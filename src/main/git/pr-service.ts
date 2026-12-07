import { execFile as nodeExecFile } from 'node:child_process'
import type { GitStatusSnapshot } from '../../shared/contracts.js'
import {
  buildCompareUrl,
  inferDefaultBaseBranch,
  isValidBranchRef,
  parseGitRemoteUrl,
  preferredRemoteName,
  type GitCreatePrRequest,
  type GitCreatePrResult,
  type GitPrStatus,
  type GitShipRequest,
  type GitShipResult,
} from '../../shared/git-ship-draft.js'

const GH_AUTH_TIMEOUT_MS = 10_000
const GH_CREATE_TIMEOUT_MS = 30_000
const MAX_OUTPUT_BYTES = 1024 * 1024
const MAX_PR_TITLE_LENGTH = 256
const MAX_PR_BODY_LENGTH = 65_536

const SAFE_REMOTE_PATTERN = /^[\w.-]{1,128}$/

export interface PrCommandOptions {
  cwd: string
  timeout: number
  windowsHide: true
  maxBuffer?: number | undefined
  env?: NodeJS.ProcessEnv | undefined
}

export interface PrCommandOutput {
  stdout: string
  stderr: string
}

/** Injectable safe process runner seam (must never invoke a shell). */
export type PrCommandRunner = (
  file: string,
  args: readonly string[],
  options: PrCommandOptions,
) => Promise<PrCommandOutput>

/** Narrow subset of GitService used by PrService so push always passes through assertNoCommittedSecrets. */
export interface GitServiceLike {
  readonly current: GitStatusSnapshot
  refresh(): Promise<GitStatusSnapshot>
  stage(relativePaths: string[]): Promise<GitStatusSnapshot>
  commit(message: string): Promise<GitStatusSnapshot>
  push(): Promise<GitStatusSnapshot>
  pushBranch(remote: string, branch: string): Promise<GitStatusSnapshot>
  remoteUrl(remote: string): Promise<string | null>
}

export interface PrServiceOptions {
  ghPath?: string | undefined
  runCommand?: PrCommandRunner | undefined
  authTimeoutMs?: number | undefined
  createTimeoutMs?: number | undefined
}

interface GhAuthCheckResult {
  available: boolean
  authenticated: boolean
  reason?: string | undefined
}

/**
 * Safe Pull Request & 1-Click Ship orchestration service.
 *
 * Security invariants:
 * - Always invokes `gh` via `execFile` with explicit argv arrays, `windowsHide: true`,
 *   and bounded timeouts (zero shell interpolation).
 * - Never runs `git push` directly; all pushes go through `GitService.push()` or
 *   `GitService.pushBranch()`, which enforce `assertNoCommittedSecrets` fail-closed.
 * - Falls back cleanly to verified `https://` GitHub/GitLab compare URLs for ND's
 *   canonical visible browser when `gh` is unavailable or unauthenticated.
 */
export class PrService {
  private readonly git: GitServiceLike
  private readonly ghPath: string
  private readonly runCommand: PrCommandRunner
  private readonly authTimeoutMs: number
  private readonly createTimeoutMs: number

  constructor(git: GitServiceLike, options: PrServiceOptions = {}) {
    this.git = git
    this.ghPath = options.ghPath?.trim() || 'gh'
    this.runCommand = options.runCommand ?? defaultExecFileRunner
    this.authTimeoutMs = options.authTimeoutMs ?? GH_AUTH_TIMEOUT_MS
    this.createTimeoutMs = options.createTimeoutMs ?? GH_CREATE_TIMEOUT_MS
  }

  async status(requestedRemote?: string): Promise<GitPrStatus> {
    const snapshot = await this.git.refresh()
    const defaultBaseBranch = inferDefaultBaseBranch(snapshot.branches)

    if (!snapshot.repoRoot) {
      return {
        ghAvailable: false,
        ghAuthenticated: false,
        remoteName: null,
        remoteUrl: null,
        provider: 'unknown',
        defaultBaseBranch,
        reason: 'This folder is not a Git repository.',
      }
    }

    const remoteName = this.resolveRemoteName(snapshot, requestedRemote)
    const remoteUrl = remoteName ? await this.git.remoteUrl(remoteName) : null
    const parsed = parseGitRemoteUrl(remoteUrl)
    const provider = parsed?.provider ?? 'unknown'

    if (provider === 'gitlab') {
      return {
        ghAvailable: false,
        ghAuthenticated: false,
        remoteName,
        remoteUrl: parsed?.webUrl ?? remoteUrl,
        provider,
        defaultBaseBranch,
        reason: 'GitLab merge requests open via ND Browser compare URL.',
      }
    }

    const gh = await this.checkGhAuth(snapshot.repoRoot)
    return {
      ghAvailable: gh.available,
      ghAuthenticated: gh.authenticated,
      remoteName,
      remoteUrl: parsed?.webUrl ?? remoteUrl,
      provider,
      defaultBaseBranch,
      ...(gh.reason ? { reason: gh.reason } : {}),
    }
  }

  async createPr(request: GitCreatePrRequest): Promise<GitCreatePrResult> {
    const snapshot = await this.git.refresh()
    const repoRoot = snapshot.repoRoot
    if (!repoRoot) {
      throw new Error('Cannot open a pull request: this folder is not a Git repository.')
    }

    const headBranch = (request.headBranch ?? snapshot.branch ?? '').trim()
    if (!isValidBranchRef(headBranch)) {
      throw new Error('Cannot open a pull request: active branch is missing, detached, or invalid.')
    }

    const baseBranch = (request.baseBranch ?? inferDefaultBaseBranch(snapshot.branches)).trim()
    if (!isValidBranchRef(baseBranch)) {
      throw new Error(`Invalid base branch '${baseBranch}'.`)
    }
    if (baseBranch === headBranch) {
      throw new Error(`Head branch '${headBranch}' matches base branch '${baseBranch}'. Create or switch to a feature branch before opening a PR.`)
    }

    const title = sanitizePrText(request.title, MAX_PR_TITLE_LENGTH).trim()
    if (!title) {
      throw new Error('A pull request title is required.')
    }
    const body = sanitizePrText(request.body, MAX_PR_BODY_LENGTH)

    const remoteName = this.resolveRemoteName(snapshot, request.remote)
    if (!remoteName) {
      throw new Error('No Git remote is configured for this repository.')
    }
    const remoteUrl = await this.git.remoteUrl(remoteName)
    const parsed = parseGitRemoteUrl(remoteUrl)
    if (!parsed || parsed.provider === 'unknown') {
      throw new Error('Could not determine a supported GitHub or GitLab remote URL for pull requests.')
    }

    const compareUrl = buildCompareUrl({
      remoteUrl: parsed.webUrl,
      headBranch,
      baseBranch,
      title,
      body,
    })

    if (parsed.provider === 'gitlab') {
      if (!compareUrl) {
        throw new Error('Unable to build a verified GitLab merge request compare URL.')
      }
      return {
        mode: 'compare-url',
        url: compareUrl,
        provider: 'gitlab',
        headBranch,
        baseBranch,
        fallbackReason: 'GitLab merge requests open via ND Browser compare URL.',
      }
    }

    const gh = await this.checkGhAuth(repoRoot)
    if (!gh.available || !gh.authenticated) {
      if (!compareUrl) {
        throw new Error(gh.reason ?? 'GitHub CLI (gh) is unavailable and no compare URL could be constructed.')
      }
      return {
        mode: 'compare-url',
        url: compareUrl,
        provider: 'github',
        headBranch,
        baseBranch,
        fallbackReason: gh.reason ?? 'GitHub CLI (gh) is unavailable; opened compare URL instead.',
      }
    }

    const args = [
      'pr',
      'create',
      '--title',
      title,
      '--body',
      body,
      '--base',
      baseBranch,
      '--head',
      headBranch,
      ...(request.draft ? ['--draft'] : []),
    ]

    try {
      const result = await this.runCommand(this.ghPath, args, {
        cwd: repoRoot,
        timeout: this.createTimeoutMs,
        windowsHide: true,
        maxBuffer: MAX_OUTPUT_BYTES,
      })
      const prUrl = extractVerifiedHttpsUrl(result.stdout, parsed.host)
        ?? extractVerifiedHttpsUrl(result.stderr, parsed.host)
      if (!prUrl) {
        if (compareUrl) {
          return {
            mode: 'compare-url',
            url: compareUrl,
            provider: 'github',
            headBranch,
            baseBranch,
            fallbackReason: 'GitHub CLI completed without returning a verified pull request URL.',
          }
        }
        throw new Error('GitHub CLI did not return a verified pull request URL.')
      }
      return {
        mode: 'gh-pr',
        url: prUrl,
        provider: 'github',
        headBranch,
        baseBranch,
      }
    } catch (error) {
      const code = errorCode(error)
      const stderr = errorStderr(error)
      const message = error instanceof Error ? error.message : String(error)

      // If gh already created a PR for this branch and printed its verified URL, surface it cleanly.
      const existingUrl = /already exists/i.test(stderr)
        ? extractVerifiedHttpsUrl(stderr, parsed.host)
        : null
      if (existingUrl) {
        return {
          mode: 'gh-pr',
          url: existingUrl,
          provider: 'github',
          headBranch,
          baseBranch,
        }
      }

      if (compareUrl && (code === 'ENOENT' || isGhAuthError(stderr) || isGhAuthError(message))) {
        return {
          mode: 'compare-url',
          url: compareUrl,
          provider: 'github',
          headBranch,
          baseBranch,
          fallbackReason: code === 'ENOENT'
            ? 'GitHub CLI (gh) is not installed; opened compare URL instead.'
            : 'GitHub CLI (gh) authentication failed; opened compare URL instead.',
        }
      }

      const detail = stderr.trim() || message
      throw new Error(`Failed to create pull request via gh CLI: ${detail}`)
    }
  }

  /**
   * 1-Click Ship pipeline: optional stage-all -> commit -> secret-scanned push (via GitService) -> optional PR.
   * Push NEVER bypasses `GitService.assertNoCommittedSecrets`.
   */
  async ship(request: GitShipRequest): Promise<GitShipResult> {
    let snapshot = await this.git.refresh()
    if (!snapshot.repoRoot) {
      throw new Error('Cannot ship: this folder is not a Git repository.')
    }
    if (snapshot.conflicts.length > 0) {
      throw new Error(`Resolve ${snapshot.conflicts.length} merge ${snapshot.conflicts.length === 1 ? 'conflict' : 'conflicts'} before shipping.`)
    }

    const shouldPush = Boolean(request.push || request.openPr)
    let committed = false
    let pushed = false
    let secretScanPassed = false

    if (request.stageAll) {
      const pathsToStage = Array.from(new Set([
        ...snapshot.unstaged.map((change) => change.path),
        ...snapshot.untracked.map((change) => change.path),
      ]))
      if (pathsToStage.length > 0) {
        snapshot = await this.git.stage(pathsToStage)
      }
    }

    const hasDirtyWorktree = snapshot.unstaged.length > 0 || snapshot.untracked.length > 0
    if (snapshot.staged.length > 0) {
      const commitMessage = sanitizePrText(request.commitMessage, MAX_PR_BODY_LENGTH).trim()
      if (!commitMessage) {
        throw new Error('A commit message is required to commit staged changes.')
      }
      snapshot = await this.git.commit(commitMessage)
      committed = true
    } else if (hasDirtyWorktree && shouldPush) {
      throw new Error('Stage your changes or enable "Stage all changes" before pushing.')
    }

    const remoteName = this.resolveRemoteName(snapshot, request.remote)
    if (shouldPush) {
      if (!remoteName) {
        throw new Error('No Git remote is configured. Connect a remote before pushing.')
      }
      if (!snapshot.branch || !isValidBranchRef(snapshot.branch)) {
        throw new Error('Cannot push from a detached HEAD. Create or switch to a branch first.')
      }
      const activeBranch = snapshot.branches.find((branch) => branch.name === snapshot.branch)
      // Always delegate pushing to GitService so assertNoCommittedSecrets runs fail-closed.
      snapshot = activeBranch?.upstream
        ? await this.git.push()
        : await this.git.pushBranch(remoteName, snapshot.branch)
      pushed = true
      secretScanPassed = true
    }

    let pr: GitCreatePrResult | undefined
    if (request.openPr) {
      const fallbackTitle = request.commitMessage.split(/\r?\n/)[0]?.trim() || snapshot.heads[0]?.message.split(/\r?\n/)[0]?.trim() || ''
      const prTitle = (request.prTitle ?? fallbackTitle).trim()
      pr = await this.createPr({
        title: prTitle,
        body: request.prBody ?? '',
        ...(request.baseBranch ? { baseBranch: request.baseBranch } : {}),
        ...(snapshot.branch ? { headBranch: snapshot.branch } : {}),
        ...(request.draftPr !== undefined ? { draft: request.draftPr } : {}),
        ...(remoteName ? { remote: remoteName } : {}),
      })
    }

    return {
      snapshot,
      committed,
      pushed,
      secretScanPassed,
      ...(pr ? { pr } : {}),
    }
  }

  async checkGhAuth(cwd: string): Promise<GhAuthCheckResult> {
    try {
      await this.runCommand(this.ghPath, ['auth', 'status'], {
        cwd,
        timeout: this.authTimeoutMs,
        windowsHide: true,
        maxBuffer: MAX_OUTPUT_BYTES,
      })
      return { available: true, authenticated: true }
    } catch (error) {
      const code = errorCode(error)
      if (code === 'ENOENT') {
        return {
          available: false,
          authenticated: false,
          reason: 'GitHub CLI (gh) is not installed. Opening compare URL in ND Browser instead.',
        }
      }
      return {
        available: true,
        authenticated: false,
        reason: 'GitHub CLI (gh) is not authenticated. Run `gh auth login` or open the compare URL in ND Browser.',
      }
    }
  }

  private resolveRemoteName(snapshot: GitStatusSnapshot, requested?: string): string | null {
    if (requested !== undefined && requested.trim() !== '') {
      const trimmed = requested.trim()
      if (!SAFE_REMOTE_PATTERN.test(trimmed) || trimmed.startsWith('-')) {
        throw new Error(`'${trimmed}' is not a valid Git remote name.`)
      }
      return trimmed
    }
    return preferredRemoteName(snapshot.remotes)
  }
}

function defaultExecFileRunner(
  file: string,
  args: readonly string[],
  options: PrCommandOptions,
): Promise<PrCommandOutput> {
  return new Promise((resolve, reject) => {
    nodeExecFile(
      file,
      [...args],
      {
        cwd: options.cwd,
        timeout: options.timeout,
        windowsHide: true,
        maxBuffer: options.maxBuffer ?? MAX_OUTPUT_BYTES,
        ...(options.env ? { env: options.env } : {}),
      },
      (error, stdout, stderr) => {
        if (error) {
          const enriched = error as Error & { stdout?: string; stderr?: string }
          enriched.stdout = typeof stdout === 'string' ? stdout : String(stdout ?? '')
          enriched.stderr = typeof stderr === 'string' ? stderr : String(stderr ?? '')
          reject(enriched)
          return
        }
        resolve({
          stdout: typeof stdout === 'string' ? stdout : String(stdout ?? ''),
          stderr: typeof stderr === 'string' ? stderr : String(stderr ?? ''),
        })
      },
    )
  })
}

function sanitizePrText(value: string, maxLength: number): string {
  return value.replace(/\0/g, '').slice(0, maxLength)
}

function extractVerifiedHttpsUrl(output: string, expectedHost?: string): string | null {
  const matches = output.match(/https:\/\/[^\s"'<>]+/g)
  if (!matches || matches.length === 0) return null
  for (let index = matches.length - 1; index >= 0; index -= 1) {
    const raw = matches[index]?.replace(/[.,;)]+$/, '')
    if (!raw) continue
    try {
      const parsed = new URL(raw)
      if (parsed.protocol !== 'https:') continue
      if (expectedHost && parsed.hostname.toLowerCase() !== expectedHost.toLowerCase()) continue
      return parsed.toString()
    } catch {
      continue
    }
  }
  return null
}

function errorCode(error: unknown): string | undefined {
  if (!error || typeof error !== 'object') return undefined
  const code = (error as { code?: unknown }).code
  return typeof code === 'string' ? code : undefined
}

function errorStderr(error: unknown): string {
  if (!error || typeof error !== 'object') return ''
  const stderr = (error as { stderr?: unknown }).stderr
  return typeof stderr === 'string' ? stderr : ''
}

function isGhAuthError(text: string): boolean {
  return /not logged into|gh auth login|authentication failed|bad credentials|no oauth token|requires authentication/i.test(text)
}

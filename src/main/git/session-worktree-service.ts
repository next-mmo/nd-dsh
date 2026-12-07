import { createHash, randomUUID } from 'node:crypto'
import { execFile } from 'node:child_process'
import { existsSync, mkdirSync, promises as fs, readFileSync, renameSync, rmSync, writeFileSync } from 'node:fs'
import { basename, dirname, isAbsolute, join, relative, resolve } from 'node:path'
import { promisify } from 'node:util'
import {
  SESSION_WORKTREE_BRANCH_PREFIX,
  parseAheadBehind,
  parsePorcelainCounts,
  sanitizeWorktreeSlug,
  type SessionWorktreeApplyOptions,
  type SessionWorktreeApplyResult,
  type SessionWorktreeInfo,
  type SessionWorktreeRemoveOptions,
  type SessionWorktreeRemoveResult,
  type SessionWorktreeStatus,
} from '../../shared/session-worktree.js'
import { removeDisposableArtifacts, type WorktreeGitRunner } from '../organization/task-worktree.js'

const execFileAsync = promisify(execFile)
const MAX_GIT_OUTPUT = 24 * 1024 * 1024
const DEFAULT_REMOVE_RETRIES = 5
const DEFAULT_REMOVE_RETRY_DELAY_MS = 100
const SESSION_WORKTREE_BRANCH_PATTERN = /^nd-dsh\/chat-[a-z0-9][a-z0-9-]{0,63}$/

const AUTO_COMMIT_EXCLUDED_PATHS = [
  ':(exclude,glob)**/node_modules/**',
  ':(exclude,glob)**/.pnpm-store/**',
  ':(exclude,glob)**/.npm-cache/**',
  ':(exclude,glob)**/dist/**',
  ':(exclude,glob)**/build/**',
  ':(exclude,glob)**/.next/**',
  ':(exclude,glob)**/.turbo/**',
  ':(exclude,glob)**/.cache/**',
  ':(exclude,glob)**/coverage/**',
]

interface PersistedSessionWorktreeFile {
  version: 1
  worktrees: SessionWorktreeInfo[]
}

export interface SessionWorktreeServiceOptions {
  /** Git runner (production uses `createCoreWorktreeGit(core)`; tests default to local git). */
  runGit?: WorktreeGitRunner
  /** Optional JSON store path so session -> worktree mappings persist across restarts. */
  storePath?: string
  /** Bounded retries for Windows directory/worktree cleanup (default: 5). */
  removeRetries?: number
  /** Retry delay in ms for Windows cleanup (default: 100). */
  removeRetryDelayMs?: number
}

export class SessionWorktreeConflictError extends Error {
  readonly code = 'session-worktree-conflict'
}

export class SessionWorktreeDirtyBaseError extends Error {
  readonly code = 'session-worktree-dirty-base'
}

export class SessionWorktreeBaseBranchError extends Error {
  readonly code = 'session-worktree-base-branch-mismatch'
}

/**
 * Interactive per-thread Git worktree lifecycle service.
 *
 * Unlike `TaskWorktreeManager` (which serves automated Company OS tasks), this
 * service manages user-initiated chat worktrees under
 * `.nd-dsh-worktrees/<repoKey>/chat-<slug>-<hash>` so parallel interactive
 * threads — including panes in `ChatSplitStage` — can edit files without
 * colliding on the primary checkout, inspect live ahead/behind/dirty state,
 * cleanly merge back into the base branch, or tear down safely on Windows.
 */
export class SessionWorktreeService {
  private readonly runGit: WorktreeGitRunner
  private readonly storePath: string | undefined
  private readonly removeRetries: number
  private readonly removeRetryDelayMs: number
  private readonly records = new Map<string, SessionWorktreeInfo>()
  private readonly knownRoots = new Set<string>()
  private loaded = false

  constructor(options: SessionWorktreeServiceOptions = {}) {
    this.runGit = options.runGit ?? git
    this.storePath = options.storePath
    this.removeRetries = Math.max(1, Math.floor(options.removeRetries ?? DEFAULT_REMOVE_RETRIES))
    this.removeRetryDelayMs = Math.max(10, Math.floor(options.removeRetryDelayMs ?? DEFAULT_REMOVE_RETRY_DELAY_MS))
  }

  /** Whether ND owns this interactive chat worktree path. */
  ownsRoot(path: string): boolean {
    this.ensureLoaded()
    if (!path?.trim()) return false
    return this.knownRoots.has(normalizeRoot(path))
  }

  /** Synchronously return recorded worktree metadata for a chat session. */
  get(sessionId: string): SessionWorktreeInfo | undefined {
    this.ensureLoaded()
    const record = this.records.get(sessionId)
    return record ? { ...record } : undefined
  }

  /** List recorded chat worktrees, optionally filtered to one repository. */
  async list(repoPath?: string): Promise<SessionWorktreeInfo[]> {
    this.ensureLoaded()
    let targetRootKey: string | undefined
    if (repoPath?.trim()) {
      const resolved = await repositoryRoot(repoPath, this.runGit).catch(() => resolve(repoPath))
      targetRootKey = normalizeRoot(resolved)
    }
    const items = [...this.records.values()]
      .filter((item) => targetRootKey === undefined || normalizeRoot(item.repoRoot) === targetRootKey)
      .sort((left, right) => right.createdAt - left.createdAt)
      .map((item) => ({ ...item }))
    return items
  }

  /**
   * Create (or idempotently recover) an isolated Git worktree and branch for an
   * interactive chat thread under `.nd-dsh-worktrees/<repoKey>/chat-<slug>`.
   */
  async create(repoPath: string, sessionId: string, label?: string): Promise<SessionWorktreeInfo> {
    this.ensureLoaded()
    const cleanSessionId = sessionId.trim()
    if (!cleanSessionId) {
      throw new Error('Session worktree creation requires a non-empty session id.')
    }
    if (!repoPath?.trim()) {
      throw new Error('Session worktree creation requires a repository workspace path.')
    }

    const repoRoot = await repositoryRoot(repoPath, this.runGit).catch((error) => {
      throw new Error(`Session worktrees require a Git repository: ${errorMessage(error)}`)
    })

    const existing = this.records.get(cleanSessionId)
    if (existing && normalizeRoot(existing.repoRoot) === normalizeRoot(repoRoot)) {
      if (await isAttachedWorktree(existing.worktreePath, this.runGit)) {
        this.knownRoots.add(normalizeRoot(existing.worktreePath))
        return { ...existing }
      }
    }

    const hasHead = await this.runGit(repoRoot, ['rev-parse', '--verify', 'HEAD'])
      .then(() => true)
      .catch(() => false)
    if (!hasHead) {
      throw new Error('Cannot create a worktree before the repository has an initial commit.')
    }

    const baseBranch = await currentBranchName(repoRoot, this.runGit)
    const cleanLabel = label?.trim() || undefined
    const descriptor = describeSessionWorktree(repoRoot, cleanSessionId, cleanLabel)

    if (await isAttachedWorktree(descriptor.worktreePath, this.runGit)) {
      const info: SessionWorktreeInfo = {
        sessionId: cleanSessionId,
        repoRoot,
        worktreePath: descriptor.worktreePath,
        branch: descriptor.branch,
        baseBranch,
        ...(cleanLabel === undefined ? {} : { label: cleanLabel }),
        createdAt: existing?.createdAt ?? Date.now(),
      }
      this.recordWorktree(info)
      return { ...info }
    }

    await fs.mkdir(dirname(descriptor.worktreePath), { recursive: true })
    if (await pathExists(descriptor.worktreePath)) {
      throw new Error(`ND session worktree path already exists and is not a Git worktree: ${descriptor.worktreePath}`)
    }

    await this.runGit(repoRoot, ['worktree', 'prune'])
    if (await branchExists(repoRoot, descriptor.branch, this.runGit)) {
      await this.runGit(repoRoot, ['worktree', 'add', descriptor.worktreePath, descriptor.branch])
    } else {
      await this.runGit(repoRoot, ['worktree', 'add', '-b', descriptor.branch, descriptor.worktreePath, 'HEAD'])
    }

    const info: SessionWorktreeInfo = {
      sessionId: cleanSessionId,
      repoRoot,
      worktreePath: descriptor.worktreePath,
      branch: descriptor.branch,
      baseBranch,
      ...(cleanLabel === undefined ? {} : { label: cleanLabel }),
      createdAt: Date.now(),
    }
    this.recordWorktree(info)
    return { ...info }
  }

  /** Inspect live ahead/behind/dirty counts for a chat session's worktree. */
  async status(sessionId: string): Promise<SessionWorktreeStatus> {
    this.ensureLoaded()
    const info = this.records.get(sessionId)
    if (!info) {
      throw new Error(`No worktree is registered for session ${sessionId}.`)
    }

    const [exists, baseStatus] = await Promise.all([
      isAttachedWorktree(info.worktreePath, this.runGit),
      this.runGit(info.repoRoot, ['status', '--porcelain=v1', '--untracked-files=all']).catch(() => ({ stdout: '', stderr: '' })),
    ])
    const baseDirty = baseStatus.stdout.trim().length > 0

    if (!exists) {
      return {
        sessionId: info.sessionId,
        repoRoot: info.repoRoot,
        worktreePath: info.worktreePath,
        branch: info.branch,
        baseBranch: info.baseBranch,
        exists: false,
        ahead: 0,
        behind: 0,
        dirtyCount: 0,
        stagedCount: 0,
        unstagedCount: 0,
        untrackedCount: 0,
        baseDirty,
      }
    }

    const baseRef = await resolveBaseComparisonRef(info.repoRoot, info.baseBranch, this.runGit)
    const [wtStatus, revList, headResult] = await Promise.all([
      this.runGit(info.worktreePath, ['status', '--porcelain=v1', '--untracked-files=all']),
      this.runGit(info.worktreePath, ['rev-list', '--left-right', '--count', `${baseRef}...HEAD`]).catch(() => ({ stdout: '0\t0', stderr: '' })),
      this.runGit(info.worktreePath, ['rev-parse', 'HEAD']).catch(() => ({ stdout: '', stderr: '' })),
    ])

    const counts = parsePorcelainCounts(wtStatus.stdout)
    const { ahead, behind } = parseAheadBehind(revList.stdout)
    const head = headResult.stdout.trim()

    return {
      sessionId: info.sessionId,
      repoRoot: info.repoRoot,
      worktreePath: info.worktreePath,
      branch: info.branch,
      baseBranch: info.baseBranch,
      exists: true,
      ahead,
      behind,
      dirtyCount: counts.dirtyCount,
      stagedCount: counts.stagedCount,
      unstagedCount: counts.unstagedCount,
      untrackedCount: counts.untrackedCount,
      baseDirty,
      ...(head ? { head } : {}),
    }
  }

  /**
   * Merge a chat worktree branch cleanly (`--no-ff`) into the base checkout.
   *
   * Fails closed if the base checkout has uncommitted changes or if the merge
   * produces conflicts — aborting the merge on base and leaving the worktree
   * intact and clean.
   */
  async applyToBase(sessionId: string, options: SessionWorktreeApplyOptions = {}): Promise<SessionWorktreeApplyResult> {
    this.ensureLoaded()
    const info = this.records.get(sessionId)
    if (!info) {
      throw new Error(`No worktree is registered for session ${sessionId}.`)
    }
    if (!isSafeSessionWorktreeBranch(info.branch) || !isSafeSessionWorktreePath(info.repoRoot, info.worktreePath)) {
      throw new Error(`Refusing to apply unsafe worktree metadata for session ${sessionId}.`)
    }
    if (!(await isAttachedWorktree(info.worktreePath, this.runGit))) {
      throw new Error(`Worktree directory is missing or detached: ${info.worktreePath}`)
    }
    if (!(await branchExists(info.repoRoot, info.branch, this.runGit))) {
      throw new Error(`Worktree branch ${info.branch} does not exist.`)
    }

    // Verify base branch & detached-HEAD state BEFORE checking/auto-committing worktree edits.
    const activeBaseBranch = await currentBranchName(info.repoRoot, this.runGit)
    if (activeBaseBranch === 'HEAD') {
      throw new SessionWorktreeBaseBranchError(
        'Base workspace is in detached HEAD state. Check out a branch before applying this worktree.',
      )
    }
    if (info.baseBranch !== 'HEAD' && activeBaseBranch !== info.baseBranch) {
      throw new SessionWorktreeBaseBranchError(
        `Base workspace is on '${activeBaseBranch}', expected '${info.baseBranch}'. Switch back to '${info.baseBranch}' before applying this worktree.`,
      )
    }

    const baseStatus = await this.runGit(info.repoRoot, ['status', '--porcelain=v1', '--untracked-files=all'])
    if (baseStatus.stdout.trim()) {
      throw new SessionWorktreeDirtyBaseError(
        'Base workspace has uncommitted changes. Commit, stash, or discard them before applying this worktree.',
      )
    }

    const wtStatus = await this.runGit(info.worktreePath, ['status', '--porcelain=v1', '--untracked-files=all'])
    let autoCommitted = false
    if (wtStatus.stdout.trim()) {
      if (options.autoCommitDirty === false) {
        throw new Error('Worktree has uncommitted changes. Commit them or allow auto-commit before applying to base.')
      }
      await this.runGit(info.worktreePath, ['add', '-u', '--', '.']).catch(() => undefined)
      await this.runGit(info.worktreePath, ['add', '-A', '--', '.', ...AUTO_COMMIT_EXCLUDED_PATHS])
      const staged = await this.runGit(info.worktreePath, ['diff', '--cached', '--name-only'])
      if (staged.stdout.trim()) {
        const message = options.commitMessage?.trim()
          || `nd-dsh: apply ${info.label ? info.label.slice(0, 80) : info.branch}`
        await this.runGit(info.worktreePath, [
          '-c', 'user.name=ND-DSH',
          '-c', 'user.email=nd-dsh@local',
          'commit', '-m', message,
        ])
        autoCommitted = true
      }
    }

    if (await isAncestor(info.repoRoot, info.branch, 'HEAD', this.runGit)) {
      const head = (await this.runGit(info.repoRoot, ['rev-parse', 'HEAD'])).stdout.trim()
      return {
        merged: false,
        alreadyMerged: true,
        baseBranch: activeBaseBranch,
        branch: info.branch,
        head,
        autoCommitted,
        message: `${info.branch} is already merged into ${activeBaseBranch}.`,
      }
    }

    try {
      await this.runGit(info.repoRoot, [
        '-c', 'user.name=ND-DSH',
        '-c', 'user.email=nd-dsh@local',
        'merge', '--no-ff', '--no-edit', info.branch,
      ])
    } catch (error) {
      await this.runGit(info.repoRoot, ['merge', '--abort']).catch(() => undefined)
      throw new SessionWorktreeConflictError(
        `Merge conflict applying ${info.branch} into ${activeBaseBranch}; ND aborted the merge and left your worktree intact. ${errorMessage(error)}`,
      )
    }

    const head = (await this.runGit(info.repoRoot, ['rev-parse', 'HEAD'])).stdout.trim()
    return {
      merged: true,
      alreadyMerged: false,
      baseBranch: activeBaseBranch,
      branch: info.branch,
      head,
      autoCommitted,
      message: `Merged ${info.branch} into ${activeBaseBranch}.`,
    }
  }

  /**
   * Safely remove a chat session's worktree and optionally delete its local
   * branch, with Windows retry/hardening for locked directories.
   */
  async remove(sessionId: string, options: SessionWorktreeRemoveOptions = {}): Promise<SessionWorktreeRemoveResult> {
    this.ensureLoaded()
    const info = this.records.get(sessionId)
    if (!info) {
      return { removed: false, branchDeleted: false, sessionId }
    }
    if (!isSafeSessionWorktreeBranch(info.branch) || !isSafeSessionWorktreePath(info.repoRoot, info.worktreePath)) {
      throw new Error(`Refusing to remove unsafe worktree metadata for session ${sessionId}.`)
    }

    const force = options.force === true
    const deleteBranch = options.deleteBranch !== false
    const attached = await isAttachedWorktree(info.worktreePath, this.runGit)

    if (attached && !force) {
      const status = await this.runGit(info.worktreePath, ['status', '--porcelain=v1', '--untracked-files=all'])
      if (status.stdout.trim()) {
        throw new Error('Worktree has uncommitted changes. Pass force=true to remove it and discard local edits.')
      }
    }

    if (attached) {
      await removeDisposableArtifacts(info.worktreePath, this.runGit).catch(() => undefined)
      const removeArgs = force
        ? ['worktree', 'remove', '--force', info.worktreePath]
        : ['worktree', 'remove', info.worktreePath]
      let lastError: unknown
      for (let attempt = 0; attempt < this.removeRetries; attempt += 1) {
        try {
          await this.runGit(info.repoRoot, removeArgs)
          lastError = undefined
          break
        } catch (error) {
          lastError = error
          if (attempt + 1 < this.removeRetries) {
            await delay(this.removeRetryDelayMs * (attempt + 1))
          }
        }
      }
      if (lastError && (await pathExists(info.worktreePath))) {
        await safeRemoveWorktreeDir(info.worktreePath, this.removeRetries, this.removeRetryDelayMs)
      }
    } else if (await pathExists(info.worktreePath)) {
      await safeRemoveWorktreeDir(info.worktreePath, this.removeRetries, this.removeRetryDelayMs)
    }

    await this.runGit(info.repoRoot, ['worktree', 'prune']).catch(() => undefined)
    await fs.rmdir(dirname(info.worktreePath)).catch(() => undefined)

    let branchDeleted = false
    if (deleteBranch && (await branchExists(info.repoRoot, info.branch, this.runGit))) {
      const flag = force ? '-D' : '-d'
      branchDeleted = await this.runGit(info.repoRoot, ['branch', flag, '--', info.branch])
        .then(() => true)
        .catch(() => false)
    }

    this.records.delete(sessionId)
    this.knownRoots.delete(normalizeRoot(info.worktreePath))
    this.persist()

    return {
      removed: true,
      branchDeleted,
      sessionId,
    }
  }

  private recordWorktree(info: SessionWorktreeInfo): void {
    this.records.set(info.sessionId, info)
    this.knownRoots.add(normalizeRoot(info.worktreePath))
    this.persist()
  }

  private ensureLoaded(): void {
    if (this.loaded) return
    this.loaded = true
    if (!this.storePath || !existsSync(this.storePath)) return
    try {
      const parsed = JSON.parse(readFileSync(this.storePath, 'utf8')) as unknown
      if (!parsed || typeof parsed !== 'object' || Array.isArray(parsed)) return
      const record = parsed as Partial<PersistedSessionWorktreeFile>
      if (record.version !== 1 || !Array.isArray(record.worktrees)) return
      for (const entry of record.worktrees) {
        if (!isValidWorktreeInfo(entry)) continue
        this.records.set(entry.sessionId, entry)
        this.knownRoots.add(normalizeRoot(entry.worktreePath))
      }
    } catch {
      // Fail closed on corrupt metadata: ignore unreadable file instead of crashing startup.
      this.records.clear()
      this.knownRoots.clear()
    }
  }

  private persist(): void {
    if (!this.storePath) return
    const dir = dirname(this.storePath)
    mkdirSync(dir, { recursive: true })
    const payload: PersistedSessionWorktreeFile = {
      version: 1,
      worktrees: [...this.records.values()].sort((left, right) => left.createdAt - right.createdAt),
    }
    const tempPath = `${this.storePath}.${process.pid}.${randomUUID()}.tmp`
    try {
      writeFileSync(tempPath, `${JSON.stringify(payload, null, 2)}\n`, 'utf8')
      renameSync(tempPath, this.storePath)
    } catch (error) {
      try { rmSync(tempPath, { force: true }) } catch { /* best effort */ }
      throw error
    }
  }
}

function describeSessionWorktree(
  repoRoot: string,
  sessionId: string,
  label?: string,
): { worktreePath: string; branch: string } {
  const repoKey = createHash('sha256').update(normalizeRoot(repoRoot)).digest('hex').slice(0, 12)
  const slug = sanitizeWorktreeSlug(label ?? sessionId, 24)
  const digest = createHash('sha256').update(sessionId).digest('hex').slice(0, 8)
  const suffix = `${slug}-${digest}`
  const dirName = `chat-${suffix}`
  return {
    branch: `${SESSION_WORKTREE_BRANCH_PREFIX}${suffix}`,
    worktreePath: join(dirname(repoRoot), '.nd-dsh-worktrees', repoKey, dirName),
  }
}

function isSafeSessionWorktreeBranch(branch: string): boolean {
  return SESSION_WORKTREE_BRANCH_PATTERN.test(branch)
}

function isSafeSessionWorktreePath(repoRoot: string, worktreePath: string): boolean {
  const container = normalizeRoot(join(dirname(resolve(repoRoot)), '.nd-dsh-worktrees'))
  const candidate = normalizeRoot(worktreePath)
  const rel = relative(container, candidate)
  if (!rel || rel.startsWith('..') || isAbsolute(rel)) return false
  return basename(candidate).startsWith('chat-')
}

async function safeRemoveWorktreeDir(worktreePath: string, maxRetries: number, retryDelay: number): Promise<void> {
  const stat = await fs.lstat(worktreePath).catch(() => undefined)
  if (!stat || stat.isSymbolicLink()) return
  await fs.rm(worktreePath, {
    recursive: true,
    force: true,
    maxRetries,
    retryDelay,
  })
}

function isValidWorktreeInfo(value: unknown): value is SessionWorktreeInfo {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false
  const candidate = value as Record<string, unknown>
  if (
    typeof candidate.sessionId !== 'string' || candidate.sessionId.length === 0 ||
    typeof candidate.repoRoot !== 'string' || candidate.repoRoot.length === 0 ||
    typeof candidate.worktreePath !== 'string' || candidate.worktreePath.length === 0 ||
    typeof candidate.branch !== 'string' || !isSafeSessionWorktreeBranch(candidate.branch) ||
    typeof candidate.baseBranch !== 'string' || candidate.baseBranch.length === 0 || candidate.baseBranch.startsWith('-') ||
    typeof candidate.createdAt !== 'number' || !Number.isFinite(candidate.createdAt) ||
    (candidate.label !== undefined && typeof candidate.label !== 'string')
  ) {
    return false
  }
  return isSafeSessionWorktreePath(candidate.repoRoot, candidate.worktreePath)
}

function normalizeRoot(path: string): string {
  const resolved = resolve(path)
  return process.platform === 'win32' ? resolved.toLowerCase() : resolved
}

async function repositoryRoot(cwd: string, runGit: WorktreeGitRunner): Promise<string> {
  const target = resolve(cwd)
  return resolve((await runGit(target, ['rev-parse', '--show-toplevel'])).stdout.trim())
}

async function currentBranchName(repoRoot: string, runGit: WorktreeGitRunner): Promise<string> {
  const symbolic = await runGit(repoRoot, ['symbolic-ref', '--short', 'HEAD'])
    .then((result) => result.stdout.trim())
    .catch(() => '')
  return symbolic || 'HEAD'
}

async function resolveBaseComparisonRef(
  repoRoot: string,
  baseBranch: string,
  runGit: WorktreeGitRunner,
): Promise<string> {
  if (baseBranch !== 'HEAD' && (await branchExists(repoRoot, baseBranch, runGit))) {
    return baseBranch
  }
  return (await runGit(repoRoot, ['rev-parse', 'HEAD'])).stdout.trim()
}

async function isAttachedWorktree(path: string, runGit: WorktreeGitRunner): Promise<boolean> {
  if (!(await pathExists(path))) return false
  try {
    const root = resolve((await runGit(path, ['rev-parse', '--show-toplevel'])).stdout.trim())
    return normalizeRoot(root) === normalizeRoot(path)
  } catch {
    return false
  }
}

async function branchExists(repoRoot: string, branch: string, runGit: WorktreeGitRunner): Promise<boolean> {
  try {
    await runGit(repoRoot, ['show-ref', '--verify', '--quiet', `refs/heads/${branch}`])
    return true
  } catch {
    return false
  }
}

async function isAncestor(
  repoRoot: string,
  ancestor: string,
  descendant: string,
  runGit: WorktreeGitRunner,
): Promise<boolean> {
  try {
    await runGit(repoRoot, ['merge-base', '--is-ancestor', ancestor, descendant])
    return true
  } catch {
    return false
  }
}

async function pathExists(path: string): Promise<boolean> {
  try {
    await fs.stat(path)
    return true
  } catch {
    return false
  }
}

function delay(ms: number): Promise<void> {
  return new Promise((resolveDelay) => setTimeout(resolveDelay, ms))
}

async function git(cwd: string, args: string[]): Promise<{ stdout: string; stderr: string }> {
  const result = await execFileAsync('git', args, {
    cwd,
    encoding: 'utf8',
    maxBuffer: MAX_GIT_OUTPUT,
    windowsHide: true,
  })
  return { stdout: result.stdout, stderr: result.stderr }
}

function errorMessage(error: unknown): string {
  if (error && typeof error === 'object') {
    const stderr = (error as { stderr?: unknown }).stderr
    if (typeof stderr === 'string' && stderr.trim()) return stderr.trim()
  }
  return error instanceof Error ? error.message : String(error)
}

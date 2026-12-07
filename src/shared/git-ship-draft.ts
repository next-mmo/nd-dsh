import {
  assessDiffRisk,
  type OrganizationDiffRiskAssessment,
} from './diff-risk.js'
import type { GitFileChange, GitStatusSnapshot } from './contracts.js'

export type GitRemoteProvider = 'github' | 'gitlab' | 'unknown'

export interface ParsedGitRemote {
  provider: GitRemoteProvider
  host: string
  /** Owner/namespace + repository path, e.g. "acme/app" or "group/subgroup/app". */
  repoPath: string
  /** Credential-free HTTPS repository web URL, e.g. "https://github.com/acme/app". */
  webUrl: string
}

export interface BuildCompareUrlOptions {
  remoteUrl: string | null | undefined
  headBranch: string
  baseBranch?: string | undefined
  title?: string | undefined
  body?: string | undefined
}

export type GitShipCommitType =
  | 'feat'
  | 'fix'
  | 'docs'
  | 'test'
  | 'style'
  | 'refactor'
  | 'chore'
  | 'ci'
  | 'build'

export type GitShipFileStatus =
  | 'added'
  | 'modified'
  | 'deleted'
  | 'renamed'
  | 'untracked'
  | 'conflict'

export interface GitShipDraftFile {
  path: string
  status: GitShipFileStatus
  staged: boolean
  originalPath?: string | undefined
}

export interface GitShipDraftCommitRef {
  hash: string
  message: string
}

export interface GitShipDraftInput {
  branch: string | null
  baseBranch?: string | undefined
  staged: readonly GitFileChange[]
  unstaged: readonly GitFileChange[]
  untracked: readonly GitFileChange[]
  conflicts?: readonly GitFileChange[] | undefined
  recentCommits?: readonly GitShipDraftCommitRef[] | undefined
  ahead?: number | undefined
  changedLines?: number | null | undefined
  binary?: boolean | undefined
  fingerprint?: string | undefined
  exact?: boolean | undefined
  remoteUrl?: string | null | undefined
  assessedAt?: number | undefined
}

export interface GitShipDraftStats {
  totalFiles: number
  stagedFiles: number
  unstagedFiles: number
  untrackedFiles: number
  conflictFiles: number
  added: number
  modified: number
  deleted: number
  renamed: number
  changedLines: number | null
}

export interface GitShipDraft {
  commitType: GitShipCommitType
  scope: string | null
  commitMessage: string
  prTitle: string
  prBody: string
  baseBranch: string
  headBranch: string | null
  compareUrl: string | null
  risk: OrganizationDiffRiskAssessment
  stats: GitShipDraftStats
  files: GitShipDraftFile[]
}

/** Shared Ship / PR contracts wired across main, preload, and renderer. */
export interface GitPrStatus {
  ghAvailable: boolean
  ghAuthenticated: boolean
  remoteName: string | null
  remoteUrl: string | null
  provider: GitRemoteProvider
  defaultBaseBranch: string
  reason?: string | undefined
}

export interface GitCreatePrRequest {
  title: string
  body: string
  baseBranch?: string | undefined
  headBranch?: string | undefined
  draft?: boolean | undefined
  remote?: string | undefined
}

export interface GitCreatePrResult {
  mode: 'gh-pr' | 'compare-url'
  url: string
  provider: GitRemoteProvider
  headBranch: string
  baseBranch: string
  fallbackReason?: string | undefined
}

export interface GitShipRequest {
  commitMessage: string
  stageAll?: boolean | undefined
  push: boolean
  openPr: boolean
  prTitle?: string | undefined
  prBody?: string | undefined
  baseBranch?: string | undefined
  draftPr?: boolean | undefined
  remote?: string | undefined
}

export interface GitShipResult {
  snapshot: GitStatusSnapshot
  committed: boolean
  pushed: boolean
  secretScanPassed: boolean
  pr?: GitCreatePrResult | undefined
}

export interface GitShipDesktopApiExtension {
  prStatus?(remote?: string): Promise<GitPrStatus>
  ship?(request: GitShipRequest): Promise<GitShipResult>
  createPr?(request: GitCreatePrRequest): Promise<GitCreatePrResult>
  remoteUrl?(remote?: string): Promise<string | null>
}

const SAFE_BRANCH_PATTERN = /^[\w.\-/]{1,256}$/
const SAFE_HOST_PATTERN = /^[a-z0-9](?:[a-z0-9.-]*[a-z0-9])?$/i
const SAFE_PATH_SEGMENT = /^[A-Za-z0-9._-]+$/
const SCP_SSH_PATTERN = /^(?:[A-Za-z0-9._-]+@)?([A-Za-z0-9.-]+):([^/].*)$/

const DOC_FILE_PATTERN = /(^|\/)(readme|changelog|contributing|license|docs\/)|(\.(md|mdx|txt|rst))$/i
const TEST_FILE_PATTERN = /(^|\/)(tests?|__tests__|e2e)\/|\.(test|spec)\.[cm]?[jt]sx?$/i
const STYLE_FILE_PATTERN = /\.(css|scss|sass|less|styl|svg)$/i
const CI_FILE_PATTERN = /(^|\/)(\.github\/workflows\/|\.gitlab-ci\.ya?ml|\.circleci\/)/i
const BUILD_FILE_PATTERN = /(^|\/)(package(-lock)?\.json|pnpm-lock\.yaml|yarn\.lock|cargo\.(toml|lock)|tsconfig[^/]*\.json|vite\.config\.[^/]+|electron\.vite\.config\.[^/]+|dockerfile|makefile)$/i

const BRANCH_TYPE_PREFIXES: ReadonlyArray<readonly [RegExp, GitShipCommitType]> = [
  [/^(?:fix|bugfix|hotfix|patch)(?:\/|-|_)/i, 'fix'],
  [/^(?:feat|feature)(?:\/|-|_)/i, 'feat'],
  [/^(?:docs?|documentation)(?:\/|-|_)/i, 'docs'],
  [/^(?:tests?|spec|e2e)(?:\/|-|_)/i, 'test'],
  [/^(?:refactor|cleanup)(?:\/|-|_)/i, 'refactor'],
  [/^(?:style|ui-style|css)(?:\/|-|_)/i, 'style'],
  [/^(?:ci|workflow)(?:\/|-|_)/i, 'ci'],
  [/^(?:build|deps|release)(?:\/|-|_)/i, 'build'],
  [/^(?:chore|maint|infra)(?:\/|-|_)/i, 'chore'],
]

const DEFAULT_BRANCHES = new Set(['main', 'master', 'develop', 'dev', 'trunk', 'head'])

const MAX_COMPARE_TITLE_LENGTH = 200
const MAX_COMPARE_BODY_LENGTH = 1500
const MAX_PR_BODY_FILES = 15

export function isValidBranchRef(branch: string | null | undefined): branch is string {
  if (!branch) return false
  return (
    SAFE_BRANCH_PATTERN.test(branch)
    && !branch.startsWith('-')
    && !branch.startsWith('/')
    && !branch.endsWith('/')
    && !branch.endsWith('.lock')
    && !branch.includes('..')
    && !branch.includes('//')
  )
}

export function detectRemoteProvider(host: string): GitRemoteProvider {
  const lower = host.toLowerCase()
  if (lower === 'github.com' || lower.endsWith('.github.com') || /(^|\.)github([.-]|$)/.test(lower)) {
    return 'github'
  }
  if (lower === 'gitlab.com' || lower.endsWith('.gitlab.com') || /(^|\.)gitlab([.-]|$)/.test(lower)) {
    return 'gitlab'
  }
  return 'unknown'
}

/**
 * Parse a GitHub or GitLab HTTPS/SSH remote URL into a credential-free web base URL.
 * Rejects local filesystem paths, control characters, and unsafe protocols.
 */
export function parseGitRemoteUrl(rawUrl: string | null | undefined): ParsedGitRemote | null {
  if (!rawUrl) return null
  const trimmed = rawUrl.trim()
  if (!trimmed || /[\s\x00-\x1f]/.test(trimmed)) return null

  let host = ''
  let rawPath = ''
  let port = ''

  if (/^https?:\/\//i.test(trimmed) || /^ssh:\/\//i.test(trimmed)) {
    let parsed: URL
    try {
      parsed = new URL(trimmed)
    } catch {
      return null
    }
    if (parsed.protocol !== 'https:' && parsed.protocol !== 'http:' && parsed.protocol !== 'ssh:') {
      return null
    }
    host = parsed.hostname.toLowerCase()
    rawPath = parsed.pathname.replace(/^\/+/, '')
    // Preserve non-standard HTTPS web ports only for HTTP(S) remotes; SSH ports (e.g. 22, 2222) are not web ports.
    if ((parsed.protocol === 'https:' || parsed.protocol === 'http:') && parsed.port && parsed.port !== '443' && parsed.port !== '80') {
      port = `:${parsed.port}`
    }
  } else if (!trimmed.includes('://')) {
    // Reject Windows drive paths like C:\repo or C:/repo.
    if (/^[a-zA-Z]:[\\/]/.test(trimmed)) return null
    const scp = SCP_SSH_PATTERN.exec(trimmed)
    if (!scp) return null
    const matchedHost = scp[1]
    const matchedPath = scp[2]
    if (!matchedHost || !matchedPath) return null
    host = matchedHost.toLowerCase()
    rawPath = matchedPath.replace(/^\/+/, '')
  } else {
    return null
  }

  if (!host || !SAFE_HOST_PATTERN.test(host)) return null

  const cleanedPath = rawPath.replace(/\/+$/, '').replace(/\.git$/i, '')
  const segments = cleanedPath.split('/').filter(Boolean)
  if (segments.length < 2) return null
  if (segments.some((segment) => segment === '.' || segment === '..' || !SAFE_PATH_SEGMENT.test(segment))) {
    return null
  }

  const repoPath = segments.join('/')
  const provider = detectRemoteProvider(host)
  const webUrl = `https://${host}${port}/${repoPath}`

  return {
    provider,
    host,
    repoPath,
    webUrl,
  }
}

/**
 * Build a verified HTTPS GitHub or GitLab compare / new-PR URL.
 * Returns null for unsupported providers, invalid branch names, or invalid remotes.
 */
export function buildCompareUrl(options: BuildCompareUrlOptions): string | null {
  const remote = parseGitRemoteUrl(options.remoteUrl)
  if (!remote || remote.provider === 'unknown') return null
  if (!isValidBranchRef(options.headBranch)) return null
  if (options.baseBranch !== undefined && options.baseBranch !== '' && !isValidBranchRef(options.baseBranch)) {
    return null
  }

  const head = options.headBranch
  const base = options.baseBranch && options.baseBranch !== head ? options.baseBranch : undefined
  const title = options.title?.trim()
  const body = options.body?.trim()

  let urlString: string
  if (remote.provider === 'github') {
    const comparePath = base
      ? `${encodeBranchRef(base)}...${encodeBranchRef(head)}`
      : encodeBranchRef(head)
    const params = new URLSearchParams({ expand: '1' })
    if (title) params.set('title', truncateText(title, MAX_COMPARE_TITLE_LENGTH))
    if (body) params.set('body', truncateText(body, MAX_COMPARE_BODY_LENGTH))
    urlString = `${remote.webUrl}/compare/${comparePath}?${params.toString()}`
  } else {
    const params = new URLSearchParams()
    params.set('merge_request[source_branch]', head)
    if (base) params.set('merge_request[target_branch]', base)
    if (title) params.set('merge_request[title]', truncateText(title, MAX_COMPARE_TITLE_LENGTH))
    if (body) params.set('merge_request[description]', truncateText(body, MAX_COMPARE_BODY_LENGTH))
    urlString = `${remote.webUrl}/-/merge_requests/new?${params.toString()}`
  }

  try {
    const verified = new URL(urlString)
    return verified.protocol === 'https:' ? verified.toString() : null
  } catch {
    return null
  }
}

export function inferDefaultBaseBranch(branches: readonly { name: string }[]): string {
  if (branches.some((branch) => branch.name === 'main')) return 'main'
  if (branches.some((branch) => branch.name === 'master')) return 'master'
  return 'main'
}

export function preferredRemoteName(remotes: readonly string[]): string | null {
  if (remotes.includes('origin')) return 'origin'
  return remotes[0] ?? null
}

/**
 * Pure offline Ship draft generator (<5ms, zero network/LLM calls).
 * Produces a conventional commit message, PR title/body, deterministic diff risk
 * summary, file stats, and a verified compare URL when a supported remote is supplied.
 */
export function generateGitShipDraft(input: GitShipDraftInput): GitShipDraft {
  const conflicts = input.conflicts ?? []
  const files = collectDraftFiles(input.staged, input.unstaged, input.untracked, conflicts)
  const filePaths = files.map((file) => file.path)
  const baseBranch = input.baseBranch?.trim() || 'main'
  const headBranch = input.branch?.trim() || null
  const changedLines = typeof input.changedLines === 'number' && Number.isFinite(input.changedLines)
    ? Math.max(0, Math.round(input.changedLines))
    : null

  const stats: GitShipDraftStats = {
    totalFiles: files.length,
    stagedFiles: input.staged.length,
    unstagedFiles: input.unstaged.length,
    untrackedFiles: input.untracked.length,
    conflictFiles: conflicts.length,
    added: files.filter((file) => file.status === 'added' || file.status === 'untracked').length,
    modified: files.filter((file) => file.status === 'modified' || file.status === 'conflict').length,
    deleted: files.filter((file) => file.status === 'deleted').length,
    renamed: files.filter((file) => file.status === 'renamed').length,
    changedLines,
  }

  const fingerprint = input.fingerprint
    ?? computeDraftFingerprint(headBranch, files, input.ahead ?? 0, changedLines)

  const risk = assessDiffRisk(
    {
      files: filePaths,
      changedLines,
      binary: Boolean(input.binary),
      fingerprint,
      exact: input.exact ?? true,
    },
    undefined,
    input.assessedAt !== undefined ? { assessedAt: input.assessedAt } : {},
  )

  const commitType = inferCommitType(headBranch, files)
  const scope = inferScope(files)
  const subject = buildCommitSubject({
    branch: headBranch,
    files,
    scope,
    stats,
    recentCommits: input.recentCommits,
    ahead: input.ahead ?? 0,
  })
  const commitMessage = formatConventionalCommit(commitType, scope, subject)
  const prTitle = buildPrTitle(commitMessage, headBranch, files.length, input.recentCommits, input.ahead ?? 0)
  const prBody = buildPrBody({
    headBranch,
    baseBranch,
    commitMessage,
    files,
    stats,
    risk,
    ahead: input.ahead ?? 0,
    recentCommits: input.recentCommits,
  })

  const compareUrl = headBranch
    ? buildCompareUrl({
        remoteUrl: input.remoteUrl,
        headBranch,
        baseBranch,
        title: prTitle,
        body: prBody,
      })
    : null

  return {
    commitType,
    scope,
    commitMessage,
    prTitle,
    prBody,
    baseBranch,
    headBranch,
    compareUrl,
    risk,
    stats,
    files,
  }
}

export function generateGitShipDraftFromSnapshot(
  snapshot: GitStatusSnapshot,
  options: {
    baseBranch?: string | undefined
    remoteUrl?: string | null | undefined
    changedLines?: number | null | undefined
    binary?: boolean | undefined
    fingerprint?: string | undefined
    exact?: boolean | undefined
    assessedAt?: number | undefined
  } = {},
): GitShipDraft {
  return generateGitShipDraft({
    branch: snapshot.branch,
    baseBranch: options.baseBranch ?? inferDefaultBaseBranch(snapshot.branches),
    staged: snapshot.staged,
    unstaged: snapshot.unstaged,
    untracked: snapshot.untracked,
    conflicts: snapshot.conflicts,
    recentCommits: snapshot.heads,
    ahead: snapshot.ahead,
    changedLines: options.changedLines,
    binary: options.binary,
    fingerprint: options.fingerprint,
    exact: options.exact,
    remoteUrl: options.remoteUrl,
    assessedAt: options.assessedAt,
  })
}

function collectDraftFiles(
  staged: readonly GitFileChange[],
  unstaged: readonly GitFileChange[],
  untracked: readonly GitFileChange[],
  conflicts: readonly GitFileChange[],
): GitShipDraftFile[] {
  const byPath = new Map<string, GitShipDraftFile>()

  const upsert = (change: GitFileChange, status: GitShipFileStatus, isStaged: boolean): void => {
    const normalized = change.path.replace(/\\/g, '/').trim()
    if (!normalized) return
    const existing = byPath.get(normalized)
    if (existing) {
      if (isStaged) existing.staged = true
      if (status === 'conflict') existing.status = 'conflict'
      if (!existing.originalPath && change.originalPath) {
        existing.originalPath = change.originalPath.replace(/\\/g, '/')
      }
      return
    }
    byPath.set(normalized, {
      path: normalized,
      status,
      staged: isStaged,
      ...(change.originalPath ? { originalPath: change.originalPath.replace(/\\/g, '/') } : {}),
    })
  }

  for (const change of conflicts) upsert(change, 'conflict', false)
  for (const change of staged) upsert(change, classifyGitChange(change, true), true)
  for (const change of unstaged) upsert(change, classifyGitChange(change, false), false)
  for (const change of untracked) upsert(change, 'untracked', false)

  return Array.from(byPath.values()).sort((left, right) => left.path.localeCompare(right.path))
}

function classifyGitChange(change: GitFileChange, staged: boolean): GitShipFileStatus {
  const code = (staged ? change.x : change.y).toUpperCase()
  if (code === 'A') return 'added'
  if (code === 'D') return 'deleted'
  if (code === 'R' || code === 'C') return 'renamed'
  if (code === '?') return 'untracked'
  return 'modified'
}

function inferCommitType(branch: string | null, files: readonly GitShipDraftFile[]): GitShipCommitType {
  if (branch) {
    for (const [pattern, type] of BRANCH_TYPE_PREFIXES) {
      if (pattern.test(branch)) return type
    }
  }
  if (files.length === 0) return 'chore'

  const paths = files.map((file) => file.path)
  if (paths.every((path) => DOC_FILE_PATTERN.test(path))) return 'docs'
  if (paths.every((path) => TEST_FILE_PATTERN.test(path))) return 'test'
  if (paths.every((path) => STYLE_FILE_PATTERN.test(path))) return 'style'
  if (paths.every((path) => CI_FILE_PATTERN.test(path))) return 'ci'
  if (paths.every((path) => BUILD_FILE_PATTERN.test(path))) return 'build'

  const addedCount = files.filter((file) => file.status === 'added' || file.status === 'untracked').length
  const renamedCount = files.filter((file) => file.status === 'renamed').length
  if (addedCount > 0 && addedCount >= Math.ceil(files.length / 2)) return 'feat'
  if (renamedCount > 0 && renamedCount >= Math.ceil(files.length / 2)) return 'refactor'
  if (paths.some((path) => /\bfix\b|\bbug\b/i.test(path))) return 'fix'
  return 'chore'
}

function inferScope(files: readonly GitShipDraftFile[]): string | null {
  if (files.length === 0) return null
  const counts = new Map<string, number>()

  for (const file of files) {
    const scope = extractPathScope(file.path)
    if (!scope) continue
    counts.set(scope, (counts.get(scope) ?? 0) + 1)
  }

  let bestScope: string | null = null
  let bestCount = 0
  for (const [candidate, count] of counts.entries()) {
    if (count > bestCount || (count === bestCount && bestScope !== null && candidate < bestScope)) {
      bestScope = candidate
      bestCount = count
    }
  }

  if (!bestScope) return null
  if (bestCount / files.length >= 0.6) return bestScope
  return null
}

function extractPathScope(rawPath: string): string | null {
  const path = rawPath.replace(/\\/g, '/').replace(/^\/+/, '')
  const segments = path.split('/').filter(Boolean)
  if (segments.length === 0) return null

  const genericPrefixes = new Set(['src', 'main', 'renderer', 'shared', 'preload', 'components', 'lib', 'packages', 'apps', 'crates'])
  const dirSegments = segments.slice(0, -1)

  for (let index = dirSegments.length - 1; index >= 0; index -= 1) {
    const segment = dirSegments[index]
    if (!segment || genericPrefixes.has(segment.toLowerCase())) continue
    const sanitized = sanitizeScopeToken(segment)
    if (sanitized) return sanitized
  }

  // Fall back to the first meaningful top-level directory (e.g. docs, tests, e2e, scripts).
  const firstDir = dirSegments[0]
  if (firstDir && firstDir !== 'src') {
    const sanitized = sanitizeScopeToken(firstDir)
    if (sanitized) return sanitized
  }

  // Single root-level or flat component file: derive from filename stem.
  const fileName = segments[segments.length - 1]
  if (!fileName) return null
  const stem = fileName.replace(/\.(?:test|spec)\.[cm]?[jt]sx?$/i, '').replace(/\.[^.]+$/, '')
  return sanitizeScopeToken(stem)
}

function sanitizeScopeToken(token: string): string | null {
  const normalized = token
    .replace(/([a-z0-9])([A-Z])/g, '$1-$2')
    .toLowerCase()
    .replace(/[^a-z0-9-]+/g, '-')
    .replace(/^-+|-+$/g, '')
    .slice(0, 20)
  return normalized || null
}

function buildCommitSubject(params: {
  branch: string | null
  files: readonly GitShipDraftFile[]
  scope: string | null
  stats: GitShipDraftStats
  recentCommits?: readonly GitShipDraftCommitRef[] | undefined
  ahead: number
}): string {
  const { branch, files, scope, stats, recentCommits, ahead } = params

  if (files.length === 0) {
    const latest = recentCommits?.[0]?.message.split(/\r?\n/)[0]?.trim()
    if (ahead > 0 && latest) {
      return stripConventionalPrefix(latest)
    }
    const branchSlug = humanizeBranchSlug(branch)
    return branchSlug || 'update workspace'
  }

  const verb = inferActionVerb(stats)
  if (files.length === 1) {
    const onlyFile = files[0]!
    const baseName = fileBaseName(onlyFile.path)
    return `${verb} ${baseName}`
  }

  const branchSlug = humanizeBranchSlug(branch)
  if (branchSlug) {
    return branchSlug
  }

  if (files.length <= 3) {
    const first = fileBaseName(files[0]!.path)
    const restCount = files.length - 1
    return `${verb} ${first} and ${restCount} other ${restCount === 1 ? 'file' : 'files'}`
  }

  return `${verb} ${scope ?? 'workspace'} (${files.length} files)`
}

function inferActionVerb(stats: GitShipDraftStats): 'add' | 'remove' | 'rename' | 'update' {
  if (stats.totalFiles > 0 && stats.added === stats.totalFiles) return 'add'
  if (stats.totalFiles > 0 && stats.deleted === stats.totalFiles) return 'remove'
  if (stats.totalFiles > 0 && stats.renamed === stats.totalFiles) return 'rename'
  return 'update'
}

function humanizeBranchSlug(branch: string | null): string | null {
  if (!branch) return null
  const lower = branch.toLowerCase()
  if (DEFAULT_BRANCHES.has(lower)) return null

  const stripped = branch
    .replace(/^(?:feat|feature|fix|bugfix|hotfix|patch|docs?|tests?|refactor|chore|ci|build|style)[/_-]/i, '')
    .replace(/^nd-session[-/]/i, '')
    .trim()
  if (!stripped) return null

  const words = stripped
    .replace(/[/_-]+/g, ' ')
    .replace(/\s+/g, ' ')
    .trim()
    .toLowerCase()
  if (words.length < 3) return null
  return truncateText(words, 56)
}

function formatConventionalCommit(type: GitShipCommitType, scope: string | null, rawSubject: string): string {
  const prefix = scope ? `${type}(${scope}): ` : `${type}: `
  const cleanSubject = rawSubject.replace(/\s+/g, ' ').replace(/\.+$/, '').trim() || 'update workspace'
  const maxSubjectLength = Math.max(16, 72 - prefix.length)
  return `${prefix}${truncateText(cleanSubject, maxSubjectLength)}`
}

function buildPrTitle(
  commitMessage: string,
  branch: string | null,
  fileCount: number,
  recentCommits: readonly GitShipDraftCommitRef[] | undefined,
  ahead: number,
): string {
  if (fileCount === 0 && ahead > 0) {
    const latest = recentCommits?.[0]?.message.split(/\r?\n/)[0]?.trim()
    if (latest) return truncateText(latest, 100)
  }
  const branchSlug = humanizeBranchSlug(branch)
  if (fileCount === 0 && branchSlug) {
    return `${branchSlug.charAt(0).toUpperCase()}${branchSlug.slice(1)}`
  }
  return truncateText(commitMessage, 100)
}

function buildPrBody(params: {
  headBranch: string | null
  baseBranch: string
  commitMessage: string
  files: readonly GitShipDraftFile[]
  stats: GitShipDraftStats
  risk: OrganizationDiffRiskAssessment
  ahead: number
  recentCommits?: readonly GitShipDraftCommitRef[] | undefined
}): string {
  const { headBranch, baseBranch, commitMessage, files, stats, risk, ahead, recentCommits } = params
  const lines: string[] = []

  lines.push('## Summary')
  lines.push(`- ${commitMessage}`)
  if (headBranch) {
    lines.push(`- Branch: \`${headBranch}\` -> \`${baseBranch}\``)
  }
  if (stats.totalFiles > 0) {
    const breakdown: string[] = []
    if (stats.added > 0) breakdown.push(`${stats.added} added`)
    if (stats.modified > 0) breakdown.push(`${stats.modified} modified`)
    if (stats.deleted > 0) breakdown.push(`${stats.deleted} deleted`)
    if (stats.renamed > 0) breakdown.push(`${stats.renamed} renamed`)
    const lineStat = stats.changedLines !== null ? `, ${stats.changedLines} changed lines` : ''
    lines.push(`- Changes: ${stats.totalFiles} ${stats.totalFiles === 1 ? 'file' : 'files'} (${breakdown.join(', ')}${lineStat})`)
  } else if (ahead > 0) {
    lines.push(`- Publishing ${ahead} committed ${ahead === 1 ? 'change' : 'changes'} ahead of upstream`)
    const topCommits = (recentCommits ?? []).slice(0, Math.min(ahead, 5))
    for (const commit of topCommits) {
      const subject = commit.message.split(/\r?\n/)[0]?.trim()
      if (subject) lines.push(`  - \`${commit.hash.slice(0, 7)}\` ${subject}`)
    }
  }

  if (files.length > 0) {
    lines.push('')
    lines.push('## Files')
    const visible = files.slice(0, MAX_PR_BODY_FILES)
    for (const file of visible) {
      const badge = statusShortCode(file.status)
      const label = file.originalPath ? `${file.originalPath} -> ${file.path}` : file.path
      lines.push(`- \`[${badge}]\` \`${label}\``)
    }
    if (files.length > MAX_PR_BODY_FILES) {
      lines.push(`- ...and ${files.length - MAX_PR_BODY_FILES} more files`)
    }
  }

  lines.push('')
  lines.push('## Risk Gate (Deterministic)')
  lines.push(`- **Level**: ${risk.level.toUpperCase()} (score ${risk.score}/10, floor ${risk.floor}/10)`)
  lines.push(`- **Human review required**: ${risk.requiresHumanReview ? 'Yes' : 'No'}`)
  lines.push(`- **Summary**: ${risk.reason}`)
  if (risk.safeguards.length > 0) {
    for (const safeguard of risk.safeguards) {
      lines.push(`  - ${safeguard}`)
    }
  }

  lines.push('')
  lines.push('## Pre-flight')
  lines.push('- [x] Pre-push secret scan enforced by ND GitService')
  lines.push('- [ ] Verification checks / tests reviewed')

  return lines.join('\n')
}

function statusShortCode(status: GitShipFileStatus): string {
  switch (status) {
    case 'added':
      return 'A'
    case 'deleted':
      return 'D'
    case 'renamed':
      return 'R'
    case 'untracked':
      return 'U'
    case 'conflict':
      return '!'
    default:
      return 'M'
  }
}

function stripConventionalPrefix(message: string): string {
  return message.replace(/^[a-z]+(?:\([^)]+\))?!?:\s*/i, '').trim() || message.trim()
}

function fileBaseName(path: string): string {
  const index = path.lastIndexOf('/')
  return index === -1 ? path : path.slice(index + 1)
}

function encodeBranchRef(branch: string): string {
  return branch.split('/').map((segment) => encodeURIComponent(segment)).join('/')
}

function truncateText(value: string, maxLength: number): string {
  if (value.length <= maxLength) return value
  return `${value.slice(0, Math.max(1, maxLength - 1)).trimEnd()}…`
}

function computeDraftFingerprint(
  branch: string | null,
  files: readonly GitShipDraftFile[],
  ahead: number,
  changedLines: number | null,
): string {
  let hash = 0x811c9dc5
  const feed = (text: string): void => {
    for (let index = 0; index < text.length; index += 1) {
      hash ^= text.charCodeAt(index)
      hash = Math.imul(hash, 0x01000193)
    }
  }
  feed(branch ?? 'detached')
  feed(`|${ahead}|${changedLines ?? 'na'}`)
  for (const file of files) {
    feed(`|${file.status}:${file.staged ? '1' : '0'}:${file.path}`)
  }
  return `ship-${(hash >>> 0).toString(16).padStart(8, '0')}`
}

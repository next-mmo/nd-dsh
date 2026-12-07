export type ThreadWorktreeMode = 'local' | 'worktree'

export interface SessionWorktreeInfo {
  sessionId: string
  repoRoot: string
  worktreePath: string
  branch: string
  baseBranch: string
  label?: string
  createdAt: number
}

export interface SessionWorktreeStatus {
  sessionId: string
  repoRoot: string
  worktreePath: string
  branch: string
  baseBranch: string
  exists: boolean
  ahead: number
  behind: number
  dirtyCount: number
  stagedCount: number
  unstagedCount: number
  untrackedCount: number
  baseDirty: boolean
  head?: string
}

export interface SessionWorktreeApplyOptions {
  /** Automatically stage and commit uncommitted edits in the worktree before merging (default: true). */
  autoCommitDirty?: boolean
  /** Optional commit message used when auto-committing dirty worktree edits. */
  commitMessage?: string
}

export interface SessionWorktreeApplyResult {
  merged: boolean
  alreadyMerged: boolean
  baseBranch: string
  branch: string
  head: string
  autoCommitted: boolean
  message: string
}

export interface SessionWorktreeRemoveOptions {
  /** Force removal even if the worktree has uncommitted edits or an unmerged branch. */
  force?: boolean
  /** Delete the local chat branch after removing the worktree (default: true). */
  deleteBranch?: boolean
}

export interface SessionWorktreeRemoveResult {
  removed: boolean
  branchDeleted: boolean
  sessionId: string
}

export const SESSION_WORKTREE_BRANCH_PREFIX = 'nd-dsh/chat-'

export function sanitizeWorktreeSlug(input: string, maxLength = 28): string {
  const limit = Math.max(4, Math.floor(maxLength))
  const normalized = input
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '')
    .slice(0, limit)
    .replace(/-+$/g, '')
  return normalized || 'thread'
}

export function formatSessionWorktreeBranch(slug: string): string {
  const trimmed = slug.trim()
  const raw = trimmed.startsWith(SESSION_WORKTREE_BRANCH_PREFIX)
    ? trimmed.slice(SESSION_WORKTREE_BRANCH_PREFIX.length)
    : trimmed
  return `${SESSION_WORKTREE_BRANCH_PREFIX}${sanitizeWorktreeSlug(raw, 48)}`
}

export function shortWorktreeBranchLabel(branch: string): string {
  const trimmed = branch.trim()
  if (trimmed.startsWith('nd-dsh/')) {
    return trimmed.slice('nd-dsh/'.length)
  }
  return trimmed
}

export function parseAheadBehind(stdout: string): { behind: number; ahead: number } {
  const parts = stdout.trim().split(/\s+/)
  const behind = Number.parseInt(parts[0] ?? '0', 10)
  const ahead = Number.parseInt(parts[1] ?? '0', 10)
  return {
    behind: Number.isFinite(behind) && behind > 0 ? behind : 0,
    ahead: Number.isFinite(ahead) && ahead > 0 ? ahead : 0,
  }
}

export function parsePorcelainCounts(stdout: string): {
  dirtyCount: number
  stagedCount: number
  unstagedCount: number
  untrackedCount: number
} {
  let dirtyCount = 0
  let stagedCount = 0
  let unstagedCount = 0
  let untrackedCount = 0

  for (const rawLine of stdout.split(/\r?\n/)) {
    if (!rawLine) continue
    if (rawLine.length < 2) continue
    const x = rawLine[0] ?? ' '
    const y = rawLine[1] ?? ' '
    dirtyCount += 1
    if (x === '?' && y === '?') {
      untrackedCount += 1
      continue
    }
    if (x !== ' ' && x !== '?') stagedCount += 1
    if (y !== ' ' && y !== '?') unstagedCount += 1
  }

  return { dirtyCount, stagedCount, unstagedCount, untrackedCount }
}

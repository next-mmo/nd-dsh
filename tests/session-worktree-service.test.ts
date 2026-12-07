import { execFile } from 'node:child_process'
import { existsSync } from 'node:fs'
import { mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { promisify } from 'node:util'
import { afterEach, describe, expect, it } from 'vitest'
import {
  SessionWorktreeBaseBranchError,
  SessionWorktreeConflictError,
  SessionWorktreeDirtyBaseError,
  SessionWorktreeService,
} from '../src/main/git/session-worktree-service.js'
import {
  formatSessionWorktreeBranch,
  parseAheadBehind,
  parsePorcelainCounts,
  sanitizeWorktreeSlug,
  shortWorktreeBranchLabel,
} from '../src/shared/session-worktree.js'

const exec = promisify(execFile)
const tempDirs: string[] = []

const readNormalized = async (path: string): Promise<string> =>
  (await readFile(path, 'utf8')).replace(/\r\n/g, '\n')

async function createTempRepo(): Promise<{ parent: string; repo: string }> {
  const parent = await mkdtemp(join(tmpdir(), 'nd-session-wt-'))
  tempDirs.push(parent)
  const repo = join(parent, 'repo')
  await mkdir(repo, { recursive: true })
  await exec('git', ['init', '-b', 'main', repo])
  await exec('git', ['config', 'user.email', 'nd-test@example.com'], { cwd: repo })
  await exec('git', ['config', 'user.name', 'ND Test'], { cwd: repo })
  await writeFile(join(repo, 'README.md'), '# Repo\nline-1\n')
  await exec('git', ['add', '.'], { cwd: repo })
  await exec('git', ['commit', '-m', 'chore: initial commit'], { cwd: repo })
  return { parent, repo }
}

afterEach(async () => {
  await Promise.all(
    tempDirs.splice(0).map((dir) =>
      rm(dir, { recursive: true, force: true, maxRetries: 20, retryDelay: 100 }),
    ),
  )
})

describe('session-worktree shared helpers', () => {
  it('sanitizes slugs and formats/shortens branch labels deterministically', () => {
    expect(sanitizeWorktreeSlug('Fix Auth / OAuth2!!')).toBe('fix-auth-oauth2')
    expect(sanitizeWorktreeSlug('   ---   ')).toBe('thread')
    expect(formatSessionWorktreeBranch('Refactor Sidebar')).toBe('nd-dsh/chat-refactor-sidebar')
    expect(formatSessionWorktreeBranch('nd-dsh/chat-Already-Prefixed')).toBe('nd-dsh/chat-already-prefixed')
    expect(shortWorktreeBranchLabel('nd-dsh/chat-fix-auth-a1b2c3d4')).toBe('chat-fix-auth-a1b2c3d4')
    expect(shortWorktreeBranchLabel('feature/other')).toBe('feature/other')
  })

  it('parses ahead/behind counts and porcelain status categories accurately', () => {
    expect(parseAheadBehind('2\t5\n')).toEqual({ behind: 2, ahead: 5 })
    expect(parseAheadBehind('')).toEqual({ behind: 0, ahead: 0 })

    const porcelain = [
      'M  staged.ts',
      ' M unstaged.ts',
      'MM both.ts',
      '?? untracked.txt',
      '',
    ].join('\n')
    expect(parsePorcelainCounts(porcelain)).toEqual({
      dirtyCount: 4,
      stagedCount: 2,
      unstagedCount: 2,
      untrackedCount: 1,
    })
  })
})

describe('SessionWorktreeService', () => {
  it('creates an isolated worktree under .nd-dsh-worktrees/<repo>/chat-*, tracks ownership, persists metadata, and lists by repo', async () => {
    const { parent, repo } = await createTempRepo()
    const storePath = join(parent, 'session-worktrees.json')
    const service = new SessionWorktreeService({ storePath })

    const info = await service.create(repo, 'sess-alpha-1', 'Fix Login Flow')
    expect(info.sessionId).toBe('sess-alpha-1')
    expect(info.baseBranch).toBe('main')
    expect(info.branch).toMatch(/^nd-dsh\/chat-fix-login-flow-[0-9a-f]{8}$/)
    expect(info.worktreePath).toContain('.nd-dsh-worktrees')
    expect(info.worktreePath).toMatch(/[\\/]chat-fix-login-flow-[0-9a-f]{8}$/)
    expect(existsSync(join(info.worktreePath, 'README.md'))).toBe(true)
    expect(service.ownsRoot(info.worktreePath)).toBe(true)
    expect(service.ownsRoot(repo)).toBe(false)

    // Idempotent second call returns the same worktree without error.
    const same = await service.create(repo, 'sess-alpha-1', 'Fix Login Flow')
    expect(same.worktreePath).toBe(info.worktreePath)
    expect(same.branch).toBe(info.branch)

    // Reload from persisted storePath verifies restart survival and list/get.
    const reloaded = new SessionWorktreeService({ storePath })
    expect(reloaded.ownsRoot(info.worktreePath)).toBe(true)
    expect(reloaded.get('sess-alpha-1')).toMatchObject({
      branch: info.branch,
      worktreePath: info.worktreePath,
      baseBranch: 'main',
    })
    const listed = await reloaded.list(repo)
    expect(listed).toHaveLength(1)
    expect(listed[0]?.sessionId).toBe('sess-alpha-1')
  }, 30_000)

  it('reports live ahead, behind, dirty counts, and baseDirty accurately', async () => {
    const { repo } = await createTempRepo()
    const service = new SessionWorktreeService()
    const info = await service.create(repo, 'sess-status-1', 'Status Probe')

    // Advance base by 1 commit so worktree is 1 behind.
    await writeFile(join(repo, 'base-only.txt'), 'from base\n')
    await exec('git', ['add', 'base-only.txt'], { cwd: repo })
    await exec('git', ['commit', '-m', 'chore: advance base'], { cwd: repo })

    // Advance worktree by 2 commits, plus 1 staged edit + 1 untracked file.
    await writeFile(join(info.worktreePath, 'wt-1.txt'), 'one\n')
    await exec('git', ['add', 'wt-1.txt'], { cwd: info.worktreePath })
    await exec('git', ['commit', '-m', 'feat: wt commit 1'], { cwd: info.worktreePath })

    await writeFile(join(info.worktreePath, 'wt-2.txt'), 'two\n')
    await exec('git', ['add', 'wt-2.txt'], { cwd: info.worktreePath })
    await exec('git', ['commit', '-m', 'feat: wt commit 2'], { cwd: info.worktreePath })

    await writeFile(join(info.worktreePath, 'staged.txt'), 'staged\n')
    await exec('git', ['add', 'staged.txt'], { cwd: info.worktreePath })
    await writeFile(join(info.worktreePath, 'untracked.txt'), 'untracked\n')

    // Dirty base checkout as well.
    await writeFile(join(repo, 'local-wip.txt'), 'wip\n')

    const st = await service.status('sess-status-1')
    expect(st.exists).toBe(true)
    expect(st.ahead).toBe(2)
    expect(st.behind).toBe(1)
    expect(st.dirtyCount).toBe(2)
    expect(st.stagedCount).toBe(1)
    expect(st.untrackedCount).toBe(1)
    expect(st.baseDirty).toBe(true)
    expect(st.head).toMatch(/^[0-9a-f]{40}$/)
  }, 30_000)

  it('fails closed on applyToBase when the base checkout is dirty without mutating either checkout', async () => {
    const { repo } = await createTempRepo()
    const service = new SessionWorktreeService()
    const info = await service.create(repo, 'sess-dirty-base', 'Dirty Base Guard')

    await writeFile(join(info.worktreePath, 'feature.txt'), 'feature work\n')
    await exec('git', ['add', 'feature.txt'], { cwd: info.worktreePath })
    await exec('git', ['commit', '-m', 'feat: add feature'], { cwd: info.worktreePath })

    // Create uncommitted local change on base checkout.
    await writeFile(join(repo, 'README.md'), '# Repo\nlocal-human-edit\n')

    await expect(service.applyToBase('sess-dirty-base')).rejects.toThrow(SessionWorktreeDirtyBaseError)
    expect(existsSync(join(repo, 'feature.txt'))).toBe(false)
    expect(await readNormalized(join(repo, 'README.md'))).toBe('# Repo\nlocal-human-edit\n')
    expect(existsSync(join(info.worktreePath, 'feature.txt'))).toBe(true)
  }, 30_000)

  it('cleanly merges worktree edits into base with --no-ff and handles idempotent re-apply', async () => {
    const { repo } = await createTempRepo()
    const service = new SessionWorktreeService()
    const info = await service.create(repo, 'sess-apply-ok', 'Add Greeting')

    // Uncommitted worktree edit should be auto-committed and merged cleanly.
    await writeFile(join(info.worktreePath, 'greeting.ts'), 'export const hi = "hello"\n')

    const applied = await service.applyToBase('sess-apply-ok')
    expect(applied.merged).toBe(true)
    expect(applied.alreadyMerged).toBe(false)
    expect(applied.autoCommitted).toBe(true)
    expect(applied.baseBranch).toBe('main')
    expect(await readNormalized(join(repo, 'greeting.ts'))).toBe('export const hi = "hello"\n')

    const log = (await exec('git', ['log', '--oneline', '-n', '3'], { cwd: repo })).stdout
    expect(log).toContain('Merge branch')

    const afterStatus = await service.status('sess-apply-ok')
    expect(afterStatus.ahead).toBe(0)
    expect(afterStatus.dirtyCount).toBe(0)

    const again = await service.applyToBase('sess-apply-ok')
    expect(again.merged).toBe(false)
    expect(again.alreadyMerged).toBe(true)
  }, 30_000)

  it('fails closed on merge conflicts, aborts merge cleanly on base, and leaves worktree intact', async () => {
    const { repo } = await createTempRepo()
    const service = new SessionWorktreeService()
    const info = await service.create(repo, 'sess-conflict', 'Conflicting Edit')

    // Divergent edits to README.md on base and worktree.
    await writeFile(join(repo, 'README.md'), '# Repo\nbase-change\n')
    await exec('git', ['add', 'README.md'], { cwd: repo })
    await exec('git', ['commit', '-m', 'chore: base edit'], { cwd: repo })

    await writeFile(join(info.worktreePath, 'README.md'), '# Repo\nworktree-change\n')
    await exec('git', ['add', 'README.md'], { cwd: info.worktreePath })
    await exec('git', ['commit', '-m', 'feat: worktree edit'], { cwd: info.worktreePath })

    await expect(service.applyToBase('sess-conflict')).rejects.toThrow(SessionWorktreeConflictError)

    // Base checkout must remain completely clean and uncorrupted.
    const baseStatus = (await exec('git', ['status', '--porcelain'], { cwd: repo })).stdout.trim()
    expect(baseStatus).toBe('')
    expect(await readNormalized(join(repo, 'README.md'))).toBe('# Repo\nbase-change\n')

    // Worktree remains intact and clean so user can inspect or rebase.
    const wtStatus = await service.status('sess-conflict')
    expect(wtStatus.exists).toBe(true)
    expect(wtStatus.dirtyCount).toBe(0)
    expect(await readNormalized(join(info.worktreePath, 'README.md'))).toBe('# Repo\nworktree-change\n')
  }, 30_000)

  it('guards dirty worktree removal unless forced and cleans up worktree, branch, ownership, and persisted store', async () => {
    const { parent, repo } = await createTempRepo()
    const storePath = join(parent, 'session-worktrees.json')
    const service = new SessionWorktreeService({ storePath, removeRetries: 3, removeRetryDelayMs: 25 })
    const info = await service.create(repo, 'sess-remove-1', 'Temp Experiment')

    // Make the worktree dirty so non-forced removal refuses.
    await writeFile(join(info.worktreePath, 'scratch.txt'), 'uncommitted\n')
    await expect(service.remove('sess-remove-1')).rejects.toThrow(/uncommitted changes/i)
    expect(existsSync(info.worktreePath)).toBe(true)

    // Forced removal deletes directory, prunes git metadata, deletes branch, and clears store.
    const result = await service.remove('sess-remove-1', { force: true, deleteBranch: true })
    expect(result).toEqual({
      removed: true,
      branchDeleted: true,
      sessionId: 'sess-remove-1',
    })
    expect(existsSync(info.worktreePath)).toBe(false)
    expect(service.ownsRoot(info.worktreePath)).toBe(false)
    expect(service.get('sess-remove-1')).toBeUndefined()

    const branches = (await exec('git', ['branch', '--list', info.branch], { cwd: repo })).stdout.trim()
    expect(branches).toBe('')

    const reloaded = new SessionWorktreeService({ storePath })
    expect(reloaded.get('sess-remove-1')).toBeUndefined()
    expect(await reloaded.list(repo)).toEqual([])
  }, 30_000)

  it('fails closed on applyToBase when base checkout is on a different branch or detached HEAD without auto-committing', async () => {
    const { repo } = await createTempRepo()
    const service = new SessionWorktreeService()
    const info = await service.create(repo, 'sess-branch-mismatch', 'Branch Guard')

    // Leave an uncommitted edit in the worktree to prove applyToBase checks branch BEFORE auto-commit.
    await writeFile(join(info.worktreePath, 'pending.txt'), 'uncommitted\n')

    // Switch base checkout to another branch.
    await exec('git', ['checkout', '-b', 'other-branch'], { cwd: repo })
    await expect(service.applyToBase('sess-branch-mismatch')).rejects.toThrow(SessionWorktreeBaseBranchError)
    const wtAfterWrongBranch = await service.status('sess-branch-mismatch')
    expect(wtAfterWrongBranch.dirtyCount).toBe(1)
    expect(wtAfterWrongBranch.ahead).toBe(0)

    // Switch base checkout to detached HEAD.
    const headSha = (await exec('git', ['rev-parse', 'HEAD'], { cwd: repo })).stdout.trim()
    await exec('git', ['checkout', '--detach', headSha], { cwd: repo })
    await expect(service.applyToBase('sess-branch-mismatch')).rejects.toThrow(SessionWorktreeBaseBranchError)
    const wtAfterDetached = await service.status('sess-branch-mismatch')
    expect(wtAfterDetached.dirtyCount).toBe(1)
    expect(wtAfterDetached.ahead).toBe(0)
  }, 30_000)

  it('rejects tampered persisted metadata with unsafe worktreePath or flag-like branch names', async () => {
    const { parent, repo } = await createTempRepo()
    const storePath = join(parent, 'session-worktrees.json')
    const outsideDir = join(parent, 'outside-target')
    await mkdir(outsideDir, { recursive: true })

    await writeFile(storePath, JSON.stringify({
      version: 1,
      worktrees: [
        {
          sessionId: 'tampered-path',
          repoRoot: repo,
          worktreePath: outsideDir,
          branch: 'nd-dsh/chat-safe-12345678',
          baseBranch: 'main',
          createdAt: Date.now(),
        },
        {
          sessionId: 'tampered-branch',
          repoRoot: repo,
          worktreePath: join(parent, '.nd-dsh-worktrees', '000000000000', 'chat-evil-12345678'),
          branch: '--delete-everything',
          baseBranch: 'main',
          createdAt: Date.now(),
        },
      ],
    }, null, 2))

    const service = new SessionWorktreeService({ storePath })
    expect(service.get('tampered-path')).toBeUndefined()
    expect(service.get('tampered-branch')).toBeUndefined()
    expect(service.ownsRoot(outsideDir)).toBe(false)
    expect(await service.list(repo)).toEqual([])
    expect(existsSync(outsideDir)).toBe(true)
  }, 30_000)
})

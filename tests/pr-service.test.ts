import { describe, expect, it, vi } from 'vitest'
import type { GitStatusSnapshot } from '../src/shared/contracts.js'
import {
  PrService,
  type GitServiceLike,
  type PrCommandOptions,
  type PrCommandRunner,
} from '../src/main/git/pr-service.js'

function makeSnapshot(overrides: Partial<GitStatusSnapshot> = {}): GitStatusSnapshot {
  return {
    root: 'C:\\repo\\app',
    repoRoot: 'C:\\repo\\app',
    branch: 'feat/ship-flow',
    ahead: 1,
    behind: 0,
    heads: [
      {
        hash: '1122334455667788',
        message: 'feat(git): ship flow',
        authorName: 'Dev',
        authorEmail: 'dev@example.com',
        date: '2026-01-01T00:00:00.000Z',
      },
    ],
    branches: [
      { name: 'main', current: false },
      { name: 'feat/ship-flow', current: true, upstream: 'origin/feat/ship-flow', ahead: 1, behind: 0 },
    ],
    staged: [],
    unstaged: [],
    untracked: [],
    conflicts: [],
    remotes: ['origin'],
    timestamp: 1_700_000_000_000,
    ...overrides,
  }
}

function makeMockGit(
  initialSnapshot: GitStatusSnapshot,
  overrides: Partial<GitServiceLike> = {},
): {
  git: GitServiceLike
  calls: string[]
} {
  let current = initialSnapshot
  const calls: string[] = []
  const git: GitServiceLike = {
    get current() {
      return current
    },
    refresh: vi.fn(async () => {
      calls.push('refresh')
      return current
    }),
    stage: vi.fn(async (paths: string[]) => {
      calls.push(`stage:${paths.join(',')}`)
      current = {
        ...current,
        staged: [
          ...current.staged,
          ...paths.map((path) => ({ path, x: 'A', y: ' ' })),
        ],
        unstaged: [],
        untracked: [],
      }
      return current
    }),
    commit: vi.fn(async (message: string) => {
      calls.push(`commit:${message}`)
      current = {
        ...current,
        staged: [],
        ahead: current.ahead + 1,
      }
      return current
    }),
    push: vi.fn(async () => {
      calls.push('push')
      current = { ...current, ahead: 0 }
      return current
    }),
    pushBranch: vi.fn(async (remote: string, branch: string) => {
      calls.push(`pushBranch:${remote}:${branch}`)
      current = {
        ...current,
        ahead: 0,
        branches: current.branches.map((b) =>
          b.name === branch ? { ...b, upstream: `${remote}/${branch}`, ahead: 0 } : b,
        ),
      }
      return current
    }),
    remoteUrl: vi.fn(async () => 'git@github.com:acme/nd-dsh.git'),
    ...overrides,
  }
  return { git, calls }
}

describe('PrService', () => {
  it('invokes gh pr create with strict argv array, windowsHide, bounded timeout, and zero shell interpolation', async () => {
    const invocations: Array<{ file: string; args: readonly string[]; options: PrCommandOptions }> = []
    const runCommand: PrCommandRunner = async (file, args, options) => {
      invocations.push({ file, args, options })
      if (args[0] === 'auth') {
        return { stdout: 'Logged in to github.com', stderr: '' }
      }
      return { stdout: 'https://github.com/acme/nd-dsh/pull/42\n', stderr: '' }
    }

    const { git } = makeMockGit(makeSnapshot())
    const service = new PrService(git, { runCommand })

    const shellLikeTitle = 'feat(git): handle $(whoami) & `rm -rf /`; "safe"'
    const result = await service.createPr({
      title: shellLikeTitle,
      body: 'Body with $HOME and `backticks`',
      baseBranch: 'main',
      headBranch: 'feat/ship-flow',
      draft: true,
    })

    expect(result).toEqual({
      mode: 'gh-pr',
      url: 'https://github.com/acme/nd-dsh/pull/42',
      provider: 'github',
      headBranch: 'feat/ship-flow',
      baseBranch: 'main',
    })

    expect(invocations).toHaveLength(2)
    expect(invocations[0]?.file).toBe('gh')
    expect(invocations[0]?.args).toEqual(['auth', 'status'])
    expect(invocations[0]?.options.windowsHide).toBe(true)
    expect(invocations[0]?.options.timeout).toBeLessThanOrEqual(10_000)

    expect(invocations[1]?.file).toBe('gh')
    expect(invocations[1]?.args).toEqual([
      'pr',
      'create',
      '--title',
      shellLikeTitle,
      '--body',
      'Body with $HOME and `backticks`',
      '--base',
      'main',
      '--head',
      'feat/ship-flow',
      '--draft',
    ])
    expect(invocations[1]?.options.windowsHide).toBe(true)
    expect(invocations[1]?.options.timeout).toBeLessThanOrEqual(30_000)
  })

  it('falls back cleanly to a verified GitHub compare URL when gh CLI is not installed', async () => {
    const runCommand: PrCommandRunner = async () => {
      const err = new Error('spawn gh ENOENT') as Error & { code?: string }
      err.code = 'ENOENT'
      throw err
    }

    const { git } = makeMockGit(makeSnapshot())
    const service = new PrService(git, { runCommand })

    const status = await service.status()
    expect(status.ghAvailable).toBe(false)
    expect(status.ghAuthenticated).toBe(false)
    expect(status.provider).toBe('github')

    const result = await service.createPr({
      title: 'feat(git): ship dialog',
      body: 'Summary',
      baseBranch: 'main',
    })

    expect(result.mode).toBe('compare-url')
    expect(result.provider).toBe('github')
    expect(result.fallbackReason).toMatch(/not installed/i)
    const parsed = new URL(result.url)
    expect(parsed.protocol).toBe('https:')
    expect(parsed.pathname).toBe('/acme/nd-dsh/compare/main...feat/ship-flow')
    expect(parsed.searchParams.get('title')).toBe('feat(git): ship dialog')
  })

  it('falls back cleanly to a verified GitHub compare URL when gh is unauthenticated', async () => {
    const runCommand: PrCommandRunner = async (_file, args) => {
      if (args[0] === 'auth') {
        const err = new Error('not logged in') as Error & { stderr?: string }
        err.stderr = 'You are not logged into any GitHub hosts. Run gh auth login'
        throw err
      }
      throw new Error('gh pr create should not be invoked when unauthenticated')
    }

    const { git } = makeMockGit(makeSnapshot())
    const service = new PrService(git, { runCommand })

    const result = await service.createPr({
      title: 'fix(ui): theme parity',
      body: 'Details',
      baseBranch: 'main',
    })

    expect(result.mode).toBe('compare-url')
    expect(result.url).toContain('https://github.com/acme/nd-dsh/compare/main...feat/ship-flow')
    expect(result.fallbackReason).toMatch(/not authenticated/i)
  })

  it('opens GitLab compare URL directly without invoking gh', async () => {
    const runCommand = vi.fn<PrCommandRunner>(async () => {
      throw new Error('gh should not be invoked for GitLab remotes')
    })

    const { git } = makeMockGit(makeSnapshot(), {
      remoteUrl: vi.fn(async () => 'git@gitlab.com:acme/platform/nd-dsh.git'),
    })
    const service = new PrService(git, { runCommand })

    const result = await service.createPr({
      title: 'feat(git): gitlab mr support',
      body: 'MR body',
      baseBranch: 'main',
    })

    expect(runCommand).not.toHaveBeenCalled()
    expect(result.mode).toBe('compare-url')
    expect(result.provider).toBe('gitlab')
    expect(result.url).toContain('https://gitlab.com/acme/platform/nd-dsh/-/merge_requests/new')
  })

  it('rejects flag-like branch names and head===base attempts before running gh', async () => {
    const runCommand = vi.fn<PrCommandRunner>()
    const { git } = makeMockGit(makeSnapshot({ branch: 'feat/ship-flow' }))
    const service = new PrService(git, { runCommand })

    await expect(
      service.createPr({
        title: 'test',
        body: '',
        baseBranch: '--malicious',
      }),
    ).rejects.toThrow(/Invalid base branch/i)

    await expect(
      service.createPr({
        title: 'test',
        body: '',
        baseBranch: 'feat/ship-flow',
        headBranch: 'feat/ship-flow',
      }),
    ).rejects.toThrow(/matches base branch/i)

    expect(runCommand).not.toHaveBeenCalled()
  })

  it('orchestrates stage -> commit -> pushBranch (new branch) -> createPr through GitService', async () => {
    const runCommand: PrCommandRunner = async (_file, args) => {
      if (args[0] === 'auth') return { stdout: 'Logged in', stderr: '' }
      return { stdout: 'https://github.com/acme/nd-dsh/pull/99\n', stderr: '' }
    }

    const { git, calls } = makeMockGit(
      makeSnapshot({
        branches: [
          { name: 'main', current: false },
          { name: 'feat/ship-flow', current: true }, // no upstream yet
        ],
        unstaged: [{ path: 'src/shared/git-ship-draft.ts', x: ' ', y: 'M' }],
        untracked: [{ path: 'src/main/git/pr-service.ts', x: '?', y: '?' }],
      }),
    )

    const service = new PrService(git, { runCommand })
    const result = await service.ship({
      commitMessage: 'feat(git): add 1-click ship flow',
      stageAll: true,
      push: true,
      openPr: true,
      prTitle: 'feat(git): add 1-click ship flow',
      prBody: '## Summary\n- Ship flow',
      baseBranch: 'main',
    })

    expect(result.committed).toBe(true)
    expect(result.pushed).toBe(true)
    expect(result.secretScanPassed).toBe(true)
    expect(result.pr?.mode).toBe('gh-pr')
    expect(result.pr?.url).toBe('https://github.com/acme/nd-dsh/pull/99')
    expect(calls).toEqual([
      'refresh',
      'stage:src/shared/git-ship-draft.ts,src/main/git/pr-service.ts',
      'commit:feat(git): add 1-click ship flow',
      'pushBranch:origin:feat/ship-flow',
      'refresh',
    ])
  })

  it('never bypasses GitService secret-scan push gate and aborts PR creation when push is blocked', async () => {
    const runCommand = vi.fn<PrCommandRunner>()
    const { git } = makeMockGit(
      makeSnapshot({
        staged: [{ path: 'src/config.ts', x: 'M', y: ' ' }],
      }),
      {
        push: vi.fn(async () => {
          throw new Error(
            'Refusing to push: high-confidence secret material was detected in committed files (src/config.ts). Remove and rotate the secret, recommit, then retry.',
          )
        }),
      },
    )

    const service = new PrService(git, { runCommand })

    await expect(
      service.ship({
        commitMessage: 'chore(config): update sample fixture',
        push: true,
        openPr: true,
        prTitle: 'chore(config): update sample fixture',
        baseBranch: 'main',
      }),
    ).rejects.toThrow(/Refusing to push: high-confidence secret material was detected/i)

    expect(git.push).toHaveBeenCalledTimes(1)
    expect(runCommand).not.toHaveBeenCalled()
  })
})

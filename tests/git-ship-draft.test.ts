import { describe, expect, it } from 'vitest'
import type { GitStatusSnapshot } from '../src/shared/contracts.js'
import {
  buildCompareUrl,
  generateGitShipDraft,
  generateGitShipDraftFromSnapshot,
  isValidBranchRef,
  parseGitRemoteUrl,
} from '../src/shared/git-ship-draft.js'

describe('git ship remote URL parsing and compare URL builder', () => {
  it('parses SSH and HTTPS GitHub remotes and strips credentials', () => {
    expect(parseGitRemoteUrl('git@github.com:acme/nd-dsh.git')).toEqual({
      provider: 'github',
      host: 'github.com',
      repoPath: 'acme/nd-dsh',
      webUrl: 'https://github.com/acme/nd-dsh',
    })

    expect(parseGitRemoteUrl('ssh://git@github.com:22/acme/nd-dsh.git')).toEqual({
      provider: 'github',
      host: 'github.com',
      repoPath: 'acme/nd-dsh',
      webUrl: 'https://github.com/acme/nd-dsh',
    })

    expect(parseGitRemoteUrl('https://user:dummy-not-a-secret@github.com/acme/nd-dsh.git')).toEqual({
      provider: 'github',
      host: 'github.com',
      repoPath: 'acme/nd-dsh',
      webUrl: 'https://github.com/acme/nd-dsh',
    })
  })

  it('parses SSH and HTTPS GitLab remotes including nested subgroups', () => {
    expect(parseGitRemoteUrl('git@gitlab.com:acme/platform/nd-dsh.git')).toEqual({
      provider: 'gitlab',
      host: 'gitlab.com',
      repoPath: 'acme/platform/nd-dsh',
      webUrl: 'https://gitlab.com/acme/platform/nd-dsh',
    })

    expect(parseGitRemoteUrl('https://gitlab.internal.example/team/sub/repo.git')).toEqual({
      provider: 'gitlab',
      host: 'gitlab.internal.example',
      repoPath: 'team/sub/repo',
      webUrl: 'https://gitlab.internal.example/team/sub/repo',
    })
  })

  it('rejects local paths, traversal segments, and unsafe schemes', () => {
    expect(parseGitRemoteUrl('file:///tmp/repo.git')).toBeNull()
    expect(parseGitRemoteUrl('C:\\Users\\dev\\repo')).toBeNull()
    expect(parseGitRemoteUrl('/srv/git/repo.git')).toBeNull()
    expect(parseGitRemoteUrl('javascript:alert(1)')).toBeNull()
    expect(parseGitRemoteUrl('https://github.com/acme/../escape')).toBeNull()
    expect(parseGitRemoteUrl('https://github.com/acme/repo\nwhoami')).toBeNull()
  })

  it('builds verified GitHub and GitLab compare URLs with branch encoding', () => {
    const ghUrl = buildCompareUrl({
      remoteUrl: 'git@github.com:acme/nd-dsh.git',
      headBranch: 'feat/1-click-ship',
      baseBranch: 'main',
      title: 'feat(git): 1-click ship',
      body: 'Summary body',
    })
    expect(ghUrl).not.toBeNull()
    const ghParsed = new URL(ghUrl!)
    expect(ghParsed.protocol).toBe('https:')
    expect(ghParsed.origin).toBe('https://github.com')
    expect(ghParsed.pathname).toBe('/acme/nd-dsh/compare/main...feat/1-click-ship')
    expect(ghParsed.searchParams.get('expand')).toBe('1')
    expect(ghParsed.searchParams.get('title')).toBe('feat(git): 1-click ship')
    expect(ghParsed.searchParams.get('body')).toBe('Summary body')

    const glUrl = buildCompareUrl({
      remoteUrl: 'git@gitlab.com:acme/platform/nd-dsh.git',
      headBranch: 'fix/push-gate',
      baseBranch: 'main',
      title: 'fix(git): push gate',
    })
    expect(glUrl).not.toBeNull()
    const glParsed = new URL(glUrl!)
    expect(glParsed.protocol).toBe('https:')
    expect(glParsed.pathname).toBe('/acme/platform/nd-dsh/-/merge_requests/new')
    expect(glParsed.searchParams.get('merge_request[source_branch]')).toBe('fix/push-gate')
    expect(glParsed.searchParams.get('merge_request[target_branch]')).toBe('main')
    expect(glParsed.searchParams.get('merge_request[title]')).toBe('fix(git): push gate')
  })

  it('returns null compare URLs for unknown hosts or invalid branch refs', () => {
    expect(buildCompareUrl({
      remoteUrl: 'https://bitbucket.org/acme/repo.git',
      headBranch: 'feat/test',
      baseBranch: 'main',
    })).toBeNull()

    expect(buildCompareUrl({
      remoteUrl: 'https://github.com/acme/repo.git',
      headBranch: '--evil-flag',
      baseBranch: 'main',
    })).toBeNull()

    expect(isValidBranchRef('feat/ship-flow')).toBe(true)
    expect(isValidBranchRef('-bad')).toBe(false)
    expect(isValidBranchRef('a..b')).toBe(false)
  })
})

describe('offline git ship draft generator', () => {
  it('generates a low-risk docs conventional commit and PR body offline', () => {
    const started = performance.now()
    const draft = generateGitShipDraft({
      branch: 'docs/update-guide',
      baseBranch: 'main',
      staged: [{ path: 'docs/guide.md', x: 'M', y: ' ' }],
      unstaged: [],
      untracked: [],
      changedLines: 24,
      remoteUrl: 'git@github.com:acme/nd-dsh.git',
      assessedAt: 1_700_000_000_000,
    })
    const elapsedMs = performance.now() - started

    expect(elapsedMs).toBeLessThan(50)
    expect(draft.commitType).toBe('docs')
    expect(draft.scope).toBe('docs')
    expect(draft.commitMessage).toBe('docs(docs): update guide.md')
    expect(draft.prTitle).toBe('docs(docs): update guide.md')
    expect(draft.risk.level).toBe('low')
    expect(draft.risk.score).toBe(1)
    expect(draft.risk.requiresHumanReview).toBe(false)
    expect(draft.stats.totalFiles).toBe(1)
    expect(draft.stats.modified).toBe(1)
    expect(draft.stats.changedLines).toBe(24)
    expect(draft.prBody).toContain('## Summary')
    expect(draft.prBody).toContain('## Files')
    expect(draft.prBody).toContain('`[M]` `docs/guide.md`')
    expect(draft.prBody).toContain('## Risk Gate (Deterministic)')
    expect(draft.prBody).toContain('LOW (score 1/10, floor 1/10)')
    expect(draft.compareUrl).toContain('https://github.com/acme/nd-dsh/compare/main...docs/update-guide')
  })

  it('infers feat scope and surfaces high deterministic risk for sensitive paths', () => {
    const draft = generateGitShipDraft({
      branch: 'feat/oauth-refresh',
      baseBranch: 'main',
      staged: [
        { path: 'src/main/auth/token-store.ts', x: 'A', y: ' ' },
        { path: 'src/main/auth/oauth-client.ts', x: 'M', y: ' ' },
      ],
      unstaged: [],
      untracked: [{ path: 'src/main/auth/session-guard.ts', x: '?', y: '?' }],
      changedLines: 140,
      assessedAt: 1_700_000_000_000,
    })

    expect(draft.commitType).toBe('feat')
    expect(draft.scope).toBe('auth')
    expect(draft.commitMessage).toBe('feat(auth): oauth refresh')
    expect(draft.stats.totalFiles).toBe(3)
    expect(draft.stats.added).toBe(2)
    expect(draft.stats.modified).toBe(1)
    expect(draft.risk.level).toBe('high')
    expect(draft.risk.floor).toBeGreaterThanOrEqual(7)
    expect(draft.risk.requiresHumanReview).toBe(true)
    expect(draft.prBody).toContain('HIGH')
    expect(draft.prBody).toContain('Security, data, dependencies, deployment, or server configuration changed.')
  })

  it('infers test commit type when only test files change', () => {
    const draft = generateGitShipDraft({
      branch: 'main',
      staged: [],
      unstaged: [{ path: 'tests/pr-service.test.ts', x: ' ', y: 'M' }],
      untracked: [{ path: 'tests/git-ship-draft.test.ts', x: '?', y: '?' }],
      changedLines: 60,
    })

    expect(draft.commitType).toBe('test')
    expect(draft.scope).toBe('tests')
    expect(draft.commitMessage.startsWith('test(tests):')).toBe(true)
    expect(draft.risk.level).toBe('low')
  })

  it('generates clean-tree PR drafts from ahead commits via snapshot helper', () => {
    const snapshot: GitStatusSnapshot = {
      root: '/workspace/app',
      repoRoot: '/workspace/app',
      branch: 'fix/retry-backoff',
      ahead: 2,
      behind: 0,
      heads: [
        {
          hash: 'abcdef1234567890',
          message: 'fix(net): add exponential retry backoff',
          authorName: 'Dev',
          authorEmail: 'dev@example.com',
          date: '2026-01-01T00:00:00.000Z',
        },
      ],
      branches: [
        { name: 'master', current: false },
        { name: 'fix/retry-backoff', current: true, ahead: 2, behind: 0 },
      ],
      staged: [],
      unstaged: [],
      untracked: [],
      conflicts: [],
      remotes: ['origin'],
      timestamp: 1_700_000_000_000,
    }

    const draft = generateGitShipDraftFromSnapshot(snapshot, {
      remoteUrl: 'https://github.com/acme/app.git',
    })

    expect(draft.baseBranch).toBe('master')
    expect(draft.commitType).toBe('fix')
    expect(draft.prTitle).toBe('fix(net): add exponential retry backoff')
    expect(draft.prBody).toContain('Publishing 2 committed changes ahead of upstream')
    expect(draft.prBody).toContain('`abcdef1` fix(net): add exponential retry backoff')
    expect(draft.compareUrl).toContain('https://github.com/acme/app/compare/master...fix/retry-backoff')
  })
})

import { describe, expect, it, vi } from 'vitest'
import {
  EngineSessionRouter,
  buildTurnCheckpointLabel,
  isWritableTurnPermissionMode,
  type TurnCheckpointContext,
} from '../src/main/engines/engine-session-router.js'
import { GitError } from '../src/main/git/git-cli.js'
import { GitService } from '../src/main/git/git-service.js'
import { CODEX_CLI_ENGINE_ID, ND_HARNESS_ENGINE_ID } from '../src/shared/coding-engines.js'
import type {
  GitCheckpointRecord,
  GitCheckpointRestoreResult,
  WorkspaceState,
} from '../src/shared/contracts.js'

const WORKSPACE_STATE: WorkspaceState = {
  root: 'C:/projects/nd-checkpoints-test',
  name: 'nd-checkpoints-test',
  binding: 'project',
  projectId: 'proj-cp',
  projectName: 'Checkpoint Repo',
}

function makeRecord(overrides: Partial<GitCheckpointRecord> = {}): GitCheckpointRecord {
  return {
    id: overrides.id ?? '1700000000000-abcd1234',
    sessionId: overrides.sessionId ?? 'sess-1',
    label: overrides.label ?? 'Before: refactor auth',
    branch: overrides.branch ?? 'main',
    headSha: overrides.headSha ?? 'a'.repeat(40),
    indexTreeSha: overrides.indexTreeSha ?? 'b'.repeat(40),
    worktreeTreeSha: overrides.worktreeTreeSha ?? 'c'.repeat(40),
    timestampMs: overrides.timestampMs ?? 1_700_000_000_000,
    preexistingUntracked: overrides.preexistingUntracked ?? ['draft.txt'],
    skippedLargeFiles: overrides.skippedLargeFiles ?? [],
    skippedLargeDirs: overrides.skippedLargeDirs ?? [],
  }
}

function createGitFixture(options: {
  records?: GitCheckpointRecord[]
  currentBranch?: string
  diffStdout?: string
} = {}) {
  const root = WORKSPACE_STATE.root
  const records = options.records ?? [makeRecord()]
  const currentBranch = options.currentBranch ?? 'main'
  const diffStdout = options.diffStdout ?? 'diff --git a/src/app.ts b/src/app.ts\n--- a/src/app.ts\n+++ b/src/app.ts\n@@ -1 +1 @@\n-old\n+new\n'

  const request = vi.fn(async (method: string, params: Record<string, unknown>) => {
    if (method === 'git.exec') {
      const args = (params.args as string[]) ?? []
      if (args[0] === 'rev-parse' && args[1] === '--show-toplevel') {
        return { exitCode: 0, stdout: `${root}\n`, stderr: '', truncated: false }
      }
      if (args[0] === 'diff') {
        return { exitCode: 0, stdout: diffStdout, stderr: '', truncated: false }
      }
      if (args[0] === 'symbolic-ref') {
        return { exitCode: 0, stdout: `${currentBranch}\n`, stderr: '', truncated: false }
      }
      return { exitCode: 0, stdout: '', stderr: '', truncated: false }
    }
    if (method === 'git.status') {
      return { exitCode: 0, stderr: '', truncated: false, entries: [] }
    }
    if (method === 'git.log') {
      return { exitCode: 0, stderr: '', truncated: false, commits: [] }
    }
    if (method === 'git.checkpoint.list') {
      const filterSession = params.sessionId as string | undefined
      return filterSession ? records.filter((record) => record.sessionId === filterSession) : records
    }
    if (method === 'git.checkpoint.create') {
      const record = makeRecord({
        id: '1700000001000-ef567890',
        sessionId: String(params.sessionId),
        label: typeof params.label === 'string' ? params.label : 'checkpoint',
        branch: currentBranch,
      })
      records.unshift(record)
      return record
    }
    if (method === 'git.checkpoint.restore') {
      const record = records.find(
        (candidate) => candidate.id === params.checkpointId && candidate.sessionId === params.sessionId,
      )
      if (!record) {
        throw new Error(`checkpoint '${String(params.checkpointId)}' was not found for session '${String(params.sessionId)}'`)
      }
      if (params.allowBranchMismatch !== true && currentBranch !== record.branch) {
        throw new Error(
          `checkpoint '${record.id}' was recorded on branch '${record.branch}', but repository is currently on '${currentBranch}'`,
        )
      }
      const backup = params.createBackup !== false
        ? makeRecord({
            id: '1700000002000-backup01',
            sessionId: record.sessionId,
            label: 'before-restore',
            branch: currentBranch,
            timestampMs: 1_700_000_002_000,
          })
        : null
      if (backup) records.unshift(backup)
      const result: GitCheckpointRestoreResult = {
        restored: record,
        backup,
        removedUntracked: ['generated.tmp'],
      }
      return result
    }
    if (method === 'git.checkpoint.delete') {
      return true
    }
    throw new Error(`Unexpected RPC: ${method}`)
  })

  const service = new GitService({ state: () => WORKSPACE_STATE }, { core: { request: request as never } })
  return { service, request, root, records, diffStdout }
}

function createRouterFixture() {
  const callOrder: string[] = []
  const sessions = new Map<string, {
    sessionId: string
    engineId: string
    cwd?: string
    title: string
    createdAt: number
    updatedAt: number
    running: boolean
  }>()
  let directCounter = 0
  let harnessCounter = 0

  const directRun = vi.fn(async (_prompt: string, options?: { sessionId?: string }) => {
    callOrder.push(`direct.run:${options?.sessionId ?? 'none'}`)
    return { sessionId: options?.sessionId ?? 'direct-fallback' }
  })

  const direct = {
    run: directRun,
    stop: vi.fn(),
    listModels: async () => [{ id: 'codex-test' }],
    ownsSession: (id: string) => sessions.has(id),
    createSession: vi.fn(async (input: { cwd?: string } = {}) => {
      directCounter += 1
      const sessionId = `direct-${directCounter}`
      sessions.set(sessionId, {
        sessionId,
        engineId: CODEX_CLI_ENGINE_ID,
        ...(input.cwd ? { cwd: input.cwd } : {}),
        title: sessionId,
        createdAt: Date.now(),
        updatedAt: Date.now(),
        running: false,
      })
      return { sessionId }
    }),
    listSessions: () => [...sessions.values()],
    transcript: (sessionId: string) => ({ sessionId, engineId: CODEX_CLI_ENGINE_ID, events: [] }),
    handlesApproval: () => false,
    respond: vi.fn(),
  }

  const harnessRun = vi.fn(async (_prompt: string, options?: { sessionId?: string }) => {
    callOrder.push(`harness.run:${options?.sessionId ?? 'none'}`)
    return { sessionId: options?.sessionId ?? 'harness-fallback', ok: true }
  })

  const harness = {
    run: harnessRun,
    stop: vi.fn(),
    createSession: vi.fn(async () => {
      harnessCounter += 1
      return `harness-${harnessCounter}`
    }),
    renameSession: vi.fn(async () => {}),
    gatewayRpc: vi.fn(async (method: string) => {
      if (method === 'session.create') {
        harnessCounter += 1
        return { ok: true, value: { sessionId: `harness-${harnessCounter}` } }
      }
      return { ok: true }
    }),
    status: () => ({ state: 'ready', provider: 'deepseek', model: 'deepseek-chat' }),
  }

  const workspace = { state: () => WORKSPACE_STATE, assertUsable: vi.fn() }
  const router = new EngineSessionRouter(
    harness as never,
    direct as never,
    workspace as never,
  )

  return { router, harness, harnessRun, direct, directRun, workspace, callOrder }
}

describe('GitService checkpoint diff, restore+backup, and branch-mismatch guard', () => {
  it('diffCheckpoint returns unified diff against worktreeTreeSha with or without sessionId', async () => {
    const record = makeRecord()
    const { service, request, root, diffStdout } = createGitFixture({ records: [record] })

    const patchByIdOnly = await service.diffCheckpoint(record.id)
    expect(patchByIdOnly).toBe(diffStdout)
    expect(request).toHaveBeenCalledWith(
      'git.checkpoint.list',
      { cwd: root },
      30_000,
    )
    expect(request).toHaveBeenCalledWith(
      'git.exec',
      expect.objectContaining({
        cwd: root,
        args: ['diff', '--no-ext-diff', record.worktreeTreeSha, '--'],
      }),
      expect.any(Number),
    )

    request.mockClear()
    const patchWithSession = await service.diffCheckpoint(record.id, record.sessionId)
    expect(patchWithSession).toBe(diffStdout)
    expect(request).toHaveBeenCalledWith(
      'git.checkpoint.list',
      { cwd: root, sessionId: record.sessionId },
      30_000,
    )
  })

  it('diffCheckpoint falls back to the hidden checkpoint ref if worktreeTreeSha is not a hex SHA', async () => {
    const record = makeRecord({ worktreeTreeSha: '' })
    const { service, request, root } = createGitFixture({ records: [record] })

    await service.diffCheckpoint(record.id, record.sessionId)
    expect(request).toHaveBeenCalledWith(
      'git.exec',
      expect.objectContaining({
        cwd: root,
        args: ['diff', '--no-ext-diff', `refs/nd-checkpoints/${record.sessionId}/${record.id}`, '--'],
      }),
      expect.any(Number),
    )
  })

  it('diffCheckpoint rejects unknown checkpoints and unsafe ref segments before calling nd-core', async () => {
    const { service, request } = createGitFixture({ records: [] })

    await expect(service.diffCheckpoint('1700000000000-missing1')).rejects.toThrow(/was not found/)

    request.mockClear()
    for (const badId of ['--cached', '../escape', 'bad.lock', 'a/b', '']) {
      await expect(service.diffCheckpoint(badId)).rejects.toBeInstanceOf(GitError)
    }
    expect(request).not.toHaveBeenCalled()
  })

  it('restoreCheckpoint creates a backup snapshot and supports 1-click undo rewind', async () => {
    const original = makeRecord()
    const { service, request } = createGitFixture({ records: [original], currentBranch: 'main' })

    const restored = await service.restoreCheckpoint({
      sessionId: original.sessionId,
      checkpointId: original.id,
      createBackup: true,
    })
    expect(restored.restored.id).toBe(original.id)
    expect(restored.backup).not.toBeNull()
    expect(restored.backup?.label).toBe('before-restore')
    expect(request.mock.calls.some(([method]) => method === 'git.status')).toBe(true)

    request.mockClear()
    const backup = restored.backup!
    const undone = await service.restoreCheckpoint({
      sessionId: backup.sessionId,
      checkpointId: backup.id,
      createBackup: false,
    })
    expect(undone.restored.id).toBe(backup.id)
    expect(undone.backup).toBeNull()
    expect(request.mock.calls.some(([method]) => method === 'git.status')).toBe(true)
  })

  it('restoreCheckpoint fails closed on branch mismatch without refreshing or overriding the guard', async () => {
    const recordOnMain = makeRecord({ branch: 'main' })
    const { service, request, root } = createGitFixture({
      records: [recordOnMain],
      currentBranch: 'feature/auth',
    })

    await expect(
      service.restoreCheckpoint({
        sessionId: recordOnMain.sessionId,
        checkpointId: recordOnMain.id,
        createBackup: true,
      }),
    ).rejects.toThrow(/was recorded on branch 'main', but repository is currently on 'feature\/auth'/)

    const restoreCall = request.mock.calls.find(([method]) => method === 'git.checkpoint.restore')
    expect(restoreCall?.[1]).toEqual({
      cwd: root,
      sessionId: recordOnMain.sessionId,
      checkpointId: recordOnMain.id,
      createBackup: true,
    })
    // Guard failed before worktree mutation, so no status refresh should have run.
    expect(request.mock.calls.some(([method]) => method === 'git.status')).toBe(false)

    // Explicit opt-in forwards allowBranchMismatch: true.
    const forced = await service.restoreCheckpoint({
      sessionId: recordOnMain.sessionId,
      checkpointId: recordOnMain.id,
      createBackup: true,
      allowBranchMismatch: true,
    })
    expect(forced.restored.id).toBe(recordOnMain.id)
  })
})

describe('EngineSessionRouter auto-checkpoint hook', () => {
  it('classifies writable vs non-writable permission modes and formats labels cleanly', () => {
    expect(isWritableTurnPermissionMode(undefined)).toBe(true)
    expect(isWritableTurnPermissionMode('workspace-write')).toBe(true)
    expect(isWritableTurnPermissionMode('danger-full-access')).toBe(true)
    expect(isWritableTurnPermissionMode('read-only')).toBe(false)
    expect(isWritableTurnPermissionMode('READ-ONLY')).toBe(false)
    expect(isWritableTurnPermissionMode('plan')).toBe(false)

    expect(buildTurnCheckpointLabel('   ')).toBe('Before turn')
    expect(buildTurnCheckpointLabel('Fix\n  login   bug')).toBe('Before: Fix login bug')
    expect(buildTurnCheckpointLabel('x'.repeat(120)).length).toBeLessThanOrEqual(80)
  })

  it('captures a checkpoint BEFORE writable turns on both Harness and direct workspace engines', async () => {
    const { router, callOrder } = createRouterFixture()
    const captured: TurnCheckpointContext[] = []
    router.setTurnCheckpointHook(async (ctx) => {
      callOrder.push(`checkpoint:${ctx.sessionId}`)
      captured.push(ctx)
    })

    await router.run('Update README', {
      sessionId: 'harness-existing',
      permissionMode: 'workspace-write',
    })
    expect(captured).toHaveLength(1)
    expect(captured[0]).toEqual({
      sessionId: 'harness-existing',
      engineId: ND_HARNESS_ENGINE_ID,
      cwd: WORKSPACE_STATE.root,
      label: 'Before: Update README',
      permissionMode: 'workspace-write',
    })
    expect(callOrder).toEqual(['checkpoint:harness-existing', 'harness.run:harness-existing'])

    callOrder.length = 0
    await router.run('Edit module', {
      engineId: CODEX_CLI_ENGINE_ID,
      permissionMode: 'danger-full-access',
    })
    expect(captured).toHaveLength(2)
    expect(captured[1]).toEqual({
      sessionId: 'direct-1',
      engineId: CODEX_CLI_ENGINE_ID,
      cwd: WORKSPACE_STATE.root,
      label: 'Before: Edit module',
      permissionMode: 'danger-full-access',
    })
    expect(callOrder).toEqual(['checkpoint:direct-1', 'direct.run:direct-1'])
  })

  it('skips auto-checkpoint for read-only, plan, steer, or when no hook is set', async () => {
    const { router, harnessRun } = createRouterFixture()
    const hook = vi.fn()
    router.setTurnCheckpointHook(hook)

    await router.run('Inspect code', { sessionId: 'sess-ro', permissionMode: 'read-only' })
    await router.run('Draft a plan', { sessionId: 'sess-plan', permissionMode: 'plan' })
    await router.run('Steer turn', { sessionId: 'sess-steer', mode: 'steer', permissionMode: 'workspace-write' })
    expect(hook).not.toHaveBeenCalled()
    expect(harnessRun).toHaveBeenCalledTimes(3)

    router.setTurnCheckpointHook(undefined)
    await router.run('Normal edit', { sessionId: 'sess-none', permissionMode: 'workspace-write' })
    expect(hook).not.toHaveBeenCalled()
  })

  it('is a safe non-blocking no-op when the hook throws (non-Git dir) or hangs past timeout', async () => {
    const { router, harnessRun } = createRouterFixture()

    router.setTurnCheckpointHook(async () => {
      throw new Error('Not a git repository')
    })
    await expect(
      router.run('Edit outside git', { sessionId: 'sess-nogit', permissionMode: 'workspace-write' }),
    ).resolves.toMatchObject({ sessionId: 'sess-nogit', ok: true })
    expect(harnessRun).toHaveBeenCalledTimes(1)

    // Hung hook must not block the turn past the configured timeout budget.
    let rejectLate: ((reason?: unknown) => void) | undefined
    router.setTurnCheckpointHook(
      () => new Promise<void>((_resolve, reject) => {
        rejectLate = reject
      }),
      { timeoutMs: 25 },
    )
    const started = Date.now()
    await expect(
      router.run('Edit with slow git', { sessionId: 'sess-slow', permissionMode: 'workspace-write' }),
    ).resolves.toMatchObject({ sessionId: 'sess-slow', ok: true })
    expect(Date.now() - started).toBeLessThan(1_000)
    // Late rejection after timeout must not cause an unhandledRejection.
    rejectLate?.(new Error('late git timeout'))
    await new Promise((resolve) => setTimeout(resolve, 10))
  })
})

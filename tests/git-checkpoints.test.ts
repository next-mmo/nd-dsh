import { describe, expect, it, vi } from 'vitest'
import { GitService } from '../src/main/git/git-service.js'
import type { GitCheckpointRecord, GitCheckpointRestoreResult, WorkspaceState } from '../src/shared/contracts.js'

function fixture(root = 'C:/repo') {
  const state: WorkspaceState = {
    root,
    name: 'repo',
    binding: 'project',
    projectId: 'proj-1',
    projectName: 'Repo',
  }
  const sampleRecord: GitCheckpointRecord = {
    id: '100-abc12345',
    sessionId: 'sess-1',
    label: 'before-edit',
    branch: 'main',
    headSha: 'a'.repeat(40),
    indexTreeSha: 'b'.repeat(40),
    worktreeTreeSha: 'c'.repeat(40),
    timestampMs: 100,
    preexistingUntracked: ['notes.txt'],
    skippedLargeFiles: [],
    skippedLargeDirs: [],
  }
  const restoreResult: GitCheckpointRestoreResult = {
    restored: sampleRecord,
    backup: null,
    removedUntracked: ['extra.txt'],
  }

  const request = vi.fn(async (method: string, params: Record<string, unknown>) => {
    if (method === 'git.exec') {
      const args = (params.args as string[]) ?? []
      if (args[0] === 'rev-parse' && args[1] === '--show-toplevel') {
        return { exitCode: 0, stdout: `${root}\n`, stderr: '', truncated: false }
      }
      if (args[0] === 'symbolic-ref' || args[0] === 'rev-list' || args[0] === 'for-each-ref' || args[0] === 'remote') {
        return { exitCode: 0, stdout: '', stderr: '', truncated: false }
      }
      return { exitCode: 0, stdout: '', stderr: '', truncated: false }
    }
    if (method === 'git.status') {
      return { exitCode: 0, stderr: '', truncated: false, entries: [] }
    }
    if (method === 'git.log') {
      return { exitCode: 0, stderr: '', truncated: false, commits: [] }
    }
    if (method === 'git.checkpoint.create') return sampleRecord
    if (method === 'git.checkpoint.list') return [sampleRecord]
    if (method === 'git.checkpoint.restore') return restoreResult
    if (method === 'git.checkpoint.delete') return true
    throw new Error(`Unexpected RPC: ${method}`)
  })

  const service = new GitService({ state: () => state }, { core: { request: request as never } })
  return { service, request, sampleRecord, restoreResult, root }
}

describe('GitService checkpoints', () => {
  it('delegates create, list, restore (with refresh), and delete to nd-core RPCs', async () => {
    const { service, request, sampleRecord, restoreResult, root } = fixture()

    const created = await service.createCheckpoint('sess-1', 'before-edit')
    expect(created).toEqual(sampleRecord)
    expect(request).toHaveBeenCalledWith(
      'git.checkpoint.create',
      { cwd: root, sessionId: 'sess-1', label: 'before-edit' },
      60_000,
    )

    const listed = await service.listCheckpoints('sess-1')
    expect(listed).toEqual([sampleRecord])
    expect(request).toHaveBeenCalledWith(
      'git.checkpoint.list',
      { cwd: root, sessionId: 'sess-1' },
      30_000,
    )

    request.mockClear()
    const restored = await service.restoreCheckpoint({
      sessionId: 'sess-1',
      checkpointId: sampleRecord.id,
      createBackup: false,
    })
    expect(restored).toEqual(restoreResult)
    expect(request).toHaveBeenCalledWith(
      'git.checkpoint.restore',
      {
        cwd: root,
        sessionId: 'sess-1',
        checkpointId: sampleRecord.id,
        createBackup: false,
      },
      60_000,
    )
    // restoreCheckpoint must refresh the Git snapshot so UI status stays accurate.
    expect(request.mock.calls.some(([method]) => method === 'git.status')).toBe(true)

    const deleted = await service.deleteCheckpoint('sess-1', sampleRecord.id)
    expect(deleted).toBe(true)
    expect(request).toHaveBeenCalledWith(
      'git.checkpoint.delete',
      { cwd: root, sessionId: 'sess-1', checkpointId: sampleRecord.id },
      30_000,
    )
  })
})

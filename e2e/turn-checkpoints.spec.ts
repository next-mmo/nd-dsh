// Offline deterministic E2E spec for Upgrade 1: Turn Checkpoints & Safe Rewind
// (Rust nd-core refs/nd-checkpoints create -> mutate -> diff -> Rewind with
// automatic backup -> Undo rewind, plus live CheckpointTimeline UI verification).
/// <reference lib="dom" />

import { readFile, rm, writeFile } from 'node:fs/promises'
import { spawnSync } from 'node:child_process'
import { join } from 'node:path'
import { expect, test } from '@playwright/test'
import type { GitCheckpointRecord, GitCheckpointRestoreResult } from '../src/shared/contracts.js'
import { closeApp, createWorkspaceDir, launchApp, type LaunchedApp } from './fixtures.js'

type CheckpointRendererWindow = {
  ndDsh: {
    workspace: { setRoot(path: string): Promise<{ root: string }> }
    git: {
      refresh(): Promise<{ repoRoot: string | null }>
      createCheckpoint(sessionId: string, label?: string): Promise<GitCheckpointRecord>
      listCheckpoints(sessionId?: string): Promise<GitCheckpointRecord[]>
      diffCheckpoint(checkpointId: string, sessionId?: string): Promise<string>
      restoreCheckpoint(input: {
        sessionId: string
        checkpointId: string
        createBackup?: boolean
        allowBranchMismatch?: boolean
      }): Promise<GitCheckpointRestoreResult>
      deleteCheckpoint(sessionId: string, checkpointId: string): Promise<boolean>
    }
    dsh: {
      rpc(method: string, payload?: unknown): Promise<{ ok: boolean; value?: unknown; error?: { message?: string } }>
    }
  }
}

function runGit(cwd: string, args: string[]): void {
  const result = spawnSync('git', [
    '-c', 'user.name=ND-DSH E2E',
    '-c', 'user.email=e2e@nd-dsh.invalid',
    '-c', 'commit.gpgsign=false',
    ...args,
  ], { cwd, encoding: 'utf8', windowsHide: true })
  if (result.status !== 0) {
    throw new Error(`git ${args.join(' ')} failed: ${result.stderr?.trim() || String(result.status)}`)
  }
}

test.describe.configure({ mode: 'serial' })

let launched: LaunchedApp | undefined
let workspaceDir = ''
const rendererErrors: string[] = []

test.beforeAll(async () => {
  workspaceDir = await createWorkspaceDir()
  await writeFile(join(workspaceDir, 'counter.ts'), 'export const count = 1\n', 'utf8')
  runGit(workspaceDir, ['add', 'counter.ts'])
  runGit(workspaceDir, ['commit', '-m', 'chore: add counter fixture'])

  launched = await launchApp()
  launched.page.on('pageerror', (error) => rendererErrors.push(`pageerror: ${error.message}`))
  launched.page.on('console', (message) => {
    if (message.type() === 'error') rendererErrors.push(`console: ${message.text()}`)
  })

  await launched.page.evaluate(async (root) => {
    const api = (globalThis as unknown as CheckpointRendererWindow).ndDsh
    await api.workspace.setRoot(root)
    await api.git.refresh()
  }, workspaceDir)
})

test.afterAll(async () => {
  try {
    await closeApp(launched)
  } finally {
    if (workspaceDir) {
      await rm(workspaceDir, { recursive: true, force: true }).catch(() => undefined)
    }
  }
})

test('hidden-ref checkpoint create -> mutate -> diff -> rewind with auto-backup -> undo rewind', async () => {
  const { page } = launched!
  const sessionId = `e2e-checkpoint-${Date.now()}`

  const created = await page.evaluate(async (sid) => {
    const api = (globalThis as unknown as CheckpointRendererWindow).ndDsh
    return await api.git.createCheckpoint(sid, 'before-turn-1')
  }, sessionId)

  expect(created.sessionId).toBe(sessionId)
  expect(created.label).toBe('before-turn-1')
  expect(created.branch).toBe('main')

  // Mutate a tracked file and add a new untracked file after the checkpoint.
  await writeFile(join(workspaceDir, 'counter.ts'), 'export const count = 2\n', 'utf8')
  await writeFile(join(workspaceDir, 'untracked-after.txt'), 'created after checkpoint\n', 'utf8')

  const { records, patch } = await page.evaluate(async ({ sid, id }) => {
    const api = (globalThis as unknown as CheckpointRendererWindow).ndDsh
    const list = await api.git.listCheckpoints(sid)
    const diff = await api.git.diffCheckpoint(id, sid)
    return { records: list, patch: diff }
  }, { sid: sessionId, id: created.id })

  expect(records.some((item) => item.id === created.id)).toBe(true)
  expect(patch).toContain('counter.ts')
  expect(patch).toContain('-export const count = 1')
  expect(patch).toContain('+export const count = 2')

  // Rewind to the checkpoint with automatic backup creation.
  const rewound = await page.evaluate(async ({ sid, id }) => {
    const api = (globalThis as unknown as CheckpointRendererWindow).ndDsh
    return await api.git.restoreCheckpoint({
      sessionId: sid,
      checkpointId: id,
      createBackup: true,
    })
  }, { sid: sessionId, id: created.id })

  expect(rewound.restored.id).toBe(created.id)
  expect(rewound.backup).not.toBeNull()
  expect(rewound.removedUntracked).toContain('untracked-after.txt')
  expect((await readFile(join(workspaceDir, 'counter.ts'), 'utf8')).replace(/\r\n/g, '\n')).toBe('export const count = 1\n')

  // Undo rewind by restoring the automatic backup checkpoint.
  const backupId = rewound.backup!.id
  await page.evaluate(async ({ sid, id }) => {
    const api = (globalThis as unknown as CheckpointRendererWindow).ndDsh
    await api.git.restoreCheckpoint({
      sessionId: sid,
      checkpointId: id,
      createBackup: false,
    })
  }, { sid: sessionId, id: backupId })

  expect((await readFile(join(workspaceDir, 'counter.ts'), 'utf8')).replace(/\r\n/g, '\n')).toBe('export const count = 2\n')

  // Restore clean state and delete test checkpoints.
  await page.evaluate(async ({ sid, firstId, secondId }) => {
    const api = (globalThis as unknown as CheckpointRendererWindow).ndDsh
    await api.git.restoreCheckpoint({ sessionId: sid, checkpointId: firstId, createBackup: false })
    await api.git.deleteCheckpoint(sid, secondId)
    await api.git.deleteCheckpoint(sid, firstId)
  }, { sid: sessionId, firstId: created.id, secondId: backupId })

  expect((await readFile(join(workspaceDir, 'counter.ts'), 'utf8')).replace(/\r\n/g, '\n')).toBe('export const count = 1\n')
  expect(rendererErrors).toEqual([])
})

test('CheckpointTimeline popover rewinds and undoes rewind via UI when an active thread exists', async () => {
  const { page } = launched!
  await page.getByRole('group', { name: 'Workspace profile' }).getByRole('button', { name: 'CODING', exact: true }).click()
  await page.getByRole('navigation', { name: 'ND-DSH navigation' }).getByTitle('Agent').click()

  const beforeIds = await page.evaluate(async (root) => {
    const api = (globalThis as unknown as CheckpointRendererWindow).ndDsh
    await api.workspace.setRoot(root)
    await api.git.refresh()
    const list = await api.dsh.rpc('session.list', {})
    if (!list.ok) return null
    const items = (list.value as { items?: Array<{ sessionId?: unknown }> } | undefined)?.items ?? []
    return items.map((item) => item.sessionId).filter((id): id is string => typeof id === 'string')
  }, workspaceDir)

  test.skip(!beforeIds, 'Harness gateway session.list unavailable in this environment')
  const existingIds = new Set(beforeIds!)

  // Click New chat so ChatPanel creates and activates a real thread in the header.
  const newChatButton = page.getByRole('button', { name: 'New chat', exact: true })
  await expect(newChatButton).toBeVisible({ timeout: 10_000 })
  await newChatButton.click()

  const trigger = page.getByRole('button', { name: /Turn checkpoints/i }).first()
  await expect(trigger).toBeVisible({ timeout: 15_000 })

  let sessionId = ''
  await expect.poll(async () => {
    const items = await page.evaluate(async () => {
      const api = (globalThis as unknown as CheckpointRendererWindow).ndDsh
      const list = await api.dsh.rpc('session.list', {})
      if (!list.ok) return [] as string[]
      const rows = (list.value as { items?: Array<{ sessionId?: unknown }> } | undefined)?.items ?? []
      return rows.map((row) => row.sessionId).filter((id): id is string => typeof id === 'string')
    })
    const created = items.find((id) => !existingIds.has(id))
    if (created) sessionId = created
    return sessionId
  }, { timeout: 15_000 }).not.toBe('')

  await page.evaluate(async (sid) => {
    const api = (globalThis as unknown as CheckpointRendererWindow).ndDsh
    await api.git.createCheckpoint(sid, 'ui-turn-snapshot')
  }, sessionId)

  await writeFile(join(workspaceDir, 'counter.ts'), 'export const count = 99\n', 'utf8')

  await trigger.click()

  const popover = page.getByRole('dialog', { name: 'Turn checkpoints' })
  await expect(popover).toBeVisible()
  await expect(popover).toContainText('ui-turn-snapshot')

  // Inspect diff preview before rewinding.
  await popover.getByRole('button', { name: 'Diff', exact: true }).first().click()
  await expect(popover).toContainText('export const count = 99')

  // Click Rewind and verify file restored + Undo rewind banner appears.
  await popover.getByRole('button', { name: 'Rewind', exact: true }).first().click()
  await expect(popover.getByRole('button', { name: 'Undo rewind', exact: true })).toBeVisible({ timeout: 15_000 })
  expect((await readFile(join(workspaceDir, 'counter.ts'), 'utf8')).replace(/\r\n/g, '\n')).toBe('export const count = 1\n')

  // Click Undo rewind and wait for the backup banner itself to clear (button text flips to "Undoing…" while restore is in flight).
  await popover.getByRole('button', { name: 'Undo rewind', exact: true }).click()
  await expect(popover.getByText('Previous state saved as a backup checkpoint.')).toBeHidden({ timeout: 15_000 })
  expect((await readFile(join(workspaceDir, 'counter.ts'), 'utf8')).replace(/\r\n/g, '\n')).toBe('export const count = 99\n')

  expect(rendererErrors).toEqual([])
})

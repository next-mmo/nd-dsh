// Offline deterministic E2E spec for Upgrade 3: Interactive Per-Thread Git Worktrees
// (ThreadWorktreeChip Local/Worktree toggle, isolated branch & checkout creation,
// main checkout stays clean, dirty-base fail-closed guard, Apply to main, Remove).
/// <reference lib="dom" />

import { existsSync } from 'node:fs'
import { readFile, rm, writeFile } from 'node:fs/promises'
import { spawnSync } from 'node:child_process'
import { join } from 'node:path'
import { expect, test } from '@playwright/test'
import type {
  SessionWorktreeApplyResult,
  SessionWorktreeInfo,
  SessionWorktreeRemoveResult,
  SessionWorktreeStatus,
} from '../src/shared/session-worktree.js'
import { closeApp, createWorkspaceDir, launchApp, type LaunchedApp } from './fixtures.js'

type WorktreeRendererWindow = {
  ndDsh: {
    workspace: { setRoot(path: string): Promise<{ root: string }> }
    git: {
      refresh(): Promise<{ repoRoot: string | null }>
      worktreeCreate(sessionId: string, label?: string): Promise<SessionWorktreeInfo>
      worktreeList(): Promise<SessionWorktreeInfo[]>
      worktreeGet(sessionId: string): Promise<SessionWorktreeInfo | null>
      worktreeStatus(sessionId: string): Promise<SessionWorktreeStatus>
      worktreeApply(sessionId: string, options?: { commitMessage?: string }): Promise<SessionWorktreeApplyResult>
      worktreeRemove(sessionId: string, options?: { force?: boolean }): Promise<SessionWorktreeRemoveResult>
    }
  }
}

function runGit(cwd: string, args: string[]): string {
  const result = spawnSync('git', [
    '-c', 'user.name=ND-DSH E2E',
    '-c', 'user.email=e2e@nd-dsh.invalid',
    '-c', 'commit.gpgsign=false',
    ...args,
  ], { cwd, encoding: 'utf8', windowsHide: true })
  if (result.status !== 0) {
    throw new Error(`git ${args.join(' ')} failed in ${cwd}: ${result.stderr?.trim() || String(result.status)}`)
  }
  return result.stdout.trim()
}

test.describe.configure({ mode: 'serial' })

let launched: LaunchedApp | undefined
let workspaceDir = ''
const createdSessionIds: string[] = []
const rendererErrors: string[] = []

test.beforeAll(async () => {
  workspaceDir = await createWorkspaceDir()
  launched = await launchApp()
  launched.page.on('pageerror', (error) => rendererErrors.push(`pageerror: ${error.message}`))
  launched.page.on('console', (message) => {
    if (message.type() === 'error') rendererErrors.push(`console: ${message.text()}`)
  })

  await launched.page.evaluate(async (root) => {
    const api = (globalThis as unknown as WorktreeRendererWindow).ndDsh
    await api.workspace.setRoot(root)
    await api.git.refresh()
  }, workspaceDir)
})

test.afterAll(async () => {
  try {
    if (launched) {
      for (const sid of createdSessionIds) {
        await launched.page.evaluate(async (id) => {
          const api = (globalThis as unknown as WorktreeRendererWindow).ndDsh
          await api.git.worktreeRemove(id, { force: true }).catch(() => undefined)
        }, sid).catch(() => undefined)
      }
    }
    await closeApp(launched)
  } finally {
    if (workspaceDir) {
      await rm(workspaceDir, { recursive: true, force: true }).catch(() => undefined)
    }
  }
})

test('ThreadWorktreeChip exposes Local vs Worktree mode toggle in Git workspaces', async () => {
  const { page } = launched!

  await page.getByRole('group', { name: 'Workspace profile' }).getByRole('button', { name: 'CODING', exact: true }).click()
  await page.getByRole('navigation', { name: 'ND-DSH navigation' }).getByTitle('Agent').click()

  const modeGroup = page.getByRole('group', { name: 'Thread workspace mode' })
  await expect(modeGroup).toBeVisible({ timeout: 15_000 })

  const localBtn = modeGroup.getByRole('button', { name: 'Local', exact: true })
  const worktreeBtn = modeGroup.getByRole('button', { name: 'Worktree', exact: true })
  await expect(localBtn).toHaveAttribute('aria-pressed', 'true')
  await expect(worktreeBtn).toBeEnabled()

  await worktreeBtn.click()
  await expect(worktreeBtn).toHaveAttribute('aria-pressed', 'true')
  await expect(localBtn).toHaveAttribute('aria-pressed', 'false')

  await localBtn.click()
  await expect(localBtn).toHaveAttribute('aria-pressed', 'true')
  expect(rendererErrors).toEqual([])
})

test('isolated thread worktree keeps main checkout clean, enforces dirty-base guard, applies to main, and removes cleanly', async () => {
  const { page } = launched!
  const sessionId = `e2e-wt-${Date.now()}`
  createdSessionIds.push(sessionId)

  const created = await page.evaluate(async (sid) => {
    const api = (globalThis as unknown as WorktreeRendererWindow).ndDsh
    return await api.git.worktreeCreate(sid, 'isolated feature')
  }, sessionId)

  expect(created.sessionId).toBe(sessionId)
  expect(created.branch).toMatch(/^nd-dsh\/chat-/)
  expect(created.baseBranch).toBe('main')
  expect(created.worktreePath).not.toBe(workspaceDir)
  expect(existsSync(created.worktreePath)).toBe(true)

  // Edit a file inside the isolated worktree and verify base checkout stays completely clean.
  const featureFileName = 'isolated-feature.txt'
  await writeFile(join(created.worktreePath, featureFileName), 'built inside isolated worktree\n', 'utf8')

  expect(existsSync(join(workspaceDir, featureFileName))).toBe(false)
  expect(runGit(workspaceDir, ['status', '--porcelain'])).toBe('')

  const statusBeforeApply = await page.evaluate(async (sid) => {
    const api = (globalThis as unknown as WorktreeRendererWindow).ndDsh
    return await api.git.worktreeStatus(sid)
  }, sessionId)

  expect(statusBeforeApply.exists).toBe(true)
  expect(statusBeforeApply.dirtyCount).toBe(1)
  expect(statusBeforeApply.baseDirty).toBe(false)

  // Dirty-base fail-closed guard: base checkout with uncommitted edits refuses apply.
  const dirtyBaseFile = join(workspaceDir, 'dirty-base.tmp')
  await writeFile(dirtyBaseFile, 'uncommitted edit on main\n', 'utf8')
  const dirtyApplyError = await page.evaluate(async (sid) => {
    const api = (globalThis as unknown as WorktreeRendererWindow).ndDsh
    try {
      await api.git.worktreeApply(sid)
      return null
    } catch (error) {
      return error instanceof Error ? error.message : String(error)
    }
  }, sessionId)
  expect(dirtyApplyError).not.toBeNull()
  expect(dirtyApplyError).toMatch(/uncommitted|dirty/i)
  await rm(dirtyBaseFile, { force: true })

  // Clean apply-to-main lands the commit on base checkout.
  const applied = await page.evaluate(async (sid) => {
    const api = (globalThis as unknown as WorktreeRendererWindow).ndDsh
    return await api.git.worktreeApply(sid, { commitMessage: 'feat: apply isolated worktree changes' })
  }, sessionId)

  expect(applied.merged).toBe(true)
  expect(applied.baseBranch).toBe('main')
  expect(existsSync(join(workspaceDir, featureFileName))).toBe(true)
  expect((await readFile(join(workspaceDir, featureFileName), 'utf8')).replace(/\r\n/g, '\n')).toBe('built inside isolated worktree\n')
  expect(runGit(workspaceDir, ['log', '-1', '--pretty=%s'])).toContain('nd-dsh/chat-')

  // Remove worktree and verify cleanup.
  const removed = await page.evaluate(async (sid) => {
    const api = (globalThis as unknown as WorktreeRendererWindow).ndDsh
    const res = await api.git.worktreeRemove(sid, { force: true })
    const after = await api.git.worktreeGet(sid)
    return { res, after }
  }, sessionId)

  expect(removed.res.removed).toBe(true)
  expect(removed.after).toBeNull()
  expect(existsSync(created.worktreePath)).toBe(false)
  expect(rendererErrors).toEqual([])
})

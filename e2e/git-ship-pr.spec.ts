// Offline deterministic E2E spec for Upgrade 4: 1-Click Ship Flow
// (Smart offline draft + Risk Gate + fail-closed Push Secret Scan + Push).
/// <reference lib="dom" />

import { spawnSync } from 'node:child_process'
import { mkdir, mkdtemp, rm, writeFile } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { expect, test } from '@playwright/test'
import { closeApp, createWorkspaceDir, launchApp, type LaunchedApp } from './fixtures.js'

type ShipRendererWindow = {
  ndDsh: {
    workspace: { setRoot(path: string): Promise<{ root: string }> }
    git: { refresh(): Promise<{ branch: string | null; remotes: string[] }> }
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
let bareOriginDir = ''
let pushedHeadAfterCleanShip = ''
const rendererErrors: string[] = []

test.beforeAll(async () => {
  workspaceDir = await createWorkspaceDir()
  bareOriginDir = await mkdtemp(join(tmpdir(), 'nd-dsh-e2e-bare-origin-'))
  runGit(bareOriginDir, ['init', '--bare'])
  runGit(workspaceDir, ['remote', 'add', 'origin', bareOriginDir])
  runGit(workspaceDir, ['push', '-u', 'origin', 'main'])
  runGit(workspaceDir, ['checkout', '-b', 'feat/e2e-ship-flow'])

  launched = await launchApp()
  launched.page.on('pageerror', (error) => rendererErrors.push(`pageerror: ${error.message}`))
  launched.page.on('console', (message) => {
    if (message.type() === 'error') rendererErrors.push(`console: ${message.text()}`)
  })

  await launched.page.evaluate(async (root) => {
    const api = (globalThis as unknown as ShipRendererWindow).ndDsh
    await api.workspace.setRoot(root)
    await api.git.refresh()
  }, workspaceDir)
})

test.afterAll(async () => {
  try {
    await closeApp(launched)
  } finally {
    await Promise.all([
      workspaceDir ? rm(workspaceDir, { recursive: true, force: true }).catch(() => undefined) : Promise.resolve(),
      bareOriginDir ? rm(bareOriginDir, { recursive: true, force: true }).catch(() => undefined) : Promise.resolve(),
    ])
  }
})

test('1-Click Ship dialog generates offline draft, shows Risk Gate badge, and commits & pushes to origin', async () => {
  const { page } = launched!
  await mkdir(join(workspaceDir, 'docs'), { recursive: true })
  await writeFile(join(workspaceDir, 'docs', 'ship-guide.md'), '# Ship Guide\n\nVerified offline draft.\n', 'utf8')

  await page.getByRole('group', { name: 'Workspace profile' }).getByRole('button', { name: 'CODING', exact: true }).click()
  await page.getByRole('navigation', { name: 'ND-DSH navigation' }).getByTitle('Agent').click()
  await page.getByRole('tablist', { name: 'Agent workspace panes' }).getByRole('button', { name: 'Files', exact: true }).click()
  await page.getByRole('button', { name: 'Source Control' }).click()

  await page.evaluate(async () => {
    await (globalThis as unknown as ShipRendererWindow).ndDsh.git.refresh()
  })

  const shipTrigger = page.getByTestId('source-control-ship-btn')
  await expect(shipTrigger).toBeVisible({ timeout: 15_000 })
  await shipTrigger.click()

  const dialog = page.getByTestId('git-ship-dialog')
  await expect(dialog).toBeVisible()

  const riskBadge = dialog.getByTestId('git-ship-risk-badge')
  await expect(riskBadge).toHaveAttribute('data-risk-level', 'low')
  await expect(riskBadge).toContainText(/low/i)

  const secretBadge = dialog.getByTestId('git-ship-secret-status')
  await expect(secretBadge).toHaveAttribute('data-secret-status', 'idle')
  await expect(secretBadge).toContainText(/fail-closed/i)

  const commitInput = dialog.getByTestId('git-ship-commit-input')
  await expect(commitInput).toHaveValue(/ship-guide\.md|docs/)

  const prTitleInput = dialog.getByTestId('git-ship-pr-title-input')
  await expect(prTitleInput).not.toHaveValue('')

  const prBodyInput = dialog.getByTestId('git-ship-pr-body-input')
  await expect(prBodyInput).toHaveValue(/## Risk Gate \(Deterministic\)/)
  await expect(prBodyInput).toHaveValue(/docs\/ship-guide\.md/)

  await dialog.getByTestId('git-ship-commit-push-btn').click()

  await expect(dialog.getByTestId('git-ship-success')).toBeVisible({ timeout: 20_000 })
  await expect(secretBadge).toHaveAttribute('data-secret-status', 'passed')

  const localHead = runGit(workspaceDir, ['rev-parse', 'HEAD'])
  const remoteHead = runGit(bareOriginDir, ['rev-parse', 'refs/heads/feat/e2e-ship-flow'])
  expect(remoteHead).toBe(localHead)
  pushedHeadAfterCleanShip = remoteHead

  await dialog.locator('[data-slot="dialog-close"]').click()
  await expect(dialog).toBeHidden()
  expect(rendererErrors).toEqual([])
})

test('fail-closed secret scan blocks pushing a synthetic dummy token pattern to origin', async () => {
  const { page } = launched!
  // Dynamically construct a non-live synthetic fixture string at runtime so no
  // credential-like literal exists in repository source.
  const syntheticDummyToken = ['sk', 'test', 'placeholder', '0'.repeat(24)].join('-')
  await mkdir(join(workspaceDir, 'src'), { recursive: true })
  await writeFile(
    join(workspaceDir, 'src', 'dummy-secret-fixture.ts'),
    `export const DUMMY_FIXTURE = '${syntheticDummyToken}'\n`,
    'utf8',
  )

  await page.evaluate(async () => {
    await (globalThis as unknown as ShipRendererWindow).ndDsh.git.refresh()
  })

  await page.getByTestId('source-control-ship-btn').click()
  const dialog = page.getByTestId('git-ship-dialog')
  await expect(dialog).toBeVisible()

  // Sensitive path (`src/dummy-secret-fixture.ts`) raises the deterministic risk floor to high.
  await expect(dialog.getByTestId('git-ship-risk-badge')).toHaveAttribute('data-risk-level', 'high')

  await dialog.getByTestId('git-ship-commit-push-btn').click()

  const errorBanner = dialog.getByTestId('git-ship-error')
  await expect(errorBanner).toBeVisible({ timeout: 20_000 })
  await expect(errorBanner).toHaveAttribute('data-error-kind', 'secret-scan')
  await expect(errorBanner).toContainText(/Push Blocked by Secret Scan/i)
  await expect(errorBanner).toContainText(/high-confidence secret material/i)
  await expect(dialog.getByTestId('git-ship-secret-status')).toHaveAttribute('data-secret-status', 'blocked')

  // Verify local commit happened but remote bare origin did NOT receive the blocked commit.
  const localHead = runGit(workspaceDir, ['rev-parse', 'HEAD'])
  const remoteHead = runGit(bareOriginDir, ['rev-parse', 'refs/heads/feat/e2e-ship-flow'])
  expect(localHead).not.toBe(pushedHeadAfterCleanShip)
  expect(remoteHead).toBe(pushedHeadAfterCleanShip)

  await dialog.getByRole('button', { name: 'Cancel' }).click()
  await expect(dialog).toBeHidden()
})

// Offline deterministic E2E spec for Upgrade 2: Multi-file Review Cockpit
// (Live Risk Gate badge, Unified/Split diff toggle, inline line comments ->
// batch send into active chat composer, Ctrl/Cmd+Shift+D shortcut, Ship bridge).
/// <reference lib="dom" />

import { mkdir, rm, writeFile } from 'node:fs/promises'
import { join } from 'node:path'
import { expect, test } from '@playwright/test'
import { closeApp, createWorkspaceDir, launchApp, type LaunchedApp } from './fixtures.js'

type ReviewRendererWindow = {
  ndDsh: {
    workspace: { setRoot(path: string): Promise<{ root: string }> }
    git: { refresh(): Promise<{ staged: unknown[]; unstaged: unknown[]; untracked: unknown[] }> }
  }
}

test.describe.configure({ mode: 'serial' })

let launched: LaunchedApp | undefined
let workspaceDir = ''
const rendererErrors: string[] = []

test.beforeAll(async () => {
  workspaceDir = await createWorkspaceDir()
  await mkdir(join(workspaceDir, 'docs'), { recursive: true })
  await mkdir(join(workspaceDir, 'src', 'main', 'auth'), { recursive: true })
  await writeFile(
    join(workspaceDir, 'docs', 'notes.md'),
    '# Notes\n\n- Documented review flow\n- Added risk gate summary\n',
    'utf8',
  )
  await writeFile(
    join(workspaceDir, 'src', 'main', 'auth', 'policy-check.ts'),
    [
      'export function checkPolicy(role: string): boolean {',
      '  if (!role) return false',
      '  return role === "admin"',
      '}',
      '',
    ].join('\n'),
    'utf8',
  )

  launched = await launchApp()
  launched.page.on('pageerror', (error) => rendererErrors.push(`pageerror: ${error.message}`))
  launched.page.on('console', (message) => {
    if (message.type() === 'error') rendererErrors.push(`console: ${message.text()}`)
  })

  await launched.page.evaluate(async (root) => {
    const api = (globalThis as unknown as ReviewRendererWindow).ndDsh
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

test('Review Cockpit opens from Source Control, shows live Risk Gate, supports Unified/Split + inline comments -> chat', async () => {
  const { page } = launched!

  await page.getByRole('group', { name: 'Workspace profile' }).getByRole('button', { name: 'CODING', exact: true }).click()
  await page.getByRole('navigation', { name: 'ND-DSH navigation' }).getByTitle('Agent').click()
  await page.getByRole('tablist', { name: 'Agent workspace panes' }).getByRole('button', { name: 'Files', exact: true }).click()
  await page.getByRole('button', { name: 'Source Control' }).click()

  await page.evaluate(async () => {
    await (globalThis as unknown as ReviewRendererWindow).ndDsh.git.refresh()
  })

  const reviewAllBtn = page.getByTestId('source-control-review-all-btn')
  await expect(reviewAllBtn).toBeVisible({ timeout: 15_000 })
  await expect(reviewAllBtn).toContainText('Review all (2)')
  await reviewAllBtn.click()

  const cockpitDialog = page.getByRole('dialog', { name: 'Review Cockpit' })
  await expect(cockpitDialog).toBeVisible()
  const cockpit = cockpitDialog.getByRole('region', { name: 'Review Cockpit' })
  await expect(cockpit).toBeVisible()
  await expect(cockpit).toContainText('2 files')

  // Sensitive auth path raises deterministic diff risk to High (>= 7/10).
  const riskButton = cockpit.getByRole('button', { name: /Risk: High/i })
  await expect(riskButton).toBeVisible({ timeout: 10_000 })
  await riskButton.click()
  await expect(cockpit).toContainText(/Security, data, dependencies, deployment, or server configuration changed/i)

  // Unified <-> Split mode toggle.
  const splitButton = cockpit.getByRole('button', { name: 'Split', exact: true })
  const unifiedButton = cockpit.getByRole('button', { name: 'Unified', exact: true })
  await expect(unifiedButton).toHaveAttribute('aria-pressed', 'true')
  await splitButton.click()
  await expect(splitButton).toHaveAttribute('aria-pressed', 'true')
  await unifiedButton.click()
  await expect(unifiedButton).toHaveAttribute('aria-pressed', 'true')

  // Mark docs/notes.md as reviewed and verify sidebar counter updates.
  await cockpit.getByRole('checkbox', { name: 'Mark docs/notes.md as reviewed' }).click()
  await expect(cockpit).toContainText('1/2 reviewed')

  // Select the auth file, add an inline diff comment, and batch-send to active chat.
  await cockpit.getByRole('button', { name: /policy-check\.ts/ }).click()
  const commentTrigger = cockpit.getByRole('button', { name: /^Comment on line \d+$/ }).first()
  await expect(commentTrigger).toBeAttached({ timeout: 10_000 })
  await commentTrigger.click({ force: true })

  const commentBox = cockpit.getByRole('textbox', { name: 'Inline diff comment' })
  await expect(commentBox).toBeVisible()
  await commentBox.fill('Add strict allowlist check before granting admin policy.')
  await cockpit.getByRole('button', { name: 'Add comment', exact: true }).click()

  await expect(cockpit).toContainText('Add strict allowlist check before granting admin policy.')
  const sendCommentsBtn = cockpit.getByRole('button', { name: /Send 1 comment to agent/i })
  await expect(sendCommentsBtn).toBeEnabled()
  await sendCommentsBtn.click()

  // Review Cockpit closes and populates the active chat composer with the structured prompt.
  await expect(cockpitDialog).toBeHidden()
  const composer = page.getByPlaceholder('Ask the agent to build, debug, or edit code — @ files, / skills')
  await expect(composer).toHaveValue(/src\/main\/auth\/policy-check\.ts/)
  await expect(composer).toHaveValue(/Add strict allowlist check before granting admin policy\./)

  // Global Ctrl/Cmd+Shift+D opens Review Cockpit and Escape closes it.
  const shortcut = process.platform === 'darwin' ? 'Meta+Shift+D' : 'Control+Shift+D'
  await page.keyboard.press(shortcut)
  await expect(cockpitDialog).toBeVisible()
  await page.keyboard.press('Escape')
  await expect(cockpitDialog).toBeHidden()

  expect(rendererErrors).toEqual([])
})

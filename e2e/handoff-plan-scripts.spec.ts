// Offline deterministic E2E spec for Upgrade 5:
// Structured Plan Mode toggle, Context-Preserving Engine Picker, and Quick
// Project Scripts (Quick Launcher `core.scripts` + TerminalDock PTY execution).
/// <reference lib="dom" />

import { rm, writeFile } from 'node:fs/promises'
import { join } from 'node:path'
import { expect, test } from '@playwright/test'
import type { TerminalDesktopApi } from '../src/shared/terminal.js'
import { closeApp, createWorkspaceDir, launchApp, type LaunchedApp } from './fixtures.js'

type ErgonomicsRendererWindow = {
  ndDsh: {
    workspace: { setRoot(path: string): Promise<{ root: string }> }
    git: { refresh(): Promise<{ repoRoot: string | null }> }
    dsh: {
      rpc(method: string, payload?: unknown): Promise<{ ok: boolean; value?: unknown; error?: { message?: string } }>
    }
  }
  ndDshTerminal: TerminalDesktopApi
}

test.describe.configure({ mode: 'serial' })

let launched: LaunchedApp | undefined
let workspaceDir = ''
const rendererErrors: string[] = []

test.beforeAll(async () => {
  workspaceDir = await createWorkspaceDir()
  await writeFile(
    join(workspaceDir, 'package.json'),
    JSON.stringify(
      {
        name: 'nd-e2e-scripts-fixture',
        private: true,
        scripts: {
          test: "node -e \"console.log('ND_SCRIPT_TEST_OK')\"",
          lint: "node -e \"console.log('ND_SCRIPT_LINT_OK')\"",
        },
      },
      null,
      2,
    ),
    'utf8',
  )

  launched = await launchApp()
  launched.page.on('pageerror', (error) => rendererErrors.push(`pageerror: ${error.message}`))
  launched.page.on('console', (message) => {
    if (message.type() === 'error') rendererErrors.push(`console: ${message.text()}`)
  })

  await launched.page.evaluate(async (root) => {
    const api = (globalThis as unknown as ErgonomicsRendererWindow).ndDsh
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

test('Plan Mode toggle switches cleanly between normal and read-only planning states', async () => {
  const { page } = launched!

  await page.getByRole('group', { name: 'Workspace profile' }).getByRole('button', { name: 'CODING', exact: true }).click()
  await page.getByRole('navigation', { name: 'ND-DSH navigation' }).getByTitle('Agent').click()

  const planToggle = page.getByTestId('plan-mode-toggle')
  await expect(planToggle).toBeVisible({ timeout: 15_000 })
  await expect(planToggle).toHaveAttribute('aria-pressed', 'false')

  await planToggle.click()
  await expect(planToggle).toHaveAttribute('aria-pressed', 'true')
  await expect(planToggle).toContainText(/read-only/i)

  await planToggle.click()
  await expect(planToggle).toHaveAttribute('aria-pressed', 'false')
  expect(rendererErrors).toEqual([])
})

test('Quick Launcher exposes detected workspace Project Scripts (`Run Tests`, `Run Lint`)', async () => {
  const { page } = launched!
  const launcherShortcut = process.platform === 'darwin' ? 'Meta+k' : 'Control+k'
  await page.keyboard.press(launcherShortcut)

  const dialog = page.getByRole('dialog')
  await expect(dialog).toBeVisible({ timeout: 10_000 })

  const searchInput = dialog.getByRole('combobox').or(dialog.locator('input')).first()
  await searchInput.fill('Run Tests')

  await expect(dialog.getByText('Project scripts', { exact: false })).toBeVisible({ timeout: 10_000 })
  await expect(dialog.getByText('Run Tests', { exact: true })).toBeVisible()

  await searchInput.fill('Run Lint')
  await expect(dialog.getByText('Run Lint', { exact: true })).toBeVisible()

  await page.keyboard.press('Escape')
  await expect(dialog).toBeHidden()
  expect(rendererErrors).toEqual([])
})

test('detected project script executes inside a session PTY scoped to the active workspace cwd', async () => {
  const { page } = launched!

  const output = await page.evaluate(async (cwd) => {
    const terminalApi = (globalThis as unknown as ErgonomicsRendererWindow).ndDshTerminal
    const sessionId = `e2e-script-${Date.now()}`
    const created = await terminalApi.create({ sessionId, cwd, title: 'Script runner' })
    const term = created.terminals[0]
    if (!term) throw new Error('Expected session terminal to be created')
    try {
      return await new Promise<string>((resolve, reject) => {
        let buffer = ''
        const timeout = setTimeout(() => {
          off()
          reject(new Error(`Timed out waiting for script output. Captured:\n${buffer}`))
        }, 20_000)
        const off = terminalApi.onOutput((event) => {
          if (event.sessionId !== sessionId || event.terminalId !== term.id) return
          buffer += event.data
          if (buffer.includes('ND_SCRIPT_TEST_OK')) {
            clearTimeout(timeout)
            off()
            resolve(buffer)
          }
        })
        void terminalApi.write(sessionId, term.id, 'npm run test\r').catch((cause) => {
          clearTimeout(timeout)
          off()
          reject(cause)
        })
      })
    } finally {
      await terminalApi.close(sessionId, term.id).catch(() => undefined)
    }
  }, workspaceDir)

  expect(output).toContain('ND_SCRIPT_TEST_OK')
  expect(rendererErrors).toEqual([])
})

test('Engine picker exposes alternate coding engines for context-preserving handoff', async () => {
  const { page } = launched!
  const enginePicker = page.getByRole('combobox', { name: 'Coding engine' }).first()
  await expect(enginePicker).toBeVisible({ timeout: 10_000 })

  await enginePicker.click()
  await expect(page.getByRole('option', { name: /ND Harness/i })).toBeVisible()
  await expect(page.getByRole('option', { name: /Codex CLI/i })).toBeVisible()
  await page.keyboard.press('Escape')

  expect(rendererErrors).toEqual([])
})

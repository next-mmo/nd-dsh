/// <reference lib="dom" />

import { createServer, type Server } from 'node:http'
import type { AddressInfo } from 'node:net'
import { resolve } from 'node:path'
import { expect, test } from '@playwright/test'
import type { BrowserExtensionRecord, BrowserPlatformState } from '../src/shared/browser-platform.js'
import { closeApp, launchApp, type LaunchedApp } from './fixtures.js'

type RendererWindow = {
  ndDsh: {
    browser: { navigate(url: string): Promise<unknown> }
    browserPlatform: {
      state(): Promise<BrowserPlatformState>
      setDeveloperMode(enabled: boolean): Promise<BrowserPlatformState>
      installExtension(): Promise<BrowserExtensionRecord | null>
    }
  }
}

const EXTENSION_PATH = resolve('tests/fixtures/browser-runtime-spike/extensions/mv3-chrome-compat')

test.describe.configure({ mode: 'serial' })

let launched: LaunchedApp
let server: Server
let origin = ''

test.beforeAll(async () => {
  server = createServer((_request, response) => {
    response.writeHead(200, { 'content-type': 'text/html; charset=utf-8', 'cache-control': 'no-store' })
    response.end('<!doctype html><html><head><title>ND Compat Page</title></head><body>ND Compat Page</body></html>')
  })
  await new Promise<void>((done) => server.listen(0, '127.0.0.1', done))
  origin = `http://127.0.0.1:${(server.address() as AddressInfo).port}`

  launched = await launchApp()
  // Load unpacked asks for a folder and a native confirmation; answer both inside this throwaway app only.
  await launched.app.evaluate(({ dialog }, path) => {
    dialog.showMessageBox = (async () => ({ response: 1, checkboxChecked: false })) as typeof dialog.showMessageBox
    dialog.showOpenDialog = (async () => ({ canceled: false, filePaths: [path] })) as typeof dialog.showOpenDialog
  }, EXTENSION_PATH)
})

test.afterAll(async () => {
  await closeApp(launched)
  await new Promise<void>((done) => server.close(() => done()))
})

test('ND Security blocks unsigned unpacked browser extension installation even in developer mode', async () => {
  const { page } = launched
  await page.getByRole('navigation', { name: 'ND-DSH navigation' }).getByTitle('Agent').click()
  await page.getByRole('tablist', { name: 'Agent workspace panes' }).getByRole('button', { name: 'Browser' }).click()
  await expect(page.getByRole('region', { name: 'Built-in browser' })).toBeVisible()

  const pageUrl = `${origin}/page`
  await page.evaluate((url) => (window as unknown as RendererWindow).ndDsh.browser.navigate(url), pageUrl)

  const before = await page.evaluate(() => (window as unknown as RendererWindow).ndDsh.browserPlatform.state())
  await page.evaluate(() => (window as unknown as RendererWindow).ndDsh.browserPlatform.setDeveloperMode(true))

  // ND Security intentionally refuses unsigned/unpacked browser extension
  // installation even when developer mode is enabled; bundled catalog
  // extension popup semantics are covered in e2e/browser-extension-popup.spec.ts.
  const errorMessage = await page.evaluate(async () => {
    try {
      await (window as unknown as RendererWindow).ndDsh.browserPlatform.installExtension()
      return null
    } catch (cause) {
      return cause instanceof Error ? cause.message : String(cause)
    }
  })
  expect(errorMessage).toMatch(/ND Security blocked unsigned browser extension installation/)

  const after = await page.evaluate(() => (window as unknown as RendererWindow).ndDsh.browserPlatform.state())
  expect(after.extensions).toHaveLength(before.extensions.length)
})

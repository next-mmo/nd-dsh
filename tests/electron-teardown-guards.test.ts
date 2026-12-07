import { mkdtemp, rm } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { afterEach, describe, expect, it, vi } from 'vitest'

const createdViews: Array<{
  webContents: {
    id: number
    isDestroyed: ReturnType<typeof vi.fn>
    close: ReturnType<typeof vi.fn>
    reload: ReturnType<typeof vi.fn>
    getURL: ReturnType<typeof vi.fn>
    loadURL: ReturnType<typeof vi.fn>
    setUserAgent: ReturnType<typeof vi.fn>
    setWindowOpenHandler: ReturnType<typeof vi.fn>
    on: ReturnType<typeof vi.fn>
    once: ReturnType<typeof vi.fn>
    removeListener: ReturnType<typeof vi.fn>
    off: ReturnType<typeof vi.fn>
    isCurrentlyAudible: ReturnType<typeof vi.fn>
    getTitle: ReturnType<typeof vi.fn>
    debugger: { isAttached: ReturnType<typeof vi.fn>; detach: ReturnType<typeof vi.fn>; on: ReturnType<typeof vi.fn>; off: ReturnType<typeof vi.fn> }
    navigationHistory: { canGoBack: () => boolean; canGoForward: () => boolean }
  } | undefined
  setBounds: ReturnType<typeof vi.fn>
  setVisible: ReturnType<typeof vi.fn>
  setBackgroundColor: ReturnType<typeof vi.fn>
}> = []

let nextWebContentsId = 100

const electronState = vi.hoisted(() => ({ userData: '' }))

vi.mock('electron', () => {
  class FakeWebContentsView {
    webContents: (typeof createdViews)[number]['webContents']
    setBounds = vi.fn()
    setVisible = vi.fn()
    setBackgroundColor = vi.fn()

    constructor() {
      const id = ++nextWebContentsId
      this.webContents = {
        id,
        isDestroyed: vi.fn(() => false),
        close: vi.fn(),
        reload: vi.fn(),
        getURL: vi.fn(() => 'about:blank'),
        loadURL: vi.fn(async () => undefined),
        setUserAgent: vi.fn(),
        setWindowOpenHandler: vi.fn(),
        on: vi.fn(),
        once: vi.fn(),
        removeListener: vi.fn(),
        off: vi.fn(),
        isCurrentlyAudible: vi.fn(() => false),
        getTitle: vi.fn(() => 'Tab'),
        debugger: { isAttached: vi.fn(() => false), detach: vi.fn(), on: vi.fn(), off: vi.fn() },
        navigationHistory: { canGoBack: () => false, canGoForward: () => false },
      }
      createdViews.push(this)
    }
  }

  return {
    app: {
      getPath: () => electronState.userData,
      isPackaged: false,
      userAgentFallback: 'Mozilla/5.0 Electron/35.0.0 Chrome/134.0.0.0 Safari/537.36',
    },
    ipcMain: {
      on: vi.fn(),
      handle: vi.fn(),
    },
    session: {
      fromPartition: vi.fn(() => ({
        getPreloadScripts: () => [],
        registerPreloadScript: vi.fn(),
        setPermissionRequestHandler: vi.fn(),
        setPermissionCheckHandler: vi.fn(),
        on: vi.fn(),
        removeListener: vi.fn(),
        off: vi.fn(),
        cookies: { flushStore: vi.fn(async () => undefined) },
        flushStorageData: vi.fn(),
        webRequest: { onBeforeRequest: vi.fn(), onBeforeSendHeaders: vi.fn() },
      })),
    },
    shell: {
      openExternal: vi.fn(async () => undefined),
    },
    WebContentsView: FakeWebContentsView,
    BrowserWindow: class {},
  }
})

import { BrowserController } from '../src/main/browser/browser-controller.js'
import { DshSurfaceController } from '../src/main/dsh/dsh-surface.js'

const temporary: string[] = []

afterEach(async () => {
  createdViews.length = 0
  await Promise.all(temporary.splice(0).map((dir) => rm(dir, { recursive: true, force: true })))
})

function fakeWindow() {
  return {
    id: 1,
    isDestroyed: vi.fn(() => false),
    isVisible: vi.fn(() => true),
    isMinimized: vi.fn(() => false),
    getContentBounds: vi.fn(() => ({ x: 0, y: 0, width: 1280, height: 800 })),
    contentView: {
      addChildView: vi.fn(),
      removeChildView: vi.fn(),
    },
  } as unknown as Electron.BrowserWindow
}

describe('Electron WebContentsView teardown guards', () => {
  it('DshSurfaceController.destroy() tolerates nullified view.webContents during window close', async () => {
    const window = fakeWindow()
    const surface = new DshSurfaceController(window)
    surface.setTarget('http://127.0.0.1:4321/?token=abc')
    await surface.setVisible(true)
    expect(createdViews).toHaveLength(1)

    // Simulate Electron clearing view.webContents mid-window teardown.
    createdViews[0]!.webContents = undefined

    expect(() => surface.destroy()).not.toThrow()
    expect(window.contentView.removeChildView).toHaveBeenCalledTimes(1)
  })

  it('BrowserController.destroy() finishes closing remaining tabs when one view.webContents is undefined', async () => {
    const dir = await mkdtemp(join(tmpdir(), 'nd-browser-teardown-'))
    temporary.push(dir)
    electronState.userData = dir

    const window = fakeWindow()
    const controller = new BrowserController(window, 9_222, dir, { dataPath: dir })
    await controller.createTab('about:blank', false)
    expect(createdViews).toHaveLength(2)

    const secondContents = createdViews[1]!.webContents!
    // Simulate Electron clearing the first tab's webContents during window teardown.
    createdViews[0]!.webContents = undefined

    await expect(controller.destroy()).resolves.toBeUndefined()
    expect(secondContents.close).toHaveBeenCalledTimes(1)
    expect(controller.listTabs()).toEqual([])
  })
})

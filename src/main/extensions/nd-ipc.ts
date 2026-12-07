import { RemoteExtensionCatalog } from './remote-catalog.js'
import type { ChildProcess } from 'node:child_process'
import { app, clipboard, dialog, ipcMain, nativeImage, nativeTheme, powerMonitor, protocol, safeStorage, shell, type BrowserWindow, type IpcMainInvokeEvent } from 'electron'
import { existsSync, promises as fs } from 'node:fs'
import { basename, dirname, join, resolve } from 'node:path'
import process from 'node:process'
import { asNdContext, contextKey, type NdContext } from '../../shared/nd-context.js'
import { ND_HOST_METHODS, ND_EXTENSION_MANIFEST_FILENAME, manifestPermissionIssues, validateNdExtensionManifest, type NdHostMethod } from '../../shared/extension-package.js'
import {
  ND_EXTENSIONS_IPC,
  ND_HOME_IPC,
  type NdExtensionsStateView,
  type NdAvailablePackageView,
  type NdInvocationRequest,
  type NdBrowserFocusEvent,
} from '../../shared/nd-invocations.js'
import type { OrganizationMutation, OrganizationSnapshot } from '../../shared/organization.js'
import { BUILTIN_EXTENSION_PACKAGES, defaultActivationContexts, ND_SECURITY_ID, WALLPAPER_MANAGER_ID } from '../../shared/builtin-extension-packages.js'
import { captureDisplayUnderPointer, captureScreenRegion } from '../capture/app-capture.js'
import {
  applyWallpaperFromFolder,
  cycleWallpaper,
  getActiveWallpaperState,
  listWallpapersInFolder,
  normalizeWallpaperPath,
  resolveDefaultWallpaperFolder,
  resolveWallpaperFolder,
  setDesktopWallpaper,
  setActiveWallpaperState,
  type WallpaperEntry,
} from '../os/wallpaper.js'
import { WallpaperThumbnailCache, type CachedThumbnail } from '../os/wallpaper-thumbnails.js'
import {
  WallpaperLinkStore,
  addBundledWallpaperLink,
  bundledCollectionFromSeed,
  bundledLinkFromSeed,
  bundledWallpaperLinksPath,
  downloadWallpaperImage,
  findCachedImage,
  linkIdForUrl,
  readWallpaperLinksBundle,
  removeBundledWallpaperLink,
  updateBundledWallpaperLink,
  writeBundledCollections,
} from '../os/wallpaper-links.js'
import { parseWallpaperLinkUrl, parseWallpaperLinksBundle, type WallpaperCollection, type WallpaperCollectionEntry, type WallpaperCollectionItemInput, type WallpaperLink } from '../../shared/wallpaper-links.js'
import type { CoreMedia } from '../core/core-media.js'
import type { CoreDiskScan } from '../core/core-disk.js'
import type { CoreComputer } from '../core/core-computer.js'
import type { CoreApiHttp } from '../core/core-api-http.js'
import type { CoreOsTheme, OsThemeState } from '../core/core-os-theme.js'
import { applyOsTheme, resolveBackend } from '../os/theme.js'
import { revealInFolder } from '../os/reveal.js'
import {
  desiredTheme,
  nextChange,
  osToolkitApplyTarget,
  resolveOsToolkitSettings,
  validateOsToolkitSetting,
  OS_TOOLKIT_EXTENSION_ID as OS_TOOLKIT_ID,
  OS_TOOLKIT_SETTING_KEYS,
  type OsToolkitSettings,
} from '../../shared/os-toolkit-schedule.js'
import { ComputerUseService } from './computer-use-service.js'
import { EmulatorService } from './emulator-service.js'
import { emulatorMirror, MIRROR_CONTENT_TYPE, parseMirrorStreamUrl } from './emulator-mirror.js'
import { MediaDownloadService, type MediaSpawnProcess } from '../media-download/media-download-service.js'
import { MediaToolInstaller, mediaToolRoot } from '../media-download/media-tool-installer.js'
import { activeYouTubePage } from '../media-download/active-tab.js'
import {
  ApiStudioSpecStore,
  ApiStudioWorkspaceSaveBuffer,
  ApiStudioWorkspaceStore,
  sanitizeApiStudioRequest,
  type ApiStudioCipher,
} from './api-studio-store.js'
import { DiskScanService } from './disk-scan-service.js'
import { listDiskVolumes, nodeDiskVolumeSources } from '../os/disk-volumes.js'
import type { CoreClipboard } from '../core/core-clipboard.js'
import type { CoreVault } from '../core/core-vault.js'
import { ProcessInventory } from '../os/process-inventory.js'
import { BUILTIN_BROWSER_TARGET_ID, type BrowserController } from '../browser/browser-controller.js'
import type { BrowserPlatformService } from '../browser-platform/browser-platform-service.js'
import type { WorkflowService } from '../workflows/workflow-service.js'
import type { HomeStore } from '../home/home-store.js'
import type { ExtensionPackageStore } from './package-store.js'
import type { InvocationBroker, NdOrganizationPort } from './invocation-broker.js'
import type { InvocationStateStore } from './invocation-state.js'
import type { NativeHostRegistry, NdHostCallContext } from './native-host.js'
import { NdTranslateService, type TranslateBrowserPort } from './translate-service.js'
import { translateWithLlm } from './translate-llm.js'
import { TranslateHistoryStore } from './translate-history-store.js'
import type { NineRouterManagedRuntime } from '../router/nine-router-managed.js'
import {
  attachClipboardHistory,
  capsFromSettings,
  CLIPBOARD_HISTORY_ID,
  type ClipboardHistoryAttachment,
  type ClipboardHistoryStore,
} from './clipboard-history.js'
import { starterKitFiles } from './starter-kit.js'
import { createZipFile } from './zip.js'
import { promptVaultEntry, type VaultPromptValues } from './vault-prompt.js'
import { ExtensionWebViewAssets } from './webview-assets.js'
import { TicTacToeStatsStore, asTicTacToeOutcome } from './tic-tac-toe-store.js'
import { AccountMgtStore } from './account-mgt-store.js'
import { AccessStore } from './access-store.js'
import { fetchInbox, fetchMessage } from './access-imap.js'
import { generateTotp } from './access-totp.js'
import { WizardChessStatsStore, asWizardChessOutcome } from './wizard-chess-store.js'
import { MiniBrowserStore, browserTabUrl, asMiniEntryId, miniTabTitle, legacyYouTubeQueuePath, type MiniLink } from './mini-browser-store.js'
import { PayGuardStore } from './pay-guard-store.js'
import { PayGuardScheduler } from './pay-guard-scheduler.js'
import { OsToolkitScheduler } from './os-toolkit-scheduler.js'
import { TutorStore } from './tutor-store.js'
import { PhoneAudioService } from './phone-audio-service.js'
import { createFileCredentialsStore } from './phone-link-credentials.js'
import type { CoreInput } from '../core/core-input.js'
import type { CoreSystemVolume } from '../core/core-system-volume.js'
import {
  PHONE_AUDIO_EXTENSION_ID,
  PHONE_AUDIO_IPC,
  type PhoneAudioRendererReport,
  type PhoneAudioSignalFromRenderer,
} from '../../shared/phone-audio.js'
import { PHONE_INPUT_IPC } from '../../shared/phone-input.js'
import { ND_TRANSLATE_ID, ND_TRANSLATE_MAX_TEXT, isLlmProvider } from '../../shared/nd-translate.js'
import { ND_WEBVIEW_URL_SCHEME } from '../../shared/extension-webview.js'
import type { ProviderStore } from '../providers.js'
import { registerSkillComposeHost, type SkillCatalogPort } from './skill-compose-host.js'
import { registerVideoGenHosts } from './video-gen-host.js'
import { OPENSPEC_HUB_ID, OpenSpecHubService, type OpenSpecRouterPort } from './openspec-hub/nd-service.js'
import { assertSafeId, readProjectFile } from './openspec-hub/security.js'
import { findProject } from './openspec-hub/config.js'
import { docRelPath, parseChecklist } from './openspec-hub/scanner.js'
import { HttpError, type TicketInput } from './openspec-hub/types.js'
import type { TicketPatch } from './openspec-hub/tickets.js'
import type { ChatRequest } from './openspec-hub/assistant.js'
import type { WorkspaceRegistry } from '../workspace/workspace-registry.js'

export interface NdOrganizationPortFull extends NdOrganizationPort {
  mutate(mutation: OrganizationMutation): Promise<unknown>
  policy(companyId: string, action: string): Promise<'allow' | 'ask' | 'deny'>
}

export interface NdIpcDependencies {
  window: BrowserWindow
  /** The launcher popup renderer; admitted for launcher-facing extension channels only. */
  launcherPopup?: () => BrowserWindow | null
  home: HomeStore
  packages: ExtensionPackageStore
  state: InvocationStateStore
  broker: InvocationBroker
  host: NativeHostRegistry
  organization: NdOrganizationPortFull
  browser: Pick<BrowserController, 'navigate'> & TranslateBrowserPort
  skills?: SkillCatalogPort
  /** Multi-tab platform surface for extension hosts that manage real browser tabs. */
  browserPlatform?: Pick<BrowserPlatformService, 'createTab' | 'activateTab' | 'closeTab' | 'tabs' | 'selection'>
  /** nd-core-backed spawner for the media downloader; no background policy is injected. */
  spawnProcess?: MediaSpawnProcess
  /** Whole-tree teardown for a media-download child (nd-core process.cancel). */
  stopProcess?: (child: ChildProcess, timeoutMs?: number) => Promise<void>
  providers: ProviderStore
  workflow: Pick<WorkflowService, 'projectView' | 'refresh'>
  /**
   * nd-core's native image and wallpaper surface. Optional because the sidecar
   * can be unavailable; the wallpaper handlers fail closed without it rather
   * than silently doing nothing.
   */
  media?: CoreMedia
  /**
   * nd-core's clipboard surface (read, write, watcher). Optional for the same
   * reason; the clipboard.read and clipboard.write host methods fall back to
   * Electron's in-process clipboard, and history recording stays off.
   */
  coreClipboard?: CoreClipboard
  /**
   * nd-core's encrypted local password vault. Optional like the other sidecar
   * surfaces; the vault host methods fail closed without it.
   */
  coreVault?: CoreVault
  /**
   * nd-core's disk-usage scan surface. Optional like the other sidecar
   * surfaces; the disk scan host methods fail closed without it.
   */
  coreDisk?: CoreDiskScan
  /**
   * nd-core's read-only desktop observation surface. Optional like the other
   * sidecar surfaces; Computer Use host methods fail closed without it.
   */
  coreComputer?: CoreComputer
  /** nd-core's outbound HTTP surface, used by API Studio's request runner. */
  coreApiHttp?: CoreApiHttp
  /**
   * nd-core's Windows theme surface. Optional like the other sidecar surfaces;
   * the OS Toolkit handlers fail closed with an actionable message without it
   * rather than silently reporting success.
   */
  coreOsTheme?: CoreOsTheme
  /** nd-core-backed system output volume/mute state for Phone Audio diagnostics. */
  coreSystemVolume?: CoreSystemVolume
  /** nd-core keyboard injection for Phone Keyboard; fails closed without it. */
  coreInput?: CoreInput
  /** Main session display-media gate for Phone Audio loopback capture. */
  phoneAudioCaptureGate?: {
    current?: {
      isCaptureArmed(): boolean
      requestedLoopbackAudioMode(): 'loopback' | 'loopbackWithMute'
    }
  }
  /** Notified after ND Home records change, so other services can re-derive views. */
  onHomeChanged?: () => void
  nineRouterManaged?: NineRouterManagedRuntime
  /** Pinned workspaces; OpenSpec Hub derives its project portfolio from them. */
  workspaces?: Pick<WorkspaceRegistry, 'list'>
  /** ND Router playground lane for the OpenSpec assistant; no external key needed. */
  router?: OpenSpecRouterPort
}

const NOTE_TITLE_MAX = 80
const MAX_OPEN_TARGETS = 1
const QUIT_PROCESS_ID = 'nd.quit-process'
const PASSWORD_VAULT_ID = 'nd.password-vault'
const TIC_TAC_TOE_ID = 'nd.tic-tac-toe'
const ACCOUNT_MGT_ID = 'nd.account-mgt'
const ACCESS_ID = 'nd.access'
const WIZARD_CHESS_ID = 'nd.wizard-chess-3d'
const MINI_BROWSER_ID = 'nd.mini-browser'
const PAY_GUARD_ID = 'nd.pay-guard'
const DISK_CLEANER_ID = 'nd.disk-cleaner'
const API_STUDIO_ID = 'nd.api-studio'
const COMPUTER_USE_ID = 'nd.computer-use'
const ANTIGRAVITY_PATCH_ID = 'nd.antigravity-patch'
const YOUTUBE_DOWNLOADER_ID = 'nd.youtube-downloader'
export const NINE_ROUTER_ID = 'nd.9router'
export const EMULATOR_ID = 'nd.emulator'
export const ND_TUTOR_ID = 'nd.tutor'
export const PHONE_AUDIO_ID = PHONE_AUDIO_EXTENSION_ID

/**
 * Development package sources. Release Discover uses separately published metadata.
 * Not built-ins: nothing here is registered or
 * activated automatically, and each is installed only by explicit user action
 * through the catalog. Clipboard History in particular must never appear in
 * `BUILTIN_EXTENSION_PACKAGES` — a clipboard watcher that starts by default is
 * surveillance, not a feature.
 */
const AVAILABLE_PACKAGES: readonly { id: string; path: () => string }[] = app.isPackaged ? [] : [
  { id: ND_TRANSLATE_ID, path: translatePackagePath },
  { id: QUIT_PROCESS_ID, path: quitProcessPackagePath },
  { id: CLIPBOARD_HISTORY_ID, path: clipboardHistoryPackagePath },
  { id: PASSWORD_VAULT_ID, path: passwordVaultPackagePath },
  // Discovery is dev-only for this one: the package (with its vendored
  // three.js) is fully external and is never staged into packaged releases,
  // where it would only ever show as unavailable. Developers install it from
  // Discover; packaged users install it from a folder.
  ...(app.isPackaged ? [] : [
    { id: TIC_TAC_TOE_ID, path: ticTacToePackagePath },
    { id: ACCOUNT_MGT_ID, path: accountMgtPackagePath },
    { id: ACCESS_ID, path: accessPackagePath },
    { id: WIZARD_CHESS_ID, path: wizardChessPackagePath },
    { id: MINI_BROWSER_ID, path: miniBrowserPackagePath },
    { id: PAY_GUARD_ID, path: payGuardPackagePath },
    { id: DISK_CLEANER_ID, path: diskCleanerPackagePath },
    { id: API_STUDIO_ID, path: apiStudioPackagePath },
    { id: COMPUTER_USE_ID, path: computerUsePackagePath },
    { id: ANTIGRAVITY_PATCH_ID, path: antigravityPatchPackagePath },
    { id: YOUTUBE_DOWNLOADER_ID, path: youtubeDownloaderPackagePath },
    { id: NINE_ROUTER_ID, path: nineRouterPackagePath },
    { id: EMULATOR_ID, path: emulatorPackagePath },
    // OS Toolkit runs a timer, so it must stay here and never move to
    // `BUILTIN_EXTENSION_PACKAGES`: built-ins auto-activate in the personal
    // context, and a package that can change the whole desktop's theme has to be
    // installed and switched on by an explicit user decision.
    { id: OS_TOOLKIT_ID, path: osToolkitPackagePath },
    { id: ND_TUTOR_ID, path: tutorPackagePath },
    { id: PHONE_AUDIO_ID, path: phoneAudioPackagePath },
    { id: OPENSPEC_HUB_ID, path: openspecHubPackagePath },
  ]),
]

/**
 * Bridges the auto-rotate timer (wired early, in the IPC layer) to the
 * rotation player (wired with the native hosts below). The player reads the
 * current play sources on every tick, so edits take effect without a resync;
 * before registration, and when nothing is playable, rotation walks the
 * default Pictures folder exactly as it always has.
 */
let applyWallpaperRotation: ((mode: 'next' | 'random' | 'previous') => Promise<unknown>) | null = null
let refreshWallpaperRotation: (() => void) | null = null
let refreshPayGuardScheduler: (() => void) | null = null
let refreshOsToolkitScheduler: (() => void) | null = null

/** Linked folders: the `folders` list, falling back to the legacy single `folder`. */
function readLinkedFolders(settings: Record<string, unknown> | undefined): string[] {
  const raw = settings?.folders
  if (Array.isArray(raw)) return raw.filter((value): value is string => typeof value === 'string' && value.trim().length > 0)
  const legacy = typeof settings?.folder === 'string' ? settings.folder.trim() : ''
  return legacy ? [legacy] : []
}

/** Playback sources as `folder:<path>` / `collection:<id>` refs; empty means all linked folders. */
function readPlaySources(settings: Record<string, unknown> | undefined): string[] {
  const raw = settings?.playSources
  if (!Array.isArray(raw)) return []
  return raw.filter((value): value is string => typeof value === 'string' && /^(folder|collection):/.test(value))
}

function nineRouterPackagePath(): string {
  return app.isPackaged
    ? join(process.resourcesPath, 'nd-extensions', '9router')
    : join(app.getAppPath(), 'extensions', '9router')
}

function quitProcessPackagePath(): string {
  return app.isPackaged
    ? join(process.resourcesPath, 'nd-extensions', 'quit-process')
    : join(app.getAppPath(), 'extensions', 'quit-process')
}

function translatePackagePath(): string {
  return app.isPackaged
    ? join(process.resourcesPath, 'nd-extensions', 'translate')
    : join(app.getAppPath(), 'extensions', 'translate')
}

function clipboardHistoryPackagePath(): string {
  return app.isPackaged
    ? join(process.resourcesPath, 'nd-extensions', 'clipboard-history')
    : join(app.getAppPath(), 'extensions', 'clipboard-history')
}

function passwordVaultPackagePath(): string {
  return app.isPackaged
    ? join(process.resourcesPath, 'nd-extensions', 'password-vault')
    : join(app.getAppPath(), 'extensions', 'password-vault')
}

function ticTacToePackagePath(): string {
  return app.isPackaged
    ? join(process.resourcesPath, 'nd-extensions', 'tic-tac-toe')
    : join(app.getAppPath(), 'extensions', 'tic-tac-toe')
}

function accountMgtPackagePath(): string {
  return app.isPackaged
    ? join(process.resourcesPath, 'nd-extensions', 'account-mgt')
    : join(app.getAppPath(), 'extensions', 'account-mgt')
}

function accessPackagePath(): string {
  return app.isPackaged
    ? join(process.resourcesPath, 'nd-extensions', 'nd-access')
    : join(app.getAppPath(), 'extensions', 'nd-access')
}

function wizardChessPackagePath(): string {
  const externalRepo = join(dirname(app.getAppPath()), 'next-mmo', 'wizard-chess-3d')
  if (existsSync(join(externalRepo, 'nd-extension.json'))) return externalRepo
  const cwdNeighbor = join(process.cwd(), '..', 'next-mmo', 'wizard-chess-3d')
  if (existsSync(join(cwdNeighbor, 'nd-extension.json'))) return cwdNeighbor
  return app.isPackaged
    ? join(process.resourcesPath, 'nd-extensions', 'wizard-chess-3d')
    : join(app.getAppPath(), 'extensions', 'wizard-chess-3d')
}

/**
 * OpenSpec Hub lives in its own sibling git repo. The installer copies the
 * whole source tree, so prefer the staged `dist/nd-package` (manifest + ui +
 * vendored CLI only); the repo root carries workspace node_modules that would
 * break the symlink/size caps. Build it with `pnpm build:nd-package` there.
 */
function openspecHubPackagePath(): string {
  const neighbors = [
    join(dirname(app.getAppPath()), 'openspec-hub'),
    join(process.cwd(), '..', 'openspec-hub'),
  ]
  for (const repo of neighbors) {
    const staged = join(repo, 'dist', 'nd-package')
    if (existsSync(join(staged, ND_EXTENSION_MANIFEST_FILENAME))) return staged
  }
  for (const repo of neighbors) {
    if (existsSync(join(repo, ND_EXTENSION_MANIFEST_FILENAME))) return repo
  }
  return app.isPackaged
    ? join(process.resourcesPath, 'nd-extensions', 'openspec-hub')
    : join(app.getAppPath(), 'extensions', 'openspec-hub')
}

function miniBrowserPackagePath(): string {
  return app.isPackaged
    ? join(process.resourcesPath, 'nd-extensions', 'nd-mini-browser')
    : join(app.getAppPath(), 'extensions', 'nd-mini-browser')
}

function payGuardPackagePath(): string {
  return app.isPackaged
    ? join(process.resourcesPath, 'nd-extensions', 'nd-pay-guard')
    : join(app.getAppPath(), 'extensions', 'nd-pay-guard')
}

function diskCleanerPackagePath(): string {
  return app.isPackaged
    ? join(process.resourcesPath, 'nd-extensions', 'disk-cleaner')
    : join(app.getAppPath(), 'extensions', 'disk-cleaner')
}

function apiStudioPackagePath(): string {
  return app.isPackaged
    ? join(process.resourcesPath, 'nd-extensions', 'api-studio')
    : join(app.getAppPath(), 'extensions', 'api-studio')
}

function youtubeDownloaderPackagePath(): string {
  return app.isPackaged
    ? join(process.resourcesPath, 'nd-extensions', 'youtube-downloader')
    : join(app.getAppPath(), 'extensions', 'youtube-downloader')
}

function computerUsePackagePath(): string {
  return app.isPackaged
    ? join(process.resourcesPath, 'nd-extensions', 'nd-computer-use')
    : join(app.getAppPath(), 'extensions', 'nd-computer-use')
}

function antigravityPatchPackagePath(): string {
  return join(app.getAppPath(), 'extensions', 'antigravity-patch')
}

function emulatorPackagePath(): string {
  return app.isPackaged
    ? join(process.resourcesPath, 'nd-extensions', 'nd-emulator')
    : join(app.getAppPath(), 'extensions', 'nd-emulator')
}

function osToolkitPackagePath(): string {
  return app.isPackaged
    ? join(process.resourcesPath, 'nd-extensions', 'nd-os-toolkit')
    : join(app.getAppPath(), 'extensions', 'nd-os-toolkit')
}

function tutorPackagePath(): string {
  return app.isPackaged
    ? join(process.resourcesPath, 'nd-extensions', 'nd-tutor')
    : join(app.getAppPath(), 'extensions', 'nd-tutor')
}

function phoneAudioPackagePath(): string {
  return app.isPackaged
    ? join(process.resourcesPath, 'nd-extensions', 'nd-phone-audio')
    : join(app.getAppPath(), 'extensions', 'nd-phone-audio')
}

/**
 * The ND extension invocation surface plus the ND Home personal surface. Every
 * handler runs in the trusted main process, is registered on narrow channels
 * admitted only from the primary renderer (or the launcher popup for the
 * launcher-facing subset), and delegates authorization to the broker.
 */
export function registerNdExtensionIpc(deps: NdIpcDependencies): () => void {
  const channels: string[] = []
  const remoteCatalog = new RemoteExtensionCatalog(process.env.ND_EXTENSION_CATALOG_URL?.trim() || undefined)
  let seeded: Promise<void> | undefined
  let wallpaperTimer: NodeJS.Timeout | null = null

  /**
   * Clipboard History: store + watcher reconcile + event recorder. Exists only
   * in full when the sidecar is available; it never records unless the user
   * both activates the package and turns on `recordHistory`.
   */
  const clipboardHistory = attachClipboardHistory({
    state: deps.state,
    ...(deps.coreClipboard ? { coreClipboard: deps.coreClipboard } : {}),
    userDataDir: app.getPath('userData'),
  })
  const syncClipboardWatcher = (): void => {
    void clipboardHistory.sync().catch(() => undefined)
  }

  const syncWallpaperRotation = async (): Promise<void> => {
    if (wallpaperTimer) {
      clearInterval(wallpaperTimer)
      wallpaperTimer = null
    }
    try {
      const personalContext: NdContext = { kind: 'personal' }
      const activation = await deps.state.activation(WALLPAPER_MANAGER_ID, personalContext)
      if (!activation?.enabled) return
      const intervalMinutes = typeof activation.settings.intervalMinutes === 'number' ? activation.settings.intervalMinutes : 0
      if (intervalMinutes <= 0) return
      const mode = activation.settings.mode === 'random' ? 'random' : 'next'
      const intervalMs = Math.max(1, intervalMinutes) * 60 * 1000
      wallpaperTimer = setInterval(() => {
        if (applyWallpaperRotation) {
          void applyWallpaperRotation(mode).catch(() => undefined)
        } else {
          void cycleWallpaper({ mode }).catch(() => undefined)
        }
      }, intervalMs)
    } catch {
      // Ignore background rotation failure
    }
  }
  refreshWallpaperRotation = () => { void syncWallpaperRotation() }

  const ensureSeeded = (): Promise<void> => {
    seeded ??= seedBuiltinPackages(deps).then(async () => {
      void syncWallpaperRotation()
      syncClipboardWatcher()
      refreshPayGuardScheduler?.()
      refreshOsToolkitScheduler?.()
    })
    return seeded
  }

  /**
   * Token-scoped serving of installed package UI assets for `kind: 'web'`
   * views. The scheme itself is privileged at the top of main; this handler
   * validates token, package binding, containment, type, and size per request.
   */
  const webViews = new ExtensionWebViewAssets(deps.packages)
  protocol.handle(ND_WEBVIEW_URL_SCHEME, async (request) => {
    const mirrorToken = parseMirrorStreamUrl(request.url)
    if (mirrorToken) {
      const stream = emulatorMirror.attach(mirrorToken)
      if (!stream) return new Response('Not found', { status: 404, headers: { 'content-type': 'text/plain; charset=utf-8' } })
      return new Response(stream, {
        status: 200,
        headers: {
          'content-type': MIRROR_CONTENT_TYPE,
          'cache-control': 'no-store',
          'x-content-type-options': 'nosniff',
          'access-control-allow-origin': '*',
        },
      })
    }
    const response = await webViews.respond(request.url)
    const body = response.body ? new Uint8Array(response.body) : null
    return new Response(body, { status: response.status, headers: response.headers })
  })

  const handle = (channel: string, listener: (event: IpcMainInvokeEvent, ...args: unknown[]) => unknown | Promise<unknown>): void => {
    ipcMain.removeHandler(channel)
    ipcMain.handle(channel, async (event, ...args) => {
      assertNdSender(event, deps.window)
      await ensureSeeded()
      return listener(event, ...args)
    })
    channels.push(channel)
  }

  // The launcher popup is a separate sandboxed renderer; it may list and run
  // contributions but reaches no management or Home channel.
  const handleLauncherSurface = (channel: string, listener: (event: IpcMainInvokeEvent, ...args: unknown[]) => unknown | Promise<unknown>): void => {
    ipcMain.removeHandler(channel)
    ipcMain.handle(channel, async (event, ...args) => {
      if (event.sender !== deps.window.webContents || event.senderFrame !== deps.window.webContents.mainFrame) {
        const popup = deps.launcherPopup?.() ?? null
        if (!popup || popup.isDestroyed() || event.sender !== popup.webContents || event.senderFrame !== popup.webContents.mainFrame) {
          throw new Error('Rejected ND extension IPC from an untrusted renderer frame')
        }
      }
      await ensureSeeded()
      return listener(event, ...args)
    })
    channels.push(channel)
  }

  const stateView = async (): Promise<NdExtensionsStateView> => {
    const state = await deps.broker.stateView()
    return {
      ...state,
      available: app.isPackaged ? remoteCatalog.views(new Set(state.packages.map((item) => item.id))) : await Promise.all([
        quitProcessCatalogView(state),
        translateCatalogView(state),
        clipboardHistoryCatalogView(state),
        passwordVaultCatalogView(state),
        ...(app.isPackaged ? [] : [
          ticTacToeCatalogView(state),
          accountMgtCatalogView(state),
          accessCatalogView(state),
          wizardChessCatalogView(state),
          miniBrowserCatalogView(state),
          payGuardCatalogView(state),
          diskCleanerCatalogView(state),
          apiStudioCatalogView(state),
          computerUseCatalogView(state),
          antigravityPatchCatalogView(state),
          youtubeDownloaderCatalogView(state),
          nineRouterCatalogView(state),
          emulatorCatalogView(state),
          osToolkitCatalogView(state),
          tutorCatalogView(state),
          phoneAudioCatalogView(state),
          openspecHubCatalogView(state),
        ]),
      ]),
    }
  }
  const emitState = async (): Promise<void> => {
    if (deps.window.isDestroyed()) return
    const next = await stateView()
    if (!deps.window.isDestroyed() && !deps.window.webContents.isDestroyed()) {
      deps.window.webContents.send(ND_EXTENSIONS_IPC.changedEvent, next)
    }
  }
  const homeView = async () => deps.home.state()
  const emitHome = async (): Promise<void> => {
    if (deps.window.isDestroyed()) return
    const next = await homeView()
    if (!deps.window.isDestroyed() && !deps.window.webContents.isDestroyed()) {
      deps.window.webContents.send(ND_HOME_IPC.changedEvent, next)
    }
  }

  const computerUse = deps.coreComputer ? new ComputerUseService(deps.coreComputer) : null
  const resetComputerUse = (id: string, key: string): void => {
    if (id === COMPUTER_USE_ID) void computerUse?.reset(id, key).catch(() => undefined)
  }
  // Media tool setup downloads pinned binaries but never executes them. The
  // downloader child itself is spawned through nd-core for whole-tree cancel.
  // The two ND_DSH_MEDIA_* overrides are developer/E2E-only so a live test
  // never writes the developer's real Downloads folder or redownloads tools.
  const mediaDownloadsDir = !app.isPackaged && process.env.ND_DSH_MEDIA_DOWNLOAD_DIR?.trim()
    ? resolve(process.env.ND_DSH_MEDIA_DOWNLOAD_DIR.trim())
    : app.getPath('downloads')
  const mediaToolsRoot = !app.isPackaged && process.env.ND_DSH_MEDIA_TOOLS_ROOT?.trim()
    ? resolve(process.env.ND_DSH_MEDIA_TOOLS_ROOT.trim())
    : mediaToolRoot(app.getPath('userData'))
  const mediaDownload = deps.spawnProcess
    ? new MediaDownloadService({
        userDataDir: app.getPath('userData'),
        downloadsDir: mediaDownloadsDir,
        tools: new MediaToolInstaller({ rootDir: mediaToolsRoot }),
        spawnProcess: deps.spawnProcess,
        ...(deps.stopProcess ? { stopProcess: deps.stopProcess } : {}),
        revealFile: async (path) => { await revealInFolder(path) },
      })
    : null
  const phoneAudio = new PhoneAudioService({
    readSystemVolume: async () => {
      if (!deps.coreSystemVolume) {
        return { available: false, reason: 'System audio state unavailable' }
      }
      const state = await deps.coreSystemVolume.state()
      return state.available
        ? { available: true, level: state.level, muted: state.muted }
        : { available: false, reason: state.reason }
    },
    onSnapshot: (snapshot) => {
      if (!deps.window.isDestroyed()) deps.window.webContents.send(PHONE_AUDIO_IPC.stateEvent, snapshot)
    },
    onCommand: (command) => {
      if (!deps.window.isDestroyed()) deps.window.webContents.send(PHONE_AUDIO_IPC.commandEvent, command)
    },
    onSignalToRenderer: (signal) => {
      if (!deps.window.isDestroyed()) deps.window.webContents.send(PHONE_AUDIO_IPC.signalEvent, signal)
    },
    onLog: (line) => console.warn(line),
    ...(deps.coreInput ? { inject: deps.coreInput } : {}),
    onInputSnapshot: (snapshot) => {
      if (!deps.window.isDestroyed()) deps.window.webContents.send(PHONE_INPUT_IPC.stateEvent, snapshot)
    },
    credentialsStore: createFileCredentialsStore(join(app.getPath('userData'), 'nd-phone-link', 'pairing.json')),
  })
  if (deps.phoneAudioCaptureGate) deps.phoneAudioCaptureGate.current = phoneAudio
  const stopPhoneServicesOnDisable = (id: string): void => {
    if (id === PHONE_AUDIO_ID) void phoneAudio.stop('Phone Link was deactivated or updated.').catch(() => undefined)
  }

  const disposeNativeHost = registerNativeHostHandlers(deps, clipboardHistory, computerUse, mediaDownload, phoneAudio)


  deps.broker.setOnApprovalRequested(() => { void emitState() })
  deps.home.setOnChanged(() => { void emitHome(); deps.onHomeChanged?.() })

  // --- Extension packages ----------------------------------------------------

  handle(ND_EXTENSIONS_IPC.state, () => stateView())
  handle(ND_EXTENSIONS_IPC.runtimePolicy, async (_event, policy) => {
    await deps.state.setRuntimePolicy(policy)
    await emitState()
    return stateView()
  })

  handle(ND_EXTENSIONS_IPC.installLocal, async () => {
    const result = await dialog.showOpenDialog(deps.window, {
      title: 'Choose an extension package folder',
      properties: ['openDirectory'],
    })
    const selected = result.filePaths[0]
    if (result.canceled || !selected) return null
    await deps.packages.installFromDirectory(selected)
    await emitState()
    return stateView()
  })

  handle(ND_EXTENSIONS_IPC.installFromPath, async (_event, rawPath) => {
    await deps.packages.installFromDirectory(absolutePath(rawPath))
    await emitState()
    return stateView()
  })

  handle(ND_EXTENSIONS_IPC.exportStarterKit, async () => {
    const result = await dialog.showSaveDialog(deps.window, {
      title: 'Save extension starter kit',
      defaultPath: 'nd-extension-starter.zip',
      filters: [{ name: 'ZIP archive', extensions: ['zip'] }],
    })
    if (result.canceled || !result.filePath) return null
    const archive = createZipFile(starterKitFiles())
    await fs.writeFile(result.filePath, archive)
    return { saved: true, path: result.filePath }
  })

  handle(ND_EXTENSIONS_IPC.refreshCatalog, async () => {
    if (app.isPackaged) await remoteCatalog.refresh()
    await emitState()
    return stateView()
  })

  handle(ND_EXTENSIONS_IPC.installAvailable, async (_event, extensionId) => {
    const requestedId = shortId(extensionId, 'Extension id')
    if (app.isPackaged) {
      await remoteCatalog.install(requestedId, deps.packages, join(app.getPath('userData'), 'nd-extension-downloads'))
      await emitState()
      return stateView()
    }
    const available = AVAILABLE_PACKAGES.find((entry) => entry.id === requestedId)
    if (!available) throw new Error('Unknown available ND extension')
    const packagePath = available.path()
    if (!existsSync(join(packagePath, 'nd-extension.json'))) throw new Error('This extension is missing from this ND build')
    await deps.packages.installFromDirectory(packagePath, { expectId: requestedId })
    syncClipboardWatcher()
    if (requestedId === OS_TOOLKIT_ID) refreshOsToolkitScheduler?.()
    await emitState()
    return stateView()
  })

  handle(ND_EXTENSIONS_IPC.update, async (_event, extensionId, rawPath) => {
    const id = shortId(extensionId, 'Extension id')
    const record = await deps.packages.record(id)
    if (!record) throw new Error(`Unknown extension package: ${id}`)
    if (record.source.kind === 'remote' && !rawPath) {
      await remoteCatalog.refresh()
      await remoteCatalog.install(id, deps.packages, join(app.getPath('userData'), 'nd-extension-downloads'))
      webViews.revokeExtension(id)
      if (id === OS_TOOLKIT_ID) refreshOsToolkitScheduler?.()
      stopPhoneServicesOnDisable(id)
      await emitState()
      return stateView()
    }
    const sourcePath = typeof rawPath === 'string' && rawPath.trim()
      ? absolutePath(rawPath)
      : record.source.kind === 'local' || record.source.kind === 'git' ? record.source.location : undefined
    if (!sourcePath) throw new Error('This package records no local source; choose the updated package folder')
    await deps.packages.installFromDirectory(sourcePath, { expectId: id })
    webViews.revokeExtension(id)
    resetComputerUse(id, contextKey({ kind: 'personal' }))
    syncClipboardWatcher()
    // A version change must rebuild the timer: the old one is bound to the
    // previous snapshot, and AGENTS.md requires disposal on version change.
    if (id === OS_TOOLKIT_ID) refreshOsToolkitScheduler?.()
    stopPhoneServicesOnDisable(id)
    await emitState()
    return stateView()
  })

  handle(ND_EXTENSIONS_IPC.rollback, async (_event, extensionId) => {
    const id = shortId(extensionId, 'Extension id')
    await deps.packages.rollback(id)
    webViews.revokeExtension(id)
    resetComputerUse(id, contextKey({ kind: 'personal' }))
    syncClipboardWatcher()
    if (id === OS_TOOLKIT_ID) refreshOsToolkitScheduler?.()
    stopPhoneServicesOnDisable(id)
    await emitState()
    return stateView()
  })

  handle(ND_EXTENSIONS_IPC.uninstall, async (_event, extensionId) => {
    const id = shortId(extensionId, 'Extension id')
    await deps.packages.uninstall(id)
    webViews.revokeExtension(id)
    // Uninstall revokes activation and executable access; personal notes and
    // captures are user data and stay untouched.
    await deps.state.revokeActivationsForExtension(id)
    await deps.state.revokeGrantsForExtension(id)
    resetComputerUse(id, contextKey({ kind: 'personal' }))
    syncClipboardWatcher()
    if (id === PAY_GUARD_ID) refreshPayGuardScheduler?.()
    if (id === OS_TOOLKIT_ID) refreshOsToolkitScheduler?.()
    stopPhoneServicesOnDisable(id)
    await emitState()
    return stateView()
  })

  handle(ND_EXTENSIONS_IPC.setActivation, async (_event, extensionId, context, enabled) => {
    const id = shortId(extensionId, 'Extension id')
    if (id === ND_SECURITY_ID && enabled !== true) throw new Error('ND Security cannot be disabled')
    const target = await deps.broker.resolveContext(asNdContext(context))
    const manifest = await deps.packages.activeManifest(id)
    if (!manifest) throw new Error(`Unknown extension package: ${id}`)
    await deps.state.setActivation(id, target, enabled === true)
    if (enabled !== true) {
      await deps.state.revokeGrantsForExtension(id, target)
      webViews.revokeExtension(id, contextKey(target))
      resetComputerUse(id, contextKey(target))
      stopPhoneServicesOnDisable(id)
    }
    if (id === WALLPAPER_MANAGER_ID) void syncWallpaperRotation()
    if (id === CLIPBOARD_HISTORY_ID) syncClipboardWatcher()
    if (id === PAY_GUARD_ID) refreshPayGuardScheduler?.()
    if (id === OS_TOOLKIT_ID) refreshOsToolkitScheduler?.()
    await emitState()
    return stateView()
  })

  handle(ND_EXTENSIONS_IPC.setSetting, async (_event, extensionId, context, key, value) => {
    const id = shortId(extensionId, 'Extension id')
    const target = await deps.broker.resolveContext(asNdContext(context))
    const manifest = await deps.packages.activeManifest(id)
    if (!manifest) throw new Error(`Unknown extension package: ${id}`)
    const field = manifest.settings.find((setting) => setting.key === key)
    if (!field) throw new Error(`Unknown setting for ${manifest.name}: ${String(key)}`)
    if (typeof value !== field.type) throw new Error(`"${field.title}" must be a ${field.type}`)
    await deps.state.setSetting(id, target, field.key, value)
    if (id === WALLPAPER_MANAGER_ID) void syncWallpaperRotation()
    if (id === CLIPBOARD_HISTORY_ID) syncClipboardWatcher()
    if (id === PAY_GUARD_ID) refreshPayGuardScheduler?.()
    if (id === OS_TOOLKIT_ID) refreshOsToolkitScheduler?.()
    await emitState()
    return stateView()
  })

  handle(ND_EXTENSIONS_IPC.revokeGrant, async (_event, grantId) => {
    await deps.state.revokeGrant(shortId(grantId, 'Grant id'))
    await emitState()
    return stateView()
  })

  handleLauncherSurface(ND_EXTENSIONS_IPC.commands, async (_event, context) => deps.broker.commands(await deps.broker.resolveContext(asNdContext(context))))

  handleLauncherSurface(ND_EXTENSIONS_IPC.invoke, async (_event, request) => {
    if (!request || typeof request !== 'object') throw new Error('An invocation request is required')
    // A renderer can only ever act as the user: agent authority arrives solely
    // through run credentials minted trusted-side.
    const result = await deps.broker.invoke({ ...(request as NdInvocationRequest), caller: 'user' })
    if (!result.ok && result.error?.code !== 'approval-required') await emitState()
    return result
  })

  handle(ND_EXTENSIONS_IPC.view, async (_event, extensionId, viewId, context) => {
    const data = await deps.broker.loadView(
      shortId(extensionId, 'Extension id'),
      shortId(viewId, 'View id'),
      await deps.broker.resolveContext(asNdContext(context)),
    )
    if (data.kind !== 'web' || !data.webView) return data
    const issued = await webViews.issue(data.extensionId, data.webView.entry, contextKey(data.context))
    if (!issued) throw new Error('The extension view assets could not be opened')
    return { ...data, webView: { ...data.webView, ...issued } }
  })

  handle(ND_EXTENSIONS_IPC.closeWebView, (_event, token) => {
    if (typeof token === 'string' && token) webViews.revoke(token)
  })

  handle(ND_EXTENSIONS_IPC.approve, async (_event, approvalId, remember) => {
    const result = await deps.broker.approve(shortId(approvalId, 'Approval id'), remember === true)
    await emitState()
    return result
  })

  handle(ND_EXTENSIONS_IPC.deny, async (_event, approvalId) => {
    await deps.broker.deny(shortId(approvalId, 'Approval id'))
    await emitState()
  })

  // --- ND Home ---------------------------------------------------------------

  handle(ND_HOME_IPC.state, () => homeView())

  handle(ND_HOME_IPC.noteCreate, async (_event, input) => {
    const request = asNoteInput(input)
    await deps.home.createNote({ ...request, context: request.context ?? { kind: 'personal' } })
    return homeView()
  })

  handle(ND_HOME_IPC.noteUpdate, async (_event, id, input) => {
    await deps.home.updateNote(shortId(id, 'Note id'), asNoteInput(input))
    return homeView()
  })

  handle(ND_HOME_IPC.noteDelete, async (_event, id) => {
    await deps.home.deleteNote(shortId(id, 'Note id'))
    return homeView()
  })

  handle(ND_HOME_IPC.noteSearch, (_event, query) => deps.home.searchNotes(typeof query === 'string' ? query : ''))

  handle(ND_HOME_IPC.captureScreen, async () => {
    const image = await captureDisplayUnderPointer()
    const record = await deps.home.addCapture(image, { kind: 'personal' })
    return { captureId: record.id, width: record.width, height: record.height, displayLabel: record.displayLabel, data: image.data }
  })

  handle(ND_HOME_IPC.captureArea, async (_event, rawRect) => {
    const rect = asRect(rawRect)
    if (!rect) return null
    const image = await captureScreenRegion(rect)
    const record = await deps.home.addCapture(image, { kind: 'personal' })
    return { captureId: record.id, width: record.width, height: record.height, displayLabel: record.displayLabel, data: image.data }
  })

  handle(ND_HOME_IPC.captureRead, async (_event, id) => deps.home.readCapture(shortId(id, 'Capture id')))

  handle(ND_HOME_IPC.captureDelete, async (_event, id) => {
    await deps.home.deleteCapture(shortId(id, 'Capture id'))
    return homeView()
  })

  handle(ND_HOME_IPC.captureAttach, async (_event, id, sessionId) => {
    await deps.home.attachCapture(shortId(id, 'Capture id'), shortId(sessionId, 'Session id'))
    return homeView()
  })

  handle(ND_HOME_IPC.chatEnsure, async (_event, context) => deps.home.ensureChat(await deps.broker.resolveContext(asNdContext(context))))

  handle(ND_HOME_IPC.chatBind, async (_event, chatId, sessionId) =>
    deps.home.bindChatSession(shortId(chatId, 'Chat id'), shortId(sessionId, 'Session id')))

  handle(ND_HOME_IPC.chatTitle, async (_event, sessionId, title) => {
    await deps.home.setChatTitle(shortId(sessionId, 'Session id'), typeof title === 'string' ? title : '')
    return homeView()
  })

  // Personal browser dialpad links. The store normalizes and validates the
  // address with the browser's own rules, so the renderer only sends what the
  // user typed or the address bar currently shows.
  handle(ND_HOME_IPC.linkSave, async (_event, input: unknown) => {
    const record = (input ?? {}) as Record<string, unknown>
    await deps.home.saveLink({
      url: typeof record.url === 'string' ? record.url : '',
      ...(typeof record.title === 'string' ? { title: record.title } : {}),
    })
    return homeView()
  })

  handle(ND_HOME_IPC.linkRemove, async (_event, id) => {
    await deps.home.removeLink(shortId(id, 'Link id'))
    return homeView()
  })

  handle(ND_HOME_IPC.reveal, async () => {
    const root = deps.home.storageRoot()
    if (!existsSync(root)) await fs.mkdir(root, { recursive: true })
    const error = await shell.openPath(root)
    if (error) throw new Error(error)
  })

  // --- ND Phone Audio bridge --------------------------------------------------
  handle(PHONE_AUDIO_IPC.state, () => phoneAudio.snapshot())
  handle(PHONE_AUDIO_IPC.signal, (_event, rawSignal) => {
    phoneAudio.handleRendererSignal(asPhoneAudioSignal(rawSignal))
  })
  handle(PHONE_AUDIO_IPC.reportRenderer, (_event, rawReport) => {
    phoneAudio.handleRendererReport(asPhoneAudioReport(rawReport))
  })

  // --- ND Phone Link keyboard bridge (same unified service) -------------------
  handle(PHONE_INPUT_IPC.state, () => phoneAudio.inputSnapshot())

  // Seeding happens before the first state read; failures stay visible instead
  // of silently shipping a half-registered platform.
  void ensureSeeded().catch((error) => console.warn('ND built-in extension packages failed to seed:', error))

  return () => {
    disposeNativeHost.dispose()
    if (deps.phoneAudioCaptureGate?.current === phoneAudio) {
      delete deps.phoneAudioCaptureGate.current
    }
    void phoneAudio.dispose()
    if (wallpaperTimer) clearInterval(wallpaperTimer)
    for (const channel of channels) ipcMain.removeHandler(channel)
    void clipboardHistory.dispose()
    mediaDownload?.dispose()
    deps.broker.setOnApprovalRequested(undefined)
    deps.home.setOnChanged(undefined)
    protocol.unhandle(ND_WEBVIEW_URL_SCHEME)
  }
}

/**
 * Register the allowlisted native host methods. These closures are the only
 * bridge between extension contributions and trusted services: no arbitrary
 * IPC, shell strings, or renderer code ever crosses this boundary.
 */
export function registerNativeHostHandlers(
  deps: NdIpcDependencies,
  clipboardHistory?: ClipboardHistoryAttachment,
  computerUse?: ComputerUseService | null,
  mediaDownload?: MediaDownloadService | null,
  phoneAudioService?: PhoneAudioService | null,
): { dispose: () => void } {
  const { host, providers } = deps
  const disposeVideoGen = registerVideoGenHosts(host, deps.router)
  registerSkillComposeHost(host, deps.skills, (request) => {
    if (deps.window.isDestroyed()) throw new Error('ND window is unavailable')
    deps.window.webContents.send(ND_EXTENSIONS_IPC.skillComposeEvent, request)
  })
  const emulator = new EmulatorService()
  host.register('ninerouter.status', async () => {
    const state = await deps.nineRouterManaged?.state()
    return {
      title: state?.lastError && !state.running
        ? '9Router error'
        : state?.running
          ? `9Router running (${state.endpoint})`
          : state?.installed
            ? '9Router installed (stopped)'
            : '9Router not installed',
      detail: state?.lastError
        ? state.lastError
        : state?.running
          ? `Gateway is ready at ${state.endpoint}. Models can be discovered and connected in ND Router.`
          : state?.installed
            ? 'Runtime is ready to start from ND Router or launcher.'
            : 'Install the 9Router extension from Extensions, or configure in ND Router.',
      state: state ?? null,
    }
  })
  host.register('ninerouter.start', async () => {
    if (!deps.nineRouterManaged) throw new Error('Managed 9Router runtime unavailable')
    return deps.nineRouterManaged.start()
  })
  host.register('ninerouter.stop', async () => {
    if (!deps.nineRouterManaged) throw new Error('Managed 9Router runtime unavailable')
    return deps.nineRouterManaged.stop()
  })
  host.register('security.status', async () => ({
    title: 'ND Security',
    detail: 'ND Security cannot be disabled. Signed managed-release verification is available; other installer-family gates and a signed remote catalog remain under development.',
  }))
  const organization = deps.organization
  const translator = new NdTranslateService(deps.browser)
  const history = new TranslateHistoryStore(join(app.getPath('userData'), 'nd-translate-history.json'))
  void history.initialize().catch((error) => console.warn('ND Translate history failed to load:', error))
  const media = deps.media
  const coreClipboard = deps.coreClipboard
  const coreVault = deps.coreVault
  const coreApiHttp = deps.coreApiHttp
  const clipboardStore: ClipboardHistoryStore | undefined = clipboardHistory?.store
  const thumbnailCache = media ? new WallpaperThumbnailCache(media) : null
  const applyWallpaper = media
    ? async (imagePath: string): Promise<void> => { await media.setWallpaper(imagePath) }
    : undefined

  /**
   * Decode through the sidecar, never in this process. Returns only the entries
   * the sidecar could actually read, in request order, so one unreadable file
   * leaves a gap in the grid instead of failing it.
   */
  const readThumbnails = async (
    root: string,
    sources: readonly WallpaperEntry[],
    width: number,
  ): Promise<CachedThumbnail[]> => {
    if (!thumbnailCache) throw new Error('The nd-core sidecar is required to render wallpaper thumbnails')
    const found = await thumbnailCache.get(root, sources, width)
    return sources
      .map((source) => found.get(source.path))
      .filter((entry): entry is CachedThumbnail => entry !== undefined)
  }
  host.register('browser.translate', async (input, context) => {
    const requestedProvider = input && typeof input === 'object' ? (input as Record<string, unknown>).provider : undefined
    const provider = typeof requestedProvider === 'string' ? requestedProvider : 'google'
    const result = isLlmProvider(provider)
      ? await translateWithLlm(providers, input)
      : await translator.translate(input)
    if (result.status === 'translated' && result.translatedText?.trim()) {
      void history.add(contextKey(context.context), {
        text: result.text.slice(0, ND_TRANSLATE_MAX_TEXT),
        translatedText: result.translatedText.slice(0, ND_TRANSLATE_MAX_TEXT),
        sourceLanguage: result.sourceLanguage,
        targetLanguage: result.targetLanguage,
        provider: result.provider,
        ...(result.model?.trim() ? { model: result.model.trim().slice(0, 128) } : {}),
      }).catch((error) => console.warn('ND Translate history write failed:', error))
    }
    return result
  })
  host.register('browser.translate.history', async (_input, context) => history.list(contextKey(context.context)))
  host.register('browser.translate.history.clear', async (input, context) => {
    const id = typeof input.id === 'string' ? input.id.slice(0, 160) : undefined
    return { removed: await history.remove(contextKey(context.context), id) }
  })
  const processes = new ProcessInventory(undefined, () => [
    process.pid,
    ...app.getAppMetrics().map((metric) => metric.pid),
  ])

  // --- Wallpaper Studio Discovery links ---------------------------------------
  //
  // Remote image links the user saved (JSON in userData) plus the read-only
  // ND-curated bundle shipped in resources. Images are downloaded only into
  // the local cache, through `downloadWallpaperImage`, so no renderer ever
  // talks to the network and every fetch is SSRF-checked and size-capped.

  const wallpaperLinkStore = new WallpaperLinkStore(join(app.getPath('userData'), 'wallpaper-links.json'))
  void wallpaperLinkStore.initialize().catch((error) => console.warn('Wallpaper links failed to load:', error))
  const wallpaperCacheDir = join(app.getPath('userData'), 'wallpaper-cache')
  const wallpaperThumbCacheDir = join(wallpaperCacheDir, 'thumbs')
  interface BundledDoc { links: WallpaperLink[]; collections: WallpaperCollection[] }
  let bundledDoc: BundledDoc | null = null
  const bundledDocOnce = async (): Promise<BundledDoc> => {
    if (bundledDoc) return bundledDoc
    let doc: BundledDoc
    try {
      const parsed = await readWallpaperLinksBundle(
        bundledWallpaperLinksPath({ appPath: app.getAppPath(), resourcesPath: app.isPackaged ? process.resourcesPath : undefined }),
      )
      doc = {
        links: parsed.links.map(bundledLinkFromSeed),
        collections: (parsed.collections ?? []).map(bundledCollectionFromSeed),
      }
    } catch (error) {
      console.warn('ND wallpaper bundle failed to load:', error)
      doc = { links: [], collections: [] }
    }
    bundledDoc = doc
    return doc
  }
  const bundledLinksOnce = async (): Promise<WallpaperLink[]> => (await bundledDocOnce()).links

  /** Collections resolve from the user's store first, then the curated bundle. */
  const findCollectionAnywhere = async (id: string): Promise<WallpaperCollection | null> =>
    wallpaperLinkStore.findCollection(id) ?? (await bundledDocOnce()).collections.find((entry) => entry.id === id) ?? null

  /** Curated collections ship read-only; edits belong in the user's own copy. */
  const assertCollectionEditable = async (id: string): Promise<void> => {
    if (wallpaperLinkStore.findCollection(id)) return
    if ((await bundledDocOnce()).collections.some((entry) => entry.id === id)) {
      throw new Error('Curated ND collections are read-only — save its images into one of your own collections to edit them')
    }
  }

  /** Dev builds mirror the user's collections into the in-repo bundle document. */
  const mirrorCollectionsToBundle = async (): Promise<void> => {
    if (app.isPackaged) return
    await writeBundledCollections(bundledWallpaperLinksPath({ appPath: app.getAppPath() }), wallpaperLinkStore.listCollections())
    bundledDoc = null
  }

  /** `source` marks which list a caller is addressing: `user` links or `bundle` links. */
  const findLink = async (id: string, source: string): Promise<WallpaperLink | null> => {
    if (source === 'bundle') return (await bundledLinksOnce()).find((link) => link.id === id) ?? null
    return wallpaperLinkStore.find(id)
  }

  /**
   * The on-disk image a link's cover should render from: the cached full-size
   * wallpaper when present, otherwise the bundle's small thumb URL (fetched
   * once into `thumbs/` so Discovery shows real artwork before any apply).
   */
  const ensureLinkCover = async (link: WallpaperLink): Promise<WallpaperEntry | null> => {
    if (link.cachedPath) {
      try {
        const fileStat = await fs.stat(link.cachedPath)
        return { filename: basename(link.cachedPath), path: link.cachedPath, size: fileStat.size, modifiedAt: fileStat.mtimeMs }
      } catch {
        // Cached file vanished; fall back to the thumb if there is one.
      }
    }
    if (!link.thumbUrl) return null
    const existing = await findCachedImage(wallpaperThumbCacheDir, link.thumbUrl)
    if (existing) {
      return { filename: basename(existing.path), path: existing.path, size: existing.size, modifiedAt: existing.modifiedAt }
    }
    try {
      const cached = await downloadWallpaperImage(link.thumbUrl, {
        cacheDir: wallpaperThumbCacheDir,
        maxBytes: WALLPAPER_THUMB_MAX_BYTES,
      })
      return { filename: basename(cached.path), path: cached.path, size: cached.size, modifiedAt: Date.now() }
    } catch {
      // No cover available; the card keeps its placeholder.
      return null
    }
  }

  /** Thumbnails for links whose image is already in the cache; uncached links are simply skipped. */
  const readLinkThumbnails = async (links: readonly WallpaperLink[]): Promise<Map<string, CachedThumbnail>> => {
    if (!thumbnailCache) throw new Error('The nd-core sidecar is required to render wallpaper thumbnails')
    const sources: WallpaperEntry[] = []
    const pathToLinkId = new Map<string, string>()
    for (const link of links) {
      const entry = await ensureLinkCover(link)
      if (!entry) continue
      sources.push(entry)
      pathToLinkId.set(entry.path, link.id)
    }
    if (sources.length === 0) return new Map()
    const found = await thumbnailCache.get(wallpaperCacheDir, sources, GRID_THUMBNAIL_WIDTH)
    const byLinkId = new Map<string, CachedThumbnail>()
    for (const source of sources) {
      const thumbnail = found.get(source.path)
      const id = pathToLinkId.get(source.path)
      if (thumbnail && id) byLinkId.set(id, thumbnail)
    }
    return byLinkId
  }

  const ensureLinkCached = async (link: WallpaperLink): Promise<WallpaperLink> => {
    if (link.cachedPath) {
      try {
        await fs.access(link.cachedPath)
        return link
      } catch {
        // Cached file is gone; fall through and download again.
      }
    }
    const cached = await downloadWallpaperImage(link.url, { cacheDir: wallpaperCacheDir })
    if (link.source === 'user') {
      const updated = await wallpaperLinkStore.recordCache(link.id, cached)
      if (updated) return updated
    }
    return { ...link, cachedPath: cached.path, cachedSize: cached.size, cachedAt: Date.now() }
  }

  host.register('os.wallpaper.links.list', async () => {
    await wallpaperLinkStore.initialize()
    const active = getActiveWallpaperState()
    const withActive = (link: WallpaperLink) => ({
      ...link,
      active: Boolean(link.cachedPath && active.path && link.cachedPath === active.path),
    })
    return {
      user: wallpaperLinkStore.list().map(withActive),
      bundle: (await bundledLinksOnce()).map(withActive),
      defaultFolder: resolveDefaultWallpaperFolder(),
      bundleEditable: !app.isPackaged,
    }
  })

  host.register('os.wallpaper.links.add', async (input) => {
    await wallpaperLinkStore.initialize()
    const url = requiredText(input.url, 'Image link', 2_048)
    const title = typeof input.title === 'string' ? input.title.slice(0, 200) : undefined
    // Download first so a link is only ever saved after proving it is a real,
    // supported image the sidecar can render.
    const cached = await downloadWallpaperImage(url, { cacheDir: wallpaperCacheDir })
    const { link, created } = await wallpaperLinkStore.add(url, title, cached)
    const thumbnailMap = await readLinkThumbnails([link])
    return { link: { ...link, active: false }, created, thumbnail: thumbnailMap.get(link.id)?.dataUrl }
  })

  host.register('os.wallpaper.links.remove', async (input) => {
    await wallpaperLinkStore.initialize()
    const id = requiredText(input.id, 'Link selection', 200)
    const result = await wallpaperLinkStore.remove(id)
    if (result.cachedPath) await fs.unlink(result.cachedPath).catch(() => undefined)
    return { removed: result.removed }
  })

  host.register('os.wallpaper.links.apply', async (input) => {
    await wallpaperLinkStore.initialize()
    const id = requiredText(input.id, 'Link selection', 200)
    const link = await findLink(id, typeof input.source === 'string' ? input.source : 'user')
    if (!link) throw new Error('That wallpaper link no longer exists')
    const ensured = await ensureLinkCached(link)
    await setDesktopWallpaper(ensured.cachedPath!, process.platform, applyWallpaper)
    setActiveWallpaperState(ensured.cachedPath!)
    return { changed: true, name: ensured.title, path: ensured.cachedPath }
  })

  // Discovery collects, it does not touch the desktop: saving copies a bundle
  // entry into the user's own list, where applying stays a deliberate act.
  host.register('os.wallpaper.links.save', async (input) => {
    await wallpaperLinkStore.initialize()
    const id = requiredText(input.id, 'Link selection', 200)
    const link = await findLink(id, typeof input.source === 'string' ? input.source : 'bundle')
    if (!link) throw new Error('That wallpaper link no longer exists')
    const existing = wallpaperLinkStore.list().find((entry) => entry.url === link.url)
    if (existing) return { saved: false, exists: true, link: existing }
    const { link: saved } = await wallpaperLinkStore.add(link.url, link.title, undefined, link.thumbUrl)
    return { saved: true, exists: false, link: saved }
  })

  // Dev-only curation of the shipped ND bundle. Unpacked builds edit the
  // in-repo resources document so a curation pass shows up as a normal git
  // diff; packaged builds refuse here, keeping the shipped bundle read-only.
  const bundledLinksFilePath = (): string => {
    if (app.isPackaged) throw new Error('The ND bundle is read-only in packaged builds')
    return bundledWallpaperLinksPath({ appPath: app.getAppPath() })
  }
  const bundledUrlForId = async (id: string): Promise<string> => {
    const link = (await bundledLinksOnce()).find((entry) => entry.id === id)
    if (!link) throw new Error('That ND bundle link no longer exists')
    return link.url
  }
  host.register('os.wallpaper.bundle.add', async (input) => {
    const bundle = await addBundledWallpaperLink(bundledLinksFilePath(), {
      url: requiredText(input.url, 'Image link', 2_048),
      ...(typeof input.title === 'string' ? { title: input.title } : {}),
      ...(typeof input.thumb === 'string' ? { thumb: input.thumb } : {}),
      ...(typeof input.category === 'string' ? { category: input.category } : {}),
    })
    bundledDoc = null
    return { editable: true, count: bundle.links.length }
  })
  host.register('os.wallpaper.bundle.update', async (input) => {
    const url = await bundledUrlForId(requiredText(input.id, 'Link selection', 200))
    const bundle = await updateBundledWallpaperLink(bundledLinksFilePath(), url, {
      ...(typeof input.url === 'string' ? { url: input.url } : {}),
      ...(typeof input.title === 'string' ? { title: input.title } : {}),
      ...(typeof input.thumb === 'string' ? { thumb: input.thumb } : {}),
      ...(typeof input.category === 'string' ? { category: input.category } : {}),
    })
    bundledDoc = null
    return { editable: true, count: bundle.links.length }
  })
  host.register('os.wallpaper.bundle.remove', async (input) => {
    const url = await bundledUrlForId(requiredText(input.id, 'Link selection', 200))
    const { removed, bundle } = await removeBundledWallpaperLink(bundledLinksFilePath(), url)
    bundledDoc = null
    return { removed, count: bundle.links.length }
  })

  /**
   * Play the saved links like a queue. `next` walks the list in order;
   * `random` avoids repeating the current wallpaper. Missing images download
   * on the way, so the first pass through the queue is the slow one.
   */
  const applyLinkFromQueue = async (mode: 'next' | 'random'): Promise<{ changed: boolean; name?: string; path?: string | undefined }> => {
    await wallpaperLinkStore.initialize()
    const links = wallpaperLinkStore.list()
    if (links.length === 0) throw new Error('Save some wallpaper links in Discovery first')
    const active = getActiveWallpaperState()
    let chosen: WallpaperLink | undefined
    if (mode === 'random') {
      const candidates = links.filter((link) => !link.cachedPath || link.cachedPath !== active.path)
      const pool = candidates.length > 0 ? candidates : links
      chosen = pool[Math.floor(Math.random() * pool.length)]
    } else {
      const currentIndex = links.findIndex((link) => link.cachedPath === active.path)
      chosen = links[currentIndex >= 0 ? (currentIndex + 1) % links.length : 0]
    }
    if (!chosen) throw new Error('No wallpaper link could be selected')
    const ensured = await ensureLinkCached(chosen)
    await setDesktopWallpaper(ensured.cachedPath!, process.platform, applyWallpaper)
    setActiveWallpaperState(ensured.cachedPath!)
    return { changed: true, name: ensured.title, path: ensured.cachedPath }
  }

  host.register('os.wallpaper.links.next', async () => applyLinkFromQueue('next'))
  host.register('os.wallpaper.links.random', async () => applyLinkFromQueue('random'))

  // --- Wallpaper Studio collections -------------------------------------------
  //
  // Named, user-curated sets ("Nature", "Cities") that mix saved remote links
  // and local folder images. Collections are the playable unit: next/random
  // walk one collection, and the auto-rotate timer can be pointed at one so a
  // whole day stays on theme.

  const collectionEntryFromInput = async (input: Record<string, unknown>): Promise<WallpaperCollectionEntry> => {
    await wallpaperLinkStore.initialize()
    const collectionId = requiredText(input.collectionId ?? input.id, 'Collection', 100)
    const entryId = requiredText(input.entryId ?? input.id, 'Collection entry', 100)
    const collection = await findCollectionAnywhere(collectionId)
    if (!collection) throw new Error('That collection no longer exists')
    const entry = collection.entries.find((item) => item.id === entryId)
    if (!entry) throw new Error('That image is no longer in the collection')
    return entry
  }

  /** The user link backing a collection's link entry, when it is still known. */
  const knownLinkForRef = async (ref: string): Promise<WallpaperLink | null> => {
    const normalized = parseWallpaperLinkUrl(ref).toString()
    return wallpaperLinkStore.list().find((link) => link.url === normalized)
      ?? (await bundledLinksOnce()).find((link) => link.url === normalized)
      ?? null
  }

  const applyCollectionEntry = async (entry: WallpaperCollectionEntry): Promise<{ changed: boolean; name: string; path?: string | undefined }> => {
    if (entry.kind === 'link') {
      const known = await knownLinkForRef(entry.ref)
      const link: WallpaperLink = known ?? { id: entry.id, url: parseWallpaperLinkUrl(entry.ref).toString(), title: entry.title, source: 'user', addedAt: 0 }
      const ensured = await ensureLinkCached(link)
      await setDesktopWallpaper(ensured.cachedPath!, process.platform, applyWallpaper)
      setActiveWallpaperState(ensured.cachedPath!)
      return { changed: true, name: ensured.title, path: ensured.cachedPath }
    }
    await setDesktopWallpaper(entry.ref, process.platform, applyWallpaper)
    setActiveWallpaperState(entry.ref)
    return { changed: true, name: entry.title, path: entry.ref }
  }

  /**
   * Picks from a flat list of playable entries — links resolve through their
   * cached file, files apply directly — walking in order for next/previous
   * and avoiding the current wallpaper for random.
   */
  const applyFromEntries = async (entries: readonly WallpaperCollectionEntry[], mode: 'next' | 'random' | 'previous'): Promise<{ changed: boolean; name?: string; path?: string | undefined }> => {
    if (entries.length === 0) throw new Error('There are no wallpapers to play')
    const active = getActiveWallpaperState()
    const resolved: { entry: WallpaperCollectionEntry; path: string | null }[] = []
    for (const entry of entries) {
      if (entry.kind === 'file') {
        resolved.push({ entry, path: entry.ref })
        continue
      }
      const known = wallpaperLinkStore.list().find((link) => link.url === entry.ref)
      resolved.push({ entry, path: known?.cachedPath ?? null })
    }
    const currentIndex = resolved.findIndex((item) => item.path !== null && item.path === active.path)
    let chosen: WallpaperCollectionEntry
    if (mode === 'random') {
      const candidates = resolved.filter((_, index) => index !== currentIndex)
      const pool = candidates.length > 0 ? candidates : resolved
      chosen = (pool[Math.floor(Math.random() * pool.length)] ?? pool[0]!).entry
    } else if (mode === 'previous') {
      chosen = resolved[currentIndex > 0 ? currentIndex - 1 : resolved.length - 1]!.entry
    } else {
      chosen = resolved[currentIndex >= 0 ? (currentIndex + 1) % resolved.length : 0]!.entry
    }
    return applyCollectionEntry(chosen)
  }

  const applyCollectionQueue = async (collectionId: string, mode: 'next' | 'random'): Promise<{ changed: boolean; name?: string; path?: string | undefined }> => {
    await wallpaperLinkStore.initialize()
    const collection = await findCollectionAnywhere(collectionId)
    if (!collection) throw new Error('That collection no longer exists')
    if (collection.entries.length === 0) throw new Error('This collection is empty — save some images into it first')
    return applyFromEntries(collection.entries, mode)
  }

  /**
   * The rotation pool: the union of the selected play sources. Sources are
   * `folder:<path>` / `collection:<id>` refs; when none are selected the pool
   * is every linked folder. Nothing linked means nothing plays — the library
   * is only what the user linked, never an implicit default folder.
   */
  const buildRotationPool = async (settings: Record<string, unknown> | undefined): Promise<WallpaperCollectionEntry[]> => {
    const folders = readLinkedFolders(settings)
    const sources = readPlaySources(settings)
    const folderRefs = sources.filter((ref) => ref.startsWith('folder:')).map((ref) => ref.slice('folder:'.length))
    const collectionRefs = sources.filter((ref) => ref.startsWith('collection:')).map((ref) => ref.slice('collection:'.length))
    const activeFolders = sources.length > 0 ? folderRefs : folders
    const pool: WallpaperCollectionEntry[] = []
    const addFolder = async (folder: string): Promise<void> => {
      const items = await listWallpapersInFolder(folder)
      for (const item of items) {
        pool.push({ id: `pool-${item.path}`, kind: 'file', ref: item.path, title: item.filename, addedAt: 0 })
      }
    }
    for (const folder of activeFolders) await addFolder(folder)
    for (const id of collectionRefs) {
      const collection = await findCollectionAnywhere(id)
      if (collection) pool.push(...collection.entries)
    }
    const seen = new Set<string>()
    return pool.filter((entry) => {
      const key = `${entry.kind}:${entry.ref}`
      if (seen.has(key)) return false
      seen.add(key)
      return true
    })
  }

  const applyRotationPool = async (mode: 'next' | 'random' | 'previous', settings?: Record<string, unknown> | undefined): Promise<{ changed: boolean; name?: string; path?: string | undefined }> => {
    await wallpaperLinkStore.initialize()
    const resolvedSettings = settings ?? await deps.state.activation(WALLPAPER_MANAGER_ID, { kind: 'personal' }).then((activation) => (activation?.settings ?? {}) as Record<string, unknown>)
    const pool = await buildRotationPool(resolvedSettings)
    return applyFromEntries(pool, mode)
  }
  applyWallpaperRotation = (mode) => applyRotationPool(mode)

  // Play walks the pool: the Next/Shuffle/Prev buttons and the auto-rotate
  // timer all draw from the same selected folders + collections.
  host.register('os.wallpaper.next', async (_input, context) => applyRotationPool('next', context.settings as Record<string, unknown> | undefined))
  host.register('os.wallpaper.previous', async (_input, context) => applyRotationPool('previous', context.settings as Record<string, unknown> | undefined))
  host.register('os.wallpaper.random', async (_input, context) => applyRotationPool('random', context.settings as Record<string, unknown> | undefined))

  host.register('os.wallpaper.folders.list', async (_input, context) => {
    const settings = context.settings as Record<string, unknown> | undefined
    const folders = await Promise.all(readLinkedFolders(settings).map(async (path) => ({
      path,
      count: (await listWallpapersInFolder(path)).length,
    })))
    return {
      folders,
      defaultFolder: resolveDefaultWallpaperFolder(),
      sources: readPlaySources(settings),
    }
  })

  host.register('os.wallpaper.folders.add', async (_input, context) => {
    const result = await dialog.showOpenDialog(deps.window, {
      title: 'Link wallpaper folder',
      defaultPath: resolveDefaultWallpaperFolder(),
      properties: ['openDirectory'],
    })
    if (result.canceled || result.filePaths.length !== 1) return { changed: false }
    const selected = result.filePaths[0]!
    const settings = context.settings as Record<string, unknown> | undefined
    const folders = readLinkedFolders(settings)
    if (!folders.includes(selected)) folders.push(selected)
    await deps.state.setSetting(WALLPAPER_MANAGER_ID, context.context, 'folders', folders)
    refreshWallpaperRotation?.()
    return { changed: true, folder: selected, count: (await listWallpapersInFolder(selected)).length }
  })

  host.register('os.wallpaper.folders.remove', async (input, context) => {
    const path = requiredText(input.path, 'Folder', 4096)
    const settings = context.settings as Record<string, unknown> | undefined
    const folders = readLinkedFolders(settings).filter((folder) => folder !== path)
    await deps.state.setSetting(WALLPAPER_MANAGER_ID, context.context, 'folders', folders)
    const before = readPlaySources(settings)
    const sources = before.filter((ref) => ref !== `folder:${path}`)
    if (sources.length !== before.length) {
      await deps.state.setSetting(WALLPAPER_MANAGER_ID, context.context, 'playSources', sources)
    }
    refreshWallpaperRotation?.()
    return { removed: true, folders, sources }
  })

  host.register('os.wallpaper.playSources.set', async (input, context) => {
    await wallpaperLinkStore.initialize()
    const settings = context.settings as Record<string, unknown> | undefined
    const folders = readLinkedFolders(settings)
    const requested = Array.isArray(input.sources)
      ? input.sources.filter((value): value is string => typeof value === 'string').slice(0, 100)
      : []
    const valid: string[] = []
    for (const ref of requested) {
      if (ref.startsWith('folder:')) {
        if (folders.includes(ref.slice('folder:'.length))) valid.push(ref)
      } else if (ref.startsWith('collection:')) {
        if (wallpaperLinkStore.findCollection(ref.slice('collection:'.length))) valid.push(ref)
      }
    }
    await deps.state.setSetting(WALLPAPER_MANAGER_ID, context.context, 'playSources', valid)
    refreshWallpaperRotation?.()
    return { sources: valid }
  })

  host.register('os.wallpaper.collections.list', async (_input, context) => {
    await wallpaperLinkStore.initialize()
    const sources = readPlaySources(context.settings as Record<string, unknown> | undefined)
    // The collections panel marks a collection "Rotating" when it is the solo play source.
    const soloCollectionId = sources.length === 1 && sources[0]!.startsWith('collection:')
      ? sources[0]!.slice('collection:'.length)
      : ''
    // Cache files are named `<url hash>.<ext>`, so an applied link entry can be
    // matched to the current wallpaper without touching the disk per entry.
    const activePath = getActiveWallpaperState().path ?? ''
    const activeBase = activePath ? basename(activePath) : ''
    const withActive = (collection: WallpaperCollection): WallpaperCollection => ({
      ...collection,
      entries: collection.entries.map((entry) => {
        const active = entry.kind === 'file'
          ? entry.ref === activePath
          : Boolean(activeBase && activeBase.startsWith(`${linkIdForUrl(entry.ref)}.`))
        return active ? { ...entry, active: true } : entry
      }),
    })
    const own = wallpaperLinkStore.listCollections().map(withActive)
    const ownNames = new Set(own.map((collection) => collection.name.toLowerCase()))
    // Curated collections ship in the bundle; a same-named personal copy wins.
    const curated = (await bundledDocOnce()).collections
      .filter((collection) => !ownNames.has(collection.name.toLowerCase()))
      .map(withActive)
    return {
      collections: [...own.map((collection) => ({ ...collection, source: 'user' as const })), ...curated],
      rotateCollectionId: soloCollectionId,
    }
  })

  host.register('os.wallpaper.collections.create', async (input) => {
    await wallpaperLinkStore.initialize()
    const name = requiredText(input.name, 'Collection name', 80)
    const collection = await wallpaperLinkStore.createCollection(name)
    await mirrorCollectionsToBundle()
    return { collection }
  })

  host.register('os.wallpaper.collections.delete', async (input) => {
    await wallpaperLinkStore.initialize()
    const id = requiredText(input.id, 'Collection', 100)
    await assertCollectionEditable(id)
    const result = await wallpaperLinkStore.deleteCollection(id)
    // Deleting the rotating collection falls rotation back to the folder.
    if (result.deleted) {
      await deps.state.setSetting(WALLPAPER_MANAGER_ID, { kind: 'personal' }, 'rotateCollectionId', '')
      refreshWallpaperRotation?.()
      await mirrorCollectionsToBundle()
    }
    return result
  })

  /**
   * Saves items into one or more collections in a single call. With
   * `saveLink`, link items also land in My links (Discovery saves), keeping
   * the curated title and cover thumb when the same link is known.
   */
  host.register('os.wallpaper.collections.add', async (input) => {
    await wallpaperLinkStore.initialize()
    const collectionIds = Array.isArray(input.collectionIds)
      ? input.collectionIds.filter((value): value is string => typeof value === 'string').slice(0, 50)
      : []
    if (collectionIds.length === 0) throw new Error('Choose at least one collection')
    const rawItems = Array.isArray(input.items) ? input.items.slice(0, 100) : []
    const items: WallpaperCollectionItemInput[] = rawItems
      .map((item) => {
        const record = (item ?? {}) as Record<string, unknown>
        return {
          kind: record.kind === 'file' ? 'file' as const : 'link' as const,
          ref: typeof record.ref === 'string' ? record.ref.trim() : '',
          ...(typeof record.title === 'string' ? { title: record.title } : {}),
        }
      })
      .filter((item) => item.ref)
    if (items.length === 0) throw new Error('Nothing to save')
    if (input.saveLink === true) {
      for (const item of items.filter((item) => item.kind === 'link')) {
        const known = await knownLinkForRef(item.ref)
        await wallpaperLinkStore.add(item.ref, item.title ?? known?.title, undefined, known?.thumbUrl)
      }
    }
    const results: Array<Record<string, unknown>> = []
    let mutated = false
    for (const id of collectionIds) {
      try {
        await assertCollectionEditable(id)
        const outcome = await wallpaperLinkStore.addToCollection(id, items)
        results.push({ id, ok: true, added: outcome.added, skipped: outcome.skipped })
        mutated = true
      } catch (error) {
        results.push({ id, ok: false, error: error instanceof Error ? error.message : String(error) })
      }
    }
    if (mutated) await mirrorCollectionsToBundle()
    return { results }
  })

  host.register('os.wallpaper.collections.removeEntry', async (input) => {
    await wallpaperLinkStore.initialize()
    const collectionId = requiredText(input.collectionId ?? input.id, 'Collection', 100)
    const entryId = requiredText(input.entryId, 'Collection entry', 100)
    await assertCollectionEditable(collectionId)
    const result = await wallpaperLinkStore.removeFromCollection(collectionId, entryId)
    if (result.removed) await mirrorCollectionsToBundle()
    return result
  })

  host.register('os.wallpaper.collections.apply', async (input) => {
    const entry = await collectionEntryFromInput(input)
    return applyCollectionEntry(entry)
  })

  host.register('os.wallpaper.collections.next', async (input) => {
    const collectionId = requiredText(input.id, 'Collection', 100)
    return applyCollectionQueue(collectionId, 'next')
  })

  host.register('os.wallpaper.collections.random', async (input) => {
    const collectionId = requiredText(input.id, 'Collection', 100)
    return applyCollectionQueue(collectionId, 'random')
  })

  host.register('os.wallpaper.collections.rotate', async (input, context) => {
    await wallpaperLinkStore.initialize()
    const requested = typeof input.id === 'string' ? input.id.trim() : ''
    if (requested && !(await findCollectionAnywhere(requested))) {
      throw new Error('That collection no longer exists')
    }
    const settings = context.settings as Record<string, unknown> | undefined
    const current = readPlaySources(settings)
    const ref = `collection:${requested}`
    // Solo-plays that collection on the timer; toggling off returns rotation
    // to the default (every linked folder).
    const sources = requested
      ? (current.includes(ref) ? current.filter((item) => item !== ref) : [ref])
      : []
    await deps.state.setSetting(WALLPAPER_MANAGER_ID, context.context, 'playSources', sources)
    refreshWallpaperRotation?.()
    return { sources }
  })

  host.register('os.wallpaper.collections.preview', async (input) => {
    const entry = await collectionEntryFromInput(input)
    let source: WallpaperEntry
    let root: string
    if (entry.kind === 'link') {
      const known = await knownLinkForRef(entry.ref)
      const link: WallpaperLink = known ?? { id: entry.id, url: parseWallpaperLinkUrl(entry.ref).toString(), title: entry.title, source: 'user', addedAt: 0 }
      const ensured = await ensureLinkCached(link)
      source = { filename: basename(ensured.cachedPath!), path: ensured.cachedPath!, size: ensured.cachedSize ?? 0, modifiedAt: ensured.cachedAt ?? 0 }
      root = wallpaperCacheDir
    } else {
      const fileStat = await fs.stat(entry.ref)
      source = { filename: basename(entry.ref), path: entry.ref, size: fileStat.size, modifiedAt: fileStat.mtimeMs }
      root = dirname(entry.ref)
    }
    const [preview] = await readThumbnails(root, [source], PREVIEW_WIDTH)
    const [thumbnail] = await readThumbnails(root, [source], GRID_THUMBNAIL_WIDTH)
    if (!preview) throw new Error('Could not render the image')
    return {
      id: entry.id,
      filename: entry.title,
      path: entry.ref,
      dataUrl: preview.dataUrl,
      thumbnail: thumbnail?.dataUrl ?? preview.dataUrl,
      width: preview.sourceWidth,
      height: preview.sourceHeight,
      size: source.size,
      modifiedAt: source.modifiedAt,
    }
  })

  host.register('os.wallpaper.collections.thumbnails', async (input) => {
    if (!thumbnailCache) throw new Error('The nd-core sidecar is required to render wallpaper thumbnails')
    await wallpaperLinkStore.initialize()
    const collectionId = requiredText(input?.id, 'Collection', 100)
    const ids = readThumbnailIds(input?.ids)
    const collection = await findCollectionAnywhere(collectionId)
    if (!collection || ids.length === 0) return { thumbnails: [] }
    const byEntryId = new Map(collection.entries.map((entry) => [entry.id, entry]))
    const linkEntries: WallpaperLink[] = []
    const fileGroups = new Map<string, { entry: WallpaperCollectionEntry; source: WallpaperEntry }[]>()
    for (const id of ids) {
      const entry = byEntryId.get(id)
      if (!entry) continue
      if (entry.kind === 'link') {
        const known = await knownLinkForRef(entry.ref)
        linkEntries.push({
          ...(known ?? { id: entry.id, url: entry.ref, title: entry.title, source: 'user' as const, addedAt: 0 }),
          id: entry.id,
          ...(entry.thumbUrl ? { thumbUrl: entry.thumbUrl } : {}),
        })
        continue
      }
      try {
        const fileStat = await fs.stat(entry.ref)
        const root = dirname(entry.ref)
        const group = fileGroups.get(root) ?? []
        group.push({ entry, source: { filename: basename(entry.ref), path: entry.ref, size: fileStat.size, modifiedAt: fileStat.mtimeMs } })
        fileGroups.set(root, group)
      } catch {
        // File moved or deleted; the card keeps its placeholder until removed.
      }
    }
    const results = new Map<string, CachedThumbnail>()
    for (const [id, thumbnail] of await readLinkThumbnails(linkEntries)) results.set(id, thumbnail)
    for (const [root, group] of fileGroups) {
      const found = await thumbnailCache.get(root, group.map((item) => item.source), GRID_THUMBNAIL_WIDTH)
      for (const item of group) {
        const thumbnail = found.get(item.source.path)
        if (thumbnail) results.set(item.entry.id, thumbnail)
      }
    }
    return {
      thumbnails: [...results].map(([id, thumbnail]) => ({
        id,
        path: thumbnail.path,
        dataUrl: thumbnail.dataUrl,
        width: thumbnail.width,
        height: thumbnail.height,
      })),
    }
  })

  host.register('os.wallpaper.links.preview', async (input) => {
    await wallpaperLinkStore.initialize()
    const id = requiredText(input.id, 'Link selection', 200)
    const link = await findLink(id, typeof input.source === 'string' ? input.source : 'user')
    if (!link) throw new Error('That wallpaper link no longer exists')
    const ensured = await ensureLinkCached(link)
    const root = wallpaperCacheDir
    const source: WallpaperEntry = {
      filename: basename(ensured.cachedPath!),
      path: ensured.cachedPath!,
      size: ensured.cachedSize ?? 0,
      modifiedAt: ensured.cachedAt ?? 0,
    }
    const [preview] = await readThumbnails(root, [source], PREVIEW_WIDTH)
    const [thumbnail] = await readThumbnails(root, [source], GRID_THUMBNAIL_WIDTH)
    if (!preview) throw new Error('Could not render the linked image')
    return {
      id: link.id,
      filename: link.title,
      path: link.url,
      dataUrl: preview.dataUrl,
      thumbnail: thumbnail?.dataUrl ?? preview.dataUrl,
      width: preview.sourceWidth,
      height: preview.sourceHeight,
      size: ensured.cachedSize ?? 0,
      modifiedAt: ensured.cachedAt ?? 0,
      source: link.source,
    }
  })

  host.register('os.wallpaper.links.thumbnails', async (input) => {
    await wallpaperLinkStore.initialize()
    const ids = readThumbnailIds(input?.ids)
    if (ids.length === 0) return { thumbnails: [] }
    const byId = new Map(wallpaperLinkStore.list().filter((link) => ids.includes(link.id)).map((link) => [link.id, link]))
    const bundleById = new Map((await bundledLinksOnce()).filter((link) => ids.includes(link.id)).map((link) => [link.id, link]))
    const wanted: WallpaperLink[] = []
    for (const id of ids) {
      const link = byId.get(id) ?? bundleById.get(id)
      if (link) wanted.push(link)
    }
    const found = await readLinkThumbnails(wanted.filter(Boolean))
    return {
      thumbnails: [...found].map(([id, thumbnail]) => ({
        id,
        path: thumbnail.path,
        dataUrl: thumbnail.dataUrl,
        width: thumbnail.width,
        height: thumbnail.height,
      })),
    }
  })

  host.register('os.wallpaper.links.import', async () => {
    await wallpaperLinkStore.initialize()
    const result = await dialog.showOpenDialog(deps.window, {
      title: 'Import wallpaper links',
      properties: ['openFile'],
      filters: [{ name: 'Wallpaper links (JSON)', extensions: ['json'] }],
    })
    if (result.canceled || result.filePaths.length !== 1) return { imported: false, added: 0, skipped: 0 }
    const raw = await fs.readFile(result.filePaths[0]!, 'utf8')
    const bundle = parseWallpaperLinksBundle(JSON.parse(raw))
    const summary = await wallpaperLinkStore.importLinks(bundle.links)
    return { imported: true, name: bundle.name, ...summary }
  })

  host.register('os.wallpaper.links.export', async () => {
    await wallpaperLinkStore.initialize()
    const payload = wallpaperLinkStore.exportBundle()
    if (payload.links.length === 0) throw new Error('There are no saved links to export yet')
    const result = await dialog.showSaveDialog(deps.window, {
      title: 'Export wallpaper links',
      defaultPath: 'nd-wallpaper-links.json',
      filters: [{ name: 'Wallpaper links (JSON)', extensions: ['json'] }],
    })
    if (result.canceled || !result.filePath) return { saved: false }
    await fs.writeFile(result.filePath, `${JSON.stringify(payload, null, 2)}\n`, 'utf8')
    return { saved: true, path: result.filePath, count: payload.links.length }
  })

  host.register('note.create', async (input, context) => {
    const text = requiredText(input.text, 'Note text', 64_000)
    const tags = Array.isArray(input.tags) ? input.tags.filter((tag): tag is string => typeof tag === 'string') : []
    if (context.context.kind === 'personal') {
      const note = await deps.home.createNote({ body: text, tags, context: context.context })
      return { noteId: note.id, title: note.title }
    }
    await organization.mutate({
      type: 'memory.add',
      companyId: context.context.companyId,
      ...(context.context.kind === 'project' ? { projectId: context.context.projectId } : {}),
      title: firstLine(text, NOTE_TITLE_MAX),
      content: text,
      tags,
    })
    return { noteId: `memory:${firstLine(text, NOTE_TITLE_MAX)}`, title: firstLine(text, NOTE_TITLE_MAX) }
  })

  host.register('note.search', async (input, context) => {
    const query = typeof input.query === 'string' ? input.query : ''
    const target = context.context
    if (target.kind === 'personal') {
      const notes = await deps.home.searchNotes(query, target)
      return notes.map((note) => ({ id: note.id, title: note.title, body: note.body, updatedAt: note.updatedAt }))
    }
    const snapshot = await organization.state()
    const needle = query.trim().toLowerCase()
    return snapshot.memory
      .filter((entry) => entry.companyId === target.companyId)
      .filter((entry) => target.kind !== 'project' || entry.projectId === target.projectId || entry.projectId === undefined)
      .filter((entry) => !needle || entry.title.toLowerCase().includes(needle) || entry.content.toLowerCase().includes(needle))
      .sort((left, right) => right.updatedAt - left.updatedAt)
      .map((entry) => ({ id: entry.id, title: entry.title, body: entry.content, updatedAt: entry.updatedAt }))
  })

  host.register('note.open', async (input, context) => {
    const id = requiredText(input.noteId, 'Note id', 160)
    const target = context.context
    if (target.kind === 'personal') {
      const notes = await deps.home.listNotes(target)
      const note = notes.find((item) => item.id === id)
      if (!note) throw new Error('That note no longer exists')
      return { id: note.id, title: note.title, body: note.body }
    }
    const snapshot = await organization.state()
    const entry = snapshot.memory.find((item) => item.id === id && item.companyId === target.companyId)
    if (!entry) throw new Error('That note no longer exists in this company')
    return { id: entry.id, title: entry.title, body: entry.content }
  })

  host.register('note.delete', async (input, context) => {
    const id = requiredText(input.noteId, 'Note id', 160)
    if (context.context.kind !== 'personal') {
      // Company/project memory belongs to the organization store, which has no
      // removal mutation yet; fail closed instead of pretending it was deleted.
      throw new Error('Company and project notes cannot be deleted from an extension yet; delete them in the Company workspace')
    }
    await deps.home.deleteNote(id)
    return { deleted: true }
  })

  host.register('capture.screen', async (input, context) => {
    const displayId = typeof input.displayId === 'number' && Number.isFinite(input.displayId) ? input.displayId : undefined
    const image = await captureDisplayUnderPointer(displayId)
    const record = await deps.home.addCapture(image, context.context)
    return { captureId: record.id, width: record.width, height: record.height, displayLabel: record.displayLabel }
  })

  host.register('capture.area', async (input, context) => {
    const rect = asRect(input.rect)
    if (!rect) throw new Error('Capture area needs the selected rectangle from the overlay')
    const image = await captureScreenRegion(rect)
    const record = await deps.home.addCapture(image, context.context)
    return { captureId: record.id, width: record.width, height: record.height, displayLabel: record.displayLabel }
  })

  host.register('capture.list', async (_input, context) => {
    const state = await deps.home.state()
    const key = contextKey(context.context)
    return state.captures
      .filter((capture) => capture.contextKey === key)
      .map((capture) => ({
        id: capture.id,
        title: capture.name,
        detail: `${capture.displayLabel} · ${new Date(capture.createdAt).toLocaleString()}`,
        status: capture.attachedSessionId ? 'attached' : 'local',
      }))
  })

  host.register('capture.copy', async (input) => {
    const id = requiredText(input.captureId, 'Capture id', 160)
    const capture = await deps.home.readCapture(id)
    if (!capture) throw new Error('That capture is no longer available')
    clipboard.writeImage(nativeImage.createFromBuffer(Buffer.from(capture.data, 'base64')))
    return { copied: true }
  })

  host.register('capture.export', async (input) => {
    const id = requiredText(input.captureId, 'Capture id', 160)
    const path = await deps.home.capturePath(id)
    if (!path) throw new Error('That capture is no longer available')
    const result = await dialog.showSaveDialog(deps.window, {
      title: 'Export capture',
      defaultPath: join(app.getPath('pictures'), basename(path)),
      filters: [{ name: 'PNG image', extensions: ['png'] }],
    })
    if (result.canceled || !result.filePath) return { exported: false }
    await fs.copyFile(path, result.filePath)
    return { exported: true, path: result.filePath }
  })

  host.register('clipboard.read', async (_input, context) => {
    // An explicit user command authorizes exactly this one read; agent callers
    // reach this handler only through a grant or a per-action approval.
    // Reading through the sidecar keeps read and write in one process (which
    // is what echo suppression relies on); without a sidecar, fall back to
    // Electron's clipboard so note capture keeps working.
    const text = (await readClipboardText()).trim()
    if (!text) throw new Error('The clipboard does not contain text to capture')
    if (context.context.kind === 'personal') {
      const note = await deps.home.createNote({ body: text, tags: ['capture', 'clipboard'], context: context.context })
      return { noteId: note.id, title: note.title }
    }
    await organization.mutate({
      type: 'memory.add',
      companyId: context.context.companyId,
      ...(context.context.kind === 'project' ? { projectId: context.context.projectId } : {}),
      title: firstLine(text, NOTE_TITLE_MAX),
      content: text,
      tags: ['capture', 'clipboard'],
    })
    return { title: firstLine(text, NOTE_TITLE_MAX) }
  })

  host.register('clipboard.write', async (input) => {
    const text = typeof input.text === 'string' ? input.text : ''
    if (!text.trim()) throw new Error('There is nothing to copy')
    const bounded = text.slice(0, 256_000)
    if (coreClipboard) {
      try {
        await coreClipboard.writeText(bounded)
        return { copied: true }
      } catch {
        // Sidecar unavailable: fall back to the in-process clipboard.
      }
    }
    clipboard.writeText(bounded)
    return { copied: true }
  })

  // --- Clipboard History -------------------------------------------------------
  //
  // Personal-context only host methods over the local history store. Reads
  // stay on the `clipboard.read` permission and keep its `sensitive` flag, so
  // an agent caller needs the existing explicit grant path — recording being
  // on grants nothing new.

  const requireClipboardHistory = (): ClipboardHistoryStore => {
    if (!clipboardStore) throw new Error('Clipboard history is not available in this build')
    return clipboardStore
  }
  const requirePersonalContext = (context: { context: { kind: string } }): void => {
    if (context.context.kind !== 'personal') {
      throw new Error('This action is available only in the Personal context')
    }
  }

  /**
   * Read clipboard text through the sidecar when it is available — keeping
   * read and write in the process that owns the watcher — and fall back to
   * Electron's clipboard when it is not. A non-text clipboard is a content
   * error, not an availability error, and never retries on the fallback path.
   */
  const readClipboardText = async (): Promise<string> => {
    if (coreClipboard) {
      try {
        const content = await coreClipboard.read()
        if (content.kind === 'text') return content.text ?? ''
        throw new Error('The clipboard does not contain text to capture')
      } catch (error) {
        if (error instanceof Error && error.message.includes('does not contain text')) throw error
        // The sidecar is unavailable; fall through to Electron.
      }
    }
    return clipboard.readText()
  }

  const historyEntryTitle = (entry: { kind: string; text?: string | undefined; fileName?: string | undefined; names?: string[] | undefined }): string => {
    if (entry.kind === 'text') return firstLine(entry.text ?? '', 120)
    if (entry.kind === 'image') return entry.fileName ? `Image · ${entry.fileName}` : 'Image'
    return entry.names?.length === 1 ? basename(entry.names[0]!) : `${entry.names?.length ?? 0} files`
  }

  host.register('clipboard.history.list', async (_input, context) => {
    requirePersonalContext(context)
    const store = requireClipboardHistory()
    const entries = await store.list()
    // Image rows render through the sidecar's bounded thumbnail path; a
    // missing sidecar simply omits previews rather than failing the list.
    const withImage = entries.filter((entry) => entry.imageFile)
    const thumbnails = new Map<string, string>()
    if (media && withImage.length > 0 && thumbnailCache) {
      try {
        const sources = []
        for (const entry of withImage) {
          const buffer = await store.readImageFile(entry)
          if (!buffer) continue
          const path = join(store.imageDirectory, entry.imageFile!)
          try {
            const fileStat = await fs.stat(path)
            sources.push({ id: entry.id, entry: { filename: entry.imageFile!, path, size: fileStat.size, modifiedAt: fileStat.mtimeMs } })
          } catch {
            // The image file is gone; the row keeps its placeholder.
          }
        }
        if (sources.length > 0) {
          const found = await thumbnailCache.get(
            store.imageDirectory,
            sources.map((item) => item.entry),
            GRID_THUMBNAIL_WIDTH,
          )
          for (const item of sources) {
            const thumbnail = found.get(item.entry.path)
            if (thumbnail) thumbnails.set(item.id, thumbnail.dataUrl)
          }
        }
      } catch {
        // Thumbnails are cosmetic; never fail the list over them.
      }
    }
    // A plain row array: the broker's toRows maps itemTitleKey/itemBodyKey, and
    // an object wrapper here would silently render the view's empty state.
    return entries.map((entry) => ({
      id: entry.id,
      title: historyEntryTitle(entry),
      detail: entry.kind === 'text'
        ? (entry.text ?? '').slice(0, 400)
        : `${new Date(entry.lastCopiedAt).toLocaleString()} · copied ${entry.occurrences}×`,
      status: entry.pinned ? 'Pinned' : entry.kind,
      ...(thumbnails.get(entry.id) ? { thumbnail: thumbnails.get(entry.id) } : {}),
      sortValues: { date: entry.lastCopiedAt },
    }))
  })

  host.register('clipboard.history.get', async (input, context) => {
    requirePersonalContext(context)
    const store = requireClipboardHistory()
    const id = requiredText(input.id, 'History entry', 160)
    const entry = await store.get(id)
    if (!entry) throw new Error('That history entry no longer exists')
    if (entry.kind === 'image' && entry.imageFile) {
      const buffer = await store.readImageFile(entry)
      return {
        id: entry.id,
        kind: entry.kind,
        pinned: entry.pinned,
        ...(buffer ? { dataUrl: `data:image/png;base64,${buffer.toString('base64')}` } : {}),
        ...(entry.imageWidth ? { width: entry.imageWidth } : {}),
        ...(entry.imageHeight ? { height: entry.imageHeight } : {}),
        ...(entry.fileName ? { fileName: entry.fileName } : {}),
      }
    }
    return {
      id: entry.id,
      kind: entry.kind,
      pinned: entry.pinned,
      ...(entry.text ? { text: entry.text } : {}),
      ...(entry.names ? { names: entry.names } : {}),
    }
  })

  host.register('clipboard.history.pin', async (input, context) => {
    requirePersonalContext(context)
    const store = requireClipboardHistory()
    const id = requiredText(input.id, 'History entry', 160)
    const pinned = input.pinned === undefined ? undefined : input.pinned === true
    const entry = await store.get(id)
    if (!entry) throw new Error('That history entry no longer exists')
    await store.setPinned(id, pinned ?? !entry.pinned, capsFromSettings(context.settings))
    return { id, pinned: pinned ?? !entry.pinned }
  })

  host.register('clipboard.history.delete', async (input, context) => {
    requirePersonalContext(context)
    const store = requireClipboardHistory()
    const id = requiredText(input.id, 'History entry', 160)
    return { removed: await store.delete(id) }
  })

  host.register('clipboard.history.clear', async (_input, context) => {
    requirePersonalContext(context)
    const store = requireClipboardHistory()
    return store.clear()
  })

  host.register('clipboard.history.copyAgain', async (input, context) => {
    requirePersonalContext(context)
    const store = requireClipboardHistory()
    const id = requiredText(input.id, 'History entry', 160)
    const entry = await store.get(id)
    if (!entry) throw new Error('That history entry no longer exists')
    if (entry.kind === 'text' && entry.text) {
      if (coreClipboard) {
        try {
          await coreClipboard.writeText(entry.text.slice(0, 256_000))
          return { copied: true }
        } catch {
          // Fall through to the in-process clipboard.
        }
      }
      clipboard.writeText(entry.text.slice(0, 256_000))
      return { copied: true }
    }
    if (entry.kind === 'image') {
      const buffer = await store.readImageFile(entry)
      if (!buffer) throw new Error('That image is no longer stored')
      // Electron writes the pixels; the sidecar observes the change and
      // history dedups it into this same entry by pixel fingerprint.
      clipboard.writeImage(nativeImage.createFromBuffer(buffer))
      return { copied: true }
    }
    const names = entry.names ?? []
    if (names.length === 0) throw new Error('That entry has no file list to copy')
    clipboard.writeText(names.join('\n'))
    return { copied: true }
  })

  // --- Password Vault ----------------------------------------------------------
  //
  // Secrets live in one AES-GCM-encrypted file in userData, written by the
  // sidecar under an OS-protected key (Windows DPAPI). This process only
  // composes the user-visible flow: typed input arrives through the ND-owned
  // prompt window, the list returns metadata rows the launcher can render, and
  // every path that moves a secret out (`vault.get`, `vault.copy`) is marked
  // sensitive at the broker so an agent needs an explicit grant. Create and
  // edit are user-only actions because their input IS the prompt window.

  const vaultPath = join(app.getPath('userData'), 'nd-vault', 'vault.ndvault')
  const requireVault = (): CoreVault => {
    if (!coreVault) throw new Error('The nd-core sidecar is required for the password vault')
    return coreVault
  }
  const requireUserCaller = (context: { caller: string }): void => {
    if (context.caller === 'agent') throw new Error('Changing the vault on ND\u2019s behalf is a user action; ask the user to do it in ND')
  }
  const vaultField = (value: unknown, label: string, max: number): string => {
    if (typeof value !== 'string') throw new Error(`${label} must be text`)
    if (value.length > max) throw new Error(`${label} must be at most ${max} characters`)
    if (value.includes('\0')) throw new Error(`${label} must not contain NUL`)
    return value
  }
  const vaultTitle = (value: unknown): string => {
    const title = vaultField(value, 'Title', 200).trim()
    if (!title) throw new Error('Title is required')
    return title
  }
  const vaultEntryInput = (values: VaultPromptValues) => ({
    title: vaultTitle(values.title),
    username: vaultField(values.username, 'Username', 320),
    url: vaultField(values.url, 'Website', 2_048),
    notes: vaultField(values.notes, 'Notes', 10_000),
    secret: vaultField(values.secret, 'Secret', 8_192),
  })

  host.register('vault.list', async (input, context) => {
    requirePersonalContext(context)
    const vault = requireVault()
    const query = typeof input.query === 'string' ? input.query.slice(0, 200) : undefined
    const result = await vault.list(vaultPath, query)
    // A plain row array: the broker's toRows maps itemTitleKey/itemBodyKey.
    return result.entries.map((entry) => ({
      id: entry.id,
      title: entry.title,
      detail: [entry.username, entry.url].filter(Boolean).join(' · '),
      sortValues: { date: entry.updatedAt },
    }))
  })

  host.register('vault.get', async (input, context) => {
    requirePersonalContext(context)
    const vault = requireVault()
    const id = requiredText(input.id, 'Vault entry', 128)
    const entry = await vault.get(vaultPath, id)
    return {
      id: entry.id,
      title: entry.title,
      username: entry.username,
      url: entry.url,
      notes: entry.notes,
      secret: entry.secret,
      updatedAt: entry.updatedAt,
    }
  })

  host.register('vault.create', async (_input, context) => {
    requirePersonalContext(context)
    requireUserCaller(context)
    const vault = requireVault()
    const prompt = await promptVaultEntry(deps.window, { mode: 'create' })
    if (!prompt.submitted || !prompt.values) return { created: false }
    const entry = await vault.create(vaultPath, vaultEntryInput(prompt.values))
    return { created: true, id: entry.id, title: entry.title }
  })

  host.register('vault.update', async (input, context) => {
    requirePersonalContext(context)
    requireUserCaller(context)
    const vault = requireVault()
    const id = requiredText(input.id, 'Vault entry', 128)
    const current = await vault.get(vaultPath, id)
    const prompt = await promptVaultEntry(deps.window, {
      mode: 'edit',
      initial: {
        title: current.title,
        username: current.username,
        url: current.url,
        notes: current.notes,
        secret: current.secret,
      },
    })
    if (!prompt.submitted || !prompt.values) return { updated: false }
    const entry = await vault.update(vaultPath, id, vaultEntryInput(prompt.values))
    return { updated: true, id: entry.id, title: entry.title }
  })

  host.register('vault.delete', async (input, context) => {
    requirePersonalContext(context)
    const vault = requireVault()
    const id = requiredText(input.id, 'Vault entry', 128)
    return { deleted: await vault.delete(vaultPath, id) }
  })

  host.register('vault.copy', async (input, context) => {
    requirePersonalContext(context)
    const vault = requireVault()
    const id = requiredText(input.id, 'Vault entry', 128)
    const entry = await vault.get(vaultPath, id)
    if (!entry.secret) throw new Error('That entry has no secret to copy')
    // Prefer the sidecar write: it arms echo suppression, so a clipboard
    // watcher can mistake this for a user copy. The in-process fallback only
    // exists when the sidecar is gone entirely — and with it, any watcher.
    const text = entry.secret.slice(0, 256_000)
    if (coreClipboard) {
      try {
        await coreClipboard.writeText(text)
        return { copied: true }
      } catch {
        // Fall through to the in-process clipboard.
      }
    }
    clipboard.writeText(text)
    return { copied: true }
  })

  // --- 3D Tic-Tac-Toe ----------------------------------------------------------
  //
  // The game UI itself is the package's web view (sandboxed iframe); this side
  // only owns the durable scoreboard. Personal-only and non-sensitive: the
  // worst thing an agent could do here is inflate a win counter, and even that
  // still goes through the broker's grant path.

  const ticTacToeStats = new TicTacToeStatsStore(join(app.getPath('userData'), 'nd-tic-tac-toe', 'stats.json'))

  host.register('tictactoe.stats.get', async (_input, context) => {
    requirePersonalContext(context)
    return ticTacToeStats.get()
  })

  host.register('tictactoe.stats.record', async (input, context) => {
    requirePersonalContext(context)
    return ticTacToeStats.record(asTicTacToeOutcome(input.outcome))
  })

  host.register('tictactoe.stats.reset', async (_input, context) => {
    requirePersonalContext(context)
    return ticTacToeStats.reset()
  })

  // --- API Studio --------------------------------------------------------------
  //
  // The UI is a package web view with no network, so requests run through
  // nd-core's Rust executor. The workspace is encrypted through Electron
  // safeStorage when the OS keychain is available, and history is redacted
  // host-side before it lands on disk: the frame is not trusted to decide what
  // is safe to persist.

  const apiStudioRoot = join(app.getPath('userData'), 'nd-api-studio')
  const apiStudioCipher: ApiStudioCipher = {
    available: () => safeStorage.isEncryptionAvailable(),
    encrypt: (plain) => safeStorage.encryptString(plain).toString('base64'),
    decrypt: (encoded) => safeStorage.decryptString(Buffer.from(encoded, 'base64')),
  }
  const apiStudioWorkspace = new ApiStudioWorkspaceStore(join(apiStudioRoot, 'workspace.json'), apiStudioCipher)
  const apiStudioSpecs = new ApiStudioSpecStore(apiStudioRoot)
  const requireApiStudioHttp = (): CoreApiHttp => {
    if (!coreApiHttp) throw new Error('API Studio needs the ND runtime sidecar, which is unavailable')
    return coreApiHttp
  }
  const apiStudioSpecName = (value: unknown): string | undefined =>
    typeof value === 'string' && value.trim() ? value.trim().slice(0, 160) : undefined

  // The nd.webview/1 bridge drops messages over 262,144 characters, so both
  // directions of the workspace cross it in bounded chunks. The assembled
  // payload is still capped and validated by the store.
  const API_STUDIO_READ_CHUNK = 120_000
  const API_STUDIO_SAVE_CHUNK = 180_000
  const apiStudioSaveBuffer = new ApiStudioWorkspaceSaveBuffer()

  host.register('apistudio.workspace.get', async (input, context) => {
    requirePersonalContext(context)
    const snapshot = await apiStudioWorkspace.read()
    const serialized = JSON.stringify(snapshot.workspace)
    const offset = typeof input.offset === 'number' && Number.isFinite(input.offset)
      ? Math.max(0, Math.floor(input.offset))
      : 0
    if (offset > serialized.length) throw new Error('Workspace read offset is out of range')
    const end = Math.min(serialized.length, offset + API_STUDIO_READ_CHUNK)
    return {
      chunk: serialized.slice(offset, end),
      nextOffset: end,
      done: end >= serialized.length,
      encrypted: snapshot.encrypted,
      ...(snapshot.warning ? { warning: snapshot.warning } : {}),
    }
  })

  host.register('apistudio.workspace.save', async (input, context) => {
    requirePersonalContext(context)
    const saveId = requiredText(input.saveId, 'Save id', 64)
    if (!/^[A-Za-z0-9._-]{1,64}$/.test(saveId)) throw new Error('Save id must be a simple identifier')
    const chunk = typeof input.chunk === 'string' ? input.chunk : ''
    if (chunk.length > API_STUDIO_SAVE_CHUNK) throw new Error('Workspace save chunk is too large')
    const offset = typeof input.offset === 'number' && Number.isFinite(input.offset)
      ? Math.max(0, Math.floor(input.offset))
      : 0
    const assembled = apiStudioSaveBuffer.append(saveId, offset, chunk, input.final === true)
    if (!assembled.complete) return { accepted: true, received: assembled.received }
    let parsed: unknown
    try {
      parsed = JSON.parse(assembled.text ?? '')
    } catch {
      throw new Error('The API Studio workspace payload is not valid JSON')
    }
    return apiStudioWorkspace.write(parsed)
  })

  host.register('apistudio.spec.list', async (_input, context) => {
    requirePersonalContext(context)
    return { specs: await apiStudioSpecs.list() }
  })

  host.register('apistudio.spec.read', async (input, context) => {
    requirePersonalContext(context)
    const id = requiredText(input.id, 'Specification id', 64)
    const offset = typeof input.offset === 'number' && Number.isFinite(input.offset) ? input.offset : 0
    return apiStudioSpecs.readChunk(id, offset)
  })

  host.register('apistudio.spec.delete', async (input, context) => {
    requirePersonalContext(context)
    const id = requiredText(input.id, 'Specification id', 64)
    return { deleted: await apiStudioSpecs.delete(id) }
  })

  host.register('apistudio.spec.import', async (input, context) => {
    requirePersonalContext(context)
    const documentText = typeof input.document === 'string' ? input.document : ''
    const sourceUrl = typeof input.url === 'string' ? input.url.trim() : ''
    if (documentText && sourceUrl) throw new Error('Import a specification from text or a URL, not both')
    const specName = apiStudioSpecName(input.name)
    if (documentText) {
      if (documentText.length > 200_000) {
        throw new Error('Specifications larger than 200,000 characters must be imported from a URL')
      }
      return apiStudioSpecs.import({ text: documentText, ...(specName ? { name: specName } : {}) })
    }
    if (!sourceUrl) throw new Error('Paste a specification or enter a URL')
    const response = await requireApiStudioHttp().execute({
      url: sourceUrl,
      method: 'GET',
      headers: [{ name: 'accept', value: 'application/json, application/yaml, text/yaml, */*' }],
      timeoutMs: 30_000,
      maxResponseBytes: 4 * 1024 * 1024,
    })
    if (response.status >= 400) {
      throw new Error(`The specification URL returned ${response.status} ${response.statusText}`)
    }
    if (response.bodyEncoding !== 'utf8') throw new Error('The specification URL returned binary data')
    if (response.truncated) throw new Error('The specification is larger than 4 MB')
    const contentType = response.headers.find((header) => header.name.toLowerCase() === 'content-type')?.value
    return apiStudioSpecs.import({
      text: response.body,
      sourceUrl,
      ...(contentType ? { contentType } : {}),
      ...(specName ? { name: specName } : {}),
    })
  })

  host.register('apistudio.request.execute', async (input, context) => {
    requirePersonalContext(context)
    const request = sanitizeApiStudioRequest(input.request)
    const headers = request.headers
      .filter((header) => header.enabled && header.key.trim())
      .map((header) => ({ name: header.key.trim(), value: header.value }))
    return await requireApiStudioHttp().execute({
      url: request.url,
      method: request.method,
      headers,
      ...(request.body.mode !== 'none' && request.body.text ? { body: request.body.text } : {}),
      timeoutMs: 30_000,
      maxResponseBytes: 100_000,
    })
  })

  // --- Account Manager ---------------------------------------------------------
  //
  // Metadata only: service, email, mailbox/site links, and registration status.
  // Credentials stay in ND Vault, and verification codes are entered by the
  // user on the service's page; they never reach this store.

  const accountMgt = new AccountMgtStore(join(app.getPath('userData'), 'nd-account-mgt', 'accounts.json'))

  host.register('accountmgt.accounts.list', async (input, context) => {
    requirePersonalContext(context)
    return accountMgt.list(typeof input.query === 'string' ? input.query : undefined)
  })

  host.register('accountmgt.accounts.create', async (input, context) => {
    requirePersonalContext(context)
    return accountMgt.create(input)
  })

  host.register('accountmgt.accounts.update', async (input, context) => {
    requirePersonalContext(context)
    return accountMgt.update(input.id, input)
  })

  host.register('accountmgt.accounts.delete', async (input, context) => {
    requirePersonalContext(context)
    return { deleted: await accountMgt.delete(input.id) }
  })

  // --- ND Access --------------------------------------------------------------
  //
  // Sealed mailbox + TOTP access. Secrets are OS-encrypted in a dedicated
  // store that no generic vault/IPC surface can read; host methods return only
  // mail rows and codes. Agents are refused outright: this is user-only data.

  const accessStore = new AccessStore(join(app.getPath('userData'), 'nd-access', 'accounts.json'))

  const requireAccessUser = (context: NdHostCallContext): void => {
    requirePersonalContext(context)
    if (context.caller === 'agent') {
      throw new Error('ND Access is user-only. Agents and CLI cannot read mailbox or 2FA data.')
    }
  }
  const accessAccountId = (value: unknown): string => requiredText(value, 'ND Access account', 64)
  const accessMailLimit = (value: unknown): number => {
    if (typeof value !== 'number' || !Number.isFinite(value)) return 15
    return Math.max(1, Math.min(30, Math.round(value)))
  }

  host.register('access.accounts.list', async (_input, context) => {
    requireAccessUser(context)
    return accessStore.list()
  })

  host.register('access.accounts.create', async (input, context) => {
    requireAccessUser(context)
    return accessStore.create({
      email: requiredText(input.email, 'Mailbox email', 320),
      label: typeof input.label === 'string' ? input.label : '',
      appPassword: requiredText(input.appPassword, 'Gmail app password', 512),
      ...(typeof input.totpSecret === 'string' && input.totpSecret.trim() ? { totpSecret: input.totpSecret } : {}),
      ...(typeof input.imapHost === 'string' && input.imapHost.trim() ? { imapHost: input.imapHost } : {}),
      ...(typeof input.imapPort === 'number' ? { imapPort: input.imapPort } : {}),
    })
  })

  host.register('access.accounts.update', async (input, context) => {
    requireAccessUser(context)
    return accessStore.update(accessAccountId(input.id), {
      ...(typeof input.label === 'string' ? { label: input.label } : {}),
      ...(typeof input.appPassword === 'string' && input.appPassword.trim() ? { appPassword: input.appPassword } : {}),
      ...(typeof input.totpSecret === 'string' ? { totpSecret: input.totpSecret } : {}),
      ...(typeof input.imapHost === 'string' && input.imapHost.trim() ? { imapHost: input.imapHost } : {}),
      ...(typeof input.imapPort === 'number' ? { imapPort: input.imapPort } : {}),
    })
  })

  host.register('access.accounts.delete', async (input, context) => {
    requireAccessUser(context)
    return { deleted: await accessStore.remove(accessAccountId(input.id)) }
  })

  host.register('access.mail.inbox', async (input, context) => {
    requireAccessUser(context)
    const account = await accessStore.get(accessAccountId(input.id))
    const secrets = await accessStore.secrets(account.id)
    return fetchInbox({
      email: account.email,
      appPassword: secrets.appPassword,
      host: account.imapHost,
      port: account.imapPort,
    }, accessMailLimit(input.limit))
  })

  host.register('access.mail.message', async (input, context) => {
    requireAccessUser(context)
    if (typeof input.uid !== 'number' || !Number.isInteger(input.uid) || input.uid <= 0) {
      throw new Error('Mailbox message id is invalid')
    }
    const account = await accessStore.get(accessAccountId(input.id))
    const secrets = await accessStore.secrets(account.id)
    return fetchMessage({
      email: account.email,
      appPassword: secrets.appPassword,
      host: account.imapHost,
      port: account.imapPort,
    }, input.uid)
  })

  host.register('access.totp.code', async (input, context) => {
    requireAccessUser(context)
    const account = await accessStore.get(accessAccountId(input.id))
    const secrets = await accessStore.secrets(account.id)
    if (!secrets.totpSecret) throw new Error('No 2FA secret is saved for this account')
    return generateTotp(secrets.totpSecret)
  })

  // --- Wizard Chess 3D --------------------------------------------------------
  //
  // The game UI itself is the package's web view (sandboxed iframe); this side
  // only owns the durable scoreboard. Personal-only and non-sensitive.

  const wizardChessStats = new WizardChessStatsStore(join(app.getPath('userData'), 'nd-wizard-chess', 'stats.json'))

  host.register('wizardchess.stats.get', async (_input, context) => {
    requirePersonalContext(context)
    return wizardChessStats.get()
  })

  host.register('wizardchess.stats.record', async (input, context) => {
    requirePersonalContext(context)
    return wizardChessStats.record(asWizardChessOutcome(input.outcome))
  })

  host.register('wizardchess.stats.reset', async (_input, context) => {
    requirePersonalContext(context)
    return wizardChessStats.reset()
  })

  // --- OpenSpec Hub -----------------------------------------------------------
  //
  // Multi-project OpenSpec 2.0 dashboard. The UI is the package's web view;
  // this side ports the Hub's Fastify-free engine over pinned workspaces and
  // the vendored CLI inside the installed snapshot. Reads are scoped and
  // sanitized; writes need the openspec.write grant, the enableWrites setting,
  // and (for repository edits) a human-approved diff. Personal-only.

  const openspecHub = new OpenSpecHubService({
    workspaces: deps.workspaces ?? { list: async () => ({ version: 1 as const, items: [] }) },
    packages: deps.packages,
    ...(deps.router ? { router: deps.router } : {}),
    dataDir: join(app.getPath('userData'), 'openspec-hub'),
  })
  const openspecBundle = (settings: Record<string, unknown>) => openspecHub.bundleFor(settings)
  const requireOpenSpecWrites = (writesEnabled: boolean): void => {
    if (!writesEnabled) {
      throw new HttpError(403, 'writes-disabled', 'writes require the enableWrites package setting and the openspec.write permission')
    }
  }
  const requireAvailableSnapshot = (snapshot: { available: boolean; error?: string }): void => {
    if (!snapshot.available) throw new HttpError(503, 'project-unavailable', snapshot.error ?? 'project is unavailable')
  }
  const openspecProjectId = (input: Record<string, unknown>): string => {
    assertSafeId(input.projectId, 'project id')
    return input.projectId as string
  }

  host.register('openspec.health', async (_input, context) => {
    requirePersonalContext(context)
    return { ok: true, service: 'openspec-hub' }
  })

  host.register('openspec.projects.list', async (_input, context) => {
    requirePersonalContext(context)
    const { cache } = await openspecBundle(context.settings)
    return { projects: await cache.portfolio() }
  })

  host.register('openspec.roots.list', async (_input, context) => {
    requirePersonalContext(context)
    return { roots: openspecHub.roots.list() }
  })

  host.register('openspec.roots.add', async (input, context) => {
    requirePersonalContext(context)
    const root = openspecHub.roots.add(input.path, input.name)
    return { root }
  })

  host.register('openspec.roots.remove', async (input, context) => {
    requirePersonalContext(context)
    openspecHub.roots.remove(input.path)
    return { ok: true }
  })

  host.register('openspec.projects.pick', async (_input, context) => {
    requirePersonalContext(context)
    const picked = await dialog.showOpenDialog(deps.window, {
      title: 'Choose an OpenSpec project directory',
      properties: ['openDirectory'],
    })
    return { path: picked.canceled ? null : (picked.filePaths[0] ?? null) }
  })

  host.register('openspec.snapshot.get', async (input, context) => {
    requirePersonalContext(context)
    const projectId = openspecProjectId(input)
    const { cache } = await openspecBundle(context.settings)
    const snapshot = await cache.get(projectId)
    // The webview bridge caps messages at 262,144 chars; fail closed with an
    // actionable error instead of truncating a spec silently.
    if (JSON.stringify(snapshot).length > 250_000) {
      throw new HttpError(503, 'snapshot-too-large', 'This project snapshot exceeds the ND webview message cap; browse it with the standalone OpenSpec Hub server')
    }
    return snapshot
  })

  host.register('openspec.change.get', async (input, context) => {
    requirePersonalContext(context)
    const projectId = openspecProjectId(input)
    assertSafeId(input.changeId, 'change id')
    const { cache } = await openspecBundle(context.settings)
    return cache.changeDetail(projectId, input.changeId as string)
  })

  host.register('openspec.spec.get', async (input, context) => {
    requirePersonalContext(context)
    const projectId = openspecProjectId(input)
    assertSafeId(input.capability, 'capability id')
    const { cache } = await openspecBundle(context.settings)
    const snapshot = await cache.get(projectId)
    requireAvailableSnapshot(snapshot)
    const spec = snapshot.specs.find((s) => s.id === input.capability)
    if (!spec) throw new HttpError(404, 'unknown-spec', 'capability not found in this project')
    return spec
  })

  host.register('openspec.doc.get', async (input, context) => {
    requirePersonalContext(context)
    const projectId = openspecProjectId(input)
    if (typeof input.docId !== 'string' || !input.docId.trim()) {
      throw new HttpError(400, 'invalid-doc-id', 'docId must be a non-empty string')
    }
    const docId = input.docId
    const { cache, config } = await openspecBundle(context.settings)
    const project = findProject(config, projectId)
    const snapshot = await cache.get(projectId)
    requireAvailableSnapshot(snapshot)
    const relPath = docRelPath(docId)
    const meta = snapshot.docs.find((d) => d.id === docId)
    if (!meta) throw new HttpError(404, 'unknown-doc', 'document not present in this project')
    const markdown = readProjectFile(project.path, relPath)
    if (meta.kind === 'checklist') {
      const items = parseChecklist(markdown)
      return {
        meta,
        markdown,
        checklist: {
          pending: items.filter((i) => !i.done),
          resolved: items.filter((i) => i.done),
        },
      }
    }
    return { meta, markdown }
  })

  host.register('openspec.validation.get', async (input, context) => {
    requirePersonalContext(context)
    const projectId = openspecProjectId(input)
    const { cache } = await openspecBundle(context.settings)
    const snapshot = await cache.get(projectId)
    requireAvailableSnapshot(snapshot)
    return { validation: snapshot.validation, doctor: snapshot.doctor }
  })

  host.register('openspec.refresh', async (input, context) => {
    requirePersonalContext(context)
    const projectId = openspecProjectId(input)
    const { cache } = await openspecBundle(context.settings)
    const snapshot = await cache.refresh(projectId)
    return {
      ok: snapshot.available,
      id: snapshot.id,
      updatedAt: snapshot.updatedAt,
      totals: snapshot.totals,
      validationStatus: snapshot.validation.status,
      ...(snapshot.error !== undefined ? { error: snapshot.error } : {}),
    }
  })

  host.register('openspec.tickets.list', async (input, context) => {
    requirePersonalContext(context)
    const projectId = openspecProjectId(input)
    const { tickets, config } = await openspecBundle(context.settings)
    findProject(config, projectId)
    return { tickets: tickets.list(projectId) }
  })

  host.register('openspec.tickets.save', async (input, context) => {
    requirePersonalContext(context)
    const projectId = openspecProjectId(input)
    const { tickets, config, engine } = await openspecBundle(context.settings)
    requireOpenSpecWrites(engine.writesEnabled)
    findProject(config, projectId)
    const { projectId: _pid, ticketId, ...body } = input
    if (ticketId !== undefined) {
      assertSafeId(ticketId, 'ticket id')
      return { ticket: tickets.update(projectId, ticketId as string, body as TicketPatch) }
    }
    return { ticket: tickets.create(projectId, body as unknown as TicketInput) }
  })

  host.register('openspec.tickets.delete', async (input, context) => {
    requirePersonalContext(context)
    const projectId = openspecProjectId(input)
    assertSafeId(input.ticketId, 'ticket id')
    const { tickets, config, engine } = await openspecBundle(context.settings)
    requireOpenSpecWrites(engine.writesEnabled)
    findProject(config, projectId)
    tickets.delete(projectId, input.ticketId as string)
    return { ok: true }
  })

  host.register('openspec.assistant.status', async (_input, context) => {
    requirePersonalContext(context)
    const { engine } = await openspecBundle(context.settings)
    return {
      configured: engine.configured && (await openspecHub.routerConfigured()),
      writesEnabled: engine.writesEnabled,
    }
  })

  host.register('openspec.assistant.models', async (_input, context) => {
    requirePersonalContext(context)
    const { engine } = await openspecBundle(context.settings)
    return engine.models()
  })

  host.register('openspec.assistant.ask', async (input, context) => {
    requirePersonalContext(context)
    const { engine } = await openspecBundle(context.settings)
    const req: ChatRequest = { message: input.message as string }
    if (input.projectId !== undefined) {
      assertSafeId(input.projectId, 'project id')
      req.projectId = input.projectId as string
    }
    if (input.model !== undefined) {
      if (typeof input.model !== 'string') throw new HttpError(400, 'invalid-body', 'model must be a string')
      req.model = input.model
    }
    if (input.history !== undefined) {
      if (!Array.isArray(input.history) || input.history.length > 12) {
        throw new HttpError(400, 'invalid-body', 'history must be an array of at most 12 messages')
      }
      req.history = input.history as NonNullable<ChatRequest['history']>
    }
    return engine.ask(req)
  })

  host.register('openspec.assistant.poll', async (input, context) => {
    requirePersonalContext(context)
    assertSafeId(input.jobId, 'job id')
    const since = typeof input.since === 'number' && Number.isInteger(input.since) && input.since >= 0 ? input.since : 0
    const { engine } = await openspecBundle(context.settings)
    return engine.poll(input.jobId as string, since)
  })

  host.register('openspec.assistant.active.get', async (_input, context) => {
    requirePersonalContext(context)
    const { engine } = await openspecBundle(context.settings)
    return { projectId: engine.getActiveProject() }
  })

  host.register('openspec.assistant.active.set', async (input, context) => {
    requirePersonalContext(context)
    const raw = input.projectId
    if (raw !== null && raw !== undefined && typeof raw !== 'string') {
      throw new HttpError(400, 'invalid-body', 'projectId must be a string or null')
    }
    const { engine } = await openspecBundle(context.settings)
    return { projectId: engine.setActiveProject(raw === undefined ? null : (raw as string | null)) }
  })

  host.register('openspec.actions.list', async (_input, context) => {
    requirePersonalContext(context)
    const { engine } = await openspecBundle(context.settings)
    return { actions: engine.listActions() }
  })

  host.register('openspec.actions.approve', async (input, context) => {
    requirePersonalContext(context)
    assertSafeId(input.actionId, 'action id')
    const { engine } = await openspecBundle(context.settings)
    requireOpenSpecWrites(engine.writesEnabled)
    return { action: await engine.approve(input.actionId as string) }
  })

  host.register('openspec.actions.reject', async (input, context) => {
    requirePersonalContext(context)
    assertSafeId(input.actionId, 'action id')
    const { engine } = await openspecBundle(context.settings)
    return { action: engine.reject(input.actionId as string) }
  })

  // --- Mini ND Browser ----------------------------------------------------------
  //
  // The browser chrome is the package's web view (sandboxed iframe, no
  // network): it keep-alives as a persistent tab dashboard. The pages themselves
  // are REAL tabs of the ND built-in browser — the canonical WebContentsView
  // engine — created, activated, and closed through the platform; the store
  // remembers the session so sleeping tabs can resume after a restart.
  // Personal-only and non-sensitive: it is a list of already-public links.

  const miniBrowser = new MiniBrowserStore(
    join(app.getPath('userData'), 'nd-mini-browser', 'session.json'),
    legacyYouTubeQueuePath(app.getPath('userData')),
  )
  const requireBrowserPlatform = (): Pick<NonNullable<NdIpcDependencies['browserPlatform']>, 'createTab' | 'activateTab' | 'closeTab' | 'tabs'> => {
    if (!deps.browserPlatform) throw new Error('The multi-tab browser platform is unavailable in this runtime')
    return deps.browserPlatform
  }

  /** A chrome row: a live engine tab, or a remembered session tab that can resume. */
  interface LiveMiniTab {
    id: string
    url: string
    title: string
    active: boolean
    alive: boolean
    lastActiveAt: number
  }

  const asChromeRow = (descriptor: { id: string; url: string; title: string; active: boolean }): LiveMiniTab => ({
    id: descriptor.id,
    url: descriptor.url,
    title: miniTabTitle(descriptor.title, descriptor.url),
    active: descriptor.active,
    alive: true,
    lastActiveAt: Date.now(),
  })

  /**
   * The renderer presents a focused tab in the context that opened it, so the
   * owning context travels with the event instead of being re-derived from
   * whatever company or project happens to be active.
   */
  const asBrowserFocus = (tabId: string, url: string, context: NdHostCallContext): NdBrowserFocusEvent => ({
    url,
    tabId,
    context: asNdContext(context.context),
  })

  const sessionFor = async (): Promise<{ tabs: LiveMiniTab[]; links: MiniLink[] }> => {
    const live = await requireBrowserPlatform().tabs(BUILTIN_BROWSER_TARGET_ID)
    const rows = live
      .filter((tab) => tab.targetId === BUILTIN_BROWSER_TARGET_ID)
      .map((tab) => asChromeRow(tab))
    for (const entry of await miniBrowser.tabs()) {
      if (rows.some((row) => row.id === entry.id)) continue
      rows.push({ ...entry, active: false, alive: false })
    }
    return { tabs: rows, links: await miniBrowser.links() }
  }

  host.register('minibrowser.session.list', async (_input, context) => {
    requirePersonalContext(context)
    return sessionFor()
  })

  host.register('minibrowser.link.list', async (_input, context) => {
    requirePersonalContext(context)
    return miniBrowser.links()
  })

  host.register('minibrowser.tab.open', async (input, context) => {
    requirePersonalContext(context)
    const href = browserTabUrl(requiredText(input.url, 'Address', 2_048))
    if (!href) throw new Error('Type an http(s) address to open')
    const created = await requireBrowserPlatform().createTab(BUILTIN_BROWSER_TARGET_ID, 'about:blank')
    // Start navigation in the new tab with a bounded settle window: a slow or
    // offline external site must not block the chrome from hiding and surfacing
    // the real browser pane where the page loads.
    let settleTimer: ReturnType<typeof setTimeout> | undefined
    try {
      await Promise.race([
        deps.browser.navigate(href, created.id).catch(() => undefined),
        new Promise<void>((resolve) => {
          settleTimer = setTimeout(resolve, 3_000)
          settleTimer.unref?.()
        }),
      ])
    } finally {
      if (settleTimer) clearTimeout(settleTimer)
    }
    const liveTabs = await requireBrowserPlatform().tabs(BUILTIN_BROWSER_TARGET_ID)
    const live = liveTabs.find((entry) => entry.id === created.id) ?? { ...created, url: href }
    const effectiveTab = live.url && live.url !== 'about:blank' ? live : { ...live, url: href }
    await miniBrowser.rememberTab(effectiveTab.id, effectiveTab.url, effectiveTab.title)
    // The chrome auto-hides and the app surfaces the ND browser pane so the
    // site is visible right away, not behind a dashboard.
    if (!deps.window.isDestroyed() && !deps.window.webContents.isDestroyed()) {
      deps.window.webContents.send(ND_EXTENSIONS_IPC.browserFocusEvent, asBrowserFocus(effectiveTab.id, effectiveTab.url, context))
    }
    return { tab: asChromeRow(effectiveTab), session: await sessionFor() }
  })

  host.register('minibrowser.tab.activate', async (input, context) => {
    requirePersonalContext(context)
    const id = asMiniEntryId(input.id)
    const activated = await requireBrowserPlatform().activateTab(BUILTIN_BROWSER_TARGET_ID, id)
    await miniBrowser.touchTab(id)
    if (!deps.window.isDestroyed() && !deps.window.webContents.isDestroyed()) {
      deps.window.webContents.send(ND_EXTENSIONS_IPC.browserFocusEvent, asBrowserFocus(id, activated.url, context))
    }
    return { session: await sessionFor() }
  })

  host.register('minibrowser.tab.close', async (input, context) => {
    requirePersonalContext(context)
    const id = asMiniEntryId(input.id)
    try {
      await requireBrowserPlatform().closeTab(BUILTIN_BROWSER_TARGET_ID, id)
    } catch {
      // A remembered-only (sleeping) tab has no engine tab to close.
    }
    await miniBrowser.forgetTab(id)
    return { session: await sessionFor() }
  })

  host.register('minibrowser.link.save', async (input, context) => {
    requirePersonalContext(context)
    const href = requiredText(input.url, 'Link', 2_048)
    return { links: await miniBrowser.saveLink(href, typeof input.title === 'string' ? input.title : href), session: await sessionFor() }
  })

  host.register('minibrowser.link.remove', async (input, context) => {
    requirePersonalContext(context)
    return { links: await miniBrowser.removeLink(asMiniEntryId(input.id)), session: await sessionFor() }
  })

  // --- ND Pay Guard -------------------------------------------------------------
  //
  // Personal-only manual subscription tracker with local-first persistent storage,
  // leap/month-end aware date math, and real Electron OS reminder alerts.
  // Zero network, zero bank credentials, zero third-party dependencies.

  const payGuardStore = new PayGuardStore(join(app.getPath('userData'), 'nd-pay-guard', 'subscriptions.json'))
  const payGuardScheduler = new PayGuardScheduler({
    store: payGuardStore,
    state: deps.state,
    packages: deps.packages,
  })
  refreshPayGuardScheduler = () => {
    payGuardScheduler.sync().catch((error) => {
      console.warn('[nd-pay-guard] Failed to sync scheduler:', error)
    })
  }

  host.register('payguard.subscriptions.list', async (_input, context) => {
    requirePersonalContext(context)
    const subscriptions = await payGuardStore.list()
    const upcoming = await payGuardStore.upcoming()
    const summary = await payGuardStore.summary()
    return { subscriptions, upcoming, summary }
  })

  host.register('payguard.subscriptions.create', async (input, context) => {
    requirePersonalContext(context)
    const created = await payGuardStore.create(input)
    void payGuardScheduler.checkAndNotify().catch(() => undefined)
    return created
  })

  host.register('payguard.subscriptions.update', async (input, context) => {
    requirePersonalContext(context)
    const id = typeof input?.id === 'string' ? input.id : ''
    const updated = await payGuardStore.update(id, input)
    void payGuardScheduler.checkAndNotify().catch(() => undefined)
    return updated
  })

  host.register('payguard.subscriptions.delete', async (input, context) => {
    requirePersonalContext(context)
    const id = typeof input?.id === 'string' ? input.id : ''
    const deleted = await payGuardStore.delete(id)
    return { ok: deleted, id }
  })

  host.register('payguard.subscriptions.markPaid', async (input, context) => {
    requirePersonalContext(context)
    const id = typeof input?.id === 'string' ? input.id : ''
    const paidDate = typeof input?.paidDate === 'string' ? input.paidDate : undefined
    const updated = await payGuardStore.markPaid(id, paidDate)
    void payGuardScheduler.checkAndNotify().catch(() => undefined)
    return updated
  })

  host.register('payguard.subscriptions.upcoming', async (input, context) => {
    requirePersonalContext(context)
    const daysAhead = typeof input?.daysAhead === 'number' ? input.daysAhead : 30
    return payGuardStore.upcoming(daysAhead)
  })

  host.register('payguard.notifications.test', async (_input, context) => {
    requirePersonalContext(context)
    return await payGuardScheduler.sendTestNotification()
  })

  // --- ND Disk Cleaner ----------------------------------------------------------
  //
  // The heavy work is the sidecar's: `disk.scan` walks and prunes in nd-core
  // with live progress events, and this process keeps only the job records.
  // Volumes, trash, and reveal are thin trusted adapters over Electron/Node
  // primitives — Personal-only, with the same native confirm dialog Quit
  // Processes uses for its destructive action. The path for trash/reveal is
  // normalized here; nothing from the web view ever reaches the OS unvalidated.

  const diskScans = deps.coreDisk ? new DiskScanService(deps.coreDisk) : null
  const requireDiskScans = (): DiskScanService => {
    if (!diskScans) throw new Error('The nd-core sidecar is required for disk scans')
    return diskScans
  }

  host.register('disk.volumes.list', async (_input, context) => {
    requirePersonalContext(context)
    return { volumes: await listDiskVolumes(nodeDiskVolumeSources()) }
  })

  host.register('disk.scan.start', async (input, context) => {
    requirePersonalContext(context)
    return requireDiskScans().start(requiredText(input.root ?? input.path, 'Scan folder', 4096))
  })

  host.register('disk.scan.status', async (input, context) => {
    requirePersonalContext(context)
    const job = requireDiskScans().status(requiredText(input.scanId ?? input.id, 'Scan', 160))
    if (!job) throw new Error('That scan no longer exists')
    return job
  })

  host.register('disk.scan.cancel', async (input, context) => {
    requirePersonalContext(context)
    return requireDiskScans().cancel(requiredText(input.scanId ?? input.id, 'Scan', 160))
  })

  const normalizeHostFilePath = (raw: string): string => {
    let cleaned = raw
    if (process.platform === 'win32') {
      if (/^\\\\\?\\UNC\\/i.test(cleaned)) cleaned = `\\\\${cleaned.slice(8)}`
      else if (/^\\\\\?\\[A-Za-z]:[\\/]/.test(cleaned)) cleaned = cleaned.slice(4)
    }
    return resolve(cleaned)
  }

  host.register('disk.trash.move', async (input, context) => {
    requirePersonalContext(context)
    const path = normalizeHostFilePath(requiredText(input.path, 'Item', 4096))
    const stat = await fs.stat(path).catch(() => null)
    if (!stat) throw new Error('That item no longer exists')
    if (dirname(path) === path) throw new Error('Refusing to move a filesystem root to the trash')
    if (path === resolve(app.getPath('home'))) throw new Error('Refusing to move your home folder to the trash')
    const result = await dialog.showMessageBox(deps.window, {
      type: 'warning',
      title: 'Move to trash?',
      message: `Move ${basename(path)} to the trash?`,
      detail: `${path}\n\nIt can be restored from the system trash.`,
      buttons: ['Cancel', 'Move to Trash'],
      defaultId: 0,
      cancelId: 0,
      noLink: true,
    })
    if (result.response !== 1) return { trashed: false, path }
    await shell.trashItem(path)
    return { trashed: true, path }
  })

  host.register('disk.reveal', async (input, context) => {
    requirePersonalContext(context)
    const path = normalizeHostFilePath(requiredText(input.path, 'Item', 4096))
    await fs.access(path)
    const { method } = await revealInFolder(path)
    return { revealed: true, method, path }
  })

  host.register('browser.openUrl', async (input) => {
    const url = typeof input.url === 'string' && input.url.trim() ? httpUrl(input.url) : 'https://www.google.com'
    await deps.browser.navigate(url)
    return { url, surface: 'browser' }
  })

  host.register('browser.search', async (input, context) => {
    const query = requiredText(input.query, 'Search query', 512)
    const prefix = typeof context.settings.searchPrefix === 'string' ? context.settings.searchPrefix : 'https://www.google.com/search?q='
    const base = httpUrl(prefix.endsWith('=') || prefix.endsWith('/') ? prefix : `${prefix}${prefix.includes('?') ? '&q=' : '?q='}`)
    const url = `${base}${encodeURIComponent(query)}`
    await deps.browser.navigate(url)
    return { url, surface: 'browser' }
  })

  host.register('browser.openExternal', async (input) => {
    const url = httpUrl(requiredText(input.url, 'URL', 8_192))
    await shell.openExternal(url)
    return { url, surface: 'external' }
  })

  // --- YouTube downloader -----------------------------------------------------
  //
  // The package view is sandboxed and has no network or Node. These hosts are
  // the only way to read the active tab, acquire the pinned tools, start one
  // download, or reveal its verified output. The service re-validates every
  // input; these closures only narrow the bridge to Personal and enforce that
  // status/cancel/reveal are user gestures.

  const requireMediaDownload = (): MediaDownloadService => {
    if (!mediaDownload) throw new Error('Media downloads are not available in this build')
    return mediaDownload
  }
  const requireUserMediaAction = (context: { caller: string }): void => {
    if (context.caller === 'agent') {
      throw new Error('Managing a media download is a user action; ask the user to do it in ND')
    }
  }

  host.register('media.download.current', async (_input, context) => {
    requirePersonalContext(context)
    if (!deps.browserPlatform) return null
    try {
      const selection = deps.browserPlatform.selection?.()
      const preferredTargetId = selection && selection.mode !== 'auto' ? selection.targetId : undefined
      const tabs = await deps.browserPlatform.tabs()
      return activeYouTubePage(tabs, preferredTargetId)
    } catch {
      return null
    }
  })

  host.register('media.download.status', async (_input, context) => {
    requirePersonalContext(context)
    requireUserMediaAction(context)
    return requireMediaDownload().status(context.extensionId)
  })

  host.register('media.download.prepare', async (_input, context) => {
    requirePersonalContext(context)
    return requireMediaDownload().prepare(context.extensionId)
  })

  host.register('media.download.start', async (input, context) => {
    requirePersonalContext(context)
    const mode = input.mode === 'video' || input.mode === 'audio' ? input.mode : null
    if (!mode) throw new Error('Choose video or audio')
    const url = requiredText(input.url, 'Video URL', 2_048)
    const title = typeof input.title === 'string' && input.title.trim()
      ? input.title.trim().slice(0, 300)
      : undefined
    return requireMediaDownload().start(context.extensionId, {
      url,
      mode,
      ...(title ? { title } : {}),
    })
  })

  host.register('media.download.cancel', async (input, context) => {
    requirePersonalContext(context)
    requireUserMediaAction(context)
    const id = requiredText(input.id, 'Download', 160)
    return { canceled: requireMediaDownload().cancel(context.extensionId, id) }
  })

  host.register('media.download.reveal', async (input, context) => {
    requirePersonalContext(context)
    requireUserMediaAction(context)
    const id = requiredText(input.id, 'Download', 160)
    await requireMediaDownload().reveal(context.extensionId, id)
    return { revealed: true }
  })

  host.register('os.openTarget', async (input) => {
    const kind = input.kind === 'app' ? 'app' : input.kind === 'folder' ? 'folder' : 'file'
    const filters = kind === 'app' && process.platform === 'win32'
      ? [{ name: 'Applications', extensions: ['exe', 'lnk', 'bat', 'cmd'] }]
      : undefined
    const result = await dialog.showOpenDialog(deps.window, {
      title: kind === 'app' ? 'Choose an application' : kind === 'folder' ? 'Choose a folder' : 'Choose a file',
      properties: kind === 'folder' ? ['openDirectory'] : ['openFile'],
      ...(filters ? { filters } : {}),
    })
    if (result.canceled || result.filePaths.length === 0 || result.filePaths.length > MAX_OPEN_TARGETS) return { opened: false }
    const target = result.filePaths[0]!
    const error = await shell.openPath(target)
    if (error) throw new Error(error)
    return { opened: true, path: target }
  })

  host.register('os.wallpaper.chooseAndSet', async () => {
    // The extension never supplies a filesystem path. ND owns the native picker
    // and passes the selected image directly to a fixed OS adapter.
    const result = await dialog.showOpenDialog(deps.window, {
      title: 'Choose desktop wallpaper',
      properties: ['openFile'],
      filters: [
        { name: 'Images', extensions: ['png', 'jpg', 'jpeg', 'bmp', 'webp'] },
      ],
    })
    if (result.canceled || result.filePaths.length !== 1) return { changed: false }
    const target = result.filePaths[0]!
    await setDesktopWallpaper(target, process.platform, applyWallpaper)
    return { changed: true, path: target, platform: process.platform }
  })

  host.register('os.wallpaper.applySelected', async (input, context) => {
    const filename = requiredText(input.id ?? input.filename ?? input.path, 'Wallpaper file', 4096)
    const folder = normalizeWallpaperPath(typeof input?.folder === 'string' ? input.folder : undefined)
      || normalizeWallpaperPath(typeof context.settings?.folder === 'string' ? context.settings.folder : undefined)
      || undefined
    const result = await applyWallpaperFromFolder(folder, filename, undefined, applyWallpaper)
    return { changed: result.changed, name: result.name, path: result.path }
  })

  host.register('os.wallpaper.preview', async (input, context) => {
    const filename = requiredText(input.id ?? input.filename ?? input.path, 'Wallpaper file', 4096)
    const folder = normalizeWallpaperPath(typeof input?.folder === 'string' ? input.folder : undefined)
      || normalizeWallpaperPath(typeof context.settings?.folder === 'string' ? context.settings.folder : undefined)
      || undefined
    const targetPath = await resolveWallpaperTarget(filename, folder)
    const safeName = basename(targetPath)
    const fileStat = await fs.stat(targetPath)
    const source: WallpaperEntry = {
      filename: safeName,
      path: targetPath,
      size: fileStat.size,
      modifiedAt: fileStat.mtimeMs,
    }
    // The previewed file may live outside the library folder, so its own
    // directory is the confinement root for this read.
    const root = dirname(targetPath)
    const [preview] = await readThumbnails(root, [source], PREVIEW_WIDTH)
    const [thumbnail] = await readThumbnails(root, [source], GRID_THUMBNAIL_WIDTH)
    if (!preview) throw new Error('Could not read image file')
    return {
      id: safeName,
      filename: safeName,
      path: targetPath,
      dataUrl: preview.dataUrl,
      thumbnail: thumbnail?.dataUrl ?? preview.dataUrl,
      width: preview.sourceWidth,
      height: preview.sourceHeight,
      size: fileStat.size,
      modifiedAt: fileStat.mtimeMs,
    }
  })

  /**
   * Library metadata only. Thumbnails are deliberately not part of this
   * response: they are fetched per visible row through
   * `os.wallpaper.thumbnails`, because eagerly decoding the first 60 images here
   * blocked the main process for seconds on a 4K library.
   */
  host.register('os.wallpaper.status', async (input, context) => {
    const inputFolder = normalizeWallpaperPath(typeof input?.folder === 'string' ? input.folder : undefined)
    const settingFolder = normalizeWallpaperPath(typeof context.settings?.folder === 'string' ? context.settings.folder : undefined)
      || readLinkedFolders(context.settings)[0]
      || undefined
    const folder = inputFolder || settingFolder || undefined
    const items = await listWallpapersInFolder(folder)
    const active = getActiveWallpaperState()
    return items.map((item) => {
      const isActive = active.path === item.path || (active.path !== null && active.path.endsWith(item.filename))
      return {
        id: item.filename,
        title: item.filename,
        detail: `${Math.round(item.size / 1024)} KB · ${item.path}`,
        status: isActive ? 'Active' : undefined,
        path: item.path,
        size: item.size,
        modifiedAt: item.modifiedAt,
        sortValues: { size: item.size, date: item.modifiedAt },
      }
    })
  })

  host.register('os.wallpaper.thumbnails', async (input, context) => {
    const ids = readThumbnailIds(input?.ids)
    if (ids.length === 0) return { thumbnails: [] }
    const inputFolder = normalizeWallpaperPath(typeof input?.folder === 'string' ? input.folder : undefined)
    const settingFolder = normalizeWallpaperPath(typeof context.settings?.folder === 'string' ? context.settings.folder : undefined)
      || readLinkedFolders(context.settings)[0]
      || undefined
    const folder = inputFolder || settingFolder || undefined
    const root = await resolveWallpaperFolder(folder)
    const items = await listWallpapersInFolder(folder)
    const byId = new Map(items.map((item) => [item.filename, item]))
    const wanted: WallpaperEntry[] = []
    for (const id of ids) {
      const item = byId.get(id)
      if (item) wanted.push(item)
    }
    const thumbnails = await readThumbnails(root, wanted, GRID_THUMBNAIL_WIDTH)
    return {
      thumbnails: thumbnails.map((thumbnail) => ({
        id: basename(thumbnail.path),
        path: thumbnail.path,
        dataUrl: thumbnail.dataUrl,
        width: thumbnail.width,
        height: thumbnail.height,
      })),
    }
  })

  host.register('process.list', async () => processes.list())

  const quitProcess = async (input: Record<string, unknown>, force: boolean): Promise<{ quit: boolean }> => {
    const id = requiredText(input.id, 'Process selection', 160)
    const selected = await processes.resolve(id)
    const result = await dialog.showMessageBox(deps.window, {
      type: 'warning',
      title: force ? 'Force quit process?' : 'Quit process?',
      message: `${force ? 'Force quit' : 'Quit'} ${selected.name} (PID ${selected.pid})?`,
      detail: force
        ? 'The process will stop immediately and may lose unsaved work.'
        : 'The process will be asked to stop. Unsaved work may be lost.',
      buttons: ['Cancel', force ? 'Force quit' : 'Quit'],
      defaultId: 0,
      cancelId: 0,
      noLink: true,
    })
    if (result.response !== 1) return { quit: false }
    await processes.quit(id, force)
    return { quit: true }
  }
  host.register('process.quit', async (input) => quitProcess(input, false))
  host.register('process.forceQuit', async (input) => quitProcess(input, true))

  // --- ND Computer Use ---------------------------------------------------------
  //
  // Read-only by construction: enumeration, UIA, and capture run in nd-core,
  // and these handlers expose no input, activation, or launch path. Window
  // titles are stripped for agent callers; the screenshot/tree read is marked
  // sensitive so agent callers always need an explicit grant.

  const requireComputerUse = (): ComputerUseService => {
    if (!computerUse) throw new Error('The nd-core sidecar is required for Computer Use reads')
    return computerUse
  }
  host.register('computer.apps.list', async (_input, context) => {
    requirePersonalContext(context)
    return await requireComputerUse().listApps({
      extensionId: context.extensionId,
      contextKey: contextKey(context.context),
      caller: context.caller,
    })
  })
  host.register('computer.app.state', async (input, context) => {
    requirePersonalContext(context)
    return await requireComputerUse().appState(input, {
      extensionId: context.extensionId,
      contextKey: contextKey(context.context),
      caller: context.caller,
    })
  })

  host.register('chat.ask', async (input, context) => {
    if (context.caller === 'agent') throw new Error('Starting a chat on ND’s behalf is a user action; ask the user to open ND Home')
    const text = requiredText(input.text, 'Chat prompt', 20_000)
    return { text, contextKey: contextKey(context.context) }
  })

  host.register('workflow.list', async (_input, context) => {
    const view = await workflowView(deps, context.context)
    return view
  })

  host.register('workflow.refresh', async (_input, context) => {
    if (context.context.kind !== 'project') throw new Error('Repository tasks require a project context')
    await deps.workflow.refresh(context.context.companyId, context.context.projectId)
    return workflowView(deps, context.context)
  })

  // ── ND Emulator Host Handlers ──
  host.register('emulator.devices.list', async (_input, context) => {
    requirePersonalContext(context)
    const settings = context.settings as Record<string, unknown> | undefined
    const adbPath = typeof settings?.adbPath === 'string' ? settings.adbPath : undefined
    return emulator.listDevices(adbPath)
  })

  host.register('emulator.devices.connect', async (input, context) => {
    requirePersonalContext(context)
    const address = requiredText(input.address, 'Device address (e.g. 192.168.1.100:5555)', 256)
    const settings = context.settings as Record<string, unknown> | undefined
    const adbPath = typeof settings?.adbPath === 'string' ? settings.adbPath : undefined
    return emulator.connectDevice(address, adbPath)
  })

  host.register('emulator.adb.exec', async (input, context) => {
    requirePersonalContext(context)
    const command = requiredText(input.command, 'ADB command', 4096)
    const serial = typeof input.serial === 'string' && input.serial.trim() ? input.serial.trim() : undefined
    const settings = context.settings as Record<string, unknown> | undefined
    const adbPath = typeof settings?.adbPath === 'string' ? settings.adbPath : undefined
    return emulator.execAdb(command, serial, adbPath)
  })

  host.register('emulator.screenshot.capture', async (input, context) => {
    requirePersonalContext(context)
    const serial = typeof input.serial === 'string' && input.serial.trim() ? input.serial.trim() : undefined
    const settings = context.settings as Record<string, unknown> | undefined
    const adbPath = typeof settings?.adbPath === 'string' ? settings.adbPath : undefined
    return emulator.captureScreenshot(serial, adbPath)
  })

  host.register('emulator.apk.install', async (input, context) => {
    requirePersonalContext(context)
    const apkPath = requiredText(input.apkPath, 'APK file path', 2048)
    const serial = typeof input.serial === 'string' && input.serial.trim() ? input.serial.trim() : undefined
    if (!serial) throw new Error('A target device serial is required to install an APK')
    const settings = context.settings as Record<string, unknown> | undefined
    const adbPath = typeof settings?.adbPath === 'string' ? settings.adbPath : undefined
    return emulator.installApk(serial, apkPath, adbPath)
  })

  host.register('emulator.scrcpy.start', async (input, context) => {
    requirePersonalContext(context)
    const serial = requiredText(input.serial, 'Device serial for scrcpy', 256)
    const settings = context.settings as Record<string, unknown> | undefined
    const scrcpyPath = typeof settings?.scrcpyPath === 'string' ? settings.scrcpyPath : undefined
    const adbPath = typeof settings?.adbPath === 'string' ? settings.adbPath : undefined
    const bitrate = typeof input.bitrate === 'number' ? input.bitrate : typeof settings?.defaultBitrate === 'number' ? settings.defaultBitrate : 8
    const maxFps = typeof input.maxFps === 'number' ? input.maxFps : typeof settings?.defaultMaxFps === 'number' ? settings.defaultMaxFps : 60
    const codec = typeof input.codec === 'string' ? input.codec : undefined
    const audio = typeof input.audio === 'boolean' ? input.audio : undefined
    const maxResolution = typeof input.maxResolution === 'number' ? input.maxResolution : undefined
    const mode = input.mode === 'embedded' ? 'embedded' : 'external'

    let devices = await emulator.listDevices(adbPath)
    let target = devices.devices.find((device) => device.serial === serial)
    if (!target || target.type !== 'device') {
      await new Promise((resolve) => setTimeout(resolve, 500))
      devices = await emulator.listDevices(adbPath)
      target = devices.devices.find((device) => device.serial === serial)
    }
    if (!target || target.type !== 'device') {
      return {
        started: false,
        mode,
        error: target
          ? `Device ${serial} is ${target.type}. Reconnect USB debugging and try again.`
          : `Device ${serial} is not connected. Reconnect USB debugging and try again.`,
      }
    }

    if (mode === 'external') {
      const result = await emulator.startScrcpy({ serial, bitrate, maxFps, codec, audio, maxResolution, scrcpyPath })
      return { ...result, mode }
    }

    const device = await emulator.deviceSize(serial, adbPath)
    const result = await emulator.startScrcpy({
      serial,
      bitrate,
      maxFps,
      codec,
      audio,
      maxResolution,
      scrcpyPath,
      embedded: true,
    })
    if (!result.started) return { ...result, mode }
    const model = typeof input.model === 'string' ? input.model : ''
    const token = emulatorMirror.createSession({
      serial,
      model,
      baselineIds: new Set(),
      titleHints: ['ND Emulator', serial],
      deviceWidth: device.width,
      deviceHeight: device.height,
      paused: true,
      onIdle: () => {
        void emulator.stopScrcpy(serial)
      },
    })
    const windowSourceId = await emulatorMirror.resolveWindowSourceId(serial, model)
    return { ...result, mode, streamUrl: emulatorMirror.streamUrl(token), windowSourceId, device }
  })

  host.register('emulator.scrcpy.stop', async (input, context) => {
    requirePersonalContext(context)
    const serial = typeof input.serial === 'string' && input.serial.trim() ? input.serial.trim() : undefined
    if (serial) emulatorMirror.stopBySerial(serial)
    return emulator.stopScrcpy(serial)
  })

  host.register('emulator.mirror.resume', async (input, context) => {
    requirePersonalContext(context)
    const serial = requiredText(input.serial, 'Device serial', 256)
    const size = emulatorMirror.sessionSize(serial)
    if (!size) {
      return { resumed: false, error: `No embedded mirror session exists for ${serial}. Start the embedded mirror first.` }
    }
    emulatorMirror.resumeBySerial(serial)
    const token = emulatorMirror.tokenForSerial(serial)
    if (!token) return { resumed: false, error: 'Embedded mirror session is unavailable.' }
    return { resumed: true, streamUrl: emulatorMirror.streamUrl(token) }
  })

  host.register('emulator.logcat.read', async (input, context) => {
    requirePersonalContext(context)
    const serial = typeof input.serial === 'string' && input.serial.trim() ? input.serial.trim() : undefined
    const lines = typeof input.lines === 'number' ? input.lines : 100
    const settings = context.settings as Record<string, unknown> | undefined
    const adbPath = typeof settings?.adbPath === 'string' ? settings.adbPath : undefined
    return emulator.readLogcat(serial, lines, adbPath)
  })

  host.register('emulator.input.tap', async (input, context) => {
    requirePersonalContext(context)
    const serial = requiredText(input.serial, 'Device serial', 256)
    const x = unitNumber(input.x, 'Tap X')
    const y = unitNumber(input.y, 'Tap Y')
    const settings = context.settings as Record<string, unknown> | undefined
    const adbPath = typeof settings?.adbPath === 'string' ? settings.adbPath : undefined
    const size = emulatorMirror.sessionSize(serial) ?? (await emulator.deviceSize(serial, adbPath))
    return emulator.tap(serial, x * size.width, y * size.height, adbPath)
  })

  host.register('emulator.input.swipe', async (input, context) => {
    requirePersonalContext(context)
    const serial = requiredText(input.serial, 'Device serial', 256)
    const x1 = unitNumber(input.x1, 'Swipe start X')
    const y1 = unitNumber(input.y1, 'Swipe start Y')
    const x2 = unitNumber(input.x2, 'Swipe end X')
    const y2 = unitNumber(input.y2, 'Swipe end Y')
    const duration = typeof input.duration === 'number' && Number.isFinite(input.duration)
      ? Math.min(2000, Math.max(50, Math.round(input.duration)))
      : 300
    const settings = context.settings as Record<string, unknown> | undefined
    const adbPath = typeof settings?.adbPath === 'string' ? settings.adbPath : undefined
    const size = emulatorMirror.sessionSize(serial) ?? (await emulator.deviceSize(serial, adbPath))
    return emulator.swipe(
      serial,
      x1 * size.width,
      y1 * size.height,
      x2 * size.width,
      y2 * size.height,
      duration,
      adbPath,
    )
  })

  // --- OS Toolkit -------------------------------------------------------------
  //
  // Windows has no user-facing custom day/night theme schedule, and PowerToys
  // Light Switch cannot be driven into having one: its CLI reuses times already
  // saved in PowerToys Settings and exits 3 unless Light Switch is enabled. So ND
  // owns the schedule and only the apply step is delegated, either to the nd-core
  // sidecar writing the HKCU `Personalize` DWORDs or to Light Switch's own CLI.
  //
  // Deliberately not a built-in: it runs a timer that can change the whole
  // desktop, so both installation and activation have to be explicit.

  const osToolkitScheduler = new OsToolkitScheduler({
    state: deps.state,
    packages: deps.packages,
    ...(deps.coreOsTheme ? { core: deps.coreOsTheme } : {}),
    onLog: (line) => console.warn(line),
  })
  refreshOsToolkitScheduler = () => {
    osToolkitScheduler.sync().catch((error) => {
      console.warn('[os-toolkit] Failed to sync the theme scheduler:', error)
    })
  }

  /**
   * Two reconcile triggers that cost no polling. `nativeTheme` already has a
   * subscriber inside ThemeService; a second listener is a free push whenever the
   * OS theme drifts from any source, including PowerToys. `powerMonitor` covers a
   * boundary crossed while the machine was asleep. Neither can loop: reconcile
   * only applies when the desired theme differs from the one ND last applied.
   */
  let osToolkitDriftTimer: NodeJS.Timeout | null = null
  const onOsToolkitDrift = (): void => {
    // Debounced, because Windows fires several `updated` events per transition.
    if (osToolkitDriftTimer) clearTimeout(osToolkitDriftTimer)
    osToolkitDriftTimer = setTimeout(() => {
      osToolkitDriftTimer = null
      refreshOsToolkitScheduler?.()
    }, 500)
    osToolkitDriftTimer.unref?.()
  }
  nativeTheme.on('updated', onOsToolkitDrift)
  powerMonitor.on('resume', onOsToolkitDrift)

  const osToolkitSettings = async (): Promise<OsToolkitSettings> =>
    resolveOsToolkitSettings(await deps.state.settingsFor(OS_TOOLKIT_ID, { kind: 'personal' }))

  const osToolkitBackendDeps = () => ({
    ...(deps.coreOsTheme ? { core: deps.coreOsTheme } : {}),
    onLog: (line: string) => console.warn(line),
  })

  const osToolkitStatus = async (): Promise<Record<string, unknown>> => {
    const settings = await osToolkitSettings()
    // `resolveBackend` already probes Light Switch, so status costs one spawn
    // rather than two.
    const backend = await resolveBackend(settings.backend, osToolkitBackendDeps())
    const native: OsThemeState = deps.coreOsTheme
      ? await deps.coreOsTheme.state()
      : { available: false, reason: 'The nd-core sidecar is not available, so the Windows theme cannot be read.', platform: process.platform }
    const now = new Date()
    return {
      settings,
      native,
      backend: { backend: backend.backend, reason: backend.reason, nativeAvailable: backend.nativeAvailable },
      lightSwitch: backend.lightSwitch,
      desired: desiredTheme(settings, now),
      next: nextChange(settings, now),
      schedulerRunning: osToolkitScheduler.isRunning,
      now: `${String(now.getHours()).padStart(2, '0')}:${String(now.getMinutes()).padStart(2, '0')}`,
    }
  }

  host.register('ostoolkit.theme.status', async (_input, context) => {
    requirePersonalContext(context)
    return osToolkitStatus()
  })

  host.register('ostoolkit.backends.probe', async (_input, context) => {
    requirePersonalContext(context)
    const settings = await osToolkitSettings()
    const backend = await resolveBackend(settings.backend, osToolkitBackendDeps())
    return {
      backend: backend.backend,
      reason: backend.reason,
      nativeAvailable: backend.nativeAvailable,
      lightSwitch: backend.lightSwitch,
    }
  })

  host.register('ostoolkit.schedule.get', async (_input, context) => {
    requirePersonalContext(context)
    const settings = await osToolkitSettings()
    const now = new Date()
    return { settings, desired: desiredTheme(settings, now), next: nextChange(settings, now) }
  })

  host.register('ostoolkit.schedule.save', async (input, context) => {
    requirePersonalContext(context)
    const raw = input.settings
    if (!raw || typeof raw !== 'object' || Array.isArray(raw)) {
      throw new Error('A settings object is required to save the schedule')
    }
    const requested = raw as Record<string, unknown>
    const personal: NdContext = { kind: 'personal' }
    const staged: Array<[string, string | boolean]> = []
    for (const key of OS_TOOLKIT_SETTING_KEYS) {
      if (!(key in requested)) continue
      // Validated here because this path bypasses the manifest type check the
      // `setSetting` IPC channel performs. An unusable time must never reach the
      // store, where every reader would then have to cope with it.
      staged.push([key, validateOsToolkitSetting(key, requested[key])])
    }
    if (staged.length === 0) {
      throw new Error('Nothing to save: send at least one OS Toolkit setting')
    }
    // Persist only after every key has validated. Writing as you go leaves a
    // half-applied schedule behind when a later key is rejected: the switch could
    // be turned on against the previous times, which is exactly the state a
    // careful user would not have chosen.
    const saved: Record<string, unknown> = {}
    for (const [key, value] of staged) {
      await deps.state.setSetting(OS_TOOLKIT_ID, personal, key, value)
      saved[key] = value
    }
    refreshOsToolkitScheduler?.()
    return { settings: await osToolkitSettings(), saved }
  })

  host.register('ostoolkit.theme.apply', async (input, context) => {
    requirePersonalContext(context)
    const settings = await osToolkitSettings()
    const target = osToolkitApplyTarget(context.extensionId, context.contributionId, input.mode)
    const backend = await resolveBackend(settings.backend, osToolkitBackendDeps())
    return applyOsTheme(target, {
      backend: backend.backend,
      apps: settings.applyApps,
      system: settings.applySystem,
      ...osToolkitBackendDeps(),
    })
  })

  // --- ND Tutor ---------------------------------------------------------------
  const tutorStore = new TutorStore(join(app.getPath('userData'), 'nd-tutor', 'progress.json'))

  host.register('tutor.progress.get', async (input, context) => {
    requirePersonalContext(context)
    const courseId = typeof input.courseId === 'string' ? input.courseId : undefined
    return tutorStore.get(courseId)
  })

  host.register('tutor.progress.save', async (input, context) => {
    requirePersonalContext(context)
    return tutorStore.saveProgress(input)
  })

  host.register('tutor.progress.reset', async (input, context) => {
    requirePersonalContext(context)
    return tutorStore.reset(input)
  })

  // --- ND Phone Audio --------------------------------------------------------
  const phoneAudio = phoneAudioService ?? new PhoneAudioService({ headless: true })

  host.register('phoneaudio.status.get', async (_input, context) => {
    requirePersonalContext(context)
    return phoneAudio.snapshot()
  })

  host.register('phoneaudio.session.start', async (input, context) => {
    requirePersonalContext(context)
    return phoneAudio.start(parsePhoneAudioOptionsInput(input))
  })

  host.register('phoneaudio.session.stop', async (_input, context) => {
    requirePersonalContext(context)
    return phoneAudio.stop('Stopped by user.')
  })

  host.register('phoneaudio.client.disconnect', async (_input, context) => {
    requirePersonalContext(context)
    return phoneAudio.disconnectClient()
  })

  host.register('phoneaudio.token.rotate', async (_input, context) => {
    requirePersonalContext(context)
    return phoneAudio.rotateToken()
  })

  host.register('phoneaudio.options.set', async (input, context) => {
    requirePersonalContext(context)
    return phoneAudio.setOptions(parsePhoneAudioOptionsInput(input))
  })

  // --- ND Phone Link keyboard tab (delegates to the unified service) ----------
  host.register('phoneinput.status.get', async (_input, context) => {
    requirePersonalContext(context)
    return phoneAudio.inputSnapshot()
  })

  host.register('phoneinput.session.start', async (input, context) => {
    requirePersonalContext(context)
    await phoneAudio.start(parsePhoneInputOptionsInput(input))
    return phoneAudio.currentInputSnapshot()
  })

  host.register('phoneinput.session.stop', async (_input, context) => {
    requirePersonalContext(context)
    await phoneAudio.stop('Stopped by user.')
    return phoneAudio.currentInputSnapshot()
  })

  host.register('phoneinput.client.disconnect', async (_input, context) => {
    requirePersonalContext(context)
    return phoneAudio.disconnectKeyboardClient()
  })

  host.register('phoneinput.token.rotate', async (_input, context) => {
    requirePersonalContext(context)
    await phoneAudio.rotateToken()
    return phoneAudio.currentInputSnapshot()
  })

  host.register('phoneinput.options.set', async (input, context) => {
    requirePersonalContext(context)
    await phoneAudio.setOptions(parsePhoneInputOptionsInput(input))
    return phoneAudio.currentInputSnapshot()
  })

  return {
    dispose: () => {
      if (!phoneAudioService) void phoneAudio.dispose()
      disposeVideoGen()
      translator.dispose()
      payGuardScheduler.stop()
      diskScans?.dispose()
      emulatorMirror.dispose()
      emulator.dispose()
      // Stop the timer and drop both drift listeners, so a disabled or uninstalled
      // package can never keep changing the desktop theme.
      osToolkitScheduler.stop()
      if (osToolkitDriftTimer) {
        clearTimeout(osToolkitDriftTimer)
        osToolkitDriftTimer = null
      }
      nativeTheme.off('updated', onOsToolkitDrift)
      powerMonitor.off('resume', onOsToolkitDrift)
    },
  }
}

async function translateCatalogView(state: NdExtensionsStateView): Promise<NdAvailablePackageView> {
  return packageCatalogView(state, ND_TRANSLATE_ID, translatePackagePath(), {
    name: 'ND Translate', description: 'Translate text with Google Translate, ChatGPT, or Gemini in the ND browser.', permissions: ['browser.navigate', 'translate.history'],
  })
}

async function quitProcessCatalogView(state: NdExtensionsStateView): Promise<NdAvailablePackageView> {
  return packageCatalogView(state, QUIT_PROCESS_ID, quitProcessPackagePath(), {
    name: 'Quit Processes', description: 'Inspect running processes and quit a selected process from ND.', permissions: ['process.read', 'process.quit'],
  })
}

async function clipboardHistoryCatalogView(state: NdExtensionsStateView): Promise<NdAvailablePackageView> {
  return packageCatalogView(state, CLIPBOARD_HISTORY_ID, clipboardHistoryPackagePath(), {
    name: 'Clipboard History',
    description: 'Records your clipboard only after you turn recording on. Nothing is saved at install, at activation, or by default.',
    permissions: ['clipboard.read', 'clipboard.write'],
  })
}

async function passwordVaultCatalogView(state: NdExtensionsStateView): Promise<NdAvailablePackageView> {
  return packageCatalogView(state, PASSWORD_VAULT_ID, passwordVaultPackagePath(), {
    name: 'Password Vault',
    description: 'A local-first vault for passwords and API keys, encrypted on this device. Nothing is synced, nothing leaves ND.',
    permissions: ['vault.read', 'vault.write'],
  })
}

async function ticTacToeCatalogView(state: NdExtensionsStateView): Promise<NdAvailablePackageView> {
  return packageCatalogView(state, TIC_TAC_TOE_ID, ticTacToePackagePath(), {
    name: 'ND 3D Tic-Tac-Toe',
    description: 'Play tic-tac-toe on a 3D board rendered with three.js, on demand from the launcher. Ships its own sandboxed UI; the package stays fully external to the app bundle.',
    permissions: ['tictactoe.read', 'tictactoe.write'],
  })
}

async function accountMgtCatalogView(state: NdExtensionsStateView): Promise<NdAvailablePackageView> {
  return packageCatalogView(state, ACCOUNT_MGT_ID, accountMgtPackagePath(), {
    name: 'Account Manager',
    description: 'Track the accounts you own and run a guided ChatGPT signup with an external mailbox. ND opens the pages; you enter credentials and verification codes yourself.',
    permissions: ['accountmgt.read', 'accountmgt.write', 'browser.navigate'],
  })
}

async function accessCatalogView(state: NdExtensionsStateView): Promise<NdAvailablePackageView> {
  return packageCatalogView(state, ACCESS_ID, accessPackagePath(), {
    name: 'ND Access',
    description: 'Read a Gmail inbox and generate 2FA codes. Secrets are sealed on this device; agents and CLI cannot read them.',
    permissions: ['access.read', 'access.write'],
  })
}

async function wizardChessCatalogView(state: NdExtensionsStateView): Promise<NdAvailablePackageView> {
  return packageCatalogView(state, WIZARD_CHESS_ID, wizardChessPackagePath(), {
    name: 'ND Wizard Chess 3D',
    description: 'Play 3D Gothic Cathedral Wizard Chess with sculpted stone pieces, cinematic melee captures, stone shatter physics, and single-player AI. Ships its own sandboxed UI; the package stays fully external to the app bundle.',
    permissions: ['wizardchess.read', 'wizardchess.write'],
  })
}

async function openspecHubCatalogView(state: NdExtensionsStateView): Promise<NdAvailablePackageView> {
  return packageCatalogView(state, OPENSPEC_HUB_ID, openspecHubPackagePath(), {
    name: 'OpenSpec Hub',
    description: 'Multi-project OpenSpec 2.0 dashboard across your pinned workspaces: portfolio health, changes board, specs explorer, PM docs, strict validation, tickets, and an ND Router assistant with propose-and-approve document writes. Fully external; installs on demand.',
    permissions: ['openspec.read', 'openspec.write'],
  })
}

async function miniBrowserCatalogView(state: NdExtensionsStateView): Promise<NdAvailablePackageView> {
  return packageCatalogView(state, MINI_BROWSER_ID, miniBrowserPackagePath(), {
    name: 'ND Mini Browser',
    description: 'A keep-alive browser dashboard: manage many real tabs of the ND built-in browser from a persistent chrome, with quick links and launcher quick-open. Stays fully external to the app bundle.',
    permissions: ['minibrowser.read', 'minibrowser.write'],
  })
}

async function payGuardCatalogView(state: NdExtensionsStateView): Promise<NdAvailablePackageView> {
  return packageCatalogView(state, PAY_GUARD_ID, payGuardPackagePath(), {
    name: 'ND Pay Guard',
    description: 'Track recurring subscriptions and receive desktop OS notifications before renewal charges. 100% manual, local-first, zero bank connections.',
    permissions: ['payguard.read', 'payguard.write', 'browser.openExternal'],
  })
}

async function diskCleanerCatalogView(state: NdExtensionsStateView): Promise<NdAvailablePackageView> {
  return packageCatalogView(state, DISK_CLEANER_ID, diskCleanerPackagePath(), {
    name: 'ND Disk Cleaner',
    description: 'Scan a folder or drive to see what is using space — a zoomable sunburst of the biggest items, reveal in Finder/Explorer, and move selected items to the trash. Stays fully external to the app bundle.',
    permissions: ['disk.read', 'disk.write'],
  })
}

async function apiStudioCatalogView(state: NdExtensionsStateView): Promise<NdAvailablePackageView> {
  return packageCatalogView(state, API_STUDIO_ID, apiStudioPackagePath(), {
    name: 'ND API Studio',
    description: 'One workspace for OpenAPI docs, Try It Out, a Postman-style HTTP client, collections, environments, and request history. Requests run in the Rust runtime; the workspace is local-first and encrypted at rest when the OS keychain is available.',
    permissions: ['apistudio.read', 'apistudio.write', 'apistudio.execute', 'clipboard.write'],
  })
}

async function computerUseCatalogView(state: NdExtensionsStateView): Promise<NdAvailablePackageView> {
  return packageCatalogView(state, COMPUTER_USE_ID, computerUsePackagePath(), {
    name: 'ND Computer Use',
    description: 'Read a running app window as a screenshot plus an indexed accessibility tree. Read-only: it cannot click, type, launch, or activate anything.',
    permissions: ['computer.read'],
  })
}

async function antigravityPatchCatalogView(state: NdExtensionsStateView): Promise<NdAvailablePackageView> {
  return packageCatalogView(state, ANTIGRAVITY_PATCH_ID, antigravityPatchPackagePath(), {
    name: 'Antigravity Patch',
    description: 'Prepare Help, Status, Apply, Reset, or Adopt requests in ND chat using the Antigravity patch skill. Targets the installed Antigravity app.',
    permissions: ['chat.compose'],
  })
}

async function nineRouterCatalogView(state: NdExtensionsStateView): Promise<NdAvailablePackageView> {
  return packageCatalogView(state, NINE_ROUTER_ID, nineRouterPackagePath(), {
    name: '9Router',
    description: 'Local AI model gateway and proxy runtime. Aggregate models, manage providers, and connect local routes directly to ND Router.',
    permissions: ['ninerouter.read', 'ninerouter.write'],
  })
}

async function emulatorCatalogView(state: NdExtensionsStateView): Promise<NdAvailablePackageView> {
  return packageCatalogView(state, EMULATOR_ID, emulatorPackagePath(), {
    name: 'ND Emulator',
    description: 'Manage Android devices and emulators from ND. Mirror screens with scrcpy, run ADB commands, install APKs, capture screenshots, and let the ND agent verify UI state or execute test suites on connected devices.',
    permissions: ['emulator.read', 'emulator.write'],
  })
}

async function youtubeDownloaderCatalogView(state: NdExtensionsStateView): Promise<NdAvailablePackageView> {
  return packageCatalogView(state, YOUTUBE_DOWNLOADER_ID, youtubeDownloaderPackagePath(), {
    name: 'YouTube Downloader',
    description: 'Download a YouTube video as a single-file MP4 up to 720p or audio as M4A. First use installs pinned yt-dlp and Deno (about 61 MB) from official GitHub releases after SHA-256 verification. Windows only; download only content you have rights to.',
    permissions: ['media.download'],
  })
}

async function osToolkitCatalogView(state: NdExtensionsStateView): Promise<NdAvailablePackageView> {
  return packageCatalogView(state, OS_TOOLKIT_ID, osToolkitPackagePath(), {
    name: 'OS Toolkit',
    description: 'Schedule the Windows light and dark theme. Windows has no custom day/night schedule, so ND owns the times and applies them directly, or through PowerToys Light Switch when you already use it. The schedule runs only while ND is open.',
    permissions: ['ostoolkit.read', 'ostoolkit.write'],
  })
}

async function tutorCatalogView(state: NdExtensionsStateView): Promise<NdAvailablePackageView> {
  return packageCatalogView(state, ND_TUTOR_ID, tutorPackagePath(), {
    name: 'ND Tutor',
    description: 'Interactive developer tutor and coaching laboratory for ND. Master Spring Boot and PostgreSQL data engineering with a 28-day structured curriculum, real hands-on tasks, review queues, and AI coach integration.',
    permissions: ['tutor.read', 'tutor.write', 'clipboard.write', 'chat.compose', 'live.voice'],
  })
}

async function phoneAudioCatalogView(state: NdExtensionsStateView): Promise<NdAvailablePackageView> {
  return packageCatalogView(state, PHONE_AUDIO_ID, phoneAudioPackagePath(), {
    name: 'Phone Link',
    description: 'One QR pairs your phone as both a wireless keyboard (English / Khmer, Gboard dictation) and a low-latency speaker for Windows system audio. Wi-Fi or USB tethering; no APK, App Store install, or cloud server required.',
    permissions: ['phoneaudio.read', 'phoneaudio.write', 'phoneinput.read', 'phoneinput.write', 'clipboard.write'],
  })
}

async function packageCatalogView(state: NdExtensionsStateView, id: string, packagePath: string, metadata: Pick<NdAvailablePackageView, 'name' | 'description' | 'permissions'>): Promise<NdAvailablePackageView> {
  const path = join(packagePath, 'nd-extension.json')
  const fallback: NdAvailablePackageView = {
    id,
    ...metadata,
    version: '1.0.0',
    commands: [],
    installed: state.packages.some((item) => item.id === id),
    available: false,
  }
  try {
    const parsed: unknown = JSON.parse(await fs.readFile(path, 'utf8'))
    const validated = validateNdExtensionManifest(parsed)
    if (!validated.ok || validated.manifest.id !== id || manifestPermissionIssues(validated.manifest).length > 0) return fallback
    return {
      id: validated.manifest.id,
      name: validated.manifest.name,
      description: validated.manifest.description,
      version: validated.manifest.version,
      permissions: validated.manifest.permissions,
      commands: validated.manifest.contributions.commands.map((command) => ({
        id: command.id,
        title: command.title,
        ...(command.description ? { description: command.description } : {}),
      })),
      installed: fallback.installed,
      available: true,
      ...(validated.manifest.category ? { category: validated.manifest.category } : {}),
    }
  } catch {
    return fallback
  }
}

async function workflowView(deps: NdIpcDependencies, context: { kind: string; companyId?: string; projectId?: string }): Promise<unknown[]> {
  if (context.kind !== 'project' || !context.companyId || !context.projectId) {
    throw new Error('Repository tasks require a project context')
  }
  const view = await deps.workflow.projectView(context.companyId, context.projectId)
  if (!view.binding && !view.snapshot) throw new Error('Bind the project workflow integration before opening repository tasks')
  const tasks = view.snapshot?.tasks ?? []
  return tasks
    .filter((task) => !task.archived)
    .map((task) => ({
      id: task.key ?? task.sourcePath,
      title: task.title,
      detail: [task.displayStatus ?? task.lifecycle, task.outcome, task.prdRefs.join(' ')].filter(Boolean).join(' · '),
      status: task.displayStatus ?? task.lifecycle,
    }))
}

/** Seed ND-maintained packages and their Personal activations exactly once. */
async function seedBuiltinPackages(deps: NdIpcDependencies): Promise<void> {
  for (const manifest of BUILTIN_EXTENSION_PACKAGES) {
    await deps.packages.registerBuiltin(manifest)
    for (const kind of defaultActivationContexts(manifest)) {
      const context = kind === 'personal' ? { kind: 'personal' as const } : undefined
      if (!context) continue
      const existing = await deps.state.activation(manifest.id, context)
      if (!existing || (manifest.id === ND_SECURITY_ID && !existing.enabled)) await deps.state.setActivation(manifest.id, context, true)
    }
  }

  // Pre-seed ND Emulator as a built-in proving package
  try {
    const emulatorPath = emulatorPackagePath()
    if (existsSync(join(emulatorPath, ND_EXTENSION_MANIFEST_FILENAME))) {
      const existing = await deps.packages.record(EMULATOR_ID)
      if (!existing) {
        await deps.packages.installFromDirectory(emulatorPath, { expectId: EMULATOR_ID })
        await deps.state.setActivation(EMULATOR_ID, { kind: 'personal' }, true)
      }
    }
  } catch {
    // Non-fatal if emulator folder is not present
  }

  // Pre-seed ND Tutor in development and refresh snapshot when its version changes
  try {
    const tutorPath = tutorPackagePath()
    const tutorManifestPath = join(tutorPath, ND_EXTENSION_MANIFEST_FILENAME)
    if (existsSync(tutorManifestPath)) {
      const existing = await deps.packages.record(ND_TUTOR_ID)
      if (!existing) {
        await deps.packages.installFromDirectory(tutorPath, { expectId: ND_TUTOR_ID })
        await deps.state.setActivation(ND_TUTOR_ID, { kind: 'personal' }, true)
      } else if (!app.isPackaged) {
        const diskRaw = JSON.parse(await fs.readFile(tutorManifestPath, 'utf8')) as { version?: unknown }
        if (typeof diskRaw?.version === 'string' && diskRaw.version !== existing.manifest.version) {
          await deps.packages.installFromDirectory(tutorPath, { expectId: ND_TUTOR_ID })
        }
      }
    }
  } catch {
    // Non-fatal if tutor folder is not present
  }
}

async function installPreparedPackage(deps: NdIpcDependencies, sourcePath: string): Promise<void> {
  await deps.packages.installFromDirectory(sourcePath)
}

function assertNdSender(event: IpcMainInvokeEvent, window: BrowserWindow): void {
  if (window.isDestroyed() || event.sender !== window.webContents || event.senderFrame !== window.webContents.mainFrame) {
    throw new Error('Rejected ND extension IPC from an untrusted renderer frame')
  }
}

function absolutePath(value: unknown): string {
  const path = requiredText(value, 'Package folder', 4_096)
  if (!/^[A-Za-z]:[\\/]/.test(path) && !path.startsWith('/') && !path.startsWith('\\\\')) {
    throw new Error('Package folder must be an absolute path')
  }
  return path
}

function shortId(value: unknown, label: string): string {
  return requiredText(value, label, 160)
}

const GRID_THUMBNAIL_WIDTH = 240
/** Bound for Discovery cover thumbs, which are small preview images, not wallpapers. */
const WALLPAPER_THUMB_MAX_BYTES = 8 * 1024 * 1024
const PREVIEW_WIDTH = 1920
/** One screenful at a time, matching the sidecar's own per-batch bound. */
const MAX_THUMBNAIL_IDS = 64

/**
 * Validate a thumbnail request from the renderer. Unknown, blank, oversized, and
 * duplicate ids are dropped rather than trusted; the id is only ever used to look
 * up an entry ND itself listed, so nothing here reaches the filesystem.
 */
function readThumbnailIds(value: unknown): string[] {
  if (!Array.isArray(value)) return []
  const ids: string[] = []
  for (const entry of value) {
    if (ids.length >= MAX_THUMBNAIL_IDS) break
    if (typeof entry !== 'string') continue
    const id = entry.trim()
    if (!id || id.length > 4096 || ids.includes(id)) continue
    ids.push(id)
  }
  return ids
}

/** Resolve a caller-supplied filename to a file that actually exists. */
async function resolveWallpaperTarget(filename: string, folder: string | undefined): Promise<string> {
  const targetFolder = folder || resolveDefaultWallpaperFolder()
  try {
    await fs.access(filename)
    return filename
  } catch {
    // Not a directly usable path; try it inside the library folder.
  }
  const inFolder = join(targetFolder, filename)
  try {
    await fs.access(inFolder)
    return inFolder
  } catch {
    // Fall through to the basename form, whose failure surfaces the real error.
  }
  const fallback = join(targetFolder, basename(filename))
  await fs.access(fallback)
  return fallback
}

function requiredText(value: unknown, label: string, max: number): string {
  if (typeof value !== 'string' || !value.trim()) throw new Error(`${label} is required`)
  const trimmed = value.trim()
  if (trimmed.length > max) throw new Error(`${label} must be at most ${max} characters`)
  return trimmed
}

function unitNumber(value: unknown, label: string): number {
  if (typeof value !== 'number' || !Number.isFinite(value)) throw new Error(`${label} must be a number`)
  return Math.min(1, Math.max(0, value))
}

function firstLine(text: string, max: number): string {
  const line = text.split(/\r?\n/)[0]?.trim() ?? ''
  return line.slice(0, max) || 'Quick note'
}

function httpUrl(value: string): string {
  let parsed: URL
  try {
    parsed = new URL(value)
  } catch {
    throw new Error('URL must be a valid absolute web address')
  }
  if (parsed.protocol !== 'http:' && parsed.protocol !== 'https:') throw new Error('Only http and https URLs are supported')
  return parsed.toString()
}

function asRect(value: unknown): { x: number; y: number; width: number; height: number } | undefined {
  if (!value || typeof value !== 'object') return undefined
  const record = value as Record<string, unknown>
  const numbers = [record.x, record.y, record.width, record.height]
  if (!numbers.every((item) => typeof item === 'number' && Number.isFinite(item))) return undefined
  const rect = { x: record.x as number, y: record.y as number, width: record.width as number, height: record.height as number }
  if (rect.width <= 0 || rect.height <= 0) return undefined
  return rect
}

function asNoteInput(value: unknown): { body: string; title?: string; tags?: string[]; context?: NdContext } {
  if (!value || typeof value !== 'object') throw new Error('Note input is required')
  const record = value as Record<string, unknown>
  const body = requiredText(record.body, 'Note text', 64_000)
  const tags = Array.isArray(record.tags)
    ? record.tags.filter((tag): tag is string => typeof tag === 'string' && tag.trim().length > 0).map((tag) => tag.trim().slice(0, 48)).slice(0, 16)
    : undefined
  const context = record.context === undefined ? undefined : asNdContext(record.context)
  return {
    body,
    ...(typeof record.title === 'string' && record.title.trim() ? { title: record.title.trim().slice(0, 160) } : {}),
    ...(tags ? { tags } : {}),
    ...(context ? { context } : {}),
  }
}

function parsePhoneAudioOptionsInput(input: Record<string, unknown>): Record<string, unknown> {
  const parsed: Record<string, unknown> = {}
  if (input.captureMode === 'loopback' || input.captureMode === 'device') {
    parsed.captureMode = input.captureMode
  }
  if (typeof input.muteLocalPlayback === 'boolean') {
    parsed.muteLocalPlayback = input.muteLocalPlayback
  }
  if (typeof input.inputDeviceId === 'string') {
    parsed.inputDeviceId = input.inputDeviceId.slice(0, 256)
  }
  if (typeof input.preferredInterfaceId === 'string') {
    parsed.preferredInterfaceId = input.preferredInterfaceId.slice(0, 128)
  }
  return parsed
}

function parsePhoneInputOptionsInput(input: Record<string, unknown>): Record<string, unknown> {
  const parsed: Record<string, unknown> = {}
  if (typeof input.preferredInterfaceId === 'string') {
    parsed.preferredInterfaceId = input.preferredInterfaceId.slice(0, 128)
  }
  return parsed
}

function asPhoneAudioSignal(value: unknown): PhoneAudioSignalFromRenderer {
  if (!value || typeof value !== 'object' || Array.isArray(value)) {
    throw new Error('Phone Audio signaling payload must be an object')
  }
  const raw = value as Record<string, unknown>
  const clientId = requiredText(raw.clientId, 'Client id', 64)
  if (raw.kind === 'sdp-offer') {
    // SDP is byte-sensitive: Chromium rejects an offer whose last line lost
    // its terminating CRLF, so validate length without trimming the payload.
    if (typeof raw.sdp !== 'string' || !raw.sdp.trim()) throw new Error('SDP offer is required')
    if (raw.sdp.length > 64_000) throw new Error('SDP offer must be at most 64000 characters')
    return { kind: 'sdp-offer', clientId, sdp: raw.sdp }
  }
  if (raw.kind === 'ice-candidate') {
    if (!raw.candidate || typeof raw.candidate !== 'object' || Array.isArray(raw.candidate)) {
      throw new Error('ICE candidate object is required')
    }
    const c = raw.candidate as Record<string, unknown>
    const candidate = typeof c.candidate === 'string' ? c.candidate.slice(0, 4096) : ''
    return {
      kind: 'ice-candidate',
      clientId,
      candidate: {
        candidate,
        ...(typeof c.sdpMid === 'string' || c.sdpMid === null ? { sdpMid: c.sdpMid } : {}),
        ...(typeof c.sdpMLineIndex === 'number' || c.sdpMLineIndex === null ? { sdpMLineIndex: c.sdpMLineIndex } : {}),
      },
    }
  }
  if (raw.kind === 'peer-state') {
    if (raw.state !== 'connecting' && raw.state !== 'connected' && raw.state !== 'reconnecting' && raw.state !== 'error') {
      throw new Error('Invalid peer state')
    }
    return {
      kind: 'peer-state',
      clientId,
      state: raw.state,
      ...(typeof raw.error === 'string' ? { error: raw.error.slice(0, 512) } : {}),
    }
  }
  throw new Error('Unsupported Phone Audio signaling kind')
}

function asPhoneAudioReport(value: unknown): PhoneAudioRendererReport {
  if (!value || typeof value !== 'object' || Array.isArray(value)) {
    throw new Error('Phone Audio renderer report must be an object')
  }
  const raw = value as Record<string, unknown>
  const out: PhoneAudioRendererReport = {}
  if (typeof raw.sessionId === 'string') out.sessionId = raw.sessionId.slice(0, 64)
  if (typeof raw.captureActive === 'boolean') out.captureActive = raw.captureActive
  if (typeof raw.captureError === 'string') out.captureError = raw.captureError.slice(0, 512)
  if (typeof raw.sampleRate === 'number' && Number.isFinite(raw.sampleRate)) out.sampleRate = raw.sampleRate
  if (typeof raw.channelCount === 'number' && Number.isFinite(raw.channelCount)) out.channelCount = raw.channelCount
  if (typeof raw.trackLabel === 'string') out.trackLabel = raw.trackLabel.slice(0, 200)
  if (typeof raw.silentWarning === 'string') out.silentWarning = raw.silentWarning.slice(0, 300)
  if (typeof raw.audioLevel === 'number' && Number.isFinite(raw.audioLevel)) out.audioLevel = raw.audioLevel
  if (raw.stats && typeof raw.stats === 'object' && !Array.isArray(raw.stats)) {
    const s = raw.stats as Record<string, unknown>
    out.stats = {
      ...(typeof s.codec === 'string' ? { codec: s.codec.slice(0, 64) } : {}),
      ...(typeof s.clockRate === 'number' && Number.isFinite(s.clockRate) ? { clockRate: s.clockRate } : {}),
      ...(typeof s.channels === 'number' && Number.isFinite(s.channels) ? { channels: s.channels } : {}),
      ...(typeof s.rttMs === 'number' && Number.isFinite(s.rttMs) ? { rttMs: s.rttMs } : {}),
      ...(typeof s.jitterMs === 'number' && Number.isFinite(s.jitterMs) ? { jitterMs: s.jitterMs } : {}),
      ...(typeof s.bitrateKbps === 'number' && Number.isFinite(s.bitrateKbps) ? { bitrateKbps: s.bitrateKbps } : {}),
      ...(typeof s.packetsSent === 'number' && Number.isFinite(s.packetsSent) ? { packetsSent: s.packetsSent } : {}),
      ...(typeof s.bytesSent === 'number' && Number.isFinite(s.bytesSent) ? { bytesSent: s.bytesSent } : {}),
    }
  }
  if (Array.isArray(raw.outputDevices)) {
    out.outputDevices = raw.outputDevices
      .slice(0, 32)
      .filter((d): d is Record<string, unknown> => Boolean(d) && typeof d === 'object' && !Array.isArray(d))
      .map((d) => ({
        deviceId: typeof d.deviceId === 'string' ? d.deviceId.slice(0, 256) : '',
        label: typeof d.label === 'string' ? d.label.slice(0, 256) : '',
        groupId: typeof d.groupId === 'string' ? d.groupId.slice(0, 256) : '',
        isDefault: d.isDefault === true,
      }))
  }
  if (Array.isArray(raw.inputDevices)) {
    out.inputDevices = raw.inputDevices
      .slice(0, 32)
      .filter((d): d is Record<string, unknown> => Boolean(d) && typeof d === 'object' && !Array.isArray(d))
      .map((d) => ({
        deviceId: typeof d.deviceId === 'string' ? d.deviceId.slice(0, 256) : '',
        label: typeof d.label === 'string' ? d.label.slice(0, 256) : '',
        groupId: typeof d.groupId === 'string' ? d.groupId.slice(0, 256) : '',
      }))
  }
  return out
}

/** Probe that the host allowlist and the registry cannot drift apart. */
export function missingNativeHostMethods(host: NativeHostRegistry): NdHostMethod[] {
  return host.missing(ND_HOST_METHODS.map((method) => method.id))
}

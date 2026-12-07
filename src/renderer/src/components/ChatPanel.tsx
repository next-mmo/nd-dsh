import { foldEvent, foldHistory, messageText, type HistoryEventEnvelope } from '../../../shared/chat-events'
import { prependSkillDraft } from '../../../shared/skill-compose'
import { lazy, memo, Suspense, useCallback, useEffect, useMemo, useRef, useState, type ChangeEvent, type ClipboardEvent, type CSSProperties, type DragEvent, type KeyboardEvent, type PointerEvent, type ReactNode } from 'react'
import type {
  CodingEngineDescriptor,
  DshEventFrame,
  EngineModelOption,
  EngineSessionSummary,
  ExternalElementAttachmentView,
  GitStatusSnapshot,
  HarnessRunFile,
  HarnessRunImage,
  HarnessRunOptions,
  HarnessStatus,
  ChatGptProjectBinding,
  GeminiGemBinding,
  ModelProvider,
  ModelProviderGroup,
  ProviderPingResult,
  SessionModels,
  SessionSummary,
  WorkspaceSuggestion,
} from '../../../shared/contracts'
import { AISTUDIO_WEB_ENGINE_ID, ANTIGRAVITY_ENGINE_ID, CHATGPT_WEB_ENGINE_ID, CODEX_CLI_ENGINE_ID, DEEPSEEK_WEB_ENGINE_ID, GEMINI_WEB_ENGINE_ID, GROK_WEB_ENGINE_ID, ND_HARNESS_ENGINE_ID, ND_NATIVE_ENGINE_ID, PI_CODING_ENGINE_ID, ZCODE_CLI_ENGINE_ID } from '../../../shared/coding-engines'
import { OPENCODE_CLI_ENGINE_ID } from '../../../shared/extra-coding-engines'
import { DisplayGroup, groupEntries, parseFileChanges, toolPreview, type ContextBlock } from '../../../shared/chat-grouping'
import { filterSessionsInProjectScope, isSessionInProjectScope, PERSONAL_PROJECT_ID } from '../../../shared/session-project-scope'
import { storeSessionProject } from '../lib/session-project-registry'
import { buildSessionTree, type SessionTreeNode } from '../../../shared/session-tree'
import {
  groupSessionsByProject,
  type SidebarProjectSection,
  type SidebarSessionEntry,
} from '../../../shared/session-date-group'
import {
  type WebBrowserMode,
  type WebBrowserModeSettings,
} from '../../../shared/browser-modes'
import { BrowserModeSelector } from './BrowserModeSelector'
import type { SettingsTab } from '../lib/settings-route'
import { splitAssistantSegments, type ReviewVerdict } from '../../../shared/structured-output'
import type { ProjectPlanInput } from '../../../shared/organization'
import type { AskQuestion, ThreadEntry, ThreadImage, TodoItem } from '../lib/types'
import { FOLDER_ACCENT, SKILL_ACCENT, fileExtensionOf, fileAccent } from '../lib/file-accents'
import { applyMention, detectMentionTrigger } from '../../../shared/mentions'
import type { BrowserPlatformState, BrowserSelection } from '../../../shared/browser-platform'
import { openSkillPicker, parseSkillCatalog, skillSelectionScope, type SkillSuggestion } from '../../../shared/skill-catalog'
import { isVisionModel, resolveModelSelectionDisplay, type ModelCatalogState } from '../lib/model-selection'
import { archiveableVisibleSessionIds, cleanThreadTitle, nextSessionAfterArchive } from '../../../shared/session-archive-selection'
import { imageMediaType, isImageDataUrl, MAX_PASTED_IMAGE_BYTES } from '../../../shared/images'
import { MAX_CHAT_ATTACHMENTS, MAX_RUN_ATTACHMENT_BYTES, MAX_RUN_FILE_BYTES, attachmentMediaType, formatAttachmentBytes } from '../../../shared/attachments'
import { describeAgentError, ipcFailureMessage, type AgentErrorRoute } from '../lib/runtime-notices'
import {
  ArchiveIcon,
  ArrowUpIcon,
  BrainIcon,
  BrowserIcon,
  CalendarIcon,
  CheckIcon,
  ChevronDownIcon,
  ChevronRightIcon,
  CloseIcon,
  ContextIcon,
  CopyIcon,
  CornerDownLeftIcon,
  CornerDownRightIcon,
  CrosshairIcon,
  ExternalIcon,
  FileIcon,
  FolderIcon,
  LogsIcon,
  PlusIcon,
  RotateIcon,
  SearchIcon,
  SettingsIcon,
  ShieldIcon,
  SidebarToggleIcon,
  SparkIcon,
  SpinnerIcon,
  StopIcon,
  TerminalIcon,
  TrashIcon,
} from './Icons'
import { cn } from '../lib/utils'
import { ProcessLogsDrawer, formatLogTimestamp, type ProcessLogEntry } from './ProcessLogsDrawer'

const TerminalDock = lazy(() => import('./TerminalDock').then((module) => ({ default: module.TerminalDock })))
import { ProjectServerControl } from './ProjectServerControl'
import { ChangedFilesCard } from './ChangedFilesCard'
import { CheckpointTimeline, getWindowGitCheckpointClient } from './CheckpointTimeline'
import { ThreadWorktreeChip } from './ThreadWorktreeChip'
import { ChatContextPopover } from './ChatContextPopover'
import { ZcodeModelConfigDialog } from './ZcodeModelConfigDialog'
import { ChatGptProjectDialog } from './ChatGptProjectDialog'
import { PromptShieldReviewDialog } from './PromptShieldReviewDialog'
import { parsePromptShieldBlockedError, type PromptShieldBlockedPayload } from '../../../shared/prompt-shield'
import type { WorkspaceProfile } from '../../../shared/workspace-profile'
import type {
  SessionWorktreeApplyOptions,
  SessionWorktreeApplyResult,
  SessionWorktreeInfo,
  SessionWorktreeRemoveOptions,
  SessionWorktreeRemoveResult,
  SessionWorktreeStatus,
  ThreadWorktreeMode,
} from '../../../shared/session-worktree'
import type { ProjectScriptCommand } from '../lib/command-registry'
import {
  IMPLEMENT_MODE_PERMISSION_MODE,
  PLAN_MODE_PERMISSION_MODE,
  buildApprovePlanPrompt,
  buildThreadHandoffCapsule,
  hasHandoffContent,
  isCompletedPlanEntryInThread,
  wrapPlanModePrompt,
  type ThreadHandoffCapsule,
} from '../lib/thread-handoff'
import { GeminiGemDialog } from './GeminiGemDialog'
import { ImageGalleryDialog, ImagePreviewDialog, MarkdownLite } from './MarkdownLite'
import { Button } from './ui/button'
import { Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from './ui/dialog'
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger } from './ui/dropdown-menu'
import { EnginePicker } from './EnginePicker'
import { ChatAvatar, type ChatAvatarStatus } from './ChatAvatar'
import { ChatSplitStage } from './ChatSplitStage'
import {
  addSplitPane,
  persistSplitPanes,
  pruneThreadCacheKeys,
  readStoredSplitPanes,
  removeSplitPane,
  shouldRetainSessionThread,
  swapSplitPanes,
  visibleSplitSessionIds,
  type SplitChatCandidate,
  type SplitPaneItem,
} from '../lib/chat-split'

interface ChatPanelProps {
  onGitEditableChange?(editable: boolean): void
  onOpenLink?(url: string): void
  status: HarnessStatus | null
  workspaceRoot?: string | undefined
  workspaceName?: string
  /**
   * Whether the active root was selected by the user. The boot fallback root is
   * a runtime cwd, never a project, so the sidebar must not present it as one.
   */
  workspaceSelected?: boolean
  /**
   * Organization project the active root is bound to. The PROJECTS list already
   * carries that project, so the workspace row is dropped to keep one entry each.
   */
  workspaceProjectId?: string | undefined
  /** Opens the folder picker from the unselected empty state. */
  onOpenWorkspace?(): void
  sessionsCollapsed: boolean
  /** Collapses only the thread pane; the sessions sidebar stays visible. */
  threadCollapsed: boolean
  onToggleThreadCollapsed(): void
  /** Reports the sessions sidebar width so the pane can reserve room for it. */
  onSessionsWidthChange?(width: number): void
  /** Run attribution for scoping the sidebar to the active project's sessions. */
  sessionProjectScope?: { activeProjectId?: string | undefined; sessionProjects: Readonly<Record<string, string>> }
  /** Projects of the active company, listed in the sidebar; click to switch workspace. */
  projects?: Array<{ id: string; name: string; active: boolean; linked: boolean }>
  /** Requests activation of a project; the coordinator rebinds the workspace root. */
  onSelectProject?(projectId: string): void
  onError(message: string): void
  onOpenSettings?(tab?: SettingsTab): void
  onOpenFile?(path: string): void
  externalPrompt?: { id: string; text: string; prepend?: boolean } | null
  onExternalPromptConsumed?(): void
  /** One-shot capture (data URL) from a capture shortcut; attached unsent. */
  incomingImage?: { id: string; dataUrl: string } | null
  onIncomingImageConsumed?(): void
  /** One-shot request from another surface (Home, Settings → presets) to select a session. */
  sessionOpenRequest?: { id: string; sessionId: string } | null
  onSessionOpenConsumed?(): void
  /** Bumped by the titlebar when a picked element is staged or removed. */
  elementAttachmentVersion?: number
  /** Reveals and activates the browser tab owned by a web-engine chat. */
  onActivateBrowserTab?(tabId: string): void
  /** Human-facing workspace profile: 'general' (everyday AI work) vs 'coding' (developer tools). */
  workspaceProfile?: WorkspaceProfile | null
  /** Opens the multi-file Review Cockpit (Upgrade 2). */
  onReviewAll?: (() => void) | undefined
  /** One-shot project script trigger (e.g. from Quick Launcher `core.scripts`). */
  pendingScriptRun?: { id: string; script: ProjectScriptCommand } | null | undefined
  onPendingScriptRunConsumed?: (() => void) | undefined
}

interface WindowGitWorktreeApi {
  worktreeCreate?: (sessionId: string, label?: string) => Promise<SessionWorktreeInfo>
  worktreeList?: () => Promise<SessionWorktreeInfo[]>
  worktreeGet?: (sessionId: string) => Promise<SessionWorktreeInfo | null>
  worktreeStatus?: (sessionId: string) => Promise<SessionWorktreeStatus>
  worktreeApply?: (sessionId: string, options?: SessionWorktreeApplyOptions) => Promise<SessionWorktreeApplyResult>
  worktreeRemove?: (sessionId: string, options?: SessionWorktreeRemoveOptions) => Promise<SessionWorktreeRemoveResult>
}

function getWindowGitWorktreeApi(): WindowGitWorktreeApi | null {
  if (typeof window === 'undefined') return null
  const git = (window as unknown as { ndDsh?: { git?: WindowGitWorktreeApi } }).ndDsh?.git
  return git ?? null
}

const PERMISSION_MODES = [
  { id: 'read-only', label: 'Read only' },
  { id: 'workspace-write', label: 'Workspace write' },
  { id: 'danger-full-access', label: 'Full access' },
] as const

/** Stable fallback so the project-scope memos keep a consistent dependency. */
const EMPTY_SESSION_PROJECTS: Readonly<Record<string, string>> = {}

const PREFERRED_CHAT_ENGINE_STORAGE_KEY = 'nd-dsh-preferred-chat-engine'

const FS_WRITE_TOOL_NAMES = new Set(['fs_edit', 'fs_write', 'fs_write_text', 'fs_create', 'fs_apply_patch', 'fs_str_replace', 'apply_patch'])

/**
 * ZCode fails its session with `ModelConfigMissing` until its own CLI config
 * resolves an explicit model provider; on that error ND offers its provider
 * GUI instead of asking the user to hand-write `~/.zcode/cli/config.json`.
 */
const ZCODE_MODEL_CONFIG_MISSING = /Model config is missing|explicit model provider/i


interface MentionItem {
  kind: 'skill' | 'file' | 'browser'
  insert: string
  label: string
  tag: string
  hover: string
  accent: string
  directory: boolean
  browserSelection?: BrowserSelection
}

const MENTION_MENU_LIMIT = 12
const SESSION_LIST_TIMEOUT_MS = 10_000
const SESSION_LIST_TIMEOUT_MESSAGE = 'Timed out waiting for session list'

/**
 * Sessions sidebar sizing. The sidebar is drag-resizable between the original
 * fixed width (the floor) and a wide reading width, and the default is ~19%
 * wider than the old fixed 185px so longer chat titles survive truncation.
 * The chosen width persists in localStorage across launches.
 */
const SESSIONS_SIDEBAR_DEFAULT_PX = 220
const SESSIONS_SIDEBAR_MIN_PX = 185
const SESSIONS_SIDEBAR_MAX_PX = 440
const SESSIONS_SEPARATOR_PX = 5
/** The chat column keeps at least this width when the sidebar is dragged wide. */
const CHAT_COLUMN_MIN_PX = 320
const SESSIONS_SIDEBAR_WIDTH_KEY = 'nd-dsh-sessions-sidebar-width'

function readStoredSessionsWidth(): number {
  try {
    const stored = Number(window.localStorage.getItem(SESSIONS_SIDEBAR_WIDTH_KEY))
    if (Number.isFinite(stored) && stored >= SESSIONS_SIDEBAR_MIN_PX) {
      return Math.min(Math.round(stored), SESSIONS_SIDEBAR_MAX_PX)
    }
  } catch {
    // localStorage can be unavailable; the default width still applies.
  }
  return SESSIONS_SIDEBAR_DEFAULT_PX
}

const SESSIONS_GROUP_BY_DATE_KEY = 'nd-dsh-sessions-group-by-date'

/** Recency grouping is the default, so only the flat "show all" choice is stored. */
function readStoredGroupByDate(): boolean {
  try {
    return window.localStorage.getItem(SESSIONS_GROUP_BY_DATE_KEY) !== 'off'
  } catch {
    // localStorage can be unavailable; the default grouping still applies.
  }
  return true
}

const CHAT_PROJECT_EXPANDED_KEY = 'nd-dsh-chat-project-expanded'

/**
 * Per-project expand/collapse overrides. A project with no entry here follows the
 * default of the sidebar, so only deliberate choices are remembered.
 */
function readStoredProjectExpanded(): Record<string, boolean> {
  try {
    const parsed: unknown = JSON.parse(window.localStorage.getItem(CHAT_PROJECT_EXPANDED_KEY) ?? '{}')
    if (!parsed || typeof parsed !== 'object' || Array.isArray(parsed)) return {}
    return Object.fromEntries(Object.entries(parsed).filter(([, value]) => typeof value === 'boolean'))
  } catch {
    // Unreadable or unavailable storage; every project falls back to the default.
  }
  return {}
}

function persistProjectExpanded(next: Record<string, boolean>): void {
  try {
    window.localStorage.setItem(CHAT_PROJECT_EXPANDED_KEY, JSON.stringify(next))
  } catch {
    // Storage unavailable; the collapse state just resets on the next launch.
  }
}

type PingEntry = { testing: true } | ProviderPingResult
type ModelMenuPane = 'root' | 'model' | 'effort'

/** Something the user sent while the session was already working. */
interface OutboundChatMessage {
  id: string
  text: string
  images: HarnessRunImage[]
  files: HarnessRunFile[]
  skillScope?: string
  skillSelectionId?: string
  /** Accepted by the runtime, waiting for the next step boundary to land. */
  steering?: boolean
}

type QueuedChatMessage = OutboundChatMessage

function toRunImages(dataUrls: readonly string[]): HarnessRunImage[] {
  return dataUrls.map((dataUrl, index) => {
    const mediaType = imageMediaType(dataUrl) ?? 'image/png'
    return {
      data: dataUrl.slice(dataUrl.indexOf(',') + 1),
      mediaType,
      name: `pasted-${index + 1}.${mediaType.slice('image/'.length)}`,
    }
  })
}

function fileMentionTag(relativePath: string): string {
  const extension = fileExtensionOf(relativePath)
  return extension ? extension.toUpperCase().slice(0, 5) : 'FILE'
}

const WEB_ENGINE_INFO: Record<string, { label: string; url: string; linkText: string }> = {
  'grok-web': { label: 'Grok Web · signed-in grok.com · model selectable per chat', url: 'https://grok.com/', linkText: 'Open Grok' },
  'qwen-web': { label: 'Qwen Web · signed-in chat.qwen.ai · coding, reasoning, translation', url: 'https://chat.qwen.ai/', linkText: 'Open Qwen' },
  'zai-web': { label: 'Z.ai Web · signed-in chat.z.ai · coding, technical tasks', url: 'https://chat.z.ai/', linkText: 'Open Z.ai' },
  'mistral-web': { label: 'Mistral Web · signed-in chat.mistral.ai · coding, productivity, chat', url: 'https://chat.mistral.ai/', linkText: 'Open Mistral' },
  'perplexity-web': { label: 'Perplexity Web · signed-in perplexity.ai · deep research, cited answers', url: 'https://www.perplexity.ai/', linkText: 'Open Perplexity' },
  'poe-web': { label: 'Poe Web · signed-in poe.com · multiple AI models in one site', url: 'https://poe.com/', linkText: 'Open Poe' },
  'arena-web': { label: 'Arena AI Web · signed-in arena.ai · compare AI model responses', url: 'https://arena.ai/', linkText: 'Open Arena' },
  'meta-web': { label: 'Meta AI Web · signed-in meta.ai · general chat, images', url: 'https://www.meta.ai/', linkText: 'Open Meta AI' },
  'duck-web': { label: 'Duck.ai Web · signed-in duck.ai · privacy-focused AI chat', url: 'https://duck.ai/', linkText: 'Open Duck.ai' },
}

function entriesToProcessLogs(entries: ThreadEntry[]): ProcessLogEntry[] {
  return entries.map((entry, index) => {
    const timestamp = formatLogTimestamp()
    switch (entry.kind) {
      case 'user':
        return {
          id: entry.id || `user-${index}`,
          time: Date.now(),
          timestamp,
          level: 'info',
          title: 'User message submitted',
          detail: entry.text,
          payload: entry.images?.length ? { imagesCount: entry.images.length } : undefined,
        }
      case 'assistant':
        return {
          id: entry.id || `assistant-${index}`,
          time: Date.now(),
          timestamp,
          level: 'success',
          title: 'Assistant response',
          subtitle: entry.streaming ? 'Streaming…' : 'Completed',
          detail: entry.text,
        }
      case 'reasoning':
        return {
          id: entry.id || `reasoning-${index}`,
          time: Date.now(),
          timestamp,
          level: 'phase',
          title: 'Reasoning thought',
          detail: entry.text,
        }
      case 'tool':
        return {
          id: entry.id || `tool-${index}`,
          time: Date.now(),
          timestamp,
          level: 'tool',
          title: `Tool: ${entry.name}`,
          subtitle: entry.status,
          detail: typeof entry.result === 'string' ? entry.result : JSON.stringify(entry.result, null, 2),
          payload: entry.args,
        }
      case 'approval':
        return {
          id: entry.id || `approval-${index}`,
          time: Date.now(),
          timestamp,
          level: 'warn',
          title: `Approval requested: ${entry.toolName}`,
          subtitle: entry.resolved ?? 'pending',
          detail: entry.reason,
        }
      case 'question':
        return {
          id: entry.id || `question-${index}`,
          time: Date.now(),
          timestamp,
          level: 'warn',
          title: 'Question requested by agent',
          payload: entry.questions,
        }
      case 'notice':
        return {
          id: entry.id || `notice-${index}`,
          time: Date.now(),
          timestamp,
          level: entry.tone === 'error' ? 'error' : 'info',
          title: `Notice: ${entry.text}`,
          subtitle: entry.tone,
        }
      case 'context':
        return {
          id: entry.id || `context-${index}`,
          time: Date.now(),
          timestamp,
          level: 'info',
          title: `Context: ${entry.source}`,
          detail: entry.text,
        }
      case 'todo':
        return {
          id: entry.id || `todo-${index}`,
          time: Date.now(),
          timestamp,
          level: 'status',
          title: `Todo list (${entry.items.length} items)`,
          payload: entry.items,
        }
      default:
        return {
          id: `entry-${index}`,
          time: Date.now(),
          timestamp,
          level: 'info',
          title: 'Session entry',
        }
    }
  })
}

export function ChatPanel({ status, workspaceRoot, workspaceName, workspaceSelected, workspaceProjectId, onOpenWorkspace, sessionsCollapsed, threadCollapsed, onToggleThreadCollapsed, onSessionsWidthChange, sessionProjectScope, projects, onSelectProject, onError, onOpenSettings, onOpenFile, onOpenLink, externalPrompt, onExternalPromptConsumed, incomingImage, onIncomingImageConsumed, sessionOpenRequest, onSessionOpenConsumed, elementAttachmentVersion, onGitEditableChange, onActivateBrowserTab, workspaceProfile = 'general', onReviewAll, pendingScriptRun, onPendingScriptRunConsumed }: ChatPanelProps) {
  const [sessions, setSessions] = useState<SessionSummary[]>([])
  const [collapsedSessionParents, setCollapsedSessionParents] = useState<Set<string>>(new Set())
  const [activeSessionId, setActiveSessionId] = useState<string | null>(null)
  const [splitMode, setSplitMode] = useState(false)
  const [splitPanes, setSplitPanes] = useState<SplitPaneItem[]>(readStoredSplitPanes)
  const [terminalOpen, setTerminalOpen] = useState(false)
  const [logsOpen, setLogsOpen] = useState(false)
  const [sessionLogs, setSessionLogs] = useState<Record<string, ProcessLogEntry[]>>({})
  const [threads, setThreads] = useState<Record<string, ThreadEntry[]>>({})
  const [busySessions, setBusySessions] = useState<Set<string>>(new Set())
  const [submitting, setSubmitting] = useState(false)
  const [models, setModels] = useState<SessionModels | null>(null)
  const [modelCatalogState, setModelCatalogState] = useState<ModelCatalogState>('idle')
  const [providerRoutes, setProviderRoutes] = useState<ModelProvider[]>([])
  const [providerPings, setProviderPings] = useState<Record<string, PingEntry>>({})
  const [permissionMode, setPermissionMode] = useState('workspace-write')
  const [planMode, setPlanMode] = useState(false)
  const [gitStatus, setGitStatus] = useState<GitStatusSnapshot | null>(null)
  const [worktreeMode, setWorktreeMode] = useState<ThreadWorktreeMode>('local')
  const [sessionWorktrees, setSessionWorktrees] = useState<Record<string, SessionWorktreeInfo>>({})
  const [activeWorktreeStatus, setActiveWorktreeStatus] = useState<SessionWorktreeStatus | null>(null)
  const [worktreeBusy, setWorktreeBusy] = useState(false)
  const [worktreeError, setWorktreeError] = useState<string | null>(null)
  const [pendingEngineHandoff, setPendingEngineHandoff] = useState<{
    targetEngineId: string
    targetEngineName: string
    capsule: ThreadHandoffCapsule
  } | null>(null)
  const [handoffSubmitting, setHandoffSubmitting] = useState(false)
  const checkpointClient = useMemo(() => getWindowGitCheckpointClient(), [])
  const gitWorktreeApi = useMemo(() => getWindowGitWorktreeApi(), [])
  const [prompt, setPrompt] = useState('')
  const [pendingImages, setPendingImages] = useState<string[]>([])
  const [pendingFiles, setPendingFiles] = useState<HarnessRunFile[]>([])
  const fileInputRef = useRef<HTMLInputElement | null>(null)
  const folderInputRef = useRef<HTMLInputElement | null>(null)
  const [previewPendingImage, setPreviewPendingImage] = useState<{ url: string; alt: string } | null>(null)
  const [harnessSessionsLoaded, setHarnessSessionsLoaded] = useState(false)
  const [sessionListError, setSessionListError] = useState<string | null>(null)
  const sessionListRequestRef = useRef<Promise<void> | null>(null)
  const sessionListRerunRef = useRef(false)
  const sessionListUserInitiatedRef = useRef(false)
  const [engineSessionsLoaded, setEngineSessionsLoaded] = useState(false)
  const [permissionMenuOpen, setPermissionMenuOpen] = useState(false)
  const [modelMenuOpen, setModelMenuOpen] = useState(false)
  const [modelMenuPane, setModelMenuPane] = useState<ModelMenuPane>('root')
  const [contextMenuOpen, setContextMenuOpen] = useState(false)
  const [mentionCaret, setMentionCaret] = useState(0)
  const [mentionDismissed, setMentionDismissed] = useState<string | null>(null)
  const [mentionIndex, setMentionIndex] = useState(0)
  const [skillItems, setSkillItems] = useState<SkillSuggestion[]>([])
  const [skillsState, setSkillsState] = useState<'idle' | 'loading' | 'ready' | 'unavailable'>('idle')
  const [fileItems, setFileItems] = useState<WorkspaceSuggestion[]>([])
  const [browserPlatform, setBrowserPlatform] = useState<BrowserPlatformState | null>(null)
  const [elementChips, setElementChips] = useState<ExternalElementAttachmentView[]>([])
  // Catalog-driven engine support: non-harness engines (e.g. the direct Codex
  // CLI) appear as extra "New … chat" actions and extra sidebar sections.
  const [engines, setEngines] = useState<CodingEngineDescriptor[]>([])
  const [engineSessions, setEngineSessions] = useState<EngineSessionSummary[]>([])
  // Engine id for a chat that is drafted but not created yet; the session is
  // created by the first send (router-side), never via gateway session.create.
  const [draftEngineId, setDraftEngineId] = useState<string | null>(() => {
    try {
      const saved = localStorage.getItem(PREFERRED_CHAT_ENGINE_STORAGE_KEY)
      return saved && saved !== ND_HARNESS_ENGINE_ID ? saved : null
    } catch {
      return null
    }
  })

  useEffect(() => {
    const onPreferredChanged = (): void => {
      try {
        const saved = localStorage.getItem(PREFERRED_CHAT_ENGINE_STORAGE_KEY)
        const engineId = saved && saved !== ND_HARNESS_ENGINE_ID ? saved : null
        if (activeSessionId === null) {
          setDraftEngineId(engineId)
        }
      } catch {
        // ignore
      }
    }
    window.addEventListener('nd-dsh-preferred-engine-changed', onPreferredChanged)
    window.addEventListener('storage', onPreferredChanged)
    return () => {
      window.removeEventListener('nd-dsh-preferred-engine-changed', onPreferredChanged)
      window.removeEventListener('storage', onPreferredChanged)
    }
  }, [activeSessionId])
  // Dedicated terminal session that hosts the interactive `agy` TUI for native
  // account switching (/logout); independent from per-chat terminals.
  const [switchAccountTerminalOpen, setSwitchAccountTerminalOpen] = useState(false)
  // Native model selection for engines that expose a catalog.
  // `null` asks the adapter to use its native configured default.
  const [engineModels, setEngineModels] = useState<EngineModelOption[]>([])
  const [engineModelSelections, setEngineModelSelections] = useState<Record<string, string | null>>({})
  const [engineModelMenuOpen, setEngineModelMenuOpen] = useState(false)
  // GUI for the ZCode CLI's own model-provider config (~/.zcode/cli/config.json);
  // opened from the ZCode runtime error card and the engine model menu.
  const [zcodeConfigOpen, setZcodeConfigOpen] = useState(false)
  // Chat archival lives ND-side; the sidebar filters on it and each thread
  // card gets a direct hover action that toggles it (harness and engine chats alike).
  const [showArchived, setShowArchived] = useState(false)
  // Chats from every engine share one sidebar; grouped is the readable default and
  // the flat list is the opt-out.
  const [groupByDate, setGroupByDate] = useState(readStoredGroupByDate)
  const [projectExpanded, setProjectExpanded] = useState<Record<string, boolean>>(readStoredProjectExpanded)
  const [archiveAllIds, setArchiveAllIds] = useState<string[] | null>(null)
  const [archivingAll, setArchivingAll] = useState(false)
  // ChatGPT Project binding is optional: unbound chats start on the ChatGPT home page.
  const [chatGptProjectBinding, setChatGptProjectBinding] = useState<ChatGptProjectBinding | null>(null)
  const [chatGptProjectModalOpen, setChatGptProjectModalOpen] = useState(false)
  // Gemini Gem binding is optional: unbound chats use the default Gemini conversation.
  const [geminiGemBinding, setGeminiGemBinding] = useState<GeminiGemBinding | null>(null)
  const [geminiGemModalOpen, setGeminiGemModalOpen] = useState(false)
  // A Shield-blocked send is held here so the review dialog can re-deliver it
  // with a one-turn override that never changes saved settings.
  const [shieldReview, setShieldReview] = useState<{
    payload: PromptShieldBlockedPayload
    prompt: string
    options: HarnessRunOptions
    draftEngine: string | null
  } | null>(null)
  const [geminiModeSettings, setGeminiModeSettings] = useState<WebBrowserModeSettings>({ mode: 'auto', agentFallback: false, visualRecovery: true })
  const [chatGptModeSettings, setChatGptModeSettings] = useState<WebBrowserModeSettings>({ mode: 'auto', agentFallback: false, visualRecovery: true })
  const [deepSeekModeSettings, setDeepSeekModeSettings] = useState<WebBrowserModeSettings>({ mode: 'auto', agentFallback: false, visualRecovery: true })
  const [grokModeSettings, setGrokModeSettings] = useState<WebBrowserModeSettings>({ mode: 'auto', agentFallback: false, visualRecovery: true })
  const [genericModeSettings, setGenericModeSettings] = useState<Record<string, WebBrowserModeSettings>>({})

  const scrollRef = useRef<HTMLDivElement>(null)
  const textareaRef = useRef<HTMLTextAreaElement>(null)
  // Session id another surface explicitly asked to open; the archived-view
  // fallback must reveal it instead of bouncing to a different chat.
  const explicitSessionOpenRef = useRef<string | null>(null)

  // Composer grows with its content up to the CSS max-height, then scrolls.
  const autosizeComposer = (): void => {
    const el = textareaRef.current
    if (!el) return
    el.style.height = 'auto'
    el.style.height = `${el.scrollHeight}px`
  }
  useEffect(() => {
    autosizeComposer()
  }, [prompt])
  // A pane resize can rewrap the placeholder or typed text; keep the measured
  // height in sync instead of leaving a stale scrollbar.
  useEffect(() => {
    const el = textareaRef.current
    if (!el) return
    let width = el.clientWidth
    const observer = new ResizeObserver(() => {
      if (el.clientWidth === width) return
      width = el.clientWidth
      autosizeComposer()
    })
    observer.observe(el)
    return () => observer.disconnect()
  }, [])
  const menuRef = useRef<HTMLDivElement>(null)

  useEffect(() => {
    const onShortcut = (event: globalThis.KeyboardEvent): void => {
      if (!(event.ctrlKey || event.metaKey) || event.key !== '`') return
      event.preventDefault()
      if (activeSessionId) setTerminalOpen((open) => !open)
    }
    window.addEventListener('keydown', onShortcut)
    return () => window.removeEventListener('keydown', onShortcut)
  }, [activeSessionId])

  const activeSession = useMemo(() => sessions.find((s) => s.sessionId === activeSessionId) ?? null, [sessions, activeSessionId])
  const entries = useMemo(() => threads[activeSessionId ?? ''] ?? [], [threads, activeSessionId])
  const changedFiles = useMemo(() => collectChangedFiles(entries), [entries])
  const activeSessionLogs = useMemo(() => {
    const sid = activeSessionId ?? 'draft'
    const existing = sessionLogs[sid]
    if (existing && existing.length > 0) return existing
    return entriesToProcessLogs(entries)
  }, [activeSessionId, sessionLogs, entries])
  const threadContext = useMemo(() => collectThreadContext(entries), [entries])
  const busy = busySessions.has(activeSessionId ?? '') || Boolean(activeSession?.running) || Boolean(engineSessions.find((session) => session.sessionId === activeSessionId)?.running)
  // Messages sent while this session is working wait here and go out when the
  // turn ends; Harness chats can also steer one into the running turn.
  const [queuedMessages, setQueuedMessages] = useState<Record<string, QueuedChatMessage[]>>({})
  const [steeringIds, setSteeringIds] = useState<ReadonlySet<string>>(() => new Set())
  const steeringRef = useRef<Set<string>>(new Set())
  // A manual Stop holds the queue instead of auto-running it: the user asked
  // for silence, so the next turn waits for an explicit Send.
  const heldSessionsRef = useRef<Set<string>>(new Set())
  // One drain per observed turn end. Consuming the request before the send
  // keeps a just-started turn from also draining the item after it.
  const drainRequestsRef = useRef<Set<string>>(new Set())
  const queuedForActive = activeSessionId ? queuedMessages[activeSessionId] ?? [] : []
  const dropQueued = useCallback((sessionId: string): void => {
    heldSessionsRef.current.delete(sessionId)
    drainRequestsRef.current.delete(sessionId)
    setQueuedMessages((current) => {
      if (!(sessionId in current)) return current
      const next = { ...current }
      delete next[sessionId]
      return next
    })
  }, [])
  useEffect(() => {
    const loaded = activeSessionId === null || threads[activeSessionId] !== undefined
    onGitEditableChange?.(loaded && !submitting && busySessions.size === 0 && !entries.some((entry) => entry.kind === 'user' || entry.kind === 'assistant'))
    return () => onGitEditableChange?.(false)
  }, [activeSessionId, submitting, busySessions, entries, threads, onGitEditableChange])
  // Elapsed wall-clock time for the active session's current turn; drives the
  // "Working for 2m 14s" hint next to the thinking indicator.
  const [busyElapsedMs, setBusyElapsedMs] = useState(0)
  useEffect(() => {
    if (!busy) {
      setBusyElapsedMs(0)
      return
    }
    const startedAt = Date.now()
    setBusyElapsedMs(0)
    const timer = window.setInterval(() => setBusyElapsedMs(Date.now() - startedAt), 1000)
    return () => window.clearInterval(timer)
  }, [busy])
  // Non-harness sessions (and drafts of one) hide harness-only composer controls.
  const engineSessionIds = useMemo(() => new Set(engineSessions.map((session) => session.sessionId)), [engineSessions])
  const activeEngineSession = activeSessionId !== null ? engineSessions.find((session) => session.sessionId === activeSessionId) : undefined
  const activeSessionWorktree = activeSessionId !== null ? (sessionWorktrees[activeSessionId] ?? null) : null
  const terminalCwd = activeSessionWorktree?.worktreePath ?? activeSession?.cwd ?? activeEngineSession?.cwd
  const worktreeBranches = useMemo<Readonly<Record<string, string>>>(() => {
    const map: Record<string, string> = {}
    for (const [sid, info] of Object.entries(sessionWorktrees)) {
      map[sid] = info.branch
    }
    return map
  }, [sessionWorktrees])
  const isGitRepo = Boolean(gitStatus?.repoRoot)
  const worktreeLocked = Boolean(activeSessionId && entries.length > 0 && !activeSessionWorktree)

  const refreshGitSnapshot = useCallback((): void => {
    void window.ndDsh.git.refresh().then(setGitStatus).catch(() => undefined)
  }, [])

  useEffect(() => {
    let alive = true
    void window.ndDsh.git.state()
      .then((snapshot) => { if (alive) setGitStatus(snapshot) })
      .catch(() => { if (alive) setGitStatus(null) })
    const offGit = window.ndDsh.git.onState((snapshot) => {
      if (alive) setGitStatus(snapshot)
    })
    return () => {
      alive = false
      offGit()
    }
  }, [workspaceRoot])

  const worktreeListReqRef = useRef(0)
  const sessionWorktreesRef = useRef<Record<string, SessionWorktreeInfo>>(sessionWorktrees)
  sessionWorktreesRef.current = sessionWorktrees

  const refreshSessionWorktrees = useCallback(async (): Promise<void> => {
    const reqId = ++worktreeListReqRef.current
    if (!gitWorktreeApi?.worktreeList) return
    try {
      const items = await gitWorktreeApi.worktreeList()
      if (worktreeListReqRef.current !== reqId) return
      const next: Record<string, SessionWorktreeInfo> = {}
      for (const item of items) {
        next[item.sessionId] = item
      }
      setSessionWorktrees(next)
    } catch {
      // Non-Git workspace or bridge unavailable; keep empty cleanly.
    }
  }, [gitWorktreeApi])

  const activeSessionIdRef = useRef<string | null>(activeSessionId)
  activeSessionIdRef.current = activeSessionId
  const worktreeStatusReqRef = useRef(0)

  const refreshActiveWorktreeStatus = useCallback(async (sessionId: string, worktreeSessionIdOverride?: string): Promise<void> => {
    const reqId = ++worktreeStatusReqRef.current
    const wtSessionId = worktreeSessionIdOverride ?? sessionWorktreesRef.current[sessionId]?.sessionId ?? sessionId
    if (!gitWorktreeApi?.worktreeStatus) {
      if (activeSessionIdRef.current === sessionId) setActiveWorktreeStatus(null)
      return
    }
    try {
      const next = await gitWorktreeApi.worktreeStatus(wtSessionId)
      if (worktreeStatusReqRef.current === reqId && activeSessionIdRef.current === sessionId) {
        setActiveWorktreeStatus(next)
      }
    } catch {
      if (worktreeStatusReqRef.current === reqId && activeSessionIdRef.current === sessionId) {
        setActiveWorktreeStatus(null)
      }
    }
  }, [gitWorktreeApi])

  useEffect(() => {
    void refreshSessionWorktrees()
    return () => {
      worktreeListReqRef.current += 1
    }
  }, [refreshSessionWorktrees, workspaceRoot])

  useEffect(() => {
    setWorktreeError(null)
    setWorktreeBusy(false)
    if (!activeSessionId) {
      setActiveWorktreeStatus(null)
      return
    }
    const existing = sessionWorktrees[activeSessionId]
    if (existing) {
      setWorktreeMode('worktree')
      void refreshActiveWorktreeStatus(activeSessionId, existing.sessionId)
      return
    }
    setActiveWorktreeStatus(null)
    if (entries.length > 0) {
      setWorktreeMode('local')
    }
  }, [activeSessionId, sessionWorktrees, entries.length, refreshActiveWorktreeStatus])

  // Opening a script from Quick Launcher reveals the session terminal so it runs in the thread's cwd.
  useEffect(() => {
    if (!pendingScriptRun) return
    setSplitMode(false)
    setTerminalOpen(true)
  }, [pendingScriptRun])

  const handleApplyWorktreeToBase = useCallback(async (): Promise<void> => {
    const targetSessionId = activeSessionId
    if (!targetSessionId || !gitWorktreeApi?.worktreeApply) return
    const wtSessionId = activeSessionWorktree?.sessionId ?? targetSessionId
    setWorktreeBusy(true)
    setWorktreeError(null)
    try {
      await gitWorktreeApi.worktreeApply(wtSessionId)
      if (activeSessionIdRef.current === targetSessionId) {
        await refreshActiveWorktreeStatus(targetSessionId, wtSessionId)
      }
      refreshGitSnapshot()
    } catch (cause) {
      const msg = cause instanceof Error ? cause.message : String(cause)
      if (activeSessionIdRef.current === targetSessionId) setWorktreeError(msg)
      onError(msg)
    } finally {
      if (activeSessionIdRef.current === targetSessionId) setWorktreeBusy(false)
    }
  }, [activeSessionId, activeSessionWorktree?.sessionId, gitWorktreeApi, onError, refreshActiveWorktreeStatus, refreshGitSnapshot])

  const handleRemoveWorktree = useCallback(async (force?: boolean): Promise<void> => {
    const targetSessionId = activeSessionId
    if (!targetSessionId || !gitWorktreeApi?.worktreeRemove) return
    const wtSessionId = activeSessionWorktree?.sessionId ?? targetSessionId
    setWorktreeBusy(true)
    setWorktreeError(null)
    try {
      await gitWorktreeApi.worktreeRemove(wtSessionId, force ? { force: true } : undefined)
      setSessionWorktrees((current) => {
        if (!(targetSessionId in current) && !(wtSessionId in current)) return current
        const next = { ...current }
        delete next[targetSessionId]
        delete next[wtSessionId]
        return next
      })
      if (activeSessionIdRef.current === targetSessionId) {
        setActiveWorktreeStatus(null)
        setWorktreeMode('local')
      }
      refreshGitSnapshot()
    } catch (cause) {
      const msg = cause instanceof Error ? cause.message : String(cause)
      if (activeSessionIdRef.current === targetSessionId) setWorktreeError(msg)
      onError(msg)
    } finally {
      if (activeSessionIdRef.current === targetSessionId) setWorktreeBusy(false)
    }
  }, [activeSessionId, activeSessionWorktree?.sessionId, gitWorktreeApi, onError, refreshGitSnapshot])

  const activeEngineId = activeEngineSession
    ? activeEngineSession.engineId
    : activeSessionId === null && draftEngineId !== null
      ? draftEngineId
      : ND_HARNESS_ENGINE_ID
  const onHarnessThread = activeEngineId === ND_HARNESS_ENGINE_ID
  // Only the Harness runtime admits a prompt into a running turn; vendor CLIs
  // and web engines stay queue-only.
  const canSteer = onHarnessThread && activeSessionId !== null
  const supportsEngineModels = activeEngineId === ANTIGRAVITY_ENGINE_ID || activeEngineId === CODEX_CLI_ENGINE_ID || activeEngineId === ZCODE_CLI_ENGINE_ID || activeEngineId === ND_NATIVE_ENGINE_ID || activeEngineId === PI_CODING_ENGINE_ID || activeEngineId === OPENCODE_CLI_ENGINE_ID || activeEngineId === GEMINI_WEB_ENGINE_ID || activeEngineId === AISTUDIO_WEB_ENGINE_ID || activeEngineId === DEEPSEEK_WEB_ENGINE_ID || activeEngineId === GROK_WEB_ENGINE_ID
  const engineModel = engineModelSelections[activeEngineId] ?? null
  const engineModelDefaultLabel = activeEngineId === GEMINI_WEB_ENGINE_ID || activeEngineId === AISTUDIO_WEB_ENGINE_ID ? 'AI Studio default' : activeEngineId === DEEPSEEK_WEB_ENGINE_ID ? 'DeepSeek default' : activeEngineId === GROK_WEB_ENGINE_ID ? 'Grok default' : 'Native default'
  const engineModelDefaultHint = activeEngineId === GEMINI_WEB_ENGINE_ID || activeEngineId === AISTUDIO_WEB_ENGINE_ID ? 'whatever Google AI Studio / Gemini has selected' : activeEngineId === DEEPSEEK_WEB_ENGINE_ID ? 'whatever DeepSeek has selected' : activeEngineId === GROK_WEB_ENGINE_ID ? 'whatever Grok has selected' : 'whatever the CLI is configured with'
  const engineModelIdleLabel = activeEngineId === GEMINI_WEB_ENGINE_ID || activeEngineId === AISTUDIO_WEB_ENGINE_ID ? 'AI Studio default' : activeEngineId === DEEPSEEK_WEB_ENGINE_ID ? 'DeepSeek default' : activeEngineId === GROK_WEB_ENGINE_ID ? 'Grok default' : 'Native model'
  const setEngineModel = (model: string | null): void => {
    setEngineModelSelections((current) => ({ ...current, [activeEngineId]: model }))
  }
  const activeEngineName = engines.find((engine) => engine.id === activeEngineId)?.name
    ?? (activeEngineId === ND_HARNESS_ENGINE_ID ? 'ND Harness' : activeEngineId)
  const activeWorkspaceRoot = workspaceRoot ?? terminalCwd ?? ''
  const currentProjectName = workspaceName ?? ''
  // A root bound to a listed project is already shown in PROJECTS with its ACTIVE
  // badge; only a standalone folder needs its own row here.
  const showWorkspaceRow = workspaceSelected && !(workspaceProjectId && projects?.some((project) => project.id === workspaceProjectId))

  const refreshChatGptProjectBinding = useCallback(async (): Promise<void> => {
    if (!activeWorkspaceRoot) return
    try {
      const binding = await window.ndDsh?.chatGptWeb?.getProjectBinding(activeWorkspaceRoot)
      setChatGptProjectBinding(binding ?? null)
    } catch {
      setChatGptProjectBinding(null)
    }
  }, [activeWorkspaceRoot])

  useEffect(() => {
    if (activeEngineId === CHATGPT_WEB_ENGINE_ID) {
      void refreshChatGptProjectBinding()
      void window.ndDsh?.chatGptWeb?.getModeSettings?.().then((settings) => {
        if (settings) setChatGptModeSettings(settings)
      })
    }
  }, [activeEngineId, activeWorkspaceRoot, refreshChatGptProjectBinding])

  const refreshGeminiGemBinding = useCallback(async (): Promise<void> => {
    if (!activeWorkspaceRoot) return
    try {
      const binding = await window.ndDsh?.geminiWeb?.getGemBinding(activeWorkspaceRoot)
      setGeminiGemBinding(binding ?? null)
    } catch {
      setGeminiGemBinding(null)
    }
  }, [activeWorkspaceRoot])

  useEffect(() => {
    if (activeEngineId === GEMINI_WEB_ENGINE_ID || activeEngineId === AISTUDIO_WEB_ENGINE_ID) {
      void refreshGeminiGemBinding()
      void window.ndDsh?.geminiWeb?.getModeSettings?.().then((settings) => {
        if (settings) setGeminiModeSettings(settings)
      })
    }
  }, [activeEngineId, activeWorkspaceRoot, refreshGeminiGemBinding])

  const handleSelectGeminiMode = useCallback(async (mode: WebBrowserMode) => {
    try {
      const updated = await window.ndDsh?.geminiWeb?.setModeSettings?.({ mode })
      if (updated) setGeminiModeSettings(updated)
    } catch {
      // ignore
    }
  }, [])
  const handleSelectChatGptMode = useCallback(async (mode: WebBrowserMode) => {
    try {
      const updated = await window.ndDsh?.chatGptWeb?.setModeSettings?.({ mode })
      if (updated) setChatGptModeSettings(updated)
    } catch {
      // ignore
    }
  }, [])
  useEffect(() => {
    if (activeEngineId === DEEPSEEK_WEB_ENGINE_ID) {
      void window.ndDsh?.deepseekWeb?.getModeSettings?.().then((settings) => {
        if (settings) setDeepSeekModeSettings(settings)
      })
    }
  }, [activeEngineId])
  const handleSelectDeepSeekMode = useCallback(async (mode: WebBrowserMode) => {
    try {
      const updated = await window.ndDsh?.deepseekWeb?.setModeSettings?.({ mode })
      if (updated) setDeepSeekModeSettings(updated)
    } catch {
      // ignore
    }
  }, [])
  useEffect(() => {
    if (activeEngineId === GROK_WEB_ENGINE_ID) {
      void window.ndDsh?.grokWeb?.getModeSettings?.().then((settings) => {
        if (settings) setGrokModeSettings(settings)
      })
    }
  }, [activeEngineId])
  const handleSelectGrokMode = useCallback(async (mode: WebBrowserMode) => {
    try {
      const updated = await window.ndDsh?.grokWeb?.setModeSettings?.({ mode })
      if (updated) setGrokModeSettings(updated)
    } catch {
      // ignore
    }
  }, [])
  useEffect(() => {
    if (activeEngineId && activeEngineId in WEB_ENGINE_INFO && activeEngineId !== GROK_WEB_ENGINE_ID) {
      void window.ndDsh?.webEngine?.getModeSettings?.(activeEngineId).then((settings) => {
        if (settings) setGenericModeSettings((prev) => ({ ...prev, [activeEngineId]: settings }))
      })
    }
  }, [activeEngineId])
  const handleSelectWebEngineMode = useCallback(async (engineId: string, mode: WebBrowserMode) => {
    try {
      if (engineId === GROK_WEB_ENGINE_ID) {
        const updated = await window.ndDsh?.grokWeb?.setModeSettings?.({ mode })
        if (updated) setGrokModeSettings(updated)
      } else {
        const updated = await window.ndDsh?.webEngine?.setModeSettings?.(engineId, { mode })
        if (updated) setGenericModeSettings((prev) => ({ ...prev, [engineId]: updated }))
      }
    } catch {
      // ignore
    }
  }, [])
  // Extra chat engines come straight from the catalog; unavailable ones never render.
  const chatEngines = useMemo(() => engines.filter((engine) => engine.available && engine.id !== ND_HARNESS_ENGINE_ID), [engines])
  // Header engine selector shows only active or available/enabled engines.
  const headerEngines = useMemo(
    () => engines.filter((engine) => engine.id !== ND_HARNESS_ENGINE_ID && (engine.available || engine.id === activeEngineId)),
    [engines, activeEngineId],
  )
  // Both listings arrive pre-annotated with ND archive flags; the sidebar
  // shows one bucket at a time. Run attribution narrows each bucket to the
  // active project's sessions (unattributed manual chats always stay).
  //
  // The scoped pair below drives everything that must respect the *active*
  // project — auto-selecting a chat when you switch, and what "archive all"
  // covers. The chat list itself is no longer scoped: it shows every project as
  // its own collapsible section, so it reads from the `listed*` pair instead.
  const activeProjectId = sessionProjectScope?.activeProjectId
  const sessionProjects = sessionProjectScope?.sessionProjects ?? EMPTY_SESSION_PROJECTS
  const visibleSessions = useMemo(
    () => filterSessionsInProjectScope(sessions, activeProjectId, sessionProjects)
      .filter((session) => (showArchived ? session.archived === true : session.archived !== true)),
    [sessions, showArchived, activeProjectId, sessionProjects],
  )
  const visibleEngineSessions = useMemo(
    () => filterSessionsInProjectScope(engineSessions, activeProjectId, sessionProjects)
      .filter((session) => (showArchived ? session.archived === true : session.archived !== true)),
    [engineSessions, showArchived, activeProjectId, sessionProjects],
  )
  const listedSessions = useMemo(
    () => sessions.filter((session) => (showArchived ? session.archived === true : session.archived !== true)),
    [sessions, showArchived],
  )
  const listedEngineSessions = useMemo(
    () => engineSessions.filter((session) => (showArchived ? session.archived === true : session.archived !== true)),
    [engineSessions, showArchived],
  )
  const listedHarnessSessions = useMemo(
    () => listedSessions.filter((session) => !session.blank || session.sessionId === activeSessionId),
    [listedSessions, activeSessionId],
  )
  const listedTree = useMemo(() => buildSessionTree(listedHarnessSessions), [listedHarnessSessions])
  const chatSections = useMemo(
    () => groupSessionsByProject(
      projects ?? [], listedTree, listedHarnessSessions, listedEngineSessions, sessionProjects, Date.now(),
    ),
    [projects, listedTree, listedHarnessSessions, listedEngineSessions, sessionProjects],
  )
  const totalListedChats = useMemo(
    () => chatSections.reduce((sum, section) => sum + section.entries.length, 0),
    [chatSections],
  )
  const archiveableIds = useMemo(
    () => showArchived ? [] : archiveableVisibleSessionIds(visibleSessions, visibleEngineSessions, activeSessionId),
    [showArchived, visibleSessions, visibleEngineSessions, activeSessionId],
  )

  const sessionsLoaded = (harnessSessionsLoaded && engineSessionsLoaded)
    || (engineSessionsLoaded && visibleEngineSessions.length > 0)
    || (harnessSessionsLoaded && visibleSessions.length > 0)

  const loadSessionListOnce = useCallback(async (): Promise<void> => {
    let timer: ReturnType<typeof setTimeout> | undefined
    try {
      const result = await Promise.race([
        window.ndDsh.dsh.rpc('session.list', {}),
        new Promise<never>((_, reject) => {
          timer = setTimeout(() => reject(new Error(SESSION_LIST_TIMEOUT_MESSAGE)), SESSION_LIST_TIMEOUT_MS)
        }),
      ])
      const items = ((result.value ?? {}) as { items?: SessionSummary[] }).items ?? []
      setSessions(items)
      setBusySessions((current) => {
        const next = new Set(current)
        for (const session of items) {
          if (session.running) next.add(session.sessionId)
          else next.delete(session.sessionId)
        }
        return next
      })
      setHarnessSessionsLoaded(true)
      setSessionListError(null)
      setActiveSessionId((current) => {
        if (current !== null) return current
        if (draftEngineId !== null) return null
        return items[0]?.sessionId ?? null
      })
    } catch (cause) {
      setHarnessSessionsLoaded(true)
      const message = cause instanceof Error ? cause.message : String(cause)
      setSessionListError(message)
      // Background refreshes keep the last list and report inline; only an explicit refresh raises a toast.
      if (sessionListUserInitiatedRef.current) onError(message)
    } finally {
      clearTimeout(timer)
    }
  }, [onError, draftEngineId])

  /** Coalesces overlapping refreshes into one request plus at most one follow-up. */
  const refreshSessions = useCallback((options: { userInitiated?: boolean } = {}): Promise<void> => {
    if (options.userInitiated) sessionListUserInitiatedRef.current = true
    if (sessionListRequestRef.current) {
      sessionListRerunRef.current = true
      return sessionListRequestRef.current
    }
    const request = (async () => {
      try {
        do {
          sessionListRerunRef.current = false
          await loadSessionListOnce()
        } while (sessionListRerunRef.current)
      } finally {
        sessionListRequestRef.current = null
        sessionListUserInitiatedRef.current = false
      }
    })()
    sessionListRequestRef.current = request
    return request
  }, [loadSessionListOnce])

  const loadHistory = useCallback(async (sessionId: string): Promise<void> => {
    try {
      const result = await window.ndDsh.dsh.rpc('session.history', { sessionId, maxMessages: 2_000 })
      const events = ((result.value ?? {}) as { events?: { event?: HistoryEventEnvelope }[] }).events ?? []
      const entries = foldHistory(events.flatMap((item) => (item.event ? [item.event] : [])))
      setThreads((current) => ({ ...current, [sessionId]: entries }))
    } catch (cause) {
      onError(cause instanceof Error ? cause.message : String(cause))
    }
  }, [onError])

  // Engine catalog + non-harness sessions: optional surfaces that never block
  // the primary chat panel when unavailable.
  useEffect(() => {
    void window.ndDsh.engines.list().then(setEngines).catch(() => undefined)
  }, [])

  // Error frames resolve asynchronously; compare against the live draft rather
  // than the value captured when the frame arrived.
  const draftEngineRef = useRef(draftEngineId)
  draftEngineRef.current = draftEngineId

  const refreshEngineSessions = useCallback(async (): Promise<EngineSessionSummary[]> => {
    try {
      const items = await window.ndDsh.engines.sessions()
      setEngineSessions(items)
      setBusySessions((current) => {
        const next = new Set(current)
        for (const session of items) {
          if (session.running) next.add(session.sessionId)
          else next.delete(session.sessionId)
        }
        return next
      })
      setEngineSessionsLoaded(true)
      setActiveSessionId((current) => {
        if (current !== null) return current
        if (draftEngineId !== null) return null
        return items[0]?.sessionId ?? null
      })
      return items
    } catch {
      // Engine chat listing stays empty; not an error surface.
      setEngineSessionsLoaded(true)
      return []
    }
  }, [draftEngineId])

  useEffect(() => {
    void refreshEngineSessions()
  }, [refreshEngineSessions])

  // Another surface asked to open a specific session (Home chat card, Settings →
  // presets). Refresh both lists first so a just-created session exists in the
  // sidebar, then select it; consuming the request happens up front so a parent
  // re-render can never replay it.
  useEffect(() => {
    if (!sessionOpenRequest) return
    onSessionOpenConsumed?.()
    explicitSessionOpenRef.current = sessionOpenRequest.sessionId
    setShowArchived(false)
    setActiveSessionId(sessionOpenRequest.sessionId)
    if (splitMode) {
      setSplitPanes((current) => {
        const next = addSplitPane(current, sessionOpenRequest.sessionId)
        persistSplitPanes(next)
        return next
      })
    }
    void refreshSessions()
    void refreshEngineSessions()
  }, [sessionOpenRequest, onSessionOpenConsumed, refreshSessions, refreshEngineSessions, splitMode])

  /** Restore a non-harness thread by replaying its stored session events. */
  const loadEngineTranscript = useCallback(async (sessionId: string): Promise<void> => {
    try {
      const result = await window.ndDsh.engines.transcript(sessionId)
      const restored = foldHistory(result.events)
      setThreads((current) => ({ ...current, [sessionId]: restored }))
    } catch (cause) {
      onError(cause instanceof Error ? cause.message : String(cause))
    }
  }, [onError])

  // Staged external-element chips: compact labels above the composer; the
  // full element data rides along with the next prompt from the main process.
  const refreshElementChips = useCallback(async (): Promise<void> => {
    try {
      setElementChips(await window.ndDsh.capture.elementAttachments())
    } catch {
      // Attachments are optional context; never block the composer.
    }
  }, [])

  useEffect(() => {
    void refreshElementChips()
  }, [refreshElementChips, elementAttachmentVersion])

  const removeElementChip = useCallback(async (id: string): Promise<void> => {
    try {
      setElementChips(await window.ndDsh.capture.removeElement(id))
    } catch (cause) {
      onError(cause instanceof Error ? cause.message : String(cause))
    }
  }, [onError])

  const selectSession = useCallback((session: SessionSummary): void => {
    setDraftEngineId(null)
    setActiveSessionId(session.sessionId)
    if (splitMode) {
      setSplitPanes((current) => {
        const next = addSplitPane(current, session.sessionId)
        persistSplitPanes(next)
        return next
      })
    }
    if (!threads[session.sessionId]) void loadHistory(session.sessionId)
  }, [threads, loadHistory, splitMode])

  const selectEngineSession = useCallback((summary: EngineSessionSummary): void => {
    setDraftEngineId(null)
    setActiveSessionId(summary.sessionId)
    if (splitMode) {
      setSplitPanes((current) => {
        const next = addSplitPane(current, summary.sessionId)
        persistSplitPanes(next)
        return next
      })
    }
    if (summary.engineId in WEB_ENGINE_INFO) {
      // The engine owns (and persists) the tab mapping; it recreates the tab
      // when the user closed it or the app restarted.
      void window.ndDsh.engines.browserTab(summary.sessionId)
        .then((tabId) => { if (tabId) onActivateBrowserTab?.(tabId) })
        .catch(() => undefined)
    }
    if (!threads[summary.sessionId]) void loadEngineTranscript(summary.sessionId)
  }, [threads, loadEngineTranscript, onActivateBrowserTab, splitMode])

  // Archival is a desktop-side flag; refetching both listings re-applies the
  // annotated flags exactly like every other session mutation does.
  const setSessionArchived = useCallback(async (sessionId: string, archived: boolean): Promise<void> => {
    // Optimistically update renderer state immediately (0ms latency)
    setSessions((current) => current.map((s) => (s.sessionId === sessionId ? { ...s, archived } : s)))
    setEngineSessions((current) => current.map((s) => (s.sessionId === sessionId ? { ...s, archived } : s)))

    if (archived) {
      // An archived chat keeps no pending sends: restoring it later must not
      // fire a message the user queued before they put it away.
      dropQueued(sessionId)
    }
    if (archived && !showArchived && activeSessionId === sessionId) {
      const nextId = nextSessionAfterArchive(sessionId, [sessionId], sessions, engineSessions)
      setActiveSessionId(nextId)
    }

    try {
      await window.ndDsh.sessions.setArchived(sessionId, archived)
      await Promise.allSettled([refreshSessions(), refreshEngineSessions()])
    } catch (cause) {
      // Revert optimistic update on failure
      setSessions((current) => current.map((s) => (s.sessionId === sessionId ? { ...s, archived: !archived } : s)))
      setEngineSessions((current) => current.map((s) => (s.sessionId === sessionId ? { ...s, archived: !archived } : s)))
      onError(cause instanceof Error ? cause.message : String(cause))
    }
  }, [activeSessionId, showArchived, sessions, engineSessions, onError, refreshEngineSessions, refreshSessions])

  const confirmArchiveAll = useCallback(async (): Promise<void> => {
    const ids = archiveAllIds
    if (!ids || ids.length === 0 || archivingAll) return
    setArchivingAll(true)
    const idSet = new Set(ids)

    // Optimistically update both listings
    setSessions((current) => current.map((s) => (idSet.has(s.sessionId) ? { ...s, archived: true } : s)))
    setEngineSessions((current) => current.map((s) => (idSet.has(s.sessionId) ? { ...s, archived: true } : s)))
    if (!showArchived && activeSessionId && idSet.has(activeSessionId)) {
      setActiveSessionId(nextSessionAfterArchive(activeSessionId, ids, sessions, engineSessions))
    }
    for (const id of ids) dropQueued(id)
    setArchiveAllIds(null)

    try {
      await window.ndDsh.sessions.setArchivedMany(ids, true)
      await Promise.allSettled([refreshSessions(), refreshEngineSessions()])
    } catch (cause) {
      onError(cause instanceof Error ? cause.message : String(cause))
      await Promise.allSettled([refreshSessions(), refreshEngineSessions()])
    } finally {
      setArchivingAll(false)
    }
  }, [archiveAllIds, archivingAll, activeSessionId, showArchived, sessions, engineSessions, onError, refreshEngineSessions, refreshSessions])

  /** Draft a chat on a non-harness engine; creation happens on first send. */
  const startEngineDraft = useCallback((engineId: string): void => {
    try {
      if (engineId === ND_HARNESS_ENGINE_ID) {
        localStorage.removeItem(PREFERRED_CHAT_ENGINE_STORAGE_KEY)
      } else {
        localStorage.setItem(PREFERRED_CHAT_ENGINE_STORAGE_KEY, engineId)
      }
      window.dispatchEvent(new Event('nd-dsh-preferred-engine-changed'))
    } catch {
      // ignore
    }
    setDraftEngineId(engineId)
    setActiveSessionId(null)
  }, [])

  const handleNewSession = useCallback(async (): Promise<void> => {
    let preferred: string | null = null
    try {
      preferred = localStorage.getItem(PREFERRED_CHAT_ENGINE_STORAGE_KEY)
    } catch {
      // ignore
    }
    if (preferred && preferred !== ND_HARNESS_ENGINE_ID) {
      startEngineDraft(preferred)
      return
    }
    try {
      const result = await window.ndDsh.dsh.rpc('session.create', {})
      const sessionId = ((result.value ?? {}) as { sessionId?: string }).sessionId
      if (typeof sessionId !== 'string') throw new Error('session.create returned no session id')
      storeSessionProject(sessionId, activeProjectId ?? PERSONAL_PROJECT_ID)
      const created: SessionSummary = { sessionId, updatedAt: Date.now(), running: false, blank: true }
      setSessions((current) => [created, ...current])
      setThreads((current) => ({ ...current, [sessionId]: [] }))
      setActiveSessionId(sessionId)
      setDraftEngineId(null)
    } catch (cause) {
      onError(cause instanceof Error ? cause.message : String(cause))
    }
  }, [onError, startEngineDraft, activeProjectId])

  const applyBlankEngineSwitch = useCallback((engineId: string): void => {
    try {
      if (engineId === ND_HARNESS_ENGINE_ID) {
        localStorage.removeItem(PREFERRED_CHAT_ENGINE_STORAGE_KEY)
      } else {
        localStorage.setItem(PREFERRED_CHAT_ENGINE_STORAGE_KEY, engineId)
      }
      window.dispatchEvent(new Event('nd-dsh-preferred-engine-changed'))
    } catch {
      // ignore storage failure
    }
    if (engineId === ND_HARNESS_ENGINE_ID) {
      // Return to the default ND Agent thread without an eager session.create:
      // the session is created on first send, so selecting Default also works
      // while the Harness gateway is still starting or lacks a credential.
      setDraftEngineId(null)
      setActiveSessionId(null)
      return
    }
    startEngineDraft(engineId)
  }, [startEngineDraft])

  const handoffRequestSeqRef = useRef(0)

  const selectHeaderEngine = useCallback((engineId: string): void => {
    if (engineId === activeEngineId) return
    if (!hasHandoffContent(entries)) {
      applyBlankEngineSwitch(engineId)
      return
    }
    const targetEngineName = engines.find((engine) => engine.id === engineId)?.name
      ?? (engineId === ND_HARNESS_ENGINE_ID ? 'ND Harness' : engineId)
    const baseInput = {
      entries,
      sourceEngine: activeEngineName,
      targetEngine: targetEngineName,
      ...(activeSessionId ? { sessionId: activeSessionId } : {}),
      ...(activeSessionWorktree?.branch ?? gitStatus?.branch ? { branch: activeSessionWorktree?.branch ?? gitStatus?.branch ?? undefined } : {}),
      ...(activeSessionWorktree?.worktreePath ? { worktreePath: activeSessionWorktree.worktreePath } : {}),
      ...(activeWorkspaceRoot ? { workspaceRoot: activeWorkspaceRoot } : {}),
      changedFiles,
      ...(prompt.trim() ? { nextInstruction: prompt.trim() } : {}),
    }
    const initialCapsule = buildThreadHandoffCapsule(baseInput)
    const reqId = ++handoffRequestSeqRef.current
    setPendingEngineHandoff({ targetEngineId: engineId, targetEngineName, capsule: initialCapsule })

    if (activeSessionId && checkpointClient) {
      void checkpointClient.list(activeSessionId)
        .then((records) => {
          if (handoffRequestSeqRef.current !== reqId) return
          const latest = records.find((record) => record.label !== 'before-restore') ?? records[0]
          if (!latest) return
          const enriched = buildThreadHandoffCapsule({
            ...baseInput,
            latestCheckpointId: latest.id,
            latestCheckpointLabel: latest.label,
          })
          setPendingEngineHandoff((current) =>
            current && current.targetEngineId === engineId
              ? { ...current, capsule: enriched }
              : current,
          )
        })
        .catch(() => undefined)
    }
  }, [
    activeEngineId,
    activeEngineName,
    activeSessionId,
    activeSessionWorktree,
    activeWorkspaceRoot,
    applyBlankEngineSwitch,
    changedFiles,
    checkpointClient,
    engines,
    entries,
    gitStatus?.branch,
    prompt,
  ])

  const confirmEngineHandoff = useCallback(async (mode: 'send' | 'draft'): Promise<void> => {
    const handoff = pendingEngineHandoff
    if (!handoff || handoffSubmitting) return
    const { targetEngineId, capsule } = handoff
    const preservedWorktreePath = activeSessionWorktree?.worktreePath
    if (mode === 'draft') {
      setPendingEngineHandoff(null)
      applyBlankEngineSwitch(targetEngineId)
      setPrompt(capsule.prompt)
      requestAnimationFrame(() => textareaRef.current?.focus())
      return
    }
    setHandoffSubmitting(true)
    try {
      applyBlankEngineSwitch(targetEngineId)
      const effectivePermission = planMode ? PLAN_MODE_PERMISSION_MODE : permissionMode
      const runOptions: HarnessRunOptions = {
        permissionMode: effectivePermission,
        ...(targetEngineId !== ND_HARNESS_ENGINE_ID ? { engineId: targetEngineId } : {}),
        ...(preservedWorktreePath ? { workspaceCwd: preservedWorktreePath } : {}),
      }
      const result = await window.ndDsh.harness.run(capsule.prompt, runOptions)
      setPendingEngineHandoff(null)
      setPrompt('')
      storeSessionProject(result.sessionId, activeProjectId ?? PERSONAL_PROJECT_ID)
      setActiveSessionId(result.sessionId)
      if (targetEngineId !== ND_HARNESS_ENGINE_ID) setDraftEngineId(null)
      void refreshEngineSessions()
      if (!sessions.some((s) => s.sessionId === result.sessionId)) void refreshSessions()
    } catch (cause) {
      onError(ipcFailureMessage(cause instanceof Error ? cause.message : String(cause)))
    } finally {
      setHandoffSubmitting(false)
    }
  }, [
    activeProjectId,
    activeSessionWorktree?.worktreePath,
    applyBlankEngineSwitch,
    handoffSubmitting,
    onError,
    pendingEngineHandoff,
    permissionMode,
    planMode,
    refreshEngineSessions,
    refreshSessions,
    sessions,
  ])

  const startBlankEngineSwitch = useCallback((): void => {
    const handoff = pendingEngineHandoff
    setPendingEngineHandoff(null)
    if (handoff) applyBlankEngineSwitch(handoff.targetEngineId)
  }, [applyBlankEngineSwitch, pendingEngineHandoff])

  useEffect(() => {
    void refreshSessions()
  }, [refreshSessions])

  useEffect(() => {
    void window.ndDsh.harness.getPermissionMode().then(setPermissionMode).catch(() => undefined)
  }, [])

  const refreshProviderRoutes = useCallback(async (): Promise<void> => {
    try {
      setProviderRoutes(await window.ndDsh.providers.list())
    } catch {
      setProviderRoutes([])
    }
  }, [])

  useEffect(() => {
    void refreshProviderRoutes()
  }, [refreshProviderRoutes])

  useEffect(() => {
    if (!activeSessionId) return
    if (threads[activeSessionId]) return
    // Engine-backed threads restore from their ND-side transcript instead of
    // the gateway history store.
    if (engineSessionIds.has(activeSessionId)) {
      void loadEngineTranscript(activeSessionId)
      return
    }
    // Covers the auto-selected session on startup, not just manual clicks,
    // so an existing thread shows its messages and context immediately.
    void loadHistory(activeSessionId)
  }, [activeSessionId, threads, loadHistory, loadEngineTranscript, engineSessionIds])

  const updateSplitPanes = useCallback((updater: (current: SplitPaneItem[]) => SplitPaneItem[]): void => {
    setSplitPanes((current) => {
      const next = updater(current)
      persistSplitPanes(next)
      return next
    })
  }, [])

  const toggleSplitMode = useCallback((): void => {
    setSplitMode((open) => {
      const nextOpen = !open
      if (nextOpen && activeSessionId) {
        updateSplitPanes((current) => current.length === 0 ? addSplitPane(current, activeSessionId) : current)
      }
      return nextOpen
    })
  }, [activeSessionId, updateSplitPanes])

  const ensureSplitSessionLoaded = useCallback((sessionId: string): void => {
    if (threads[sessionId]) return
    if (engineSessionIds.has(sessionId)) {
      void loadEngineTranscript(sessionId)
      return
    }
    void loadHistory(sessionId)
  }, [threads, engineSessionIds, loadEngineTranscript, loadHistory])

  const splitCandidates = useMemo<SplitChatCandidate[]>(() => {
    const projectNameById = new Map((projects ?? []).map((item) => [item.id, item.name]))
    const engineNameById = new Map(engines.map((item) => [item.id, item.name]))
    const hasPendingNeed = (sessionId: string): boolean => (threads[sessionId] ?? []).some(
      (entry) => (entry.kind === 'approval' || entry.kind === 'question') && !entry.resolved,
    )
    const projectLabelFor = (sessionId: string): string | undefined => {
      const pid = sessionProjectScope?.sessionProjects[sessionId]
      return pid ? projectNameById.get(pid) : undefined
    }
    const items: SplitChatCandidate[] = []
    for (const session of visibleSessions) {
      const state: SplitChatCandidate['state'] = hasPendingNeed(session.sessionId)
        ? 'needs-you'
        : busySessions.has(session.sessionId) || session.running
          ? 'working'
          : session.archived
            ? 'archived'
            : 'ready'
      const projectLabel = projectLabelFor(session.sessionId)
      items.push({
        sessionId: session.sessionId,
        title: sessionTitle(session),
        engineLabel: 'ND Harness',
        ...(projectLabel ? { projectLabel } : {}),
        state,
        updatedAt: typeof session.updatedAt === 'number' ? session.updatedAt : (Date.parse(String(session.updatedAt ?? '')) || 0),
      })
    }
    for (const session of visibleEngineSessions) {
      const state: SplitChatCandidate['state'] = hasPendingNeed(session.sessionId)
        ? 'needs-you'
        : busySessions.has(session.sessionId) || session.running
          ? 'working'
          : session.archived
            ? 'archived'
            : 'ready'
      const projectLabel = projectLabelFor(session.sessionId)
      items.push({
        sessionId: session.sessionId,
        title: session.title,
        engineLabel: engineNameById.get(session.engineId) ?? session.engineId,
        ...(projectLabel ? { projectLabel } : {}),
        state,
        updatedAt: session.updatedAt || session.createdAt || 0,
      })
    }
    return items
  }, [visibleSessions, visibleEngineSessions, threads, busySessions, projects, engines, sessionProjectScope])

  const sendSplitMessage = useCallback(async (sessionId: string, text: string): Promise<boolean> => {
    const cleaned = text.trim()
    if (!cleaned) return false
    const engineSession = engineSessions.find((item) => item.sessionId === sessionId)
    const isBusy = busySessions.has(sessionId) || Boolean(engineSession?.running) || Boolean(sessions.find((item) => item.sessionId === sessionId)?.running)
    try {
      await window.ndDsh.harness.run(cleaned, {
        sessionId,
        ...(engineSession ? { engineId: engineSession.engineId } : {}),
        ...(isBusy && !engineSession ? { mode: 'steer' as const } : {}),
      })
      void refreshEngineSessions()
      if (!sessions.some((s) => s.sessionId === sessionId)) void refreshSessions()
      return true
    } catch (cause) {
      onError(ipcFailureMessage(cause instanceof Error ? cause.message : String(cause)))
      return false
    }
  }, [engineSessions, busySessions, sessions, onError, refreshEngineSessions, refreshSessions])

  const stopSplitSession = useCallback(async (sessionId: string): Promise<void> => {
    try {
      await window.ndDsh.harness.stopSession(sessionId)
    } catch (cause) {
      onError(ipcFailureMessage(cause instanceof Error ? cause.message : String(cause)))
    }
  }, [onError])

  // Archiving (or leaving the archived view) must not strand the composer on
  // a hidden thread: fall back to the first visible chat, else the draft state.
  // Switching the active project hides other projects' run sessions the same
  // way, so the fallback covers project-scope changes too.
  useEffect(() => {
    if (!activeSessionId || showArchived) return
    const activeArchived = sessions.some((session) => session.sessionId === activeSessionId && session.archived === true)
      || engineSessions.some((session) => session.sessionId === activeSessionId && session.archived === true)
    const activeOutOfProject = !isSessionInProjectScope(activeSessionId, activeProjectId, sessionProjects)
    if (!activeArchived && !activeOutOfProject) return
    if (activeArchived && explicitSessionOpenRef.current === activeSessionId) {
      explicitSessionOpenRef.current = null
      setShowArchived(true)
      return
    }
    const nextHarness = visibleSessions.find((session) => !session.blank)
    const nextEngine = visibleEngineSessions[0]
    setDraftEngineId(null)
    setActiveSessionId(nextHarness?.sessionId ?? nextEngine?.sessionId ?? null)
  }, [activeSessionId, showArchived, activeProjectId, sessionProjects, visibleSessions, visibleEngineSessions, sessions, engineSessions])

  useEffect(() => {
    // The gateway model catalog only applies to harness sessions.
    setModels(null)
    if (!activeSessionId || engineSessionIds.has(activeSessionId)) {
      setModelCatalogState('idle')
      return
    }
    let cancelled = false
    setModelCatalogState('loading')
    void window.ndDsh.dsh.rpc('session.models', { sessionId: activeSessionId })
      .then((result) => {
        if (cancelled) return
        if (result.ok) {
          setModels(result.value as SessionModels)
          setModelCatalogState('ready')
        } else {
          setModelCatalogState('unavailable')
        }
      })
      .catch(() => {
        if (cancelled) return
        setModels(null)
        setModelCatalogState('unavailable')
      })
    return () => {
      cancelled = true
    }
  }, [activeSessionId, engineSessionIds])

  // Engines with a native model catalog load it once per active
  // engine; each engine keeps its own selection when switching between them.
  useEffect(() => {
    setEngineModelMenuOpen(false)
    setEngineModels([])
    if (!supportsEngineModels) {
      return
    }
    let cancelled = false
    void window.ndDsh.engines.models(activeEngineId)
      .then((options) => {
        if (!cancelled) setEngineModels(options)
      })
      .catch(() => {
        if (!cancelled) setEngineModels([])
      })
    return () => {
      cancelled = true
    }
  }, [activeEngineId, supportsEngineModels])

  // Provider routes edited in settings (model removed/renamed, provider
  // disabled) must reach open chat threads: refetch the session's catalog so
  // the picker and its current-selection state stay in sync.
  useEffect(() => {
    return window.ndDsh.providers.onChanged(() => {
      void refreshProviderRoutes()
      if (!activeSessionId || engineSessionIds.has(activeSessionId)) return
      setModelCatalogState('loading')
      void window.ndDsh.dsh.rpc('session.models', { sessionId: activeSessionId })
        .then((result) => {
          if (result.ok) {
            setModels(result.value as SessionModels)
            setModelCatalogState('ready')
          } else {
            setModels(null)
            setModelCatalogState('unavailable')
          }
        })
        .catch(() => {
          setModels(null)
          setModelCatalogState('unavailable')
        })
    })
  }, [activeSessionId, engineSessionIds, refreshProviderRoutes])

  // Opening the model picker probes every provider route for real: the main
  // process sends an authenticated request to each provider server and the
  // result (state + latency) renders as the row's status icon.
  const pingProviders = useCallback(async (ids: string[]): Promise<void> => {
    if (ids.length === 0) return
    setProviderPings((current) => {
      const next = { ...current }
      for (const id of ids) next[id] = { testing: true }
      return next
    })
    await Promise.all(ids.map(async (id) => {
      try {
        const result = await window.ndDsh.providers.ping(id)
        setProviderPings((current) => ({ ...current, [id]: result }))
      } catch {
        setProviderPings((current) => ({
          ...current,
          [id]: { providerId: id, state: 'unreachable', hasApiKey: false, at: Date.now() },
        }))
      }
    }))
  }, [])

  useEffect(() => {
    if (!modelMenuOpen) return
    const ids = [...new Set((models?.groups ?? []).map((group) => group.id))]
    if (ids.length > 0) void pingProviders(ids)
  }, [modelMenuOpen, models, pingProviders])

  const consumedExternalPromptId = useRef<string | null>(null)
  useEffect(() => {
    if (!externalPrompt || consumedExternalPromptId.current === externalPrompt.id) return
    consumedExternalPromptId.current = externalPrompt.id
    setPrompt((current) => externalPrompt.prepend ? prependSkillDraft(current, externalPrompt.text) : externalPrompt.text)
    onExternalPromptConsumed?.()
  }, [externalPrompt, onExternalPromptConsumed])

  // Capture shortcuts attach their shot here; nothing sends until the user does.
  useEffect(() => {
    if (!incomingImage) return
    setPendingImages((images) => [...images, incomingImage.dataUrl])
    onIncomingImageConsumed?.()
  }, [incomingImage, onIncomingImageConsumed])

  useEffect(() => {
    let mounted = true
    void window.ndDsh.browserPlatform.state()
      .then((value) => { if (mounted) setBrowserPlatform(value) })
      .catch(() => undefined)
    const dispose = window.ndDsh.browserPlatform.onChanged((value) => {
      if (mounted) setBrowserPlatform(value)
    })
    return () => {
      mounted = false
      dispose()
    }
  }, [])

  // Mention triggers: '/' lists ND-owned skills scoped to the active project,
  // '@' lists workspace files. Escape dismisses the current token until it
  // changes, so the menu does not fight the typist.
  const mentionTrigger = useMemo(() => {
    const trigger = detectMentionTrigger(prompt, mentionCaret)
    if (!trigger) return null
    return prompt.slice(trigger.start, trigger.end) === mentionDismissed ? null : trigger
  }, [prompt, mentionCaret, mentionDismissed])

  const skillsScope = JSON.stringify([activeProjectId, activeEngineId, activeSessionId])
  const [skillsOwner, setSkillsOwner] = useState<string | null>(null)
  const [skillsRetry, setSkillsRetry] = useState(0)
  const [skillCatalogScope, setSkillCatalogScope] = useState<string | undefined>()
  const [composerSkill, setComposerSkill] = useState<SkillSuggestion | undefined>()
  const selectedSkillScope = useRef<{ owner: string; scope: string; selectionId?: string } | null>(null)
  useEffect(() => {
    let cancelled = false
    setSkillItems([])
    setSkillsOwner(null)
    setSkillsState('idle')
    if (mentionTrigger?.kind !== 'skill') return
    setSkillsState('loading')
    void window.ndDsh.skills.catalog(activeProjectId ?? null)
      .then((result) => {
        if (cancelled) return
        setSkillItems(parseSkillCatalog(result))
        setSkillCatalogScope(result.scope)
        setSkillsOwner(skillsScope)
        setSkillsState('ready')
      })
      .catch(() => {
        if (cancelled) return
        setSkillItems([])
        setSkillsState('unavailable')
      })
    return () => { cancelled = true }
  }, [mentionTrigger?.kind, activeSessionId, activeProjectId, onHarnessThread, skillsRetry, skillsScope])

  useEffect(() => {
    if (mentionTrigger?.kind !== 'file') return
    const query = mentionTrigger.query
    let cancelled = false
    const timer = setTimeout(() => {
      void window.ndDsh.workspace.suggest(query)
        .then((items) => { if (!cancelled) setFileItems(items) })
        .catch(() => { if (!cancelled) setFileItems([]) })
    }, 120)
    return () => { cancelled = true; clearTimeout(timer) }
  }, [mentionTrigger?.kind, mentionTrigger?.query])

  const mentionItems = useMemo<MentionItem[]>(() => {
    if (!mentionTrigger) return []
    if (mentionTrigger.kind === 'skill') {
      const needle = mentionTrigger.query.toLowerCase()
      if (skillsOwner !== skillsScope || skillsState !== 'ready') return []
      return skillItems
        .filter(
          (skill) =>
            skill.name.toLowerCase().includes(needle) ||
            (skill.displayName && skill.displayName.toLowerCase().includes(needle)) ||
            skill.description.toLowerCase().includes(needle)
        )
        .slice(0, 32)
        .map((skill) => ({
          kind: 'skill' as const,
          insert: `/${skill.name}`,
          label: skill.displayName ?? skill.name,
          tag: 'SKILL',
          hover: [skill.description, skill.whenToUse].filter(Boolean).join(' — '),
          accent: SKILL_ACCENT,
          directory: false,
        }))
    }
    const needle = mentionTrigger.query.toLowerCase()
    const browserItems: MentionItem[] = []
    if ('browser'.includes(needle) || needle === '') {
      browserItems.push({
        kind: 'browser',
        insert: '@Browser',
        label: 'Browser',
        tag: 'ND',
        hover: '@Browser · use the ND built-in persistent browser profile',
        accent: '#3b82f6',
        directory: false,
        browserSelection: { mode: 'target', targetId: 'builtin' },
      })
    }
    for (const target of browserPlatform?.targets ?? []) {
      if (target.kind !== 'companion') continue
      const token = `Chrome:${target.profileLabel.replace(/\s+/g, '-')}`
      if (!token.toLowerCase().includes(needle) && !target.profileLabel.toLowerCase().includes(needle)) continue
      browserItems.push({
        kind: 'browser',
        insert: `@${token}`,
        label: `Chrome · ${target.profileLabel}`,
        tag: 'CHROME',
        hover: `@Chrome · explicit existing-profile browser target ${target.profileLabel}`,
        accent: '#3b82f6',
        directory: false,
        browserSelection: { mode: 'target', targetId: target.id },
      })
    }
    for (const tab of browserPlatform?.tabs ?? []) {
      const title = tab.title || tab.url || tab.id
      const token = `Tab:${title.replace(/\s+/g, '-').slice(0, 64)}`
      if (!token.toLowerCase().includes(needle) && !title.toLowerCase().includes(needle)) continue
      browserItems.push({
        kind: 'browser',
        insert: `@${token}`,
        label: `Tab · ${title}`,
        tag: 'TAB',
        hover: `@Tab · bind browser work to ${title}`,
        accent: '#3b82f6',
        directory: false,
        browserSelection: { mode: 'tab', targetId: tab.targetId, tabId: tab.id },
      })
    }
    const fileMentions = fileItems.map((file) => ({
      kind: 'file' as const,
      insert: `@${file.relativePath}`,
      label: file.relativePath,
      tag: file.kind === 'directory' ? 'FOLDER' : fileMentionTag(file.relativePath),
      hover: `@${file.relativePath} · ${file.kind === 'directory' ? 'directory mention' : 'file mention'}`,
      accent: file.kind === 'directory' ? FOLDER_ACCENT : fileAccent(file.relativePath),
      directory: file.kind === 'directory',
    }))
    return [...browserItems, ...fileMentions].slice(0, MENTION_MENU_LIMIT)
  }, [mentionTrigger, skillItems, fileItems, browserPlatform, onHarnessThread, skillsOwner, skillsScope, skillsState])

  useEffect(() => {
    setMentionIndex(0)
  }, [mentionTrigger?.kind, mentionTrigger?.query, mentionItems.length])

  const acceptMention = useCallback((item: MentionItem): void => {
    const trigger = detectMentionTrigger(prompt, mentionCaret)
    if (!trigger) return
    if (item.kind === 'skill') {
      if (skillsOwner !== skillsScope || !skillCatalogScope) return
      const skill = skillItems.find((candidate) => `/${candidate.name}` === item.insert)
      setComposerSkill(skill)
      selectedSkillScope.current = { owner: skillsScope, scope: skillCatalogScope, ...(skill?.selectionId ? { selectionId: skill.selectionId } : {}) }
    }
    if (item.kind === 'browser' && item.browserSelection) {
      void window.ndDsh.browserPlatform.select(item.browserSelection).catch((cause) => onError(cause instanceof Error ? cause.message : String(cause)))
    }
    const next = applyMention(prompt, trigger, item.insert)
    setPrompt(next.value)
    setMentionCaret(next.caret)
    setMentionDismissed(null)
    requestAnimationFrame(() => textareaRef.current?.setSelectionRange(next.caret, next.caret))
  }, [prompt, mentionCaret, skillsOwner, skillsScope, skillCatalogScope, skillItems, onError])

  // Opening a badge flyout must retire the mention popup: two popups over the
  // composer overlap and hide each other.
  const closeMention = useCallback((): void => {
    setMentionCaret(0)
  }, [])

  const markSessionNotBusy = useCallback((sessionId: string | null | undefined): void => {
    if (!sessionId) return
    setBusySessions((current) => {
      if (!current.has(sessionId)) return current
      const next = new Set(current)
      next.delete(sessionId)
      return next
    })
    setSessions((current) => {
      if (!current.some((s) => s.sessionId === sessionId && s.running)) return current
      return current.map((s) => (s.sessionId === sessionId ? { ...s, running: false } : s))
    })
    setEngineSessions((current) => {
      if (!current.some((s) => s.sessionId === sessionId && s.running)) return current
      return current.map((s) => (s.sessionId === sessionId ? { ...s, running: false } : s))
    })
  }, [])

  const handleFrameRef = useRef(handleFrame)
  handleFrameRef.current = handleFrame

  // The live gateway stream: fold session events into the active thread, show
  // approvals/questions as cards, and track per-session busy state.
  useEffect(() => {
    const offEvent = window.ndDsh.dsh.onEvent((frame) => handleFrameRef.current(frame))
    return offEvent
  }, [])

  const visibleSessionIds = useMemo(
    () => visibleSplitSessionIds(activeSessionId, splitMode, splitPanes),
    [activeSessionId, splitMode, splitPanes],
  )
  const visibleSessionIdSet = useMemo(() => new Set(visibleSessionIds), [visibleSessionIds])

  useEffect(() => {
    if (window.ndDsh.dsh.setVisibleSessions) {
      void window.ndDsh.dsh.setVisibleSessions(visibleSessionIds)
    } else {
      void window.ndDsh.dsh.selectSession?.(activeSessionId)
    }
  }, [visibleSessionIds, activeSessionId])

  function handleFrame(frame: DshEventFrame): void {
    const sessionId = frame.sessionId
    const logSessionId = sessionId ?? activeSessionId
    if (logSessionId && logSessionId === activeSessionId) {
      let logItem: Omit<ProcessLogEntry, 'id' | 'timestamp' | 'time'> | null = null

      if (frame.kind === 'session-status') {
        logItem = {
          level: 'status',
          title: frame.running ? 'Session turn started' : 'Session turn finished',
          subtitle: frame.running ? 'Running' : 'Idle',
          detail: `Session ${logSessionId} status changed to ${frame.running ? 'running' : 'idle'}`,
        }
      } else if (frame.kind === 'session-event' && frame.event) {
        const env = frame.event
        if (env.type === 'tool/call') {
          const data = env.data as Record<string, unknown> | undefined
          const name = String(data?.name ?? frame.toolName ?? 'tool')
          const callId = data?.callId ? String(data.callId) : frame.callId
          logItem = {
            level: 'tool',
            title: `Tool call: ${name}`,
            subtitle: callId ? `ID: ${callId.slice(0, 8)}` : undefined,
            detail: data?.args ? (typeof data.args === 'string' ? data.args.slice(0, 2000) : JSON.stringify(data.args, null, 2).slice(0, 2000)) : undefined,
          }
        } else if (env.type === 'tool/result') {
          const data = env.data as Record<string, unknown> | undefined
          const name = String(data?.name ?? frame.toolName ?? 'tool')
          const status = data?.status ? String(data.status) : undefined
          logItem = {
            level: 'tool',
            title: `Tool result: ${name}`,
            subtitle: status,
            detail: typeof data?.result === 'string' ? data.result.slice(0, 2000) : JSON.stringify(data?.result, null, 2).slice(0, 2000),
          }
        } else if (env.type === 'agent/thought') {
          const data = env.data as Record<string, unknown> | undefined
          const text = typeof data?.text === 'string' ? data.text : JSON.stringify(data)
          logItem = {
            level: 'phase',
            title: 'Agent reasoning thought',
            detail: text.slice(0, 2000),
          }
        } else if (env.type === 'agent/status') {
          const data = env.data as Record<string, unknown> | undefined
          const msg = String(data?.phase ?? data?.message ?? 'Status update')
          logItem = {
            level: 'status',
            title: `Status: ${msg}`,
            detail: JSON.stringify(data).slice(0, 2000),
          }
        }
      } else if (frame.kind === 'approval-requested') {
        logItem = {
          level: 'warn',
          title: `Approval requested: ${frame.toolName ?? 'action'}`,
          subtitle: frame.approvalId,
          detail: frame.reason,
        }
      } else if (frame.kind === 'approval-resolved') {
        logItem = {
          level: 'info',
          title: `Approval resolved: ${frame.toolName ?? 'action'}`,
          subtitle: frame.outcome,
        }
      } else if (frame.kind === 'question-requested') {
        logItem = {
          level: 'warn',
          title: 'Question requested by agent',
        }
      } else if (frame.kind === 'agent-error') {
        logItem = {
          level: 'error',
          title: `Agent Error: ${frame.message ?? 'Unknown error'}`,
          detail: frame.message,
        }
      } else if (frame.kind === 'stream-error') {
        logItem = {
          level: 'error',
          title: `Stream Error: ${frame.message ?? 'Unknown stream error'}`,
          detail: frame.message,
        }
      }

      if (logItem) {
        const item: ProcessLogEntry = {
          id: crypto.randomUUID(),
          timestamp: formatLogTimestamp(),
          time: Date.now(),
          ...logItem,
        }
        setSessionLogs((current) => ({
          ...current,
          [logSessionId]: [...(current[logSessionId] ?? []), item].slice(-1000),
        }))
      }
    }
    if (sessionId) {
      if (frame.kind === 'session-status') {
        if (frame.running) {
          // A live turn releases a held queue; its own end re-arms the drain.
          heldSessionsRef.current.delete(sessionId)
          drainRequestsRef.current.delete(sessionId)
        } else {
          // A steer left pending at turn end becomes an ordinary queued
          // message; if it did land, settleSteering already removed the row.
          releaseSteering(sessionId)
          drainRequestsRef.current.add(sessionId)
        }
        setBusySessions((current) => {
          const next = new Set(current)
          if (frame.running) next.add(sessionId)
          else next.delete(sessionId)
          return next
        })
        setSessions((current) =>
          current.map((s) => (s.sessionId === sessionId ? { ...s, running: Boolean(frame.running) } : s))
        )
        setEngineSessions((current) =>
          current.map((s) => (s.sessionId === sessionId ? { ...s, running: Boolean(frame.running) } : s))
        )
        if (!shouldRetainSessionThread(sessionId, visibleSessionIdSet, activeSessionId, draftEngineId)) {
          setThreads((current) => {
            if (!(sessionId in current)) return current
            const next = { ...current }
            delete next[sessionId]
            return next
          })
        }
        return
      }
      if (frame.kind === 'session-added' || frame.kind === 'session-removed') {
        void refreshSessions()
        void refreshEngineSessions()
        return
      }
      if (frame.kind === 'session-event' && frame.event) {
        const envelope = frame.event
        if (envelope.type === 'session/title') {
          void refreshSessions()
          return
        }
        if (envelope.type === 'user/message') {
          const data = (envelope.data ?? {}) as Record<string, unknown>
          const steeredText = messageText(data.message) ?? messageText(envelope.data)
          if (steeredText) settleSteering(sessionId, steeredText)
        }
        if (!shouldRetainSessionThread(sessionId, visibleSessionIdSet, activeSessionId, draftEngineId)) {
          setThreads((current) => {
            if (!(sessionId in current)) return current
            const next = { ...current }
            delete next[sessionId]
            return next
          })
          return
        }
        setThreads((current) => {
          const previous = current[sessionId] ?? []
          const next = foldEvent(previous, envelope)
          if (next === previous) return current
          const updated = { ...current, [sessionId]: next }
          const keys = Object.keys(updated)
          const keep = pruneThreadCacheKeys(keys, visibleSessionIds)
          if (keep) {
            const pruned: Record<string, ThreadEntry[]> = {}
            for (const key of keys) {
              if (keep.has(key)) pruned[key] = updated[key]!
            }
            return pruned
          }
          return updated
        })
      }
    }
    if (frame.kind === 'agent-error' && frame.message) {
      const targetSessionId = sessionId ?? activeSessionId ?? undefined
      if (targetSessionId) {
        markSessionNotBusy(targetSessionId)
        // A terminal agent error can end a turn without a status flip; let the
        // queue advance just as it would after a clean turn end.
        if (!heldSessionsRef.current.has(targetSessionId)) drainRequestsRef.current.add(targetSessionId)
      }
      // A draft engine chat receives its session id from the engine before the
      // failed turn rejects, but the composer still renders the draft thread.
      // Adopt that session so the actionable notice (Retry / Switch Model) is
      // actually visible, and both actions target the engine that failed
      // instead of falling back to the harness default.
      if (targetSessionId && activeSessionId === null && draftEngineId !== null) {
        const draftEngine = draftEngineId
        void refreshEngineSessions().then((items) => {
          if (draftEngineRef.current !== draftEngine) return
          if (items.find((session) => session.sessionId === targetSessionId)?.engineId !== draftEngine) return
          setDraftEngineId(null)
          setActiveSessionId(targetSessionId)
        })
      }
      const lastUserText = findLastUserPrompt(targetSessionId)
      // Quota errors on Antigravity threads are native-account limits; ND can
      // only route the user to the CLI's own account switch (/logout).
      const antigravityQuota = targetSessionId !== undefined
        && engineSessions.some((session) => session.sessionId === targetSessionId && session.engineId === ANTIGRAVITY_ENGINE_ID)
        && /quota/i.test(frame.message)
      appendNotice(targetSessionId, describeAgentError(frame.message, currentRoute()), 'error', lastUserText, antigravityQuota)
    }
    if (frame.kind === 'stream-error') {
      setBusySessions(new Set())
      setSessions((current) => current.map((s) => (s.running ? { ...s, running: false } : s)))
      setEngineSessions((current) => current.map((s) => (s.running ? { ...s, running: false } : s)))
      if (frame.message) {
        appendNotice(activeSessionId ?? undefined, describeAgentError(frame.message, currentRoute()), 'error')
      }
    }
  }

  /** The route this session is pinned to, so failure notices can name it. */
  function currentRoute(): AgentErrorRoute | null {
    const current = models?.current
    if (!current) return null
    const group = (models?.groups ?? []).find((item) => item.id === current.provider)
    return { provider: group?.name ?? current.provider, model: current.model }
  }

  function appendNotice(sessionId: string | undefined, text: string, tone: 'info' | 'error' = 'info', retryPrompt?: string, switchAccount = false): void {
    if (!sessionId) return
    setThreads((current) => ({
      ...current,
      [sessionId]: [...(current[sessionId] ?? []), { kind: 'notice', id: crypto.randomUUID(), text, tone, ...(retryPrompt ? { retryPrompt } : {}), ...(switchAccount ? { switchAccount: true } : {}) }],
    }))
  }

  function findLastUserPrompt(sessionId: string | undefined): string | undefined {
    if (!sessionId) return undefined
    const items = threads[sessionId]
    if (!items) return undefined
    for (let i = items.length - 1; i >= 0; i--) {
      const item = items[i]!
      if (item.kind === 'user') return item.text
    }
    return undefined
  }

  // Prompt that produced a given entry — walks back to the nearest user
  // message so Retry on an assistant bubble resends the right turn.
  // One pass per entries change; the feed renders on every streamed event.
  const feed = useMemo(() => {
    const groups = groupEntries(entries)
    const promptAtEntry = new Map<string, string>()
    const entryIndexById = new Map<string, number>()
    let lastPrompt: string | undefined
    entries.forEach((item, index) => {
      entryIndexById.set(item.id, index)
      if (item.kind === 'user') lastPrompt = item.text
      if (lastPrompt !== undefined) promptAtEntry.set(item.id, lastPrompt)
    })
    let lastAssistantIndex = -1
    groups.forEach((group, index) => {
      if (group.kind === 'entry' && group.entry.kind === 'assistant') lastAssistantIndex = index
    })
    return { groups, promptAtEntry, entryIndexById, lastAssistantIndex }
  }, [entries])

  // ChatGPT-style scroll: follow the newest content only while the user is
  // already at (or near) the bottom; scrolling up to read wins.
  const [atBottom, setAtBottom] = useState(true)
  const onFeedScroll = (): void => {
    const el = scrollRef.current
    if (!el) return
    setAtBottom(el.scrollHeight - el.scrollTop - el.clientHeight < 48)
  }
  const scrollToEnd = (smooth = true): void => {
    scrollRef.current?.scrollTo({ top: scrollRef.current.scrollHeight, behavior: smooth ? 'smooth' : 'auto' })
  }
  useEffect(() => {
    if (atBottom) scrollToEnd(false)
  }, [entries, atBottom])

  useEffect(() => {
    const handleOutsideClick = (event: MouseEvent): void => {
    if (menuRef.current && !menuRef.current.contains(event.target as Node)) {
      setModelMenuOpen(false)
      setModelMenuPane('root')
      setPermissionMenuOpen(false)
      setEngineModelMenuOpen(false)
      setContextMenuOpen(false)
      }
    }
    document.addEventListener('mousedown', handleOutsideClick)
    return () => document.removeEventListener('mousedown', handleOutsideClick)
  }, [])

  const addPastedImages = (files: File[]): void => {
    const room = Math.max(0, MAX_CHAT_ATTACHMENTS - pendingFiles.length)
    const candidates = files.filter((file) => file.type.startsWith('image/')).slice(0, room)
    if (candidates.length === 0) return
    const oversized = candidates.some((file) => file.size > MAX_PASTED_IMAGE_BYTES)
    void Promise.all(candidates.map((file) => new Promise<string | null>((resolve) => {
      const reader = new FileReader()
      reader.onload = () => resolve(typeof reader.result === 'string' ? reader.result : null)
      reader.onerror = () => resolve(null)
      reader.readAsDataURL(file)
    }))).then((results) => {
      const valid = results.filter((url): url is string => url !== null && isImageDataUrl(url))
      if (oversized) onError(`Images must be under ${Math.floor(MAX_PASTED_IMAGE_BYTES / 1024 / 1024)} MB each.`)
      if (valid.length > 0) {
        setPendingImages((prev) => [...prev, ...valid].slice(0, Math.max(0, MAX_CHAT_ATTACHMENTS - pendingFiles.length)))
      }
    })
  }

  const readFileAttachment = (file: File): Promise<HarnessRunFile | null> => new Promise((resolve) => {
    const reader = new FileReader()
    reader.onload = () => {
      if (typeof reader.result !== 'string') return resolve(null)
      const comma = reader.result.indexOf(',')
      if (comma === -1) return resolve(null)
      const relativePath = typeof (file as File & { webkitRelativePath?: string }).webkitRelativePath === 'string'
        ? (file as File & { webkitRelativePath?: string }).webkitRelativePath
        : undefined
      resolve({
        data: reader.result.slice(comma + 1),
        mediaType: attachmentMediaType(file.type, file.name),
        name: file.name,
        ...(relativePath ? { relativePath } : {}),
      })
    }
    reader.onerror = () => resolve(null)
    reader.readAsDataURL(file)
  })

  const addFiles = (files: File[]): void => {
    if (files.length === 0) return
    const imageFiles = files.filter((file) => file.type.startsWith('image/'))
    if (imageFiles.length > 0) addPastedImages(imageFiles)
    const otherFiles = files.filter((file) => !file.type.startsWith('image/'))
    if (otherFiles.length === 0) return
    const oversized = otherFiles.some((file) => file.size > MAX_RUN_FILE_BYTES)
    if (oversized) onError(`Files must be under ${Math.floor(MAX_RUN_FILE_BYTES / 1024 / 1024)} MB each.`)
    const room = Math.max(0, MAX_CHAT_ATTACHMENTS - pendingImages.length - pendingFiles.length)
    const candidates = otherFiles.filter((file) => file.size <= MAX_RUN_FILE_BYTES).slice(0, room)
    if (candidates.length === 0) return
    if (otherFiles.length > room) onError(`Attach at most ${MAX_CHAT_ATTACHMENTS} items per message.`)
    void Promise.all(candidates.map(readFileAttachment)).then((results) => {
      const valid = results.filter((file): file is HarnessRunFile => file !== null)
      if (valid.length === 0) {
        onError('Those files could not be read.')
        return
      }
      setPendingFiles((prev) => {
        const next = [...prev]
        let bytes = pendingImages.reduce((total, image) => total + Math.ceil((image.length - image.indexOf(',') - 1) * 3 / 4), 0)
        for (const file of next) bytes += Math.ceil(file.data.length * 3 / 4)
        for (const file of valid) {
          if (next.length + pendingImages.length >= MAX_CHAT_ATTACHMENTS) break
          const size = Math.ceil(file.data.length * 3 / 4)
          if (bytes + size > MAX_RUN_ATTACHMENT_BYTES) {
            onError(`Attachments must total under ${Math.floor(MAX_RUN_ATTACHMENT_BYTES / 1024 / 1024)} MB.`)
            break
          }
          next.push(file)
          bytes += size
        }
        return next
      })
    })
  }

  const handleComposerDrop = (event: DragEvent<HTMLDivElement>): void => {
    const files = Array.from(event.dataTransfer.files)
    const hasDirectory = Array.from(event.dataTransfer.items).some((item) => item.webkitGetAsEntry()?.isDirectory === true)
    if (files.length === 0 && hasDirectory) {
      event.preventDefault()
      onError('Use the folder button to attach a directory.')
      return
    }
    if (files.length === 0) return
    event.preventDefault()
    addFiles(files)
  }

  const enqueueQueued = (sessionId: string, message: QueuedChatMessage): void => {
    setQueuedMessages((current) => ({
      ...current,
      [sessionId]: [...(current[sessionId] ?? []), message],
    }))
  }

  const removeQueued = (sessionId: string, id: string): void => {
    setQueuedMessages((current) => {
      const items = current[sessionId]
      if (!items) return current
      return { ...current, [sessionId]: items.filter((item) => item.id !== id) }
    })
  }

  const markSteering = (sessionId: string, id: string): void => {
    setQueuedMessages((current) => {
      const items = current[sessionId]
      if (!items?.some((item) => item.id === id)) return current
      return { ...current, [sessionId]: items.map((item) => (item.id === id ? { ...item, steering: true } : item)) }
    })
  }

  /**
   * The runtime logs a steered prompt as a durable user message only when the
   * running turn reaches its next step boundary. Its arrival retires the
   * pending row; the exact text is the identity both sides share.
   */
  const settleSteering = (sessionId: string, text: string): void => {
    const landed = text.trim()
    if (!landed) return
    setQueuedMessages((current) => {
      const items = current[sessionId]
      if (!items?.some((item) => item.steering)) return current
      // Steering may append ND's attachment or element blocks after the
      // user's text; the typed text still identifies the item.
      const matches = (item: QueuedChatMessage): boolean => {
        if (!item.steering) return false
        const needle = item.text.trim()
        return landed === needle || landed.startsWith(`${needle}\n\n`)
      }
      const matched = items.findIndex(matches)
      if (matched === -1) return current
      return { ...current, [sessionId]: items.filter((_, index) => index !== matched) }
    })
  }

  /** A turn that ended without landing a steer leaves it as a queued message. */
  const releaseSteering = (sessionId: string): void => {
    setQueuedMessages((current) => {
      const items = current[sessionId]
      if (!items?.some((item) => item.steering)) return current
      return { ...current, [sessionId]: items.map((item) => (item.steering ? { ...item, steering: false } : item)) }
    })
  }

  /**
   * The single send path for the composer, a drained queue item, and a steer.
   * Composer failures return the text and attachments to the editor; queue
   * failures keep their row and hold the session so nothing retries silently.
   */
  const submitChatMessage = async (
    message: OutboundChatMessage,
    source: 'composer' | 'queue' | 'steer',
    sessionId?: string | null,
    override?: { permissionMode?: string | undefined; skipPlanWrap?: boolean | undefined },
  ): Promise<boolean> => {
    const input = message.text
    const rawOutbound = input.trim() ? input : 'Please review the attached file(s) and continue.'
    const usePlanMode = planMode && source === 'composer' && override?.skipPlanWrap !== true
    const effectivePermissionMode = override?.permissionMode ?? (usePlanMode ? PLAN_MODE_PERMISSION_MODE : permissionMode)
    const outbound = usePlanMode
      ? wrapPlanModePrompt(rawOutbound, {
          ...(activeSessionWorktree?.branch ?? gitStatus?.branch ? { branch: activeSessionWorktree?.branch ?? gitStatus?.branch ?? undefined } : {}),
          ...(changedFiles.length > 0 ? { focusFiles: changedFiles } : {}),
        })
      : rawOutbound
    const targetSessionId = sessionId ?? activeSessionId
    // A drafted engine chat has no session yet: the first send creates it on
    // that engine (router-side); harness sends stay exactly as before.
    const draftEngine = source === 'composer' && activeSessionId === null ? draftEngineId : null
    // Direct engines receive only their own selected model slug. A steered
    // message must not retarget the model route of the live turn.
    const engineModelOption = source !== 'steer' && supportsEngineModels && engineModel !== null
      ? { model: engineModel }
      : {}
    const existingWorktree = targetSessionId !== null ? (sessionWorktrees[targetSessionId] ?? null) : null
    const options = targetSessionId !== null
      ? { sessionId: targetSessionId, permissionMode: effectivePermissionMode, ...engineModelOption }
      : draftEngine !== null
        ? { engineId: draftEngine, permissionMode: effectivePermissionMode, ...engineModelOption }
        : { permissionMode: effectivePermissionMode }
    const imageOption = message.images.length > 0 ? { images: message.images } : {}
    const fileOption = message.files.length > 0 ? { files: message.files } : {}
    const sid = targetSessionId ?? 'draft'
    const promptLog: ProcessLogEntry = {
      id: crypto.randomUUID(),
      timestamp: formatLogTimestamp(),
      time: Date.now(),
      level: 'info',
      title: `Prompt submitted to ${activeEngineName || activeEngineId}`,
      subtitle: source !== 'composer' ? `Source: ${source}` : undefined,
      detail: outbound,
      payload: { source, attachmentCount: message.images.length + message.files.length },
    }
    setSessionLogs((current) => ({
      ...current,
      [sid]: [...(current[sid] ?? []), promptLog].slice(-1000),
    }))
    let runOptions: HarnessRunOptions = {
      ...options,
      ...(existingWorktree ? { workspaceCwd: existingWorktree.worktreePath } : {}),
      ...(source === 'steer' ? { mode: 'steer' as const } : {}),
      ...imageOption,
      ...fileOption,
      ...(message.skillScope ? { skillScope: message.skillScope } : {}),
      ...(message.skillSelectionId ? { skillSelectionId: message.skillSelectionId } : {}),
    }
    if (source !== 'steer') setSubmitting(true)
    try {
      // A manually typed /skill still resolves its catalog scope at send time,
      // exactly like the composer did before queueing existed.
      if (source !== 'steer' && /^\s*\//.test(input)) {
        const catalog = await window.ndDsh.skills.catalog(activeProjectId ?? null)
        runOptions = {
          ...runOptions,
          skillScope: message.skillScope ?? catalog.scope,
          ...(message.skillSelectionId ? { skillSelectionId: message.skillSelectionId } : {}),
        }
      }
      // Per-thread isolated Git worktree creation on first send when Worktree mode is active.
      let createdWorktree: SessionWorktreeInfo | null = null
      if (source === 'composer' && worktreeMode === 'worktree' && !existingWorktree && gitWorktreeApi?.worktreeCreate) {
        setWorktreeBusy(true)
        setWorktreeError(null)
        try {
          let worktreeSessionId = targetSessionId
          if (worktreeSessionId === null && draftEngine === null) {
            const created = await window.ndDsh.dsh.rpc('session.create', {})
            const createdId = ((created.value ?? {}) as { sessionId?: string }).sessionId
            if (typeof createdId === 'string') {
              worktreeSessionId = createdId
              storeSessionProject(createdId, activeProjectId ?? PERSONAL_PROJECT_ID)
              setSessions((current) => [{ sessionId: createdId, updatedAt: Date.now(), running: false, blank: true }, ...current])
              setThreads((current) => ({ ...current, [createdId]: [] }))
              runOptions = { ...runOptions, sessionId: createdId }
            }
          }
          const wtKey = worktreeSessionId ?? crypto.randomUUID()
          createdWorktree = await gitWorktreeApi.worktreeCreate(wtKey, rawOutbound.slice(0, 60))
          setSessionWorktrees((current) => ({ ...current, [createdWorktree!.sessionId]: createdWorktree! }))
          runOptions = { ...runOptions, workspaceCwd: createdWorktree.worktreePath }
        } catch (cause) {
          const msg = cause instanceof Error ? cause.message : String(cause)
          setWorktreeError(msg)
          throw cause
        } finally {
          setWorktreeBusy(false)
        }
      }
      const result = await window.ndDsh.harness.run(outbound, runOptions)
      if (createdWorktree && result.sessionId !== createdWorktree.sessionId) {
        const boundWorktree = createdWorktree
        setSessionWorktrees((current) => ({ ...current, [result.sessionId]: boundWorktree }))
      }
      if (source === 'composer') {
        selectedSkillScope.current = null
        setPrompt('')
        setPendingImages([])
        setPendingFiles([])
        setMentionCaret(0)
        setMentionDismissed(null)
      } else if (targetSessionId) {
        // A steer is only consumed at the runtime's next step boundary; keep
        // the row visible as "Steering…" until its user message lands.
        if (source === 'steer') markSteering(targetSessionId, message.id)
        else removeQueued(targetSessionId, message.id)
      }
      storeSessionProject(result.sessionId, activeProjectId ?? PERSONAL_PROJECT_ID)
      setActiveSessionId(result.sessionId)
      if (draftEngine !== null) setDraftEngineId(null)
      if (existingWorktree || createdWorktree) {
        const activeWt = createdWorktree ?? existingWorktree
        void refreshActiveWorktreeStatus(result.sessionId, activeWt?.sessionId)
      }
      // Engine turns can create the chat's browser tab; refresh so selecting
      // the chat activates it, and reconcile finished engine transcripts so a
      // completed web/direct turn never misses its assistant reply after a
      // draft-to-active handoff.
      void refreshEngineSessions().then((items) => {
        const finished = items.find((session) => session.sessionId === result.sessionId)
        if (finished && !finished.running) void loadEngineTranscript(result.sessionId)
      })
      void refreshElementChips()
      // User messages arrive through session events, including on retry.
      if (!sessions.some((s) => s.sessionId === result.sessionId)) void refreshSessions()
      return true
    } catch (cause) {
      const failure = cause instanceof Error ? cause.message : String(cause)
      const blocked = parsePromptShieldBlockedError(failure)
      if (source === 'composer') {
        if (activeSessionId) markSessionNotBusy(activeSessionId)
        // A rejected turn did not consume the text or attachments; put them
        // back so the user can fix the route and retry.
        setPrompt(input)
        if (message.images.length > 0) {
          setPendingImages(message.images.map((image) => `data:${image.mediaType};base64,${image.data}`))
        }
        if (message.files.length > 0) setPendingFiles(message.files)
        if (blocked) {
          // Keep the user's text editable behind the review dialog; the masked
          // or allowed resend uses the captured run options, not the composer.
          setShieldReview({ payload: blocked, prompt: outbound, options: runOptions, draftEngine })
          return false
        }
        onError(ipcFailureMessage(failure))
        return false
      }
      // Queue and steer rows stay above the composer; the notice explains the
      // failure in the thread, and a queue failure stops auto-retry.
      if (source === 'queue' && targetSessionId) {
        heldSessionsRef.current.add(targetSessionId)
        markSessionNotBusy(targetSessionId)
      }
      appendNotice(
        targetSessionId ?? undefined,
        blocked
          ? 'Prompt Shield blocked this queued message. Discard it and rewrite the prompt.'
          : ipcFailureMessage(failure),
        'error',
      )
      return false
    } finally {
      if (source !== 'steer') setSubmitting(false)
    }
  }

  // A turn that just ended advances its queue. The session-status event armed
  // the request, so a send that starts the next turn cannot also drain the
  // item behind it.
  useEffect(() => {
    if (submitting || busy) return
    const sessionId = activeSessionId
    if (!sessionId || !drainRequestsRef.current.has(sessionId)) return
    if (heldSessionsRef.current.has(sessionId)) {
      drainRequestsRef.current.delete(sessionId)
      return
    }
    // A steer waiting for its step boundary is not a queued turn.
    const next = queuedMessages[sessionId]?.find((item) => !item.steering)
    if (!next) {
      drainRequestsRef.current.delete(sessionId)
      return
    }
    drainRequestsRef.current.delete(sessionId)
    void submitChatMessage(next, 'queue', sessionId)
  })

  const sendQueuedNow = async (item: QueuedChatMessage): Promise<void> => {
    if (!activeSessionId || busy || submitting || item.steering) return
    await submitChatMessage(item, 'queue', activeSessionId)
  }

  const steerQueued = async (item: QueuedChatMessage): Promise<void> => {
    const sessionId = activeSessionId
    if (!sessionId || !canSteer || !busy || item.steering || steeringRef.current.has(item.id)) return
    steeringRef.current.add(item.id)
    setSteeringIds(new Set(steeringRef.current))
    try {
      await submitChatMessage(item, 'steer', sessionId)
    } finally {
      steeringRef.current.delete(item.id)
      setSteeringIds(new Set(steeringRef.current))
    }
  }

  const run = async (): Promise<void> => {
    const input = prompt
    const attachmentCount = pendingImages.length + pendingFiles.length
    if ((!input.trim() && attachmentCount === 0) || submitting) return
    const selection = /^\s*\//.test(input) ? selectedSkillScope.current : null
    let selectedScope: string | undefined
    try { selectedScope = skillSelectionScope(selection, skillsScope) } catch (cause) {
      onError(cause instanceof Error ? cause.message : String(cause))
      return
    }
    const message: OutboundChatMessage = {
      id: crypto.randomUUID(),
      text: input,
      images: toRunImages(pendingImages),
      files: pendingFiles,
      ...(selectedScope ? { skillScope: selectedScope } : {}),
      ...(selection?.selectionId ? { skillSelectionId: selection.selectionId } : {}),
    }
    if (busy) {
      // The agent is working: park the message above the composer. It drains
      // when the turn ends, or steers in while that turn is still live.
      if (!activeSessionId) return
      enqueueQueued(activeSessionId, message)
      selectedSkillScope.current = null
      setPrompt('')
      setPendingImages([])
      setPendingFiles([])
      setMentionCaret(0)
      setMentionDismissed(null)
      return
    }
    await submitChatMessage(message, 'composer')
  }

  const resolveShieldReview = async (override: 'mask' | 'allow'): Promise<void> => {
    const pending = shieldReview
    if (!pending) return
    setShieldReview(null)
    setSubmitting(true)
    try {
      const result = await window.ndDsh.harness.run(pending.prompt, { ...pending.options, promptShieldOverride: override })
      selectedSkillScope.current = null
      setPrompt('')
      setPendingImages([])
      setPendingFiles([])
      storeSessionProject(result.sessionId, activeProjectId ?? PERSONAL_PROJECT_ID)
      setActiveSessionId(result.sessionId)
      if (pending.draftEngine !== null) setDraftEngineId(null)
      void refreshEngineSessions().then((items) => {
        const finished = items.find((session) => session.sessionId === result.sessionId)
        if (finished && !finished.running) void loadEngineTranscript(result.sessionId)
      })
      void refreshElementChips()
      if (!sessions.some((s) => s.sessionId === result.sessionId)) void refreshSessions()
    } catch (cause) {
      const failure = cause instanceof Error ? cause.message : String(cause)
      const blocked = parsePromptShieldBlockedError(failure)
      if (blocked) {
        setShieldReview({ ...pending, payload: blocked })
        return
      }
      onError(ipcFailureMessage(failure))
    } finally {
      setSubmitting(false)
    }
  }

  const stop = async (): Promise<void> => {
    const targetSessionId = activeSessionId
    if (targetSessionId) {
      // Stop asks for silence: keep queued rows visible but do not start the
      // next one until the user sends it explicitly.
      heldSessionsRef.current.add(targetSessionId)
      drainRequestsRef.current.delete(targetSessionId)
      releaseSteering(targetSessionId)
      markSessionNotBusy(targetSessionId)
    }
    try {
      if (targetSessionId) await window.ndDsh.harness.stopSession(targetSessionId)
    } catch (cause) {
      const msg = cause instanceof Error ? cause.message : String(cause)
      if (!/not running|no session|already stopped|idle/i.test(msg)) {
        onError(msg)
      }
    }
  }

  /**
   * Antigravity authentication is native Google OAuth in the OS keyring, and
   * its terms forbid third-party OAuth flows — so switching accounts means
   * running the first-party `agy` TUI in an ND terminal, where `/logout`
   * purges the keyring and the next login re-authenticates in the browser.
   */
  const openAntigravityAccountTerminal = useCallback(async (): Promise<void> => {
    const terminalSession = 'antigravity-account'
    try {
      if (!window.ndDshTerminal) throw new Error('Terminal API unavailable')
      const existing = await window.ndDshTerminal.state(terminalSession)
      if (existing.terminals.length === 0) {
        const created = await window.ndDshTerminal.create({ sessionId: terminalSession, title: 'Antigravity account (agy)' })
        const terminalId = created.terminals[0]?.id
        if (terminalId) await window.ndDshTerminal.write(terminalSession, terminalId, 'agy\r')
      }
      setSwitchAccountTerminalOpen(true)
    } catch (cause) {
      onError(cause instanceof Error ? cause.message : String(cause))
    }
  }, [onError])

  const retry = async (retryPrompt: string): Promise<void> => {
    if (busy || submitting || !retryPrompt.trim()) return
    const draftEngine = activeSessionId === null ? draftEngineId : null
    const options = activeSessionId
      ? { sessionId: activeSessionId, permissionMode, ...(supportsEngineModels && engineModel !== null ? { model: engineModel } : {}) }
      : {
          permissionMode,
          ...(draftEngine !== null ? { engineId: draftEngine } : {}),
          ...(supportsEngineModels && engineModel !== null ? { model: engineModel } : {}),
        }
    setSubmitting(true)
    try {
      const catalog = /^\s*\//.test(retryPrompt) ? await window.ndDsh.skills.catalog(activeProjectId ?? null) : undefined
      const result = await window.ndDsh.harness.run(retryPrompt, { ...options, ...(catalog ? { skillScope: catalog.scope } : {}) })
      storeSessionProject(result.sessionId, activeProjectId ?? PERSONAL_PROJECT_ID)
      setActiveSessionId(result.sessionId)
      if (draftEngine !== null) setDraftEngineId(null)
      void refreshEngineSessions().then((items) => {
        const finished = items.find((session) => session.sessionId === result.sessionId)
        if (finished && !finished.running) void loadEngineTranscript(result.sessionId)
      })
      void refreshElementChips()
      // User messages arrive through session events, including on retry.
      if (!sessions.some((s) => s.sessionId === result.sessionId)) void refreshSessions()
    } catch (cause) {
      const failure = cause instanceof Error ? cause.message : String(cause)
      const blocked = parsePromptShieldBlockedError(failure)
      if (blocked) {
        setPrompt(retryPrompt)
        setShieldReview({ payload: blocked, prompt: retryPrompt, options, draftEngine })
        return
      }
      onError(ipcFailureMessage(failure))
    } finally {
      setSubmitting(false)
    }
  }

  const setSessionPermission = async (mode: string): Promise<void> => {
    setPermissionMode(mode)
    setPermissionMenuOpen(false)
    if (activeEngineId === ND_NATIVE_ENGINE_ID) return
    try {
      await window.ndDsh.harness.setPermissionMode(mode)
      if (onHarnessThread) {
        onError('Permission mode changed; the runtime restarts on the next prompt.')
      } else {
        onError(`Permission mode changed to ${PERMISSION_MODES.find((m) => m.id === mode)?.label ?? mode}.`)
      }
    } catch (cause) {
      onError(cause instanceof Error ? cause.message : String(cause))
    }
  }

  const selectModel = async (provider: string, model: string, reasoningEffort?: string): Promise<void> => {
    if (!activeSessionId) return
    try {
      await window.ndDsh.dsh.rpc('session.selectModel', {
        sessionId: activeSessionId,
        provider,
        model,
        ...(reasoningEffort === undefined ? {} : { reasoningEffort }),
      })
      setModels((current) => current ? {
        ...current,
        current: { provider, model, ...(reasoningEffort === undefined ? {} : { reasoningEffort }) },
      } : current)
    } catch (cause) {
      onError(cause instanceof Error ? cause.message : String(cause))
    }
  }

  const selectReasoningEffort = async (effortId: string | undefined): Promise<void> => {
    if (!activeSessionId || !models) return
    try {
      await window.ndDsh.dsh.rpc('session.selectModel', {
        sessionId: activeSessionId,
        provider: models.current.provider,
        model: models.current.model,
        ...(effortId === undefined ? {} : { reasoningEffort: effortId }),
      })
      const { reasoningEffort: _previousEffort, ...route } = models.current
      setModels({
        ...models,
        current: { ...route, ...(effortId === undefined ? {} : { reasoningEffort: effortId }) },
      })
    } catch (cause) {
      onError(cause instanceof Error ? cause.message : String(cause))
    }
  }

  const answerApproval = async (entry: Extract<ThreadEntry, { kind: 'approval' }>, outcome: 'allowed-once' | 'rejected'): Promise<void> => {
    try {
      await window.ndDsh.dsh.respond(entry.rpcId, { sessionId: entry.sessionId, approvalId: entry.approvalId, outcome })
      markResolved(entry.id, 'approval', outcome)
    } catch (cause) {
      onError(cause instanceof Error ? cause.message : String(cause))
    }
  }

  /**
   * Error notices offer "Switch model" as recovery. Engine chats own a native
   * model catalog in the composer, so the action must open that picker instead
   * of the harness-only gateway menu (which does not render for them).
   */
  const switchModel = useCallback((): void => {
    closeMention()
    setPermissionMenuOpen(false)
    setContextMenuOpen(false)
    if (supportsEngineModels) {
      setModelMenuOpen(false)
      setEngineModelMenuOpen(true)
    } else {
      setEngineModelMenuOpen(false)
      setModelMenuOpen(true)
      setModelMenuPane('root')
    }
  }, [closeMention, supportsEngineModels])

  const approvePlan = async (): Promise<void> => {
    if (busy || submitting) return
    setPlanMode(false)
    setPermissionMode(IMPLEMENT_MODE_PERMISSION_MODE)
    if (activeEngineId !== ND_NATIVE_ENGINE_ID) {
      void window.ndDsh.harness.setPermissionMode(IMPLEMENT_MODE_PERMISSION_MODE).catch(() => undefined)
    }
    const approvalPrompt = buildApprovePlanPrompt()
    await submitChatMessage(
      { id: crypto.randomUUID(), text: approvalPrompt, images: [], files: [] },
      'composer',
      activeSessionId,
      { permissionMode: IMPLEMENT_MODE_PERMISSION_MODE, skipPlanWrap: true },
    )
  }

  // Feed rows are memoized, so the handlers they receive must keep one identity
  // while still calling the latest closures.
  const feedHandlerRef = useRef({ answerApproval, approvePlan, retry, switchModel, openAntigravityAccountTerminal, onOpenFile, onOpenLink })
  feedHandlerRef.current = { answerApproval, approvePlan, retry, switchModel, openAntigravityAccountTerminal, onOpenFile, onOpenLink }
  const feedHandlers = useMemo(() => ({
    answerApproval: (entry: Extract<ThreadEntry, { kind: 'approval' }>, outcome: 'allowed-once' | 'rejected') =>
      feedHandlerRef.current.answerApproval(entry, outcome),
    approvePlan: () => { void feedHandlerRef.current.approvePlan() },
    retry: (retryPrompt: string) => feedHandlerRef.current.retry(retryPrompt),
    switchModel: () => feedHandlerRef.current.switchModel(),
    switchAccount: () => { void feedHandlerRef.current.openAntigravityAccountTerminal() },
    configureZcodeModel: () => setZcodeConfigOpen(true),
    openFile: (path: string) => feedHandlerRef.current.onOpenFile?.(path),
    openLink: (url: string) => feedHandlerRef.current.onOpenLink?.(url),
  }), [])

  const markResolved = (id: string, kind: 'approval' | 'question', outcome: string): void => {
    if (!activeSessionId) return
    setThreads((current) => {
      const list = current[activeSessionId] ?? []
      return {
        ...current,
        [activeSessionId]: list.map((entry) => {
          if (entry.id !== id) return entry
          if (kind === 'approval' && entry.kind === 'approval') return { ...entry, resolved: outcome as 'allowed-once' | 'rejected' }
          if (kind === 'question' && entry.kind === 'question') return { ...entry, resolved: true }
          return entry
        }),
      }
    })
  }

  const enabledProviders = providerRoutes.filter((provider) => provider.enabled)
  const enabledProviderIds = new Set(
    enabledProviders.flatMap((provider) => [provider.id, provider.id === 'deepseek' ? 'deepseek-official' : provider.id])
  )
  const modelGroups: ModelProviderGroup[] = (models?.groups ?? [])
    .filter((group) => enabledProviderIds.has(group.id))
  const currentModel = models?.current
  const currentGroup = modelGroups.find((group) => group.id === currentModel?.provider)
  const currentModelMeta = currentGroup?.models.find((model) => model.id === currentModel?.model)
  const modelSelection = resolveModelSelectionDisplay(models, activeSessionId, providerRoutes, modelCatalogState)
  // The session's stored route can reference a provider/model that was since
  // removed or renamed in settings; flag it instead of rendering a ghost route.
  const currentSelectionStale = modelSelection.stale
  const reasoningEfforts = currentModelMeta?.reasoning?.efforts ?? []
  const activeEffort = currentModel?.reasoningEffort ?? currentModelMeta?.reasoning?.defaultEffort
  const activeEffortLabel = currentModelMeta?.reasoning
    ? reasoningEfforts.find((effort) => effort.id === activeEffort)?.name ?? activeEffort ?? 'Provider default'
    : undefined
  const configuredDefault = providerRoutes
    .filter((provider) => provider.enabled)
    .flatMap((provider) => provider.models.map((model) => ({ provider, model })))
    .find(({ model }) => Boolean(model.id.trim()))
  const triggerModelLabel = currentModelMeta?.name
    ?? compactModelLabel(currentModel?.model ?? configuredDefault?.model.id ?? modelSelection.label)

  const sessionTime = (session: SessionSummary): string => {
    const minutes = Math.round((Date.now() - session.updatedAt) / 60_000)
    if (minutes < 1) return 'now'
    if (minutes < 60) return `${minutes}min`
    const hours = Math.round(minutes / 60)
    if (hours < 24) return `${hours}h`
    return new Date(session.updatedAt).toLocaleDateString()
  }

  function sessionTitle(session: SessionSummary): string {
    const title = session.projections?.values?.title
    return cleanThreadTitle(typeof title === 'string' ? title : undefined)
  }

  const renderSessionNode = (node: SessionTreeNode, depth = 0): ReactNode => {
    const session = node.session
    const childCount = countSessionDescendants(node)
    const runningChildren = countRunningSessionDescendants(node, busySessions)
    const collapsed = collapsedSessionParents.has(session.sessionId)
    const hasChildren = childCount > 0
    const sessionBusy = busySessions.has(session.sessionId) || Boolean(session.running) || runningChildren > 0
    const subtitle = hasChildren
      ? runningChildren > 0
        ? `${runningChildren}/${childCount} active`
        : `${childCount} subagent${childCount === 1 ? '' : 's'}`
      : session.archived === true
        ? 'Archived'
        : sessionBusy
          ? 'Running'
          : 'Idle'

    return (
      <div key={session.sessionId}>
        <div className="flex min-w-0 items-center gap-0.5">
          {hasChildren ? (
            <button
              type="button"
              className="flex size-5 shrink-0 items-center justify-center rounded-full text-faint transition-colors hover:bg-accent hover:text-foreground [&_svg]:size-3"
              aria-label={collapsed ? 'Expand subagents' : 'Collapse subagents'}
              title={collapsed ? 'Expand subagents' : 'Collapse subagents'}
              onClick={() => setCollapsedSessionParents((current) => {
                const next = new Set(current)
                if (next.has(session.sessionId)) next.delete(session.sessionId)
                else next.add(session.sessionId)
                return next
              })}
            >
              {collapsed ? <ChevronRightIcon /> : <ChevronDownIcon />}
            </button>
          ) : null}
          <div className="min-w-0 flex-1">
            <SessionCard
              active={activeSessionId === session.sessionId}
              busy={sessionBusy}
              title={sessionTitle(session)}
              subtitle={subtitle}
              time={hasChildren ? undefined : sessionTime(session)}
              avatarSeed={session.sessionId}
              avatarStatus={hasChildren ? (sessionBusy ? 'busy' : 'none') : session.archived === true ? 'archived' : sessionBusy ? 'busy' : 'idle'}
              leading={hasChildren ? 'parent' : session.origin === 'subagent' || depth > 0 ? 'subagent' : 'chat'}
              cardTitle={session.origin === 'subagent' ? 'Subagent session' : hasChildren ? 'Main agent session with subagents' : undefined}
              archived={session.archived === true}
              onToggleArchive={() => void setSessionArchived(session.sessionId, session.archived !== true)}
              onClick={() => selectSession(session)}
            />
          </div>
        </div>
        {!collapsed && node.children.length > 0 ? (
          <div className="ml-[10px] mt-1 flex flex-col gap-1 border-l border-border-soft pl-2">
            {node.children.map((child) => renderSessionNode(child, depth + 1))}
          </div>
        ) : null}
      </div>
    )
  }

  const renderEngineSession = (session: EngineSessionSummary): ReactNode => {
    const engineName = engines.find((engine) => engine.id === session.engineId)?.name ?? session.engineId
    const sessionBusy = busySessions.has(session.sessionId) || Boolean(session.running)
    return (
      <SessionCard
        key={session.sessionId}
        active={activeSessionId === session.sessionId}
        busy={sessionBusy}
        title={cleanThreadTitle(session.title)}
        subtitle={session.archived === true ? 'Archived' : sessionBusy ? 'Running' : 'Idle'}
        time={sessionTime({ updatedAt: session.updatedAt } as SessionSummary)}
        avatarSeed={session.sessionId}
        avatarStatus={session.archived === true ? 'archived' : sessionBusy ? 'busy' : 'idle'}
        engineChip={engineName}
        cardTitle={`${engineName} chat`}
        archived={session.archived === true}
        onToggleArchive={() => void setSessionArchived(session.sessionId, session.archived !== true)}
        onClick={() => selectEngineSession(session)}
      />
    )
  }

  const renderSessionEntry = (entry: SidebarSessionEntry): ReactNode =>
    entry.kind === 'harness' ? renderSessionNode(entry.node) : renderEngineSession(entry.session)

  const renderProjectSection = (section: SidebarProjectSection): ReactNode => {
    const expanded = isProjectSectionExpanded(section.id)
    const project = projects?.find((item) => item.id === section.id)
    const rowTitle = section.id === PERSONAL_PROJECT_ID
      ? 'Personal (built-in global workspace)'
      : project?.linked ? section.name : `${section.name} (workspace not linked)`
    return (
      <div key={section.id} className="flex flex-col gap-1">
        <div className="flex items-center gap-0.5">
          <button
            type="button"
            className="flex size-5 shrink-0 items-center justify-center rounded-full text-faint transition-colors hover:bg-accent hover:text-foreground [&_svg]:size-3"
            aria-label={expanded ? `Collapse ${section.name} chats` : `Expand ${section.name} chats`}
            aria-expanded={expanded}
            title={expanded ? `Collapse ${section.name} chats` : `Expand ${section.name} chats`}
            onClick={() => toggleProjectSection(section.id)}
          >
            {expanded ? <ChevronDownIcon /> : <ChevronRightIcon />}
          </button>
          <button
            type="button"
            className={cn(
              'flex h-[28px] min-w-0 flex-1 items-center gap-1.5 rounded-[8px] px-2 text-left text-[12px] transition-colors [&_svg]:size-3.5 [&_svg]:shrink-0',
              section.active
                ? 'bg-selected-row text-selected-row-foreground hover:bg-selected-row'
                : 'text-soft hover:bg-accent hover:text-foreground',
            )}
            title={rowTitle}
            onClick={() => selectProjectSection(section)}
          >
            <FolderIcon style={{ color: FOLDER_ACCENT }} />
            <span className="min-w-0 truncate font-medium">{section.name}</span>
            {section.active ? (
              <span className="ml-auto flex shrink-0 items-center gap-1.5">
                <span className="text-[10px] font-semibold tracking-[0.04em] text-primary">ACTIVE</span>
                <span className="text-[10.5px] font-semibold tabular-nums opacity-75">{section.entries.length}</span>
              </span>
            ) : (
              <span className="ml-auto shrink-0 text-[10.5px] font-semibold tabular-nums text-faint">{section.entries.length}</span>
            )}
          </button>
        </div>
        {!expanded ? null : (
          <div className="ml-[9px] flex flex-col gap-1 border-l border-border-soft pl-2">
            {section.entries.length === 0 ? (
              <div className="px-1.5 py-0.5 text-[11px]/[1.5] text-faint">No chats</div>
            ) : groupByDate ? (
              section.groups.map((bucket) => (
                <div key={bucket.group} className="flex flex-col gap-1">
                  <span className="px-1.5 pt-0.5 text-[11px] font-medium text-faint">{bucket.group}</span>
                  {bucket.entries.map(renderSessionEntry)}
                </div>
              ))
            ) : (
              <div className="flex flex-col gap-1">{section.entries.map(renderSessionEntry)}</div>
            )}
          </div>
        )}
      </div>
    )
  }

  const [sessionsWidth, setSessionsWidth] = useState(readStoredSessionsWidth)
  useEffect(() => {
    onSessionsWidthChange?.(sessionsWidth)
  }, [sessionsWidth, onSessionsWidthChange])
  const sessionsRowRef = useRef<HTMLDivElement | null>(null)
  const sessionsAsideRef = useRef<HTMLElement | null>(null)
  // Width lives on the ref so the drag loop can mutate the pane's inline style
  // directly (no re-render per pointer move); state mirrors it for ARIA and
  // re-renders, and mid-drag renders read the ref to avoid snapping back.
  const sessionsWidthRef = useRef(sessionsWidth)
  sessionsWidthRef.current = sessionsWidth
  const sessionsDragRef = useRef<{ pointerId: number; startX: number; startWidth: number; rowWidth: number } | null>(null)
  useEffect(() => () => {
    if (sessionsDragRef.current) {
      sessionsDragRef.current = null
      document.body.style.cursor = ''
      document.body.style.userSelect = ''
    }
  }, [])

  const clampSessionsWidth = (width: number, rowWidth = sessionsRowRef.current?.getBoundingClientRect().width ?? 0): number => {
    const roomForSidebar = rowWidth > 0 ? rowWidth - SESSIONS_SEPARATOR_PX - CHAT_COLUMN_MIN_PX : SESSIONS_SIDEBAR_MAX_PX
    const max = Math.max(SESSIONS_SIDEBAR_MIN_PX, Math.min(SESSIONS_SIDEBAR_MAX_PX, roomForSidebar))
    return Math.round(Math.min(max, Math.max(SESSIONS_SIDEBAR_MIN_PX, width)))
  }

  const persistSessionsWidth = (width: number): void => {
    try {
      window.localStorage.setItem(SESSIONS_SIDEBAR_WIDTH_KEY, String(width))
    } catch {
      // Storage unavailable; the width just resets on the next launch.
    }
  }

  const toggleGroupByDate = (): void => {
    const next = !groupByDate
    setGroupByDate(next)
    try {
      if (next) window.localStorage.removeItem(SESSIONS_GROUP_BY_DATE_KEY)
      else window.localStorage.setItem(SESSIONS_GROUP_BY_DATE_KEY, 'off')
    } catch {
      // Storage unavailable; the sidebar falls back to grouped on the next launch.
    }
  }

  // A project the user never touched follows the sidebar default: the one you are
  // in is open, the rest are tucked away.
  const isProjectSectionExpanded = (projectId: string): boolean =>
    projectExpanded[projectId] ?? projectId === activeProjectId

  const toggleProjectSection = (projectId: string): void => {
    const next = { ...projectExpanded, [projectId]: !isProjectSectionExpanded(projectId) }
    setProjectExpanded(next)
    persistProjectExpanded(next)
  }

  const selectProjectSection = (section: SidebarProjectSection): void => {
    if (section.active) {
      toggleProjectSection(section.id)
      return
    }
    onSelectProject?.(section.id)
    if (!isProjectSectionExpanded(section.id)) {
      const next = { ...projectExpanded, [section.id]: true }
      setProjectExpanded(next)
      persistProjectExpanded(next)
    }
  }

  const applySessionsWidth = (width: number): void => {
    const clamped = clampSessionsWidth(width)
    sessionsWidthRef.current = clamped
    setSessionsWidth(clamped)
    persistSessionsWidth(clamped)
  }

  const beginSessionsResize = (event: PointerEvent<HTMLDivElement>): void => {
    if (event.button !== 0) return
    sessionsDragRef.current = {
      pointerId: event.pointerId,
      startX: event.clientX,
      startWidth: sessionsWidthRef.current,
      rowWidth: sessionsRowRef.current?.getBoundingClientRect().width ?? 0,
    }
    event.currentTarget.setPointerCapture(event.pointerId)
    // Sweeping the pointer across the page must not select text or flash the cursor.
    document.body.style.cursor = 'col-resize'
    document.body.style.userSelect = 'none'
  }

  const moveSessionsResize = (event: PointerEvent<HTMLDivElement>): void => {
    const drag = sessionsDragRef.current
    if (!drag || drag.pointerId !== event.pointerId) return
    const width = clampSessionsWidth(drag.startWidth + (drag.startX - event.clientX), drag.rowWidth)
    sessionsWidthRef.current = width
    const aside = sessionsAsideRef.current
    if (aside) {
      aside.style.width = `${width}px`
      aside.style.flexBasis = `${width}px`
    }
  }

  const endSessionsResize = (event: PointerEvent<HTMLDivElement>): void => {
    const drag = sessionsDragRef.current
    if (!drag || drag.pointerId !== event.pointerId) return
    sessionsDragRef.current = null
    if (event.currentTarget.hasPointerCapture(event.pointerId)) event.currentTarget.releasePointerCapture(event.pointerId)
    document.body.style.cursor = ''
    document.body.style.userSelect = ''
    setSessionsWidth(sessionsWidthRef.current)
    persistSessionsWidth(sessionsWidthRef.current)
  }

  const onSessionsResizeKeyDown = (event: KeyboardEvent<HTMLDivElement>): void => {
    if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') return
    event.preventDefault()
    applySessionsWidth(sessionsWidthRef.current + (event.key === 'ArrowLeft' ? 1 : -1) * (event.shiftKey ? 48 : 16))
  }

  return (
    <div ref={sessionsRowRef} className="flex h-full w-full min-h-0 min-w-0 flex-1 flex-row overflow-hidden">
      <aside
        ref={sessionsAsideRef}
        className={cn('flex h-full min-h-0 shrink-0 grow-0 flex-col overflow-hidden bg-sidebar', sessionsCollapsed && 'hidden')}
        style={sessionsCollapsed ? undefined : { width: sessionsWidthRef.current, flexBasis: sessionsWidthRef.current }}
      >
        <div className="px-3 pb-1.5 pt-2.5">
          <DropdownMenu>
            <DropdownMenuTrigger asChild>
              <button
                className="flex h-[34px] w-full items-center gap-2 rounded-[10px] border border-border-soft bg-surface-1/90 bg-gradient-to-b from-white/[0.06] to-transparent px-3 text-[12.5px] font-medium text-foreground shadow-[0_1px_2px_rgba(0,0,0,0.08),var(--glass-rim)] transition-all hover:border-border-strong hover:bg-accent active:scale-[0.99] [&_svg]:size-3.5"
                title="Start a new chat"
              >
                <PlusIcon />
                <span>New Session</span>
                <ChevronDownIcon className="ml-auto opacity-60" />
              </button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align="start" className="w-(--radix-dropdown-menu-trigger-width)">
              <DropdownMenuItem className="text-[12.5px]" onSelect={() => void handleNewSession()}>
                <PlusIcon />
                <span>New Session</span>
              </DropdownMenuItem>
              {chatEngines.length > 0 ? (
                <>
                  <DropdownMenuSeparator />
                  {chatEngines.map((engine) => (
                    <DropdownMenuItem
                      key={engine.id}
                      className="text-[12.5px]"
                      title={`${engine.description}${engine.unavailableReason ? `\n${engine.unavailableReason}` : ''}`}
                      onSelect={() => startEngineDraft(engine.id)}
                    >
                      <PlusIcon />
                      <span>New {engine.name} chat</span>
                    </DropdownMenuItem>
                  ))}
                </>
              ) : null}
            </DropdownMenuContent>
          </DropdownMenu>
        </div>

        <div className="flex min-h-0 flex-1 flex-col overflow-y-auto px-3 py-2">
          <div className="mb-1.5 flex items-center justify-between gap-1">
            <span className="min-w-0 truncate text-[11.5px] font-semibold text-faint">Workspaces</span>
            <div className="flex shrink-0 items-center gap-0.5">
              <button className="grid size-[24px] place-items-center rounded-[6px] text-faint transition-colors hover:bg-accent hover:text-foreground [&_svg]:size-[13.5px]" title="Refresh sessions" onClick={() => { void refreshSessions({ userInitiated: true }); void refreshEngineSessions() }}>
                <SearchIcon />
              </button>
              {archiveableIds.length > 0 ? (
                <button
                  className="grid size-[24px] place-items-center rounded-[6px] text-faint transition-colors hover:bg-accent hover:text-foreground [&_svg]:size-[13.5px]"
                  title="Archive this project's chats"
                  aria-label="Archive this project's chats"
                  onClick={() => setArchiveAllIds([...archiveableIds])}
                >
                  <ArchiveIcon />
                </button>
              ) : null}
              <button
                className={cn(
                  'grid size-[24px] place-items-center rounded-[6px] transition-colors [&_svg]:size-[13.5px]',
                  showArchived ? 'bg-accent text-primary' : 'text-faint hover:bg-accent hover:text-foreground',
                )}
                title={showArchived ? 'Showing archived chats' : 'Show archived chats'}
                aria-label={showArchived ? 'Showing archived chats' : 'Show archived chats'}
                onClick={() => setShowArchived((value) => !value)}
              >
                <ArchiveIcon />
              </button>
              {onOpenSettings ? (
                <button className="grid size-[24px] place-items-center rounded-[6px] text-faint transition-colors hover:bg-accent hover:text-foreground [&_svg]:size-[13.5px]" onClick={() => onOpenSettings()} title="Settings">
                  <SettingsIcon />
                </button>
              ) : null}
              <button
                className="grid size-[24px] place-items-center rounded-[6px] text-faint transition-colors hover:bg-accent hover:text-foreground [&_svg]:size-[13.5px]"
                title="Create project in Google AI Studio (https://aistudio.google.com/apps)"
                aria-label="Create project in Google AI Studio"
                onClick={() => onOpenLink?.('https://aistudio.google.com/apps')}
              >
                <ExternalIcon className="size-[13.5px]" />
              </button>
              <button className="grid size-[24px] place-items-center rounded-[6px] text-faint transition-colors hover:bg-accent hover:text-foreground [&_svg]:size-[13.5px]" title="New session" onClick={() => void handleNewSession()}>
                <PlusIcon />
              </button>
            </div>
          </div>

          {showWorkspaceRow ? (
            <div className="flex items-center gap-2 rounded-md px-2 py-1.5 text-xs font-medium text-foreground [&_svg]:size-3.5 [&_svg]:shrink-0 [&_svg]:text-folder">
              <FolderIcon />
              <span className="truncate" title={workspaceName ?? 'workspace'}>{workspaceName ?? 'workspace'}</span>
            </div>
          ) : !workspaceSelected ? (
            // The boot fallback root is a runtime cwd, not a project. Present an
            // explicit empty state instead of a default project row.
            <div className="flex flex-col items-start gap-1.5 rounded-md px-2 py-1.5">
              <p className="m-0 text-[10px]/[1.45] text-faint">No project selected. Open a folder or build an app in Google AI Studio.</p>
              <div className="flex flex-wrap items-center gap-1.5">
                {onOpenWorkspace ? (
                  <button
                    className="h-[22px] rounded-md border border-border-strong px-2 text-[10px] font-semibold text-soft transition-colors hover:bg-accent hover:text-foreground"
                    onClick={() => onOpenWorkspace()}
                  >
                    Open folder
                  </button>
                ) : null}
                <button
                  className="h-[22px] rounded-md border border-border-strong px-2 text-[10px] font-semibold text-soft transition-colors hover:bg-accent hover:text-foreground"
                  onClick={() => onOpenLink?.('https://aistudio.google.com/apps')}
                  title="Create app project in Google AI Studio (https://aistudio.google.com/apps)"
                >
                  Create Project (AI Studio)
                </button>
              </div>
            </div>
          ) : null}

          <div className="mt-2 flex flex-col gap-1.5">
            <div className="flex items-center justify-between">
              <div className="flex items-center gap-1.5 px-1.5">
                <span className="text-[10.5px] font-semibold tracking-[0.07em] text-faint">CHATS</span>
                {sessionsLoaded ? (
                  <span className="inline-flex h-[17px] min-w-[17px] items-center justify-center rounded-full bg-accent px-1.5 text-[10px] font-semibold tabular-nums text-muted-foreground">
                    {totalListedChats}
                  </span>
                ) : null}
              </div>
              <div className="flex items-center gap-0.5">
                <button
                  className="grid size-[24px] shrink-0 place-items-center rounded-[6px] text-faint transition-colors hover:bg-accent hover:text-foreground [&_svg]:size-[13.5px]"
                  title="New chat"
                  aria-label="New chat"
                  onClick={() => void handleNewSession()}
                >
                  <PlusIcon />
                </button>
                <button
                  className={cn(
                    'grid size-[24px] shrink-0 place-items-center rounded-[6px] transition-colors [&_svg]:size-[13.5px]',
                    groupByDate ? 'bg-accent text-primary' : 'text-faint hover:bg-accent hover:text-foreground',
                  )}
                  title={groupByDate ? 'Chats grouped by date' : 'Chats listed together'}
                  aria-label={groupByDate ? 'Chats grouped by date' : 'Chats listed together'}
                  aria-pressed={groupByDate}
                  onClick={toggleGroupByDate}
                >
                  <CalendarIcon />
                </button>
              </div>
            </div>
            {sessionListError ? (
              <div role="status" className="flex items-center justify-between gap-2 rounded-md border border-border-soft px-2 py-1.5 text-[10px]/[1.45] text-faint">
                <span>{sessionListError === SESSION_LIST_TIMEOUT_MESSAGE ? `ND Harness is slow to list chats${sessions.length ? '; showing the last known list' : ''}.` : `Couldn't refresh chats: ${sessionListError}`}</span>
                <button
                  className="h-[20px] shrink-0 rounded-md border border-border-strong px-2 text-[10px] font-semibold text-soft transition-colors hover:bg-accent hover:text-foreground"
                  onClick={() => void refreshSessions({ userInitiated: true })}
                >
                  Retry
                </button>
              </div>
            ) : null}
            {!sessionsLoaded ? (
              <div className="px-0.5 py-2 text-[10px]/[1.5] text-faint">Loading sessions…</div>
            ) : (
              <>
                {chatSections.map(renderProjectSection)}
                {!harnessSessionsLoaded && listedEngineSessions.length > 0 ? (
                  <div className="px-0.5 py-1 text-[9px]/[1.4] text-faint animate-pulse">Syncing harness chats…</div>
                ) : null}
              </>
            )}
          </div>
        </div>

        <footer className="mt-auto border-t border-border-soft px-3 py-2">
          <button className="flex w-full items-center gap-2 rounded-[9px] px-2.5 py-2 text-[12.5px] font-medium text-soft transition-colors hover:bg-accent hover:text-foreground [&_svg]:size-[15px] [&_svg]:text-faint" onClick={() => onOpenSettings?.()} title="Settings">
            <SettingsIcon />
            <span>Settings</span>
          </button>
        </footer>
      </aside>

      {!sessionsCollapsed ? (
        <div
          role="separator"
          aria-label="Resize sessions sidebar"
          aria-orientation="vertical"
          aria-valuemin={SESSIONS_SIDEBAR_MIN_PX}
          aria-valuemax={SESSIONS_SIDEBAR_MAX_PX}
          aria-valuenow={sessionsWidth}
          aria-disabled={threadCollapsed || undefined}
          tabIndex={threadCollapsed ? -1 : 0}
          className={cn(
            "relative w-[5px] shrink-0 cursor-col-resize touch-none select-none outline-none before:absolute before:inset-y-0 before:-right-2 before:left-0 before:content-[''] [&_div]:transition-[width,background-color] [&_div]:duration-150 hover:[&_div]:w-0.5 hover:[&_div]:bg-primary focus-visible:[&_div]:w-0.5 focus-visible:[&_div]:bg-primary active:[&_div]:w-0.5 active:[&_div]:bg-primary",
            threadCollapsed && 'pointer-events-none',
          )}
          onPointerDown={threadCollapsed ? undefined : beginSessionsResize}
          onPointerMove={threadCollapsed ? undefined : moveSessionsResize}
          onPointerUp={threadCollapsed ? undefined : endSessionsResize}
          onPointerCancel={threadCollapsed ? undefined : endSessionsResize}
          onDoubleClick={threadCollapsed ? undefined : () => applySessionsWidth(SESSIONS_SIDEBAR_DEFAULT_PX)}
          onKeyDown={threadCollapsed ? undefined : onSessionsResizeKeyDown}
        >
          <div className="mx-auto h-full w-px bg-border-strong" />
        </div>
      ) : null}

      <Dialog open={archiveAllIds !== null} onOpenChange={(open) => { if (!open && !archivingAll) setArchiveAllIds(null) }}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Archive {archiveAllIds?.length ?? 0} chat threads?</DialogTitle>
            <DialogDescription>
              These threads will leave the active list and remain available under archived chats. Running sessions will not be stopped.
            </DialogDescription>
          </DialogHeader>
          <DialogFooter>
            <DialogClose asChild>
              <Button variant="outline" disabled={archivingAll}>Cancel</Button>
            </DialogClose>
            <Button variant="destructive" disabled={archivingAll || !archiveAllIds?.length} onClick={() => void confirmArchiveAll()}>
              {archivingAll ? 'Archiving…' : 'Archive chats'}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>

      <aside className={cn('flex h-full min-h-0 min-w-0 flex-1 flex-col overflow-hidden bg-surface-0', threadCollapsed && 'hidden')}>
        <header className="flex h-[42px] shrink-0 items-center justify-between border-b border-border-soft bg-sidebar/80 px-3 backdrop-blur-xl">
          <div className="flex min-w-0 flex-1 flex-row items-center gap-2.5">
            {activeSession || activeEngineSession || draftEngineId !== null ? (
              <ChatAvatar
                name={
                  activeSession
                    ? sessionTitle(activeSession)
                    : activeEngineSession
                      ? activeEngineSession.title
                      : `New ${activeEngineName} chat`
                }
                fallbackName={onHarnessThread ? 'ND' : activeEngineName}
                seed={activeSession?.sessionId ?? activeEngineSession?.sessionId ?? activeEngineId}
                size={26}
                status={
                  busy
                    ? 'busy'
                    : activeSession?.archived === true || activeEngineSession?.archived === true
                      ? 'archived'
                      : 'idle'
                }
                ringClassName="ring-sidebar"
              />
            ) : null}
            <div className="flex min-w-0 flex-1 flex-col justify-center gap-px">
              <span className="m-0 text-[10px]/[1.2] font-medium tracking-[0.06em] text-faint">{onHarnessThread ? 'ACTIVE THREAD' : 'ENGINE THREAD'}</span>
              <strong
                className="truncate text-[13px]/[1.25] font-semibold tracking-[-0.01em] text-foreground"
                title={activeSession ? sessionTitle(activeSession) : undefined}
              >
                {activeSession
                  ? sessionTitle(activeSession)
                  : activeEngineSession
                    ? activeEngineSession.title
                    : draftEngineId !== null
                    ? `New ${activeEngineName} chat`
                    : 'No session'}
              </strong>
            </div>
          </div>
          <div className="flex shrink-0 items-center gap-1.5">
            {activeSessionId && checkpointClient ? (
              <CheckpointTimeline
                sessionId={activeSessionId}
                client={checkpointClient}
                currentBranch={activeSessionWorktree?.branch ?? gitStatus?.branch ?? null}
                onRestored={() => {
                  refreshGitSnapshot()
                  if (activeSessionId) void refreshActiveWorktreeStatus(activeSessionId)
                }}
                onError={onError}
                compact
              />
            ) : null}
            <Button
              variant="ghost"
              size="xs"
              aria-pressed={splitMode}
              aria-label={splitMode ? 'Switch to single chat view' : 'Open multi-chat split view'}
              title={splitMode ? 'Return to single chat view' : 'Watch up to 4 chats side by side'}
              className={cn(
                'h-[26px] rounded-[7px] border px-2 text-[11px] font-medium',
                splitMode
                  ? 'border-primary/30 bg-primary/12 text-primary'
                  : 'border-border-soft text-faint hover:bg-accent hover:text-foreground',
              )}
              onClick={toggleSplitMode}
            >
              {splitMode ? `Split (${splitPanes.length})` : 'Split'}
            </Button>
            <span
              className={cn(
                'inline-block size-2 rounded-full',
                status?.state === 'ready' && 'bg-primary',
                (status?.state === 'running' || status?.state === 'starting') && 'animate-pulse-dot bg-info',
                status?.state === 'error' && 'bg-destructive',
                !status?.state || status.state === 'stopped' ? 'bg-faint' : '',
              )}
              title={status?.error}
            />
            <Button
              variant="ghost"
              size="icon-xs"
              aria-label="Collapse engine thread"
              title="Collapse engine thread"
              onClick={onToggleThreadCollapsed}
            >
              <SidebarToggleIcon className="size-3.5" />
            </Button>
          </div>
        </header>

        {splitMode ? (
          <ChatSplitStage
            panes={splitPanes}
            candidates={splitCandidates}
            threads={threads}
            busySessions={busySessions}
            focusedSessionId={activeSessionId}
            onFocusPane={(sessionId) => setActiveSessionId(sessionId)}
            onAddPane={(sessionId) => updateSplitPanes((current) => addSplitPane(current, sessionId))}
            onRemovePane={(index) => updateSplitPanes((current) => removeSplitPane(current, index))}
            onSwapPanes={(from, to) => updateSplitPanes((current) => swapSplitPanes(current, from, to))}
            onOpenAlone={(sessionId) => {
              setActiveSessionId(sessionId)
              setSplitMode(false)
            }}
            onExitSplit={() => setSplitMode(false)}
            onEnsureLoaded={ensureSplitSessionLoaded}
            onSendMessage={sendSplitMessage}
            onStopSession={stopSplitSession}
            worktreeBranches={worktreeBranches}
            {...(onOpenFile ? { onOpenFile } : {})}
            {...(onOpenLink ? { onOpenLink } : {})}
          />
        ) : (
        <>

        {isGitRepo || activeSessionWorktree ? (
          <div className="flex items-center justify-between gap-2 border-b border-border-soft bg-surface-0/40 px-3 py-1.5">
            <ThreadWorktreeChip
              mode={activeSessionWorktree ? 'worktree' : worktreeMode}
              locked={worktreeLocked}
              disabled={!isGitRepo || busy || submitting}
              {...(!isGitRepo ? { disabledReason: 'Open a Git repository to isolate threads in worktrees' } : {})}
              worktree={activeSessionWorktree}
              status={activeWorktreeStatus}
              busy={worktreeBusy}
              error={worktreeError}
              onModeChange={setWorktreeMode}
              onApplyToBase={handleApplyWorktreeToBase}
              onRemove={handleRemoveWorktree}
              {...(activeSessionId ? { onRefreshStatus: () => refreshActiveWorktreeStatus(activeSessionId) } : {})}
            />
          </div>
        ) : null}

        {/* Harness runtime health is a harness-thread concern; engine chats
            authenticate natively and never route through ND providers. */}
        {onHarnessThread && !status?.sourceReady ? (
          <div className="mx-3 mt-2.5 flex flex-col gap-[3px] rounded-[7px] border border-info/25 bg-info/[0.07] p-2.5 text-[9px] text-info">
            <div className="flex items-center justify-between gap-2">
              <strong>Runtime not set up</strong>
              {onOpenSettings ? (
                <button className="shrink-0 rounded border border-info/35 px-1.5 py-0.5 font-medium hover:bg-info/10" onClick={() => onOpenSettings('capabilities')}>
                  Open Capabilities
                </button>
              ) : null}
            </div>
            <span>Set it up in Settings → Capabilities, or reinstall ND.</span>
          </div>
        ) : null}
        {onHarnessThread && status?.sourceReady && status.apiKeyRequired && !status.apiKeyPresent ? (
          <div className="mx-3 mt-2.5 flex flex-col gap-[3px] rounded-[7px] border border-warning/25 bg-warning/10 p-2.5 text-[9px] text-warning">
            <div className="flex items-center justify-between gap-2">
              <strong>Provider credential missing</strong>
              {onOpenSettings ? (
                <button className="shrink-0 rounded border border-warning/35 px-1.5 py-0.5 font-medium hover:bg-warning/10" onClick={() => onOpenSettings('models')}>
                  Open Models
                </button>
              ) : null}
            </div>
            <span>Add a credential for <code className="font-mono">{status.provider}</code> in Settings → Models.</span>
          </div>
        ) : null}

        {activeEngineId === CHATGPT_WEB_ENGINE_ID ? (
          <div className="mx-3 mt-2.5 space-y-1.5">
            <div className="flex flex-wrap items-center justify-between gap-x-2 gap-y-1 rounded-[7px] border border-border-soft bg-surface-1 px-2.5 py-1.5 text-[10px]">
              <div className="flex min-w-0 items-center gap-2">
                <span className="shrink-0 font-medium text-soft">ChatGPT Project:</span>
              {chatGptProjectBinding ? (
                <span className="flex min-w-0 items-center gap-1.5 truncate">
                  <strong className="truncate font-semibold text-foreground">
                    {chatGptProjectBinding.chatGptProjectRef}
                  </strong>
                  {chatGptProjectBinding.source === 'auto' ? (
                    <span className="shrink-0 rounded bg-accent px-1 py-0.5 text-[8px] text-faint">
                      auto-matched
                    </span>
                  ) : null}
                </span>
              ) : (
                <span className="truncate text-faint">
                  No project linked — chats start a new direct ChatGPT chat (optional)
                </span>
              )}
            </div>
            <div className="flex shrink-0 items-center gap-1.5">
              {chatGptProjectBinding?.chatGptProjectUrl ? (
                <button
                  type="button"
                  className="rounded border border-border-soft px-1.5 py-0.5 text-[9px] text-faint hover:bg-accent hover:text-foreground"
                  onClick={() => onOpenLink?.(chatGptProjectBinding.chatGptProjectUrl)}
                  title="Open project in browser"
                >
                  Open in ChatGPT
                </button>
              ) : (
                <button
                  type="button"
                  className="rounded border border-border-soft px-1.5 py-0.5 text-[9px] text-faint hover:bg-accent hover:text-foreground"
                  onClick={() => onOpenLink?.('https://chatgpt.com/projects')}
                  title="Browse ChatGPT projects"
                >
                  chatgpt.com/projects
                </button>
              )}
              <button
                type="button"
                className="rounded bg-primary/10 px-2 py-0.5 text-[9px] font-medium text-primary hover:bg-primary/20"
                onClick={() => setChatGptProjectModalOpen(true)}
              >
                {chatGptProjectBinding ? 'Change' : 'Link Project'}
              </button>
            </div>
            </div>
            <BrowserModeSelector mode={chatGptModeSettings.mode} onSelect={(mode) => void handleSelectChatGptMode(mode)} />
          </div>
        ) : null}

        {activeEngineId === GEMINI_WEB_ENGINE_ID || activeEngineId === AISTUDIO_WEB_ENGINE_ID ? (
          <div className="mx-3 mt-2.5 space-y-1.5">
            <div className="flex flex-wrap items-center justify-between gap-x-2 gap-y-1 rounded-[7px] border border-border-soft bg-surface-1 px-2.5 py-1.5 text-[10px]">
              <div className="flex min-w-0 items-center gap-2">
                <span className="shrink-0 font-medium text-soft">
                  {activeEngineId === AISTUDIO_WEB_ENGINE_ID ? 'AI Studio App:' : 'Gemini / AI Studio:'}
                </span>
                {geminiGemBinding ? (
                  <span className="flex min-w-0 items-center gap-1.5 truncate">
                    <strong className="truncate font-semibold text-foreground">
                      {geminiGemBinding.gemRef}
                    </strong>
                    {geminiGemBinding.source === 'auto' ? (
                      <span className="shrink-0 rounded bg-accent px-1 py-0.5 text-[8px] text-faint">
                        auto-matched
                      </span>
                    ) : null}
                  </span>
                ) : (
                  <span className="truncate text-faint">
                    {activeEngineId === AISTUDIO_WEB_ENGINE_ID
                      ? 'No app linked — build apps at aistudio.google.com/apps (optional)'
                      : 'No project/skill linked — chats use your default Gemini (optional)'}
                  </span>
                )}
              </div>
              <div className="flex shrink-0 items-center gap-1.5">
                <button
                  type="button"
                  className="rounded border border-border-soft px-1.5 py-0.5 text-[9px] text-faint hover:bg-accent hover:text-foreground"
                  onClick={() => onOpenLink?.('https://aistudio.google.com/apps')}
                  title="Create app project in Google AI Studio (https://aistudio.google.com/apps)"
                >
                  Create Project (AI Studio)
                </button>
                {geminiGemBinding?.gemUrl ? (
                  <button
                    type="button"
                    className="rounded border border-border-soft px-1.5 py-0.5 text-[9px] text-faint hover:bg-accent hover:text-foreground"
                    onClick={() => onOpenLink?.(geminiGemBinding.gemUrl)}
                    title="Open in Gemini / AI Studio"
                  >
                    Open in Google
                  </button>
                ) : (
                  <button
                    type="button"
                    className="rounded border border-border-soft px-1.5 py-0.5 text-[9px] text-faint hover:bg-accent hover:text-foreground"
                    onClick={() => onOpenLink?.('https://gemini.google.com/customize/skills')}
                    title="Browse Gemini skills"
                  >
                    gemini.google.com/customize/skills
                  </button>
                )}
                <button
                  type="button"
                  className="rounded bg-primary/10 px-2 py-0.5 text-[9px] font-medium text-primary hover:bg-primary/20"
                  onClick={() => setGeminiGemModalOpen(true)}
                >
                  {geminiGemBinding ? 'Change' : 'Link Project'}
                </button>
              </div>
            </div>

            {activeEngineId === GEMINI_WEB_ENGINE_ID ? (
              <BrowserModeSelector mode={geminiModeSettings.mode} onSelect={(mode) => void handleSelectGeminiMode(mode)} />
            ) : null}
          </div>
        ) : null}

        {activeEngineId === DEEPSEEK_WEB_ENGINE_ID ? (
          <div className="mx-3 mt-2.5 space-y-1.5">
            <div className="flex items-center justify-between gap-2 rounded-[7px] border border-border-soft bg-surface-1 px-2.5 py-1.5 text-[10px]">
              <span className="min-w-0 truncate text-soft">
                DeepSeek Web · signed-in chat.deepseek.com · DeepThink selectable per chat
              </span>
              <button
                type="button"
                className="shrink-0 rounded border border-border-soft px-1.5 py-0.5 text-[9px] text-faint hover:bg-accent hover:text-foreground"
                onClick={() => onOpenLink?.('https://chat.deepseek.com/')}
                title="Open DeepSeek in browser"
              >
                Open DeepSeek
              </button>
            </div>
            <BrowserModeSelector
              mode={deepSeekModeSettings.mode}
              onSelect={(mode) => void handleSelectDeepSeekMode(mode)}
              modes={['auto', 'extension', 'cdp']}
            />
          </div>
        ) : null}

        {(() => {
          const webInfo = activeEngineId ? WEB_ENGINE_INFO[activeEngineId] : undefined
          if (!webInfo || !activeEngineId) return null
          return (
            <div className="mx-3 mt-2.5 space-y-1.5">
              <div className="flex items-center justify-between gap-2 rounded-[7px] border border-border-soft bg-surface-1 px-2.5 py-1.5 text-[10px]">
                <span className="min-w-0 truncate text-soft">
                  {webInfo.label}
                </span>
                <button
                  type="button"
                  className="shrink-0 rounded border border-border-soft px-1.5 py-0.5 text-[9px] text-faint hover:bg-accent hover:text-foreground"
                  onClick={() => onOpenLink?.(webInfo.url)}
                  title={`Open ${webInfo.linkText} in browser`}
                >
                  {webInfo.linkText}
                </button>
              </div>
              <BrowserModeSelector
                mode={genericModeSettings[activeEngineId]?.mode ?? (activeEngineId === GROK_WEB_ENGINE_ID ? grokModeSettings.mode : 'auto')}
                onSelect={(mode) => void handleSelectWebEngineMode(activeEngineId, mode)}
                modes={['auto', 'extension', 'cdp']}
              />
            </div>
          )
        })()}

        {changedFiles.length > 0 ? (
          <ChangedFilesCard
            files={changedFiles}
            sessionId={activeSessionId}
            currentBranch={activeSessionWorktree?.branch ?? gitStatus?.branch ?? null}
            {...(onOpenFile ? { onOpenFile } : {})}
            {...(onReviewAll ? { onReviewAll } : {})}
            onCheckpointRestored={() => {
              refreshGitSnapshot()
              if (activeSessionId) void refreshActiveWorktreeStatus(activeSessionId)
            }}
            onError={onError}
          />
        ) : null}

        <div className="relative min-h-0 flex-1">
          <div className="h-full overflow-auto px-3 pt-2.5 pb-4" ref={scrollRef} onScroll={onFeedScroll}>
          {entries.length === 0 && !busy ? (
            <div className="flex h-full flex-col items-center justify-center gap-2 p-6 text-center text-faint">
              <span className={cn(
                'mb-1.5 grid size-[52px] place-items-center rounded-[16px] border text-primary shadow-sm [&_svg]:size-[22px]',
                workspaceProfile === 'general'
                  ? 'border-sky-500/30 bg-sky-500/12 text-sky-600 shadow-[0_8px_24px_rgba(14,165,233,0.16),inset_0_1px_0_rgba(255,255,255,0.22)] dark:text-sky-400'
                  : 'border-primary/30 bg-primary/12 text-primary shadow-[0_8px_24px_rgba(var(--primary-rgb),0.18),inset_0_1px_0_rgba(255,255,255,0.22)]',
              )}>
                {workspaceProfile === 'general' ? <SparkIcon /> : <TerminalIcon />}
              </span>
              <div className="flex items-center gap-2">
                <h3 className="m-0 text-[16px] font-semibold tracking-[-0.02em] text-foreground">
                  {workspaceProfile === 'general' ? 'ND Assistant' : onHarnessThread ? 'ND Coding Agent' : activeEngineName}
                </h3>
                <span className={cn(
                  'rounded-full px-2 py-0.5 text-[10px] font-semibold tracking-wide uppercase',
                  workspaceProfile === 'general'
                    ? 'border border-sky-500/25 bg-sky-500/12 text-sky-700 dark:text-sky-400'
                    : 'border border-emerald-500/25 bg-emerald-500/12 text-emerald-700 dark:text-emerald-400',
                )}>
                  {workspaceProfile === 'general' ? 'General' : 'Coding'}
                </span>
              </div>
              <p className="m-0 max-w-[360px] text-[12.5px]/[1.6] text-muted-foreground">
                {workspaceProfile === 'general'
                  ? 'Create, learn, and explore — write documents, research the web, plan company goals, or design in ND Pencil.'
                  : 'Build, debug, and ship — inspect repository code, run tests, and execute autonomous coding workflows.'}
              </p>

              {/* Quick starter chips */}
              <div className="mt-4 flex max-w-[400px] flex-wrap justify-center gap-2">
                {workspaceProfile === 'general' ? (
                  <>
                    <button
                      type="button"
                      className="inline-flex items-center gap-1.5 rounded-full border border-border-soft bg-surface-1/90 px-3.5 py-1.5 text-[12px] font-medium text-soft shadow-[0_1px_2px_rgba(0,0,0,0.06),var(--glass-rim)] transition-all hover:border-primary/40 hover:bg-primary/10 hover:text-foreground [&_svg]:size-3.5 [&_svg]:text-primary"
                      onClick={() => {
                        setPrompt('Draft an executive summary and action plan for: ')
                        textareaRef.current?.focus()
                      }}
                    >
                      <FileIcon /> Draft a memo or summary
                    </button>
                    <button
                      type="button"
                      className="inline-flex items-center gap-1.5 rounded-full border border-border-soft bg-surface-1/90 px-3.5 py-1.5 text-[12px] font-medium text-soft shadow-[0_1px_2px_rgba(0,0,0,0.06),var(--glass-rim)] transition-all hover:border-primary/40 hover:bg-primary/10 hover:text-foreground [&_svg]:size-3.5 [&_svg]:text-primary"
                      onClick={() => {
                        setPrompt('Research and summarize current best practices for: ')
                        textareaRef.current?.focus()
                      }}
                    >
                      <BrowserIcon /> Research on the web
                    </button>
                    <button
                      type="button"
                      className="inline-flex items-center gap-1.5 rounded-full border border-border-soft bg-surface-1/90 px-3.5 py-1.5 text-[12px] font-medium text-soft shadow-[0_1px_2px_rgba(0,0,0,0.06),var(--glass-rim)] transition-all hover:border-primary/40 hover:bg-primary/10 hover:text-foreground [&_svg]:size-3.5 [&_svg]:text-primary"
                      onClick={() => {
                        setPrompt('Break down this goal into actionable project milestones: ')
                        textareaRef.current?.focus()
                      }}
                    >
                      <SparkIcon /> Plan project milestones
                    </button>
                  </>
                ) : (
                  <>
                    <button
                      type="button"
                      className="inline-flex items-center gap-1.5 rounded-full border border-border-soft bg-surface-1/90 px-3.5 py-1.5 text-[12px] font-medium text-soft shadow-[0_1px_2px_rgba(0,0,0,0.06),var(--glass-rim)] transition-all hover:border-primary/40 hover:bg-primary/10 hover:text-foreground [&_svg]:size-3.5 [&_svg]:text-primary"
                      onClick={() => {
                        setPrompt('Explain the architecture and main components of this repository.')
                        textareaRef.current?.focus()
                      }}
                    >
                      <TerminalIcon /> Explain codebase architecture
                    </button>
                    <button
                      type="button"
                      className="inline-flex items-center gap-1.5 rounded-full border border-border-soft bg-surface-1/90 px-3.5 py-1.5 text-[12px] font-medium text-soft shadow-[0_1px_2px_rgba(0,0,0,0.06),var(--glass-rim)] transition-all hover:border-primary/40 hover:bg-primary/10 hover:text-foreground [&_svg]:size-3.5 [&_svg]:text-primary"
                      onClick={() => {
                        setPrompt('Run the automated test suite and report any failing tests.')
                        textareaRef.current?.focus()
                      }}
                    >
                      <SparkIcon /> Run tests & verify health
                    </button>
                    <button
                      type="button"
                      className="inline-flex items-center gap-1.5 rounded-full border border-border-soft bg-surface-1/90 px-3.5 py-1.5 text-[12px] font-medium text-soft shadow-[0_1px_2px_rgba(0,0,0,0.06),var(--glass-rim)] transition-all hover:border-primary/40 hover:bg-primary/10 hover:text-foreground [&_svg]:size-3.5 [&_svg]:text-primary"
                      onClick={() => {
                        setPrompt('Find and debug any recent errors or regressions in: ')
                        textareaRef.current?.focus()
                      }}
                    >
                      <SearchIcon /> Find & debug issues
                    </button>
                  </>
                )}
              </div>
            </div>
          ) : null}
          {feed.groups.map((group, index) => {
            const isLastAssistant = index === feed.lastAssistantIndex
            const entryRetryPrompt = group.kind === 'entry' && group.entry.kind === 'user' ? group.entry.text : feed.promptAtEntry.get(group.key)
            const entryIndex = group.kind === 'entry' ? feed.entryIndexById.get(group.entry.id) : undefined
            const showApprovePlan = Boolean(
              isLastAssistant
              && !busy
              && !submitting
              && entryIndex !== undefined
              && isCompletedPlanEntryInThread(entries, entryIndex),
            )
            // Off-screen rows skip layout and paint; `auto` remembers each row's
            // rendered height so scrolling back does not jump.
            return (
              <div key={group.key} className="[content-visibility:auto] [contain-intrinsic-size:auto_80px]">
                {group.kind === 'tool-group' ? (
                  <ToolGroupView group={group} {...(onOpenFile ? { onOpenFile: feedHandlers.openFile } : {})} />
                ) : group.kind === 'reasoning-group' ? (
                  <ReasoningCard text={group.text} streaming={busy && index === feed.groups.length - 1} className="ml-[30px]" />
                ) : group.kind === 'context-group' ? (
                  <ContextCard blocks={group.blocks} />
                ) : (
                  <MemoThreadEntryView
                    entry={group.entry}
                    isLastAssistant={isLastAssistant}
                    showApprovePlan={showApprovePlan}
                    onApprovePlan={feedHandlers.approvePlan}
                    {...(entryRetryPrompt ? { retryPrompt: entryRetryPrompt } : {})}
                    onAnswerApproval={feedHandlers.answerApproval}
                    onRetry={feedHandlers.retry}
                    onSwitchModel={feedHandlers.switchModel}
                    onSwitchAccount={feedHandlers.switchAccount}
                    {...(group.kind === 'entry' && group.entry.kind === 'notice' && group.entry.tone === 'error'
                      && ZCODE_MODEL_CONFIG_MISSING.test(group.entry.text) && activeEngineId === ZCODE_CLI_ENGINE_ID
                      ? { onConfigureModel: feedHandlers.configureZcodeModel }
                      : {})}
                    {...(onOpenFile ? { onOpenFile: feedHandlers.openFile } : {})}
                    {...(onOpenLink ? { onOpenLink: feedHandlers.openLink } : {})}
                  />
                )}
              </div>
            )
          })}
          {busy ? (
            <div className="mb-2 flex items-center gap-2.5">
              <span className="grid size-[20px] shrink-0 place-items-center rounded-full bg-primary/15 [&_svg]:size-[11px]">
                <span className="flex items-center gap-[3px]">
                  <span className="size-1 animate-thinking rounded-full bg-primary" />
                  <span className="size-1 animate-thinking rounded-full bg-primary [animation-delay:160ms]" />
                  <span className="size-1 animate-thinking rounded-full bg-primary [animation-delay:320ms]" />
                </span>
              </span>
              <em className="text-[11px] font-normal not-italic text-faint">
                {status?.state === 'starting' && onHarnessThread ? 'Starting runtime…' : onHarnessThread ? 'Thinking…' : `${activeEngineName} is working…`}
              </em>
              {busyElapsedMs >= 30_000 ? (
                <span className="ml-auto mr-1 whitespace-nowrap font-mono text-[9px] tabular-nums text-fainter">
                  Working for {formatElapsed(busyElapsedMs)}
                </span>
              ) : null}
            </div>
          ) : null}
          </div>
          {!atBottom ? (
            <button
              className="absolute bottom-3 left-1/2 z-10 flex -translate-x-1/2 items-center gap-1 rounded-full border border-border-strong bg-surface-1 px-2.5 py-1 text-[9px] font-medium text-soft shadow-[0_4px_16px_rgba(0,0,0,0.35)] transition-colors hover:bg-accent hover:text-foreground [&_svg]:size-[10px]"
              onClick={() => { setAtBottom(true); scrollToEnd() }}
            >
              <ChevronDownIcon /> Latest
            </button>
          ) : null}
        </div>

        {switchAccountTerminalOpen || terminalOpen ? (
          <Suspense fallback={null}>
            <TerminalDock
              open={switchAccountTerminalOpen || terminalOpen}
              sessionId={switchAccountTerminalOpen ? 'antigravity-account' : activeSessionId}
              {...(switchAccountTerminalOpen || !terminalCwd ? {} : { cwd: terminalCwd })}
              onOpenChange={switchAccountTerminalOpen ? setSwitchAccountTerminalOpen : setTerminalOpen}
              onError={onError}
              {...(!switchAccountTerminalOpen ? {
                onFixInChat: (fixPrompt: string) => {
                  setPrompt(fixPrompt)
                  requestAnimationFrame(() => textareaRef.current?.focus())
                },
                ...(pendingScriptRun !== undefined ? { pendingScriptRun } : {}),
                ...(onPendingScriptRunConsumed ? { onPendingScriptRunConsumed } : {}),
              } : {})}
            />
          </Suspense>
        ) : null}

        {activeProjectId && activeProjectId !== PERSONAL_PROJECT_ID ? <ProjectServerControl key={activeProjectId} projectId={activeProjectId} /> : null}

        <div
          className="mx-3 my-2 flex flex-col rounded-[18px] border border-border-strong/75 bg-composer/92 px-3.5 py-3 shadow-[0_10px_32px_-8px_rgba(0,0,0,0.24),var(--glass-rim)] backdrop-blur-2xl transition-[border-color,box-shadow] focus-within:border-ring/65 focus-within:ring-[3px] focus-within:ring-ring/20"
          ref={menuRef}
          onDragOver={(event) => {
            if (Array.from(event.dataTransfer.types).includes('Files')) {
              event.preventDefault()
              event.dataTransfer.dropEffect = 'copy'
            }
          }}
          onDrop={handleComposerDrop}
        >
          {queuedForActive.length > 0 ? (
            <div
              className="mb-[7px] flex max-h-[120px] flex-col gap-0.5 overflow-y-auto border-b border-border-soft pb-1.5 pr-0.5"
              aria-label="Queued messages"
              aria-live="polite"
            >
              {queuedForActive.map((item) => {
                const attachmentCount = item.images.length + item.files.length
                const label = item.text.trim()
                const steeringInFlight = steeringIds.has(item.id)
                const steeringPending = Boolean(item.steering)
                return (
                  <div
                    key={item.id}
                    className="flex min-h-[24px] items-center gap-1.5 rounded-md px-1 text-[11px]"
                    title={label || 'Attachment message'}
                  >
                    {steeringInFlight || steeringPending
                      ? <SpinnerIcon className="size-3 shrink-0 text-faint" />
                      : <CornerDownRightIcon className="size-3 shrink-0 text-faint" />}
                    <span className="min-w-0 flex-1 truncate text-soft">{label || 'Attachment message'}</span>
                    {attachmentCount > 0 ? (
                      <span className="shrink-0 text-faint">+{attachmentCount} file{attachmentCount === 1 ? '' : 's'}</span>
                    ) : null}
                    {steeringPending ? (
                      <span className="shrink-0 text-[10px] text-faint">Steering…</span>
                    ) : busy && canSteer ? (
                      <button
                        type="button"
                        className="flex shrink-0 items-center gap-1 rounded px-1.5 py-[2px] text-[10px] font-medium text-soft transition-colors hover:bg-accent hover:text-foreground disabled:pointer-events-none disabled:opacity-40 [&_svg]:size-3"
                        disabled={steeringInFlight}
                        title="Interrupt the running turn with this message"
                        onClick={() => void steerQueued(item)}
                      >
                        {steeringInFlight ? <SpinnerIcon /> : <CornerDownLeftIcon />}
                        Steer
                      </button>
                    ) : !busy && !submitting ? (
                      <button
                        type="button"
                        className="flex shrink-0 items-center gap-1 rounded px-1.5 py-[2px] text-[10px] font-medium text-soft transition-colors hover:bg-accent hover:text-foreground [&_svg]:size-3"
                        title="Send this queued message now"
                        onClick={() => void sendQueuedNow(item)}
                      >
                        <ArrowUpIcon />
                        Send
                      </button>
                    ) : null}
                    <button
                      type="button"
                      className="grid size-5 shrink-0 place-items-center rounded text-faint transition-colors hover:bg-accent hover:text-foreground disabled:pointer-events-none disabled:opacity-35 [&_svg]:size-3"
                      disabled={steeringInFlight || steeringPending}
                      aria-label={`Discard queued message: ${label || 'Attachment message'}`}
                      title="Discard this queued message"
                      onClick={() => { if (activeSessionId) removeQueued(activeSessionId, item.id) }}
                    >
                      <TrashIcon />
                    </button>
                  </div>
                )
              })}
            </div>
          ) : null}
          {elementChips.length > 0 ? (
            <div className="mb-[7px] flex flex-wrap gap-[5px]" aria-label="Staged UI elements">
              {elementChips.map((chip) => (
                <span
                  key={chip.id}
                  className="inline-flex cursor-help items-center gap-[5px] rounded-full border border-violet-500/35 bg-violet-500/10 py-0.5 pl-[7px] pr-1 font-mono text-[10px] text-violet-700 dark:text-[#a78bfa]"
                  title={chip.hover}
                >
                  <CrosshairIcon className="size-2.5" />
                  <span className="max-w-[180px] truncate">{chip.shortName}</span>
                  <button
                    type="button"
                    className="grid size-3.5 place-items-center rounded-full text-[11px] leading-none text-faint transition-colors hover:bg-[#a78bfa]/25 hover:text-foreground"
                    title="Remove this element"
                    onClick={() => void removeElementChip(chip.id)}
                  >
                    ×
                  </button>
                </span>
              ))}
            </div>
          ) : null}
          <div className="relative">
            {mentionTrigger ? (
              <div className="absolute inset-x-0 bottom-full z-[110] mb-2 max-h-[300px] overflow-y-auto rounded-[12px] border border-border-strong/80 bg-popover/92 p-1.5 shadow-2xl backdrop-blur-2xl">
                {mentionItems.length === 0 ? (
                  <div className="px-2.5 py-2 text-xs text-faint">
                    {mentionTrigger.kind === 'skill'
                      ? (skillsState === 'loading' || skillsState === 'idle' ? 'Loading ND skills…' : skillsState === 'unavailable' ? 'ND skill catalog unavailable. Click Skills to retry.' : 'No matching ND skills in this project.')
                      : 'No matching files'}
                  </div>
                ) : (
                  <>
                    {mentionItems.map((item, index) => (
                      <button
                        key={item.kind + item.insert}
                        className={cn(
                          'flex w-full items-start gap-[9px] rounded-lg border-l-2 border-l-transparent px-2 py-[7px] text-left text-xs text-foreground transition-colors',
                          index === mentionIndex && '[&:hover]:bg-[transparent]',
                        )}
                        style={{
                          '--mention-accent': item.accent,
                          ...(index === mentionIndex
                            ? {
                                backgroundColor: 'color-mix(in srgb, var(--mention-accent) 12%, transparent)',
                                borderLeftColor: item.accent,
                              }
                            : {}),
                        } as CSSProperties}
                        onMouseEnter={() => setMentionIndex(index)}
                        onMouseDown={(event) => {
                          event.preventDefault()
                          acceptMention(item)
                        }}
                      >
                        <span
                          className="inline-flex size-[22px] shrink-0 place-items-center rounded-md [&_svg]:size-3"
                          style={{
                            color: item.accent,
                            backgroundColor: 'color-mix(in srgb, var(--mention-accent) 18%, transparent)',
                          }}
                        >
                          {item.kind === 'skill' ? <SparkIcon /> : item.directory ? <FolderIcon /> : <FileIcon />}
                        </span>
                        <span className="flex min-w-0 flex-1 flex-col gap-0.5">
                          <span className="flex items-center justify-between gap-2">
                            <span className="min-w-0 truncate font-medium"><span className="mr-px font-bold" style={{ color: item.accent }}>{item.kind === 'skill' ? '/' : '@'}</span>{item.label}</span>
                            <span
                              className="shrink-0 rounded px-[5px] py-px text-[9px] font-semibold tracking-[0.04em]"
                              style={{
                                color: `color-mix(in srgb, ${item.accent} 72%, var(--color-foreground))`,
                                backgroundColor: `color-mix(in srgb, ${item.accent} 14%, transparent)`,
                              }}
                            >
                              {item.tag}
                            </span>
                          </span>
                          {item.hover ? (
                            <span
                              className={cn(
                                'block max-h-0 overflow-hidden text-[11px]/[1.45] text-faint opacity-0 transition-all duration-150',
                                index === mentionIndex && 'max-h-12 opacity-100',
                              )}
                            >
                              {item.hover}
                            </span>
                          ) : null}
                        </span>
                      </button>
                    ))}
                    <div className="mt-[3px] flex gap-3 border-t border-border px-2 pb-[3px] pt-1.5 text-[10px] text-fainter">
                      <span>↑↓ navigate</span>
                      <span>↵ insert</span>
                      <span>esc dismiss</span>
                    </div>
                  </>
                )}
              </div>
            ) : null}
            {composerSkill && selectedSkillScope.current?.owner === skillsScope && prompt.trimStart().startsWith(`/${composerSkill.name} `) ? (
              <div className="mb-1 text-xs"><SkillMessage text={`/${composerSkill.name}`} skill={composerSkill} /></div>
            ) : null}
            {pendingImages.length > 0 ? (
              <div className="mb-1.5 flex flex-wrap gap-1.5">
                {pendingImages.map((image, index) => (
                  <div key={index} className="relative">
                    <button
                      type="button"
                      className="block cursor-zoom-in rounded-md focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-primary"
                      title={`Preview attached image ${index + 1}`}
                      onClick={() => setPreviewPendingImage({ url: image, alt: `Attached image ${index + 1}` })}
                    >
                      <img src={image} alt={`Pasted image ${index + 1}`} className="h-14 w-14 rounded-md border border-border object-cover transition-opacity hover:opacity-90" />
                    </button>
                    <button
                      type="button"
                      className="absolute -right-1.5 -top-1.5 grid size-4 place-items-center rounded-full border border-border-strong bg-surface-1 text-faint transition-colors hover:text-foreground"
                      aria-label={`Remove image ${index + 1}`}
                      title="Remove this image"
                      onClick={() => setPendingImages((images) => images.filter((_, item) => item !== index))}
                    >
                      <CloseIcon className="size-2.5" />
                    </button>
                  </div>
                ))}
              </div>
            ) : null}
            {pendingFiles.length > 0 ? (
              <div className="mb-1.5 flex flex-wrap gap-1.5" aria-label="Attached files">
                {pendingFiles.map((file, index) => {
                  const bytes = Math.ceil(file.data.length * 3 / 4)
                  const label = file.relativePath ?? file.name
                  return (
                    <div
                      key={`${label}-${index}`}
                      className="flex max-w-[240px] items-center gap-1.5 rounded-md border border-border bg-secondary px-1.5 py-1 text-[10px]"
                      title={label}
                    >
                      {file.relativePath?.includes('/') ? <FolderIcon className="size-3 shrink-0 text-faint" /> : <FileIcon className="size-3 shrink-0 text-faint" />}
                      <span className="min-w-0 flex-1">
                        <span className="block truncate text-foreground">{file.name}</span>
                        <span className="block text-faint">{formatAttachmentBytes(bytes)}</span>
                      </span>
                      <button
                        type="button"
                        className="grid size-3.5 shrink-0 place-items-center rounded-full text-faint transition-colors hover:bg-accent hover:text-foreground"
                        aria-label={`Remove ${file.name}`}
                        title="Remove this file"
                        onClick={() => setPendingFiles((files) => files.filter((_, item) => item !== index))}
                      >
                        <CloseIcon className="size-2.5" />
                      </button>
                    </div>
                  )
                })}
              </div>
            ) : null}
            {previewPendingImage ? (
              <ImagePreviewDialog
                open={previewPendingImage !== null}
                onOpenChange={(open) => { if (!open) setPreviewPendingImage(null) }}
                url={previewPendingImage.url}
                alt={previewPendingImage.alt}
              />
            ) : null}
            <input
              ref={fileInputRef}
              type="file"
              multiple
              className="hidden"
              onChange={(event) => {
                const files = Array.from(event.target.files ?? [])
                event.target.value = ''
                addFiles(files)
              }}
            />
            <input
              ref={(node) => {
                folderInputRef.current = node
                if (node) node.setAttribute('webkitdirectory', '')
              }}
              type="file"
              multiple
              className="hidden"
              onChange={(event) => {
                const files = Array.from(event.target.files ?? [])
                event.target.value = ''
                addFiles(files)
              }}
            />
            <textarea
              ref={textareaRef}
              value={prompt}
              onChange={(event: ChangeEvent<HTMLTextAreaElement>) => {
                setPrompt(event.target.value)
                setMentionCaret(event.target.selectionStart ?? event.target.value.length)
              }}
              onSelect={(event: ChangeEvent<HTMLTextAreaElement>) => {
                setMentionCaret(event.target.selectionStart ?? 0)
              }}
              onPaste={(event: ClipboardEvent<HTMLTextAreaElement>) => {
                const items = Array.from(event.clipboardData.items)
                if (!items.some((item) => item.kind === 'file' && item.type.startsWith('image/'))) return
                event.preventDefault()
                addPastedImages(items.map((item) => item.getAsFile()).filter((file): file is File => file !== null))
              }}
              onKeyDown={(event: KeyboardEvent<HTMLTextAreaElement>) => {
                if (mentionTrigger) {
                  if (mentionItems.length > 0 && event.key === 'ArrowDown') {
                    event.preventDefault()
                    setMentionIndex((index) => (index + 1) % mentionItems.length)
                    return
                  }
                  if (mentionItems.length > 0 && event.key === 'ArrowUp') {
                    event.preventDefault()
                    setMentionIndex((index) => (index - 1 + mentionItems.length) % mentionItems.length)
                    return
                  }
                  if (mentionItems.length > 0 && (event.key === 'Enter' || event.key === 'Tab') && !event.shiftKey) {
                    event.preventDefault()
                    const item = mentionItems[mentionIndex] ?? mentionItems[0]
                    if (item) acceptMention(item)
                    return
                  }
                  if (event.key === 'Escape') {
                    event.preventDefault()
                    setMentionDismissed(prompt.slice(mentionTrigger.start, mentionTrigger.end))
                    return
                  }
                }
                if (event.key === 'Enter' && !event.shiftKey) {
                  event.preventDefault()
                  void run()
                }
              }}
              placeholder={
                workspaceProfile === 'general'
                  ? 'Ask anything, create, research, or coordinate daily work — / skills, @ context'
                  : 'Ask the agent to build, debug, or edit code — @ files, / skills'
              }
              rows={1}
              className="max-h-[180px] w-full resize-none overflow-y-auto bg-transparent text-[13px]/[1.55] text-foreground outline-none placeholder:text-faint"
            />
          </div>

          <div className="mt-1.5 flex items-center justify-between gap-1 border-t border-border-soft pt-1.5">
            <div className="flex min-w-0 flex-1 flex-wrap items-center gap-x-1 gap-y-1">
              <button type="button" className="flex shrink-0 items-center gap-1 rounded-[7px] px-1.5 py-1 text-[11px] text-soft transition-colors hover:bg-accent [&_svg]:size-3.5"
                title="Attach files to this message (images and text/code/binary files up to 20 items)."
                aria-label="Attach files"
                onClick={() => fileInputRef.current?.click()}>
                <PlusIcon />
              </button>
              <button type="button" className="flex shrink-0 items-center gap-1 rounded-[7px] px-1.5 py-1 text-[11px] text-soft transition-colors hover:bg-accent [&_svg]:size-3.5"
                title="Attach a folder. Workspace engines read the staged files; web chats inline text/code files."
                aria-label="Attach a folder"
                onClick={() => folderInputRef.current?.click()}>
                <FolderIcon />
              </button>
              <button type="button" className="flex shrink-0 items-center gap-1 rounded-[7px] px-2 py-1 text-[11px] font-medium text-soft transition-colors hover:bg-accent [&_svg]:size-3.5"
                title="Browse this session's available skills. Skills use a leading /name; select one, then describe the task. Browser work uses live-browser when present in the catalog."
                onClick={() => {
                  const next = openSkillPicker(prompt)
                  setPrompt(next.value); setMentionCaret(next.caret); setMentionDismissed(null)
                  setSkillsRetry((value) => value + 1)
                  setPermissionMenuOpen(false); setModelMenuOpen(false); setEngineModelMenuOpen(false); setContextMenuOpen(false)
                  requestAnimationFrame(() => { textareaRef.current?.focus(); textareaRef.current?.setSelectionRange(next.caret, next.caret) })
                }}><SparkIcon /> Skills</button>
              {onHarnessThread || activeEngineId === ANTIGRAVITY_ENGINE_ID || activeEngineId === ND_NATIVE_ENGINE_ID ? (
                <div className="relative">
                  <button
                    className="flex shrink-0 items-center gap-1 whitespace-nowrap rounded-[7px] border border-amber-500/30 bg-amber-500/10 px-2 py-1 text-[11px] font-medium text-amber-700 transition-colors hover:bg-amber-500/20 dark:text-[#f59e0b] [&_svg]:size-3"
                    onClick={() => { setPermissionMenuOpen(!permissionMenuOpen); setModelMenuOpen(false); setModelMenuPane('root'); closeMention() }}
                    title={activeEngineId === ND_NATIVE_ENGINE_ID ? 'Permission mode for the next ND Agent turn' : undefined}
                  >
                    <ShieldIcon />
                    <span>{PERMISSION_MODES.find((mode) => mode.id === permissionMode)?.label ?? permissionMode}</span>
                    <ChevronDownIcon />
                  </button>
                  {permissionMenuOpen ? (
                    <div className="absolute bottom-full left-0 z-[130] mb-1.5 min-w-44 rounded-[12px] border border-border-strong/80 bg-popover/92 p-1.5 shadow-2xl backdrop-blur-2xl">
                      {PERMISSION_MODES.map((mode) => (
                        <MenuItem key={mode.id} active={permissionMode === mode.id} onClick={() => void setSessionPermission(mode.id)}>
                          {mode.label}
                          {permissionMode === mode.id ? <CheckIcon className="text-primary" /> : null}
                        </MenuItem>
                      ))}
                    </div>
                  ) : null}
                </div>
              ) : (
                // Engine threads manage their own permission policy (Codex runs
                // fail-closed unless an approval card is answered).
                <span
                  className="flex shrink-0 items-center gap-1 whitespace-nowrap rounded-[7px] border border-amber-500/30 bg-amber-500/10 px-2 py-1 text-[11px] font-medium text-amber-700 opacity-90 dark:text-[#f59e0b] [&_svg]:size-3"
                  title={`${activeEngineName} manages its own sandbox and approval policy`}
                >
                  <ShieldIcon />
                  <span>{activeEngineName}</span>
                </span>
              )}
              <button
                type="button"
                data-testid="plan-mode-toggle"
                aria-pressed={planMode}
                title={
                  planMode
                    ? 'Plan Mode active — next turn runs read-only and produces an implementation plan for approval'
                    : 'Toggle Plan Mode (read-only planning before editing files)'
                }
                onClick={() => {
                  setPlanMode((current) => !current)
                  setPermissionMenuOpen(false)
                }}
                className={cn(
                  'flex shrink-0 items-center gap-1 whitespace-nowrap rounded-[7px] border px-2 py-1 text-[11px] font-medium transition-colors',
                  planMode
                    ? 'border-primary/35 bg-primary/[0.12] text-primary hover:bg-primary/[0.18]'
                    : 'border-border-soft text-faint hover:bg-accent hover:text-foreground',
                )}
              >
                <span>Plan</span>
                {planMode ? <span className="text-[9.5px] opacity-80">· read-only</span> : null}
              </button>
              <ChatContextPopover
                key={activeSessionId ?? 'draft'}
                sessionId={onHarnessThread ? activeSessionId : null}
                projections={activeSession?.projections?.values}
                busy={busy}
                open={contextMenuOpen}
                onOpenChange={(open) => { setContextMenuOpen(open); if (open) closeMention() }}
                activity={threadContext}
                onOpenFile={onOpenFile}
              />
            </div>

            <div className="flex shrink-0 items-center gap-1">
              {busy ? <SpinnerIcon className="size-[15px] animate-spin text-primary" /> : null}

              {/* Model/reasoning routing is an ND Harness capability; engine
                  chats keep their native model configuration. */}
              {onHarnessThread ? (<>
              <div className="relative">
                <button
                  className={cn('flex min-w-0 max-w-[148px] shrink items-center gap-1 rounded-[7px] border border-border-soft bg-secondary px-2 py-1 text-[11px] text-soft transition-colors hover:border-border-strong hover:bg-accent hover:text-foreground [&_svg]:size-3 [&_svg]:shrink-0', currentSelectionStale && 'text-warning')}
                  title={modelSelection.title}
                  onClick={() => {
                    const nextOpen = !modelMenuOpen
                    setModelMenuOpen(nextOpen)
                    setModelMenuPane('root')
                    setPermissionMenuOpen(false)
                    closeMention()
                  }}
                >
                  <span className="truncate font-medium">{triggerModelLabel}</span>
                  {activeEffortLabel ? <span className="shrink-0 text-faint">· {activeEffortLabel}</span> : null}
                  <ChevronDownIcon />
                </button>

                {modelMenuOpen ? (
                  <div
                    className="absolute bottom-full right-0 z-[130] mb-1.5 w-[296px] overflow-hidden rounded-[12px] border border-border-strong/80 bg-popover/92 p-1.5 shadow-2xl backdrop-blur-2xl"
                    role="menu"
                    aria-label="Model controls"
                  >
                    {modelMenuPane === 'root' ? (<>
                      <ModelMenuRow
                        label="Model"
                        value={triggerModelLabel}
                        disabled={modelGroups.length === 0}
                        onClick={() => setModelMenuPane('model')}
                      />
                      {currentModelMeta?.reasoning && reasoningEfforts.length > 0 ? (
                        <ModelMenuRow
                          icon={<BrainIcon />}
                          label="Effort"
                          value={activeEffortLabel ?? 'Provider default'}
                          onClick={() => setModelMenuPane('effort')}
                        />
                      ) : null}
                      {modelCatalogState === 'loading' ? (
                        <div className="flex items-center gap-2 px-2.5 py-2 text-[10px] text-faint"><SpinnerIcon className="size-3 animate-spin" />Loading model capabilities…</div>
                      ) : null}
                      {activeSessionId && modelCatalogState === 'unavailable' ? (
                        <div className="rounded-md bg-warning/10 px-2.5 py-2 text-[10px] text-warning">This session’s model catalog is unavailable.</div>
                      ) : null}
                      {!activeSessionId ? (
                        <div className="px-2.5 py-1.5 text-[10px]/[1.4] text-faint">Start a session to change its model and capabilities.</div>
                      ) : null}
                      <div className="mx-1 my-1 h-px bg-border" />
                      <div className="px-2 pb-1 pt-0.5 text-[8px] font-semibold uppercase tracking-[0.11em] text-fainter">Advanced</div>
                      <MenuItem onClick={() => { setModelMenuOpen(false); setModelMenuPane('root'); if (onOpenSettings) onOpenSettings('models') }}>
                        <span className="flex items-center gap-2"><SettingsIcon />Manage providers & models</span>
                        <ChevronRightIcon className="text-faint" />
                      </MenuItem>
                    </>) : null}

                    {modelMenuPane === 'model' ? (<>
                      <ModelMenuHeader title="Choose model" onBack={() => setModelMenuPane('root')} />
                      <div className="max-h-[310px] overflow-y-auto px-0.5 pb-0.5">
                        {models?.failures.map((failure) => (
                          <div className="mx-1 mb-1 rounded-md bg-warning/10 px-2 py-1.5 text-[9px]/[1.35] text-warning" key={failure.id}>
                            {failure.name}: {failure.message}
                          </div>
                        ))}
                        {modelGroups.map((group) => (
                          <section className="mb-1 last:mb-0" key={group.id}>
                            <div className="flex items-center gap-1.5 px-2 py-1 text-[9px] font-semibold uppercase tracking-[0.08em] text-faint">
                              <ProviderPingIndicator ping={providerPings[group.id]} />
                              <span className="truncate">{group.name}</span>
                            </div>
                            {group.models.map((model) => {
                              const selected = currentModel?.provider === group.id && currentModel.model === model.id
                              return (
                                <button
                                  type="button"
                                  role="menuitemradio"
                                  aria-checked={selected}
                                  className={cn(
                                    'flex w-full items-center justify-between gap-3 rounded-lg px-2.5 py-2 text-left transition-colors',
                                    selected ? 'bg-accent text-foreground' : 'text-soft hover:bg-accent hover:text-foreground',
                                  )}
                                  key={model.id}
                                  title={model.description ?? model.id}
                                  onClick={() => {
                                    void selectModel(group.id, model.id, model.reasoning?.defaultEffort)
                                    setModelMenuOpen(false)
                                    setModelMenuPane('root')
                                  }}
                                >
                                  <span className="min-w-0">
                                    <span className="flex items-center gap-1.5">
                                      <span className="block truncate text-[11px] font-medium">{model.name ?? compactModelLabel(model.id)}</span>
                                      {isVisionModel(providerRoutes, group.id, model.id) ? (
                                        <span className="shrink-0 rounded-full bg-emerald-500/12 px-1.5 py-px text-[8px] font-semibold uppercase tracking-wide text-emerald-700 dark:text-emerald-400" title="This model accepts image input">Vision</span>
                                      ) : null}
                                    </span>
                                    {model.name ? <span className="block truncate font-mono text-[8px] text-fainter">{model.id}</span> : null}
                                    {model.description ? <span className="mt-0.5 block line-clamp-2 text-[9px]/[1.35] text-faint">{model.description}</span> : null}
                                  </span>
                                  {selected ? <CheckIcon className="size-3.5 shrink-0 text-primary" /> : null}
                                </button>
                              )
                            })}
                          </section>
                        ))}
                      </div>
                    </>) : null}

                    {modelMenuPane === 'effort' && currentModelMeta?.reasoning ? (<>
                      <ModelMenuHeader title="Reasoning effort" onBack={() => setModelMenuPane('root')} />
                      <div className="px-0.5 pb-0.5">
                        {currentModelMeta.reasoning.defaultEffort === undefined ? (
                          <CapabilityOption
                            label="Provider default"
                            active={activeEffort === undefined}
                            onClick={() => { void selectReasoningEffort(undefined); setModelMenuOpen(false); setModelMenuPane('root') }}
                          />
                        ) : null}
                        {reasoningEfforts.map((effort) => (
                          <CapabilityOption
                            key={effort.id}
                            label={effort.name}
                            description={effort.description}
                            badge={effort.id === currentModelMeta.reasoning?.defaultEffort ? 'Default' : undefined}
                            active={activeEffort === effort.id}
                            onClick={() => { void selectReasoningEffort(effort.id); setModelMenuOpen(false); setModelMenuPane('root') }}
                          />
                        ))}
                      </div>
                    </>) : null}
                  </div>
                ) : null}
              </div>
              </>) : supportsEngineModels ? (
              <div className="relative">
                <button
                  className="flex min-w-0 max-w-[148px] shrink items-center gap-1 rounded-[7px] border border-border-soft bg-secondary px-2 py-1 text-[11px] text-soft transition-colors hover:border-border-strong hover:bg-accent hover:text-foreground [&_svg]:size-3 [&_svg]:shrink-0"
                  title={engineModel ?? `${activeEngineName} keeps its own configured model`}
                  onClick={() => {
                    const nextOpen = !engineModelMenuOpen
                    setEngineModelMenuOpen(nextOpen)
                    setModelMenuOpen(false)
                    setPermissionMenuOpen(false)
                    closeMention()
                  }}
                >
                  <span className="truncate font-medium">{engineModel ? compactModelLabel(engineModel) : engineModelIdleLabel}</span>
                  <ChevronDownIcon />
                </button>

                {engineModelMenuOpen ? (
                  <div
                    className="absolute bottom-full right-0 z-[130] mb-1.5 w-[296px] overflow-hidden rounded-[12px] border border-border-strong/80 bg-popover/92 p-1.5 shadow-2xl backdrop-blur-2xl"
                    role="menu"
                    aria-label={`${activeEngineName} model`}
                  >
                    <div className="px-2 pb-1 pt-0.5 text-[8px] font-semibold uppercase tracking-[0.11em] text-fainter">{activeEngineName} model</div>
                    <div className="max-h-[310px] overflow-y-auto px-0.5 pb-0.5">
                      <button
                        type="button"
                        role="menuitemradio"
                        aria-checked={engineModel === null}
                        className={cn(
                          'flex w-full items-center justify-between gap-3 rounded-lg px-2.5 py-2 text-left transition-colors',
                          engineModel === null ? 'bg-accent text-foreground' : 'text-soft hover:bg-accent hover:text-foreground',
                        )}
                        onClick={() => { setEngineModel(null); setEngineModelMenuOpen(false) }}
                      >
                        <span className="min-w-0">
                          <span className="block truncate text-[11px] font-medium">{engineModelDefaultLabel}</span>
                          <span className="block truncate font-mono text-[8px] text-fainter">{engineModelDefaultHint}</span>
                        </span>
                        {engineModel === null ? <CheckIcon className="size-3.5 shrink-0 text-primary" /> : null}
                      </button>
                      {engineModels.map((model) => {
                        const selected = engineModel === model.id
                        return (
                          <button
                            type="button"
                            role="menuitemradio"
                            aria-checked={selected}
                            className={cn(
                              'flex w-full items-center justify-between gap-3 rounded-lg px-2.5 py-2 text-left transition-colors',
                              selected ? 'bg-accent text-foreground' : 'text-soft hover:bg-accent hover:text-foreground',
                            )}
                            key={model.id}
                            title={model.id}
                            onClick={() => { setEngineModel(model.id); setEngineModelMenuOpen(false) }}
                          >
                            <span className="min-w-0">
                              <span className="block truncate text-[11px] font-medium">{model.name ?? model.id}</span>
                              {model.name && model.name !== model.id ? <span className="block truncate font-mono text-[8px] text-fainter">{model.id}</span> : null}
                            </span>
                            {selected ? <CheckIcon className="size-3.5 shrink-0 text-primary" /> : null}
                          </button>
                        )
                      })}
                      {engineModels.length === 0 ? (
                        <div className="px-2.5 py-2 text-[10px]/[1.4] text-faint">Model catalog is unavailable; {activeEngineName} keeps its native configuration.</div>
                      ) : null}
                    </div>
                    {activeEngineId === ZCODE_CLI_ENGINE_ID ? (
                      <button
                        type="button"
                        className="flex w-full items-center gap-1.5 border-t border-border-soft px-2.5 py-2 text-left text-[10px] font-medium text-soft transition-colors hover:bg-accent hover:text-foreground"
                        title="Set up model providers in the ZCode CLI config without leaving ND"
                        onClick={() => { setEngineModelMenuOpen(false); setZcodeConfigOpen(true) }}
                      >
                        <SettingsIcon className="size-3 shrink-0 text-faint" />
                        Configure model providers…
                      </button>
                    ) : null}
                  </div>
                ) : null}
              </div>
              ) : null}

              {busy ? (
                <>
                  <button
                    className="grid size-[28px] shrink-0 place-items-center rounded-full bg-primary bg-gradient-to-b from-white/[0.18] to-transparent text-primary-foreground shadow-[0_2px_6px_rgba(var(--primary-rgb),0.35),inset_0_1px_0_rgba(255,255,255,0.28)] transition-[filter,transform] active:scale-95 enabled:hover:brightness-110 disabled:cursor-not-allowed disabled:opacity-35 [&_svg]:size-3.5"
                    onClick={() => void stop()}
                    disabled={!activeSessionId}
                    aria-label="Cancel response"
                    title="Cancel this session's response only. Project servers and other sessions keep running."
                  >
                    <StopIcon />
                  </button>
                  <button
                    className="grid size-[28px] shrink-0 place-items-center rounded-full border border-border-soft bg-surface-1 text-soft shadow-xs transition-colors active:scale-95 enabled:hover:bg-accent enabled:hover:text-foreground disabled:cursor-not-allowed disabled:opacity-35 [&_svg]:size-3.5"
                    disabled={!prompt.trim() && pendingImages.length === 0 && pendingFiles.length === 0}
                    onClick={() => void run()}
                    aria-label="Queue message"
                    title={canSteer
                      ? 'Queue this message after the current turn — or Steer it into the turn from the queued row'
                      : 'Queue this message after the current turn'}
                  >
                    <ArrowUpIcon />
                  </button>
                </>
              ) : (
                <button
                  className="grid size-[28px] shrink-0 place-items-center rounded-full bg-primary bg-gradient-to-b from-white/[0.18] to-transparent text-primary-foreground shadow-[0_2px_6px_rgba(var(--primary-rgb),0.35),inset_0_1px_0_rgba(255,255,255,0.28)] transition-[filter,transform] active:scale-95 enabled:hover:brightness-110 disabled:cursor-not-allowed disabled:opacity-35 [&_svg]:size-3.5"
                  disabled={!prompt.trim() && pendingImages.length === 0 && pendingFiles.length === 0}
                  onClick={() => void run()}
                  title="Send"
                >
                  <ArrowUpIcon />
                </button>
              )}
            </div>
          </div>
        </div>

        <div className="flex items-center justify-between gap-2 px-3 pb-2.5 pt-1">
          <div className="flex shrink-0 items-center gap-1.5">
            <EnginePicker
              value={activeEngineId}
              engines={headerEngines}
              onValueChange={selectHeaderEngine}
              side="top"
              align="start"
              triggerClassName="h-[26px] w-[132px] rounded-[7px] px-2 text-[11px]"
              title="Coding engine — switch engines with optional context-preserving thread handoff"
            />
            <button
              type="button"
              aria-pressed={terminalOpen}
              disabled={!activeSessionId}
              className={cn(
                'flex h-[26px] items-center gap-1 rounded-[7px] border px-2 font-mono text-[10.5px] transition-colors disabled:cursor-not-allowed disabled:opacity-40',
                terminalOpen
                  ? 'border-primary/30 bg-primary/[0.10] text-primary'
                  : 'border-border-soft text-faint hover:bg-accent hover:text-foreground',
              )}
              title="Toggle this chat's isolated terminal (Ctrl/Cmd + Backtick)"
              onClick={() => setTerminalOpen((open) => !open)}
            >
              <span>&gt;_</span><span>Terminal</span>
            </button>
            <button
              type="button"
              aria-pressed={logsOpen}
              disabled={!activeSessionId}
              className={cn(
                'flex h-[26px] items-center gap-1 rounded-[7px] border px-2 font-mono text-[10.5px] transition-colors disabled:cursor-not-allowed disabled:opacity-40',
                logsOpen
                  ? 'border-primary/30 bg-primary/[0.10] text-primary font-semibold'
                  : 'border-border-soft text-faint hover:bg-accent hover:text-foreground',
              )}
              title="Toggle chat process logs drawer"
              aria-label="Toggle process logs"
              onClick={() => setLogsOpen((open) => !open)}
            >
              <LogsIcon className="size-3" />
              <span>Logs</span>
              {activeSessionLogs.length > 0 ? (
                <span className="rounded-full bg-surface-2 px-1.5 text-[10px] font-mono text-faint">
                  {activeSessionLogs.length}
                </span>
              ) : null}
            </button>
          </div>
          <span className="min-w-0 truncate text-right text-[10.5px] text-fainter" title="Browser actions run in the pane you can see.">Browser actions run in the pane you can see.</span>
        </div>
        </>
        )}
      </aside>
      <ProcessLogsDrawer
        open={logsOpen}
        onClose={() => setLogsOpen(false)}
        logs={activeSessionLogs}
        onClear={() => {
          const sid = activeSessionId ?? 'draft'
          setSessionLogs((current) => ({ ...current, [sid]: [] }))
        }}
        busy={submitting || busySessions.has(activeSessionId ?? '')}
        title="Chat Process Logs"
        subtitle={activeEngineName || activeEngineId || undefined}
      />
      {threadCollapsed ? (
        <aside
          aria-label="Collapsed engine thread"
          className="flex h-full min-h-0 w-8 shrink-0 flex-col items-center overflow-hidden bg-sidebar pt-1.5"
        >
          <Button
            variant="ghost"
            size="icon-xs"
            aria-label="Expand engine thread"
            title="Expand engine thread"
            onClick={onToggleThreadCollapsed}
          >
            <SidebarToggleIcon collapsed className="size-3.5" />
          </Button>
        </aside>
      ) : null}
      <Dialog
        open={pendingEngineHandoff !== null}
        onOpenChange={(open) => {
          if (!open && !handoffSubmitting) setPendingEngineHandoff(null)
        }}
      >
        <DialogContent className="max-w-[500px]">
          <DialogHeader>
            <DialogTitle>
              Hand off thread to {pendingEngineHandoff?.targetEngineName ?? 'engine'}?
            </DialogTitle>
            <DialogDescription>
              Carry your goal, recent turns, workspace/worktree state, changed files, and latest checkpoint into {pendingEngineHandoff?.targetEngineName ?? 'the new engine'} — or start a fresh blank chat instead.
            </DialogDescription>
          </DialogHeader>
          {pendingEngineHandoff ? (
            <div className="flex flex-col gap-2 text-[11px]">
              <div className="flex flex-wrap items-center gap-1.5 text-[10.5px] text-faint">
                <span className="rounded-md border border-border-soft bg-surface-1 px-2 py-0.5 text-soft">
                  {pendingEngineHandoff.capsule.includedTurns} turn{pendingEngineHandoff.capsule.includedTurns === 1 ? '' : 's'}
                </span>
                {pendingEngineHandoff.capsule.changedFilesCount > 0 ? (
                  <span className="rounded-md border border-border-soft bg-surface-1 px-2 py-0.5 text-soft">
                    {pendingEngineHandoff.capsule.changedFilesCount} changed file{pendingEngineHandoff.capsule.changedFilesCount === 1 ? '' : 's'}
                  </span>
                ) : null}
                <span className="rounded-md border border-border-soft bg-surface-1 px-2 py-0.5 font-mono text-[10px] text-faint">
                  {pendingEngineHandoff.capsule.charCount} chars{pendingEngineHandoff.capsule.truncated ? ' (bounded)' : ''}
                </span>
              </div>
              <pre className="m-0 max-h-[210px] overflow-auto whitespace-pre-wrap rounded-lg border border-border-soft bg-surface-0 p-2.5 font-mono text-[10.5px]/[1.45] text-soft">
                {pendingEngineHandoff.capsule.prompt}
              </pre>
            </div>
          ) : null}
          <DialogFooter className="gap-1.5 sm:justify-between">
            <Button
              type="button"
              variant="ghost"
              size="sm"
              disabled={handoffSubmitting}
              onClick={startBlankEngineSwitch}
            >
              Start blank chat
            </Button>
            <div className="flex items-center gap-1.5">
              <Button
                type="button"
                variant="outline"
                size="sm"
                disabled={handoffSubmitting}
                onClick={() => void confirmEngineHandoff('draft')}
              >
                Edit in composer
              </Button>
              <Button
                type="button"
                size="sm"
                disabled={handoffSubmitting}
                data-testid="confirm-engine-handoff"
                onClick={() => void confirmEngineHandoff('send')}
              >
                {handoffSubmitting ? 'Handing off…' : `Hand off to ${pendingEngineHandoff?.targetEngineName ?? 'engine'}`}
              </Button>
            </div>
          </DialogFooter>
        </DialogContent>
      </Dialog>
      <PromptShieldReviewDialog
        open={shieldReview !== null}
        payload={shieldReview?.payload ?? null}
        busy={submitting}
        onClose={() => setShieldReview(null)}
        onSendMasked={() => void resolveShieldReview('mask')}
        onSendOnce={() => void resolveShieldReview('allow')}
      />
      <ZcodeModelConfigDialog open={zcodeConfigOpen} onClose={() => setZcodeConfigOpen(false)} onError={onError} />
      <ChatGptProjectDialog
        open={chatGptProjectModalOpen}
        workspaceRoot={activeWorkspaceRoot}
        workspaceName={currentProjectName}
        currentBinding={chatGptProjectBinding}
        onClose={() => setChatGptProjectModalOpen(false)}
        onSaved={(binding) => {
          setChatGptProjectBinding(binding)
        }}
        onCleared={() => {
          setChatGptProjectBinding(null)
        }}
        onError={onError}
      />
      <GeminiGemDialog
        open={geminiGemModalOpen}
        workspaceRoot={activeWorkspaceRoot}
        workspaceName={currentProjectName}
        currentBinding={geminiGemBinding}
        onClose={() => setGeminiGemModalOpen(false)}
        onSaved={(binding) => {
          setGeminiGemBinding(binding)
        }}
        onCleared={() => {
          setGeminiGemBinding(null)
        }}
        onError={onError}
      />
    </div>
  )
}

function countSessionDescendants(node: SessionTreeNode): number {
  return node.children.reduce((count, child) => count + 1 + countSessionDescendants(child), 0)
}

function countRunningSessionDescendants(node: SessionTreeNode, busySessions: ReadonlySet<string>): number {
  return node.children.reduce(
    (count, child) => count
      + (child.session.running || busySessions.has(child.session.sessionId) ? 1 : 0)
      + countRunningSessionDescendants(child, busySessions),
    0,
  )
}

/**
 * Session thread card in the left sidebar. Displays a circular colored monogram
 * avatar with a bottom-right status dot (green when idle, pulsing blue when
 * busy, muted when archived) and a curved left accent rail on the active row.
 *
 * The card stays a plain select button; Archive/Unarchive is a single-click
 * action button that swaps in for the timestamp on hover, so no interactive
 * element nests inside another. Long titles truncate with an expandable
 * "See more" strip when overflowing.
 */
function SessionCard({
  active,
  busy,
  title,
  subtitle,
  time,
  avatarSeed,
  avatarStatus = 'idle',
  engineChip,
  cardTitle,
  archived = false,
  leading = 'chat',
  onToggleArchive,
  onClick,
}: {
  active: boolean
  busy: boolean
  title: string
  subtitle?: string | undefined
  time?: string | undefined
  avatarSeed: string
  avatarStatus?: ChatAvatarStatus
  engineChip?: string | undefined
  cardTitle?: string | undefined
  archived?: boolean
  leading?: 'chat' | 'subagent' | 'parent'
  onToggleArchive(): void
  onClick(): void
}) {
  const titleRef = useRef<HTMLSpanElement | null>(null)
  const [titleOverflowing, setTitleOverflowing] = useState(false)
  const [titleExpanded, setTitleExpanded] = useState(false)

  useEffect(() => {
    setTitleExpanded(false)
    const element = titleRef.current
    if (!element || typeof ResizeObserver === 'undefined') return
    const checkOverflow = () => setTitleOverflowing(element.scrollWidth > element.clientWidth + 1)
    checkOverflow()
    const observer = new ResizeObserver(checkOverflow)
    observer.observe(element)
    return () => observer.disconnect()
  }, [title])

  const showTitleToggle = titleExpanded || titleOverflowing
  const tooltip = [cardTitle, title].filter(Boolean).join('\n')
  const avatarSize = leading === 'subagent' ? 24 : 28

  return (
    <div
      className={cn(
        'group relative rounded-[10px] border text-[12px] transition-colors',
        active
          ? 'border-primary/20 bg-primary/[0.10] text-strong shadow-[0_1px_2px_rgba(0,0,0,0.06),var(--glass-rim)] dark:border-primary/25 dark:bg-primary/[0.13]'
          : 'border-transparent bg-transparent text-soft hover:bg-accent/70 hover:text-foreground',
      )}
    >
      <button
        type="button"
        className="flex w-full min-w-0 items-center gap-2.5 px-2.5 py-2 text-left"
        {...(tooltip ? { title: tooltip } : {})}
        onClick={onClick}
      >
        <ChatAvatar
          name={title}
          fallbackName={engineChip ?? 'ND'}
          seed={avatarSeed}
          size={avatarSize}
          status={avatarStatus}
          ringClassName={active ? 'ring-surface-1' : 'ring-sidebar'}
        />
        <span className="flex min-w-0 flex-1 flex-col gap-0.5">
          <span
            ref={titleRef}
            className={cn(
              'min-w-0 text-[12.5px] font-medium leading-[1.35]',
              active ? 'text-strong' : 'text-soft group-hover:text-foreground',
              titleExpanded ? 'whitespace-pre-wrap break-words' : 'truncate',
            )}
          >
            {title}
          </span>
          <span className="flex w-full min-w-0 items-center gap-1.5 text-[11px] leading-[1.25] text-faint">
            {engineChip ? (
              <span className="min-w-0 truncate rounded-[5px] border border-border-soft bg-surface-1/80 px-1.5 py-px text-[10px] font-medium text-soft">
                {engineChip}
              </span>
            ) : subtitle ? (
              <span className={cn('min-w-0 truncate', busy && 'font-medium text-primary')}>
                {subtitle}
              </span>
            ) : null}
            {time ? (
              <span className="ml-auto shrink-0 text-[10.5px] text-fainter transition-opacity group-hover:opacity-0">
                {time}
              </span>
            ) : null}
          </span>
        </span>
      </button>
      {showTitleToggle ? (
        <button
          type="button"
          className={cn(
            'w-full pb-1.5 pr-2.5 text-left text-[9px] font-bold uppercase tracking-[0.06em] text-faint transition-colors hover:text-primary',
            leading === 'subagent' ? 'pl-[42px]' : 'pl-[46px]',
          )}
          onClick={(event) => {
            event.stopPropagation()
            setTitleExpanded((value) => !value)
          }}
        >
          {titleExpanded ? 'See less' : 'See more'}
        </button>
      ) : null}
      <button
        type="button"
        title={archived ? 'Unarchive chat' : 'Archive chat'}
        aria-label={archived ? 'Unarchive chat' : 'Archive chat'}
        className="absolute right-[4px] top-1/2 hidden -translate-y-1/2 place-items-center rounded-[5px] p-1 text-faint transition-colors hover:bg-accent hover:text-foreground group-hover:grid [&_svg]:size-[13px]"
        onClick={(e) => {
          e.stopPropagation()
          onToggleArchive()
        }}
      >
        <ArchiveIcon />
      </button>
    </div>
  )
}

/** Generic flyout menu row with optional check mark. */
function MenuItem({ children, active = false, onClick }: {
  children: ReactNode
  active?: boolean | undefined
  onClick(): void
}) {
  return (
    <button
      className={cn(
        'flex w-full items-center justify-between gap-2 rounded-md px-2.5 py-1.5 text-left text-[11px] transition-colors [&_svg]:size-[13px]',
        active ? 'bg-accent text-foreground' : 'text-soft hover:bg-accent hover:text-foreground',
      )}
      onClick={onClick}
    >
      {children}
    </button>
  )
}

function ModelMenuRow({ icon, label, value, disabled = false, onClick }: {
  icon?: ReactNode
  label: string
  value: string
  disabled?: boolean
  onClick(): void
}) {
  return (
    <button
      type="button"
      role="menuitem"
      disabled={disabled}
      className="flex w-full items-center gap-2 rounded-lg px-2.5 py-2 text-left text-[11px] text-foreground transition-colors hover:bg-accent disabled:cursor-default disabled:opacity-55 [&_svg]:size-3.5 [&_svg]:shrink-0"
      onClick={onClick}
    >
      {icon ? <span className="text-faint">{icon}</span> : null}
      <span className="font-medium">{label}</span>
      <span className="ml-auto max-w-[145px] truncate text-faint">{value}</span>
      {!disabled ? <ChevronRightIcon className="text-fainter" /> : null}
    </button>
  )
}

function ModelMenuHeader({ title, onBack }: { title: string; onBack(): void }) {
  return (
    <div className="mb-1 flex items-center gap-1 border-b border-border px-0.5 pb-1.5">
      <button
        type="button"
        className="grid size-7 place-items-center rounded-md text-faint transition-colors hover:bg-accent hover:text-foreground [&_svg]:size-3.5"
        aria-label="Back"
        onClick={onBack}
      >
        <ChevronRightIcon className="rotate-180" />
      </button>
      <span className="text-[11px] font-semibold text-foreground">{title}</span>
    </div>
  )
}

function CapabilityOption({ label, description, badge, active, onClick }: {
  label: string
  description?: string | undefined
  badge?: string | undefined
  active: boolean
  onClick(): void
}) {
  return (
    <button
      type="button"
      role="menuitemradio"
      aria-checked={active}
      className={cn(
        'flex w-full items-center justify-between gap-3 rounded-lg px-2.5 py-2 text-left transition-colors',
        active ? 'bg-accent text-foreground' : 'text-soft hover:bg-accent hover:text-foreground',
      )}
      onClick={onClick}
    >
      <span className="min-w-0">
        <span className="flex items-center gap-1.5 text-[11px] font-medium">
          {label}
          {badge ? <span className="rounded-full border border-border-strong px-1.5 py-px text-[7px] font-semibold uppercase tracking-wide text-faint">{badge}</span> : null}
        </span>
        {description ? <span className="mt-0.5 block text-[9px]/[1.35] text-faint">{description}</span> : null}
      </span>
      {active ? <CheckIcon className="size-3.5 shrink-0 text-primary" /> : null}
    </button>
  )
}

function compactModelLabel(value: string): string {
  const clean = value.replace(/^\u26a0\s*/, '').trim()
  return clean.split('/').filter(Boolean).at(-1) ?? clean
}

interface ThreadEntryViewProps {
  entry: ThreadEntry
  isLastAssistant?: boolean
  showApprovePlan?: boolean
  onApprovePlan?(): void
  retryPrompt?: string
  onAnswerApproval?(entry: Extract<ThreadEntry, { kind: 'approval' }>, outcome: 'allowed-once' | 'rejected'): void
  onOpenFile?(relativePath: string): void
  onOpenLink?(url: string): void
  onRetry?(prompt: string): void
  onSwitchModel?(): void
  onSwitchAccount?(): void
  /** Opens the ND GUI for the engine's own model config (ZCode CLI provider setup). */
  onConfigureModel?(): void
}

/** Streaming replaces only the changed entry, so every other row skips re-rendering. */
const MemoThreadEntryView = memo(ThreadEntryView)

function UserMessageImages({ images }: { images: ThreadImage[] }) {
  const [galleryIndex, setGalleryIndex] = useState<number | null>(null)
  const gallery = images.map((image) => ({
    url: `data:${image.mediaType};base64,${image.data}`,
    alt: image.name,
  }))
  return (
    <>
      <div className={cn('mb-1.5 grid gap-1.5', images.length === 1 ? 'grid-cols-1' : 'grid-cols-2')}>
        {images.map((image, index) => (
          <button
            key={image.id}
            type="button"
            className="group/att relative overflow-hidden rounded-lg border border-border-soft bg-surface-1 text-left focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-primary"
            title={`${image.name} — click to preview`}
            onClick={() => setGalleryIndex(index)}
          >
            <img
              src={gallery[index]!.url}
              alt={image.name}
              referrerPolicy="no-referrer"
              className={cn('w-full object-cover transition-opacity group-hover/att:opacity-90', images.length === 1 ? 'max-h-52' : 'h-28')}
            />
            {images.length > 1 ? (
              <span className="absolute right-1 top-1 rounded bg-black/60 px-1 py-px text-[9px] font-medium text-white">{index + 1}/{images.length}</span>
            ) : null}
          </button>
        ))}
      </div>
      {galleryIndex !== null ? (
        <ImageGalleryDialog
          open
          onOpenChange={(open) => { if (!open) setGalleryIndex(null) }}
          images={gallery}
          startIndex={galleryIndex}
        />
      ) : null}
    </>
  )
}

function ThreadEntryView({ entry, isLastAssistant, showApprovePlan, onApprovePlan, retryPrompt, onAnswerApproval, onOpenFile, onOpenLink, onRetry, onSwitchModel, onSwitchAccount, onConfigureModel }: ThreadEntryViewProps) {
  switch (entry.kind) {
    case 'user':
      return (
        <div className="group mb-4 flex justify-end">
          <div className="flex max-w-[85%] items-end gap-1.5">
            {entry.text.trim() ? <CopyMessageButton text={entry.text} /> : null}
            <article className="rounded-[18px] rounded-br-[6px] border border-primary/20 bg-primary/[0.13] px-3.5 py-2.5 shadow-[0_1px_2px_rgba(0,0,0,0.06)]">
              {entry.images && entry.images.length > 0 ? <UserMessageImages images={entry.images} /> : null}
              {entry.text.trim() ? (
                <div className="whitespace-pre-wrap [overflow-wrap:anywhere] text-[13px]/[1.6] text-foreground"><SkillMessage text={entry.text} skill={entry.skillMention} {...(onOpenLink ? { onOpenLink } : {})} /></div>
              ) : null}
            </article>
          </div>
        </div>
      )
    case 'assistant': {
      const segments = splitAssistantSegments(entry.text)
      return (
        <article className="group mb-2 flex items-start gap-2.5">
          <span className="mt-[2px] grid size-[20px] shrink-0 place-items-center rounded-full bg-primary/15 text-primary [&_svg]:size-[11px]">
            <SparkIcon />
          </span>
          <div className="min-w-0 flex-1 pb-1">
            {segments.map((segment, index) => {
              if (segment.kind === 'reasoning') {
                // The card sits above the answer, so it is live only while the
                // reasoning segment is still the tail of the streamed message.
                return <ReasoningCard key={index} text={segment.text} streaming={Boolean(entry.streaming) && index === segments.length - 1} />
              }
              if (segment.kind === 'review') return <ReviewVerdictCard key={index} review={segment.review} />
              if (segment.kind === 'plan') return <PlanSubmittedCard key={index} plan={segment.plan} />
              return <MarkdownLite key={index} text={segment.text} {...(onOpenFile ? { onOpenFile } : {})} {...(onOpenLink ? { onOpenLink } : {})} />
            })}
            {entry.streaming ? <span className="ml-0.5 inline-block h-[13px] w-1.5 animate-caret-blink bg-primary align-bottom" /> : null}
            {!entry.streaming && showApprovePlan && onApprovePlan ? (
              <div className="mt-2.5 flex items-center gap-2">
                <button
                  type="button"
                  data-testid="approve-plan-button"
                  onClick={onApprovePlan}
                  className="inline-flex cursor-pointer items-center gap-1.5 rounded-[8px] border border-primary/35 bg-primary/[0.12] px-3 py-1.5 text-[11.5px] font-semibold text-primary transition-colors hover:bg-primary/[0.20] focus-visible:outline-2 focus-visible:outline-primary [&_svg]:size-3.5"
                >
                  <CheckIcon />
                  <span>Approve Plan &amp; Implement</span>
                </button>
              </div>
            ) : null}
            {!entry.streaming ? (
              <div className="mt-1 flex items-center gap-1 opacity-0 transition-opacity group-hover:opacity-100">
                <CopyMessageButton text={entry.text} labeled />
                {isLastAssistant && onRetry && retryPrompt ? (
                  <button
                    className="flex items-center gap-1 rounded-md px-1.5 py-0.5 text-[9px] font-medium text-faint transition-colors hover:bg-accent hover:text-foreground [&_svg]:size-[10px]"
                    title="Regenerate from the last prompt"
                    onClick={() => onRetry(retryPrompt)}
                  >
                    <RotateIcon /> Retry
                  </button>
                ) : null}
              </div>
            ) : null}
          </div>
        </article>
      )
    }
    case 'context':
      // groupEntries() folds consecutive context blocks into one card; this
      // branch covers a context entry rendered outside the feed.
      return <ContextCard blocks={[{ source: entry.source, text: entry.text }]} />
    case 'notice':
      return (
        <article
          className={cn(
            'mb-3 ml-[30px] rounded-[12px] border px-3.5 py-2.5',
            entry.tone === 'error'
              ? 'border-destructive/30 bg-destructive/[0.08] text-destructive'
              : 'border-warning/25 bg-warning/[0.08]',
          )}
        >
          <div className="mb-1 text-[10px] font-semibold uppercase tracking-[0.06em] text-muted-foreground/75">Runtime</div>
          <div className={cn('whitespace-pre-wrap [overflow-wrap:anywhere] text-[12px]/[1.55]', entry.tone === 'error' ? 'text-destructive' : 'text-soft')}>{entry.text}</div>
          {entry.switchAccount ? (
            <div className="mt-1.5 text-[10px]/[1.45] text-muted-foreground/80">
              Quota is native to your Antigravity account: wait for the reset, switch model, or click <span className="font-medium">Switch account</span> to run <code className="font-mono">agy</code> in a terminal and use <code className="font-mono">/logout</code> to sign in as another Google user.
            </div>
          ) : null}
          {(entry.tone === 'error' && ((entry.retryPrompt && onRetry) || onSwitchModel)) || (entry.switchAccount && onSwitchAccount) || onConfigureModel ? (
            <div className="mt-2 flex items-center gap-2">
              {entry.tone === 'error' && entry.retryPrompt && onRetry ? (
                <button
                  type="button"
                  className="inline-flex items-center gap-1.5 rounded-md border border-destructive/30 bg-destructive/10 px-2.5 py-1 text-[11px] font-medium text-destructive transition-colors hover:bg-destructive/20 active:bg-destructive/25"
                  onClick={() => onRetry(entry.retryPrompt!)}
                >
                  <RotateIcon className="size-3" />
                  Retry
                </button>
              ) : null}
              {onConfigureModel ? (
                <button
                  type="button"
                  className="inline-flex items-center gap-1.5 rounded-md border border-destructive/30 bg-destructive/10 px-2.5 py-1 text-[11px] font-medium text-destructive transition-colors hover:bg-destructive/20 active:bg-destructive/25"
                  title="Set up the model provider for this engine without leaving ND"
                  onClick={onConfigureModel}
                >
                  <SettingsIcon className="size-3" />
                  Configure model
                </button>
              ) : null}
              {onSwitchModel ? (
                <button
                  type="button"
                  className="inline-flex items-center gap-1.5 rounded-md border border-border px-2.5 py-1 text-[11px] font-medium text-muted-foreground transition-colors hover:bg-accent hover:text-foreground"
                  onClick={onSwitchModel}
                >
                  Switch Model
                </button>
              ) : null}
              {entry.switchAccount && onSwitchAccount ? (
                <button
                  type="button"
                  className="inline-flex items-center gap-1.5 rounded-md border border-border px-2.5 py-1 text-[11px] font-medium text-muted-foreground transition-colors hover:bg-accent hover:text-foreground"
                  title="Opens a terminal running the Antigravity CLI: type /logout, then sign in with another Google account"
                  onClick={onSwitchAccount}
                >
                  Switch account
                </button>
              ) : null}
            </div>
          ) : null}
        </article>
      )
    case 'tool':
      // groupEntries() handles all tool entries; this branch only fires for
      // entries rendered outside the feed (e.g. approval previews).
      return <ToolCardView entry={entry} />
    case 'todo':
      return (
        <article className="mb-3 ml-[30px] rounded-[12px] border border-border-soft bg-surface-1 px-3 py-2.5">
          {entry.items.map((item: TodoItem, index) => (
            <div
              className={cn('flex items-center gap-[7px] py-[3px] text-[11.5px]', item.status === 'completed' ? 'text-faint line-through' : 'text-soft')}
              key={`${item.content}-${index}`}
            >
              <span
                className={cn(
                  'grid size-[14px] shrink-0 place-items-center rounded border text-[9.5px]',
                  item.status === 'completed' ? 'border-primary/40 text-primary' : item.status === 'in_progress' ? 'border-info text-info' : 'border-border-strong',
                )}
              >
                {item.status === 'completed' ? '✓' : item.status === 'in_progress' ? '·' : ''}
              </span>
              <span>{item.content}</span>
            </div>
          ))}
        </article>
      )
    case 'approval':
      return (
        <article className="mb-3 ml-[30px] rounded-[12px] border border-warning/25 bg-warning/[0.07] px-3.5 py-3">
          <div className="mb-2 flex items-center gap-1.5 text-[12px] font-semibold text-foreground [&_svg]:size-3.5 [&_svg]:text-warning">
            <ShieldIcon /> Approval required
          </div>
          <div className="mb-2.5 flex flex-col gap-1">
            <span className="font-mono text-[11px] text-soft">{entry.toolName}</span>
            {entry.reason ? <span className="text-[11.5px]/[1.45] text-muted-foreground">{entry.reason}</span> : null}
          </div>
          {entry.resolved ? (
            <div className="text-[11px] text-muted-foreground">{entry.resolved === 'allowed-once' ? '✓ Allowed once' : '✗ Rejected'}</div>
          ) : (
            <div className="flex gap-2">
              <button
                className="cursor-pointer rounded-[8px] border border-primary/30 bg-primary/12 px-3 py-1.5 text-[11.5px] font-medium text-primary transition-colors hover:bg-primary/[0.20]"
                onClick={() => onAnswerApproval?.(entry, 'allowed-once')}
              >
                Allow once
              </button>
              <button
                className="cursor-pointer rounded-[8px] border border-border-strong bg-transparent px-3 py-1.5 text-[11.5px] font-medium text-muted-foreground transition-colors hover:bg-accent hover:text-foreground"
                onClick={() => onAnswerApproval?.(entry, 'rejected')}
              >
                Reject
              </button>
            </div>
          )}
        </article>
      )
    case 'question':
      return <QuestionCard entry={entry} />
    default:
      return null
  }
}

function ToolCardView({ entry }: { entry: Extract<ThreadEntry, { kind: 'tool' }> }) {
  return (
    <article
      className={cn(
        'mb-2 rounded-lg border bg-meta px-2.5 py-2',
        entry.status === 'running' && 'border-info/20',
        entry.status === 'error' && 'border-destructive',
        !entry.status || (entry.status !== 'running' && entry.status !== 'error') ? 'border-border-soft' : '',
      )}
    >
      <div className="mb-[5px] flex items-center justify-between gap-2">
        <span className="truncate font-mono text-[9px] font-semibold text-soft">{entry.name}</span>
        <span
          className={cn(
            'shrink-0 text-[8px] uppercase tracking-[0.08em]',
            entry.status === 'running' ? 'animate-pulse-dot text-info' : entry.status === 'error' ? 'text-destructive' : 'text-faint',
          )}
        >
          {entry.status === 'running' ? 'running…' : entry.status === 'error' ? 'failed' : 'done'}
        </span>
      </div>
      {entry.args !== undefined && entry.name.startsWith('fs_') ? (
        <div className="truncate font-mono text-[8px] text-primary">{toolPath(entry.args)}</div>
      ) : null}
      {entry.result ? (
        <pre className="mt-1.5 max-h-[140px] overflow-auto whitespace-pre-wrap [overflow-wrap:anywhere] rounded-[5px] border border-border-soft bg-surface-0 px-2 py-[7px] font-mono text-[8px]/[1.5] text-muted-foreground">
          {entry.result}
        </pre>
      ) : null}
    </article>
  )
}

const CONTEXT_SOURCE_LABELS: Record<string, string> = {
  'agent-instructions': 'Workspace instructions',
  'skill-catalog': 'Skill catalog',
  plugin: 'Runtime context',
}

/**
 * Context the Harness injects into a turn — workspace instructions, the runtime
 * context snapshot, the skill catalog. It reaches the model as part of the
 * prompt but is not something the user wrote, so it collapses into one internal
 * card instead of rendering as the user's own message.
 */
function ContextCard({ blocks }: { blocks: ContextBlock[] }) {
  const [open, setOpen] = useState(false)
  const sources = [...new Set(blocks.map((block) => CONTEXT_SOURCE_LABELS[block.source] ?? block.source))]
  return (
    <div className="mb-3 ml-[30px]">
      <button
        className="flex items-center gap-1.5 rounded-md py-[3px] pl-[5px] pr-2 text-[11px] text-faint transition-colors hover:bg-accent hover:text-foreground [&_svg]:size-[11px]"
        onClick={() => setOpen((v) => !v)}
        title="Context attached to this turn — not written by you"
      >
        <TerminalIcon className="text-primary/50" />
        <span className="font-medium">System prompt</span>
        <span className="max-w-[260px] truncate text-[9px] text-fainter">{sources.join(' · ')}</span>
        <ChevronDownIcon className={cn('ml-0.5 transition-transform [&]:size-[10px]', open && 'rotate-180')} />
      </button>
      {open ? (
        <div className="mt-1 flex flex-col gap-2 border-l-2 border-primary/20 pl-2.5">
          {blocks.map((block, index) => (
            <div key={index}>
              <div className="mb-0.5 text-[9px] font-semibold uppercase tracking-[0.08em] text-fainter">
                {CONTEXT_SOURCE_LABELS[block.source] ?? block.source}
              </div>
              <pre className="max-h-[220px] overflow-auto whitespace-pre-wrap [overflow-wrap:anywhere] rounded-[5px] border border-border-soft bg-surface-0 px-2 py-[6px] font-mono text-[9px]/[1.6] text-faint">
                {block.text}
              </pre>
            </div>
          ))}
        </div>
      ) : null}
    </div>
  )
}

/**
 * Reasoning renders like ChatGPT's thinking block: it opens while the model
 * is still deliberating, collapses to a one-line preview once the answer
 * starts, and stops auto-toggling as soon as the user takes over.
 */
function ReasoningCard({ text, streaming = false, className }: { text: string; streaming?: boolean; className?: string }) {
  const [open, setOpen] = useState(streaming)
  const userToggled = useRef(false)
  useEffect(() => {
    if (!userToggled.current) setOpen(streaming)
  }, [streaming])
  const lines = text.split('\n').filter((line) => line.trim())
  const preview = (streaming ? lines.at(-1) : lines[0]) ?? ''
  return (
    <div className={cn('mb-2', className)}>
      <button
        className="flex max-w-full items-center gap-1.5 rounded-[7px] py-1 pl-1.5 pr-2 text-left text-[11.5px] text-faint transition-colors hover:bg-accent hover:text-foreground [&_svg]:size-3"
        aria-expanded={open}
        onClick={() => { userToggled.current = true; setOpen((value) => !value) }}
      >
        <BrainIcon className="shrink-0 text-primary/60" />
        <span className="shrink-0 font-medium">{streaming ? 'Thinking' : 'Reasoning'}</span>
        {streaming ? <span className="inline-block animate-pulse-dot">…</span> : null}
        <span className="min-w-0 max-w-[320px] truncate text-[11px] text-fainter">{preview}</span>
        <ChevronDownIcon className={cn('ml-0.5 shrink-0 transition-transform [&]:size-[11px]', open && 'rotate-180')} />
      </button>
      {open ? (
        <div className="mt-1 max-h-[280px] overflow-y-auto rounded-[12px] border border-border-soft bg-surface-1 px-3 py-2">
          <MarkdownLite text={text.trim() || 'Thinking…'} className="[&_div]:text-soft" />
        </div>
      ) : null}
    </div>
  )
}

function ToolGroupView({ group, onOpenFile }: {
  group: Extract<DisplayGroup, { kind: 'tool-group' }>
  onOpenFile?: (path: string) => void
}) {
  const hasRunning = group.tools.some((t) => t.status === 'running')
  const hasError = group.tools.some((t) => t.status === 'error')
  // Auto-open while tools are running so the user sees live activity.
  const [open, setOpen] = useState(hasRunning)

  // If a group transitions from running→done, keep the open state stable.
  const prevRunning = useRef(hasRunning)
  useEffect(() => {
    if (!prevRunning.current && hasRunning) setOpen(true)
    prevRunning.current = hasRunning
  }, [hasRunning])

  const iconEl = group.icon === 'file' ? (
    <FileIcon className={cn(hasError ? 'text-destructive' : 'text-soft/60')} />
  ) : group.icon === 'skill' ? (
    <SparkIcon className="text-primary/60" />
  ) : group.icon === 'read' ? (
    <FileIcon className="text-faint" />
  ) : group.icon === 'command' ? (
    <TerminalIcon className={cn(hasRunning ? 'text-info' : hasError ? 'text-destructive' : 'text-faint')} />
  ) : group.icon === 'search' ? (
    <SearchIcon className={cn(hasRunning ? 'text-info' : hasError ? 'text-destructive' : 'text-faint')} />
  ) : (
    <ContextIcon className={cn(hasRunning ? 'text-info' : hasError ? 'text-destructive' : 'text-faint')} />
  )

  return (
    <div className="mb-2 ml-[30px]">
      {/* Summary pill — icon + friendly verb label + expand/collapse */}
      <button
        className={cn(
          'flex items-center gap-1.5 rounded-[7px] py-1 pl-1.5 pr-2 text-[11.5px] transition-colors hover:bg-accent [&_svg]:size-3',
          hasError ? 'text-destructive' : hasRunning ? 'text-info' : 'text-faint hover:text-foreground',
        )}
        onClick={() => setOpen((v) => !v)}
      >
        {iconEl}
        <span className="font-medium">
          {group.label}
          {hasRunning ? <span className="ml-1 inline-block animate-pulse-dot">…</span> : null}
        </span>
        <ChevronDownIcon className={cn('ml-0.5 transition-transform [&]:size-[11px]', open && 'rotate-180')} />
      </button>

      {/* Expanded rows inside a soft bordered box, like a mini terminal log */}
      {open ? (
        <div className="mt-1 flex flex-col gap-px rounded-[12px] border border-border-soft bg-surface-1 px-1.5 py-1.5">
          {group.tools.map((tool) => {
            const path = toolPath(tool.args)
            const preview = toolPreview(tool)
            const rowLabel = preview ?? path ?? tool.name
            const isCommand = group.icon === 'command' && preview !== undefined
            const clickable = Boolean(path && onOpenFile)
            const Wrapper = clickable ? 'button' : 'div'
            return (
              <Wrapper
                key={tool.id}
                className={cn(
                  'flex items-center gap-1.5 rounded-[5px] px-[7px] py-[3px] text-left font-mono text-[9px] [&_svg]:size-[10px] [&_svg]:shrink-0',
                  clickable
                    ? 'cursor-pointer text-soft/80 transition-colors hover:bg-accent hover:text-foreground'
                    : 'cursor-default text-faint',
                  tool.status === 'error' && '!text-destructive',
                )}
                {...(clickable ? { onClick: () => onOpenFile!(path!) } : {})}
                title={tool.result ? tool.result.slice(0, 120) : rowLabel}
              >
                {isCommand ? (
                  <span className="shrink-0 select-none text-primary/70">$</span>
                ) : group.icon === 'file' || group.icon === 'read' ? (
                  <FileIcon />
                ) : group.icon === 'skill' ? (
                  <SparkIcon />
                ) : group.icon === 'command' ? (
                  <TerminalIcon />
                ) : group.icon === 'search' ? (
                  <SearchIcon />
                ) : (
                  <ContextIcon />
                )}
                <span className="min-w-0 truncate">{rowLabel}</span>
                {(() => {
                  // File-change rows: per-file +/- counts, like a diff stat.
                  if (group.icon !== 'file' || tool.status === 'running') return null
                  const changes = parseFileChanges(tool.args)
                  const info = changes.find((c) => c.path === path) ?? (changes.length === 1 ? changes[0] : undefined)
                  if (!info || (info.added === 0 && info.removed === 0)) return null
                  return (
                    <span className="ml-auto flex shrink-0 gap-1 font-sans text-[8px] font-medium not-italic tabular-nums">
                      {info.added > 0 ? <span className="text-emerald-600 dark:text-green-400">+{info.added}</span> : null}
                      {info.removed > 0 ? <span className="text-rose-600 dark:text-red-400">−{info.removed}</span> : null}
                    </span>
                  )
                })()}
                {tool.status === 'running' ? (
                  <span className="ml-auto shrink-0 animate-pulse-dot font-sans text-[8px] not-italic text-info">running</span>
                ) : tool.status === 'error' ? (
                  <span className="ml-auto shrink-0 font-sans text-[8px] not-italic text-destructive">failed</span>
                ) : (
                  <CheckIcon className="ml-auto shrink-0 text-fainter/50" />
                )}
              </Wrapper>
            )
          })}
        </div>
      ) : null}
    </div>
  )
}

function CopyMessageButton({ text, labeled = false }: { text: string; labeled?: boolean }) {
  const [copied, setCopied] = useState(false)
  return (
    <button
      className={cn(
        'flex shrink-0 items-center gap-1 rounded-md px-1.5 py-0.5 text-[9px] font-medium text-faint transition-colors hover:bg-accent hover:text-foreground [&_svg]:size-[10px]',
        labeled ? '' : 'mb-0.5 opacity-0 group-hover:opacity-100',
      )}
      title="Copy message"
      onClick={async () => {
        try {
          await navigator.clipboard.writeText(text)
          setCopied(true)
          window.setTimeout(() => setCopied(false), 1_600)
        } catch {
          // Clipboard may be denied; nothing to fall back to in the renderer.
        }
      }}
    >
      {copied ? <CheckIcon /> : <CopyIcon />}
      {labeled ? (copied ? 'Copied' : 'Copy') : null}
    </button>
  )
}

function ReviewVerdictCard({ review }: { review: ReviewVerdict }) {
  const passed = review.verdict === 'pass'
  return (
    <div className={cn(
      'mb-2 mt-1 rounded-lg border px-3 py-2.5',
      passed ? 'border-primary/30 bg-primary/[0.06]' : 'border-destructive/30 bg-destructive/[0.07]',
    )}>
      <div className="mb-1.5 flex items-center gap-1.5">
        <span className={cn(
          'inline-flex items-center gap-1 rounded-full px-1.5 py-px text-[9px] font-bold uppercase tracking-[0.06em] [&_svg]:size-[9px]',
          passed ? 'bg-primary/15 text-primary' : 'bg-destructive/15 text-destructive',
        )}>
          {passed ? <CheckIcon /> : <CloseIcon />}
          {review.verdict}
        </span>
        <span className="text-[9px] font-semibold uppercase tracking-[0.08em] text-faint">Review verdict</span>
      </div>
      <div className="whitespace-pre-wrap [overflow-wrap:anywhere] text-[11px]/[1.6] text-soft">{review.summary}</div>
      {review.issues && review.issues.length > 0 ? (
        <div className="mt-2 border-t border-border-soft pt-1.5">
          <div className="mb-[3px] text-[9px] font-semibold uppercase tracking-[0.08em] text-warning">Issues</div>
          {review.issues.map((issue, index) => (
            <div key={index} className="flex items-start gap-1.5 py-px text-[10.5px]/[1.5] text-soft">
              <span className="mt-[5px] size-[4px] shrink-0 rounded-full bg-warning" />
              <span className="min-w-0">{issue}</span>
            </div>
          ))}
        </div>
      ) : null}
      {review.memory && review.memory.length > 0 ? (
        <div className="mt-2 flex flex-wrap gap-1 border-t border-border-soft pt-1.5">
          {review.memory.map((lesson, index) => (
            <span
              key={index}
              className="inline-flex max-w-full items-center gap-1 rounded-full border border-border-soft bg-surface-1 px-1.5 py-px text-[9px] text-faint"
              title={lesson.content}
            >
              <BrainIcon className="size-[9px] shrink-0 text-faint" />
              <span className="truncate">{lesson.title}</span>
            </span>
          ))}
        </div>
      ) : null}
    </div>
  )
}

function PlanSubmittedCard({ plan }: { plan: ProjectPlanInput }) {
  const taskCount = plan.milestones.reduce((sum, milestone) => sum + (milestone.tasks?.length ?? 0), 0)
  return (
    <div className="mb-2 mt-1 rounded-lg border border-info/25 bg-info/[0.06] px-3 py-2.5">
      <div className="mb-1 flex items-center gap-1.5 text-[9px] font-semibold uppercase tracking-[0.08em] text-info [&_svg]:size-[10px]">
        <FolderIcon /> Project plan
      </div>
      <div className="text-[11.5px] font-semibold text-foreground">{plan.goal.title}</div>
      <div className="mt-0.5 text-[10.5px]/[1.5] text-soft">{plan.goal.description}</div>
      <div className="mt-1.5 flex flex-wrap gap-1">
        {plan.milestones.map((milestone, index) => (
          <span
            key={index}
            className="inline-flex max-w-full items-center gap-1 rounded-full border border-border-soft bg-surface-1 px-1.5 py-px text-[9px] text-faint"
            title={milestone.description}
          >
            <span className="truncate font-medium text-soft">{milestone.title}</span>
            <span className="shrink-0">{milestone.tasks?.length ?? 0} task{(milestone.tasks?.length ?? 0) === 1 ? '' : 's'}</span>
          </span>
        ))}
      </div>
      <div className="mt-1.5 text-[9px] text-faint">
        {plan.milestones.length} milestone{plan.milestones.length === 1 ? '' : 's'} · {taskCount} task{taskCount === 1 ? '' : 's'} queued
      </div>
    </div>
  )
}

function QuestionCard({ entry }: { entry: Extract<ThreadEntry, { kind: 'question' }> }) {
  const [selections, setSelections] = useState<Record<string, string[]>>({})
  const [custom, setCustom] = useState<Record<string, string>>({})

  const toggleOption = (question: AskQuestion, label: string, multiSelect: boolean): void => {
    setSelections((current) => {
      const selected = current[question.id] ?? []
      if (multiSelect) {
        return { ...current, [question.id]: selected.includes(label) ? selected.filter((value) => value !== label) : [...selected, label] }
      }
      return { ...current, [question.id]: [label] }
    })
  }

  const submit = async (): Promise<void> => {
    const answers = entry.questions.map((question) => {
      const customAnswer = custom[question.id]?.trim()
      return {
        id: question.id,
        selected: selections[question.id] ?? [],
        ...(customAnswer ? { custom: customAnswer } : {}),
      }
    })
    try {
      await window.ndDsh.dsh.respond(entry.rpcId, { sessionId: entry.sessionId, answer: { answers } })
    } catch {
      // The card stays interactive; a later submit retries the same rpcId.
    }
  }

  return (
    <article className="mb-3 ml-[30px] rounded-lg border border-warning/25 bg-warning/[0.07] px-3 py-2.5">
      <div className="mb-2 text-[10px] font-semibold text-foreground">Questions</div>
      {entry.questions.map((question) => (
        <div className="mb-2 last:mb-0" key={question.id}>
          <div className="text-[10px]/[1.5] text-soft">{question.question}</div>
          <div className="mt-1.5 flex flex-wrap gap-[5px]">
            {(question.options ?? []).map((option) => (
              <button
                key={option.label}
                className={cn(
                  'cursor-pointer rounded-md border px-2.5 py-1 text-[10px] font-medium transition-colors',
                  (selections[question.id] ?? []).includes(option.label)
                    ? 'border-primary/30 bg-primary/10 text-primary'
                    : 'border-border-strong bg-transparent text-muted-foreground hover:bg-accent hover:text-foreground',
                )}
                onClick={() => toggleOption(question, option.label, question.multiSelect ?? false)}
                title={option.description}
              >
                {option.label}
              </button>
            ))}
          </div>
          <input
            className="mt-1.5 w-full rounded-md border border-border-strong bg-surface-0 px-2.5 py-[5px] text-[10px] text-foreground outline-none placeholder:text-faint focus:border-primary/40"
            placeholder="Other…"
            value={custom[question.id] ?? ''}
            onChange={(event) => setCustom((current) => ({ ...current, [question.id]: event.target.value }))}
          />
        </div>
      ))}
      {entry.resolved ? (
        <div className="mt-2 text-[9px] text-muted-foreground">✓ Answered</div>
      ) : (
        <div className="mt-2 flex gap-2">
          <button
            className="cursor-pointer rounded-md border border-primary/30 bg-primary/10 px-3 py-1.5 text-[10px] font-medium text-primary transition-colors hover:bg-primary/[0.18]"
            onClick={() => void submit()}
          >
            Submit answers
          </button>
        </div>
      )}
    </article>
  )
}

function collectChangedFiles(entries: ThreadEntry[]): string[] {
  const files = new Set<string>()
  for (const entry of entries) {
    if (entry.kind !== 'tool') continue
    if (FS_WRITE_TOOL_NAMES.has(entry.name)) {
      const path = toolPath(entry.args)
      if (path) files.add(path)
      continue
    }
    // Codex "file change" batches carry per-file diffs in args.files.
    if (entry.name === 'file change') {
      for (const change of parseFileChanges(entry.args)) {
        if (change.path) files.add(change.path)
      }
    }
  }
  return [...files]
}

interface ThreadContext {
  readFiles: string[]
  editedFiles: string[]
  tools: Array<{ name: string; count: number }>
  userMessages: number
  assistantMessages: number
}

// Everything the agent pulled into this thread: files it read or edited and
// the tools it invoked. Derived from the folded session events of this thread only.
function collectThreadContext(entries: ThreadEntry[]): ThreadContext {
  const read = new Set<string>()
  const edited = new Set<string>()
  const toolCounts = new Map<string, number>()
  let userMessages = 0
  let assistantMessages = 0
  for (const entry of entries) {
    if (entry.kind === 'user') userMessages += 1
    else if (entry.kind === 'assistant') assistantMessages += 1
    else if (entry.kind === 'tool') {
      toolCounts.set(entry.name, (toolCounts.get(entry.name) ?? 0) + 1)
      const path = toolPath(entry.args)
      if (!path) continue
      if (FS_WRITE_TOOL_NAMES.has(entry.name)) edited.add(path)
      else read.add(path)
    }
  }
  return {
    readFiles: [...read].filter((path) => !edited.has(path)),
    editedFiles: [...edited],
    tools: [...toolCounts.entries()]
      .map(([name, count]) => ({ name, count }))
      .sort((a, b) => b.count - a.count),
    userMessages,
    assistantMessages,
  }
}

function formatElapsed(ms: number): string {
  const totalSeconds = Math.floor(ms / 1000)
  const minutes = Math.floor(totalSeconds / 60)
  const seconds = totalSeconds % 60
  return minutes > 0 ? `${minutes}m ${seconds}s` : `${seconds}s`
}

function toolPath(args: unknown): string | undefined {
  if (!args || typeof args !== 'object') return undefined
  const record = args as Record<string, unknown>
  const candidates = [record.path, record.file_path, record.filePath, record.file]
  for (const candidate of candidates) {
    if (typeof candidate === 'string' && candidate.trim()) {
      return candidate.replaceAll('\\', '/')
    }
  }
  return undefined
}

function pingTitle(ping: ProviderPingResult): string {
  if (ping.state === 'ok') {
    if (!ping.hasApiKey) {
      return `Server reachable but sessions cannot authenticate — no stored credential${ping.status !== undefined ? ` (HTTP ${ping.status})` : ''}. Save a key in Model settings.`
    }
    return `Server reachable with the stored credential — ${ping.latencyMs ?? '?'}ms round trip${ping.status !== undefined ? ` (HTTP ${ping.status})` : ''}`
  }
  if (ping.state === 'auth') {
    return `Server reachable but the stored credential was rejected${ping.status !== undefined ? ` (HTTP ${ping.status})` : ''}`
  }
  return 'No answer from the server (timeout or network error)'
}

/** Status dot + live latency for a provider row in the model flyout. */
function ProviderPingIndicator({ ping }: { ping: PingEntry | undefined }) {
  if (!ping) return null
  if ('testing' in ping) {
    return (
      <span className="inline-flex items-center gap-1" title="Probing the provider server…">
        <span className="size-[7px] shrink-0 animate-ping-pulse rounded-full bg-faint" />
      </span>
    )
  }
  const missingCredential = ping.state === 'ok' && !ping.hasApiKey
  return (
    <span className="inline-flex items-center gap-1" title={pingTitle(ping)}>
      {missingCredential
        ? <span className="inline-block size-[7px] shrink-0 rounded-full bg-amber-500 shadow-[0_0_6px_rgba(245,158,11,0.55)]" />
        : <PingDot state={ping.state} />}
      {!missingCredential && ping.state === 'ok' && ping.latencyMs !== undefined ? <span className="font-mono text-[9px] text-faint">{ping.latencyMs}ms</span> : null}
      {missingCredential ? <span className="text-[9px] font-semibold text-amber-500">no key</span> : null}
    </span>
  )
}

function PingDot({ state, title }: { state: ProviderPingResult['state']; title?: string }) {
  return (
    <span
      className={cn(
        'inline-block size-[7px] shrink-0 rounded-full',
        state === 'ok' && 'bg-green-400 shadow-[0_0_6px_rgba(74,222,128,0.55)]',
        state === 'auth' && 'bg-amber-500 shadow-[0_0_6px_rgba(245,158,11,0.55)]',
        state === 'unreachable' && 'bg-red-400 shadow-[0_0_6px_rgba(248,113,113,0.55)]',
        !state || (state !== 'ok' && state !== 'auth' && state !== 'unreachable') ? 'bg-fainter' : '',
      )}
      title={title}
    />
  )
}

const USER_MARKDOWN_IMAGE_RE = /!\[[^\]]*\]\((?:https?:\/\/|data:image\/)/i

/** Plain textarea keeps canonical invocation; sent messages use trusted ND metadata. */
function SkillMessage({ text, skill, onOpenLink }: { text: string; skill: SkillSuggestion | undefined; onOpenLink?: (url: string) => void }) {
  const [open, setOpen] = useState(false)
  const [detail, setDetail] = useState<string | null>(null)
  const [error, setError] = useState<string | null>(null)
  useEffect(() => {
    if (!open || !skill?.selectionId) return
    let cancelled = false
    setDetail(null)
    setError(null)
    void window.ndDsh.skills.detail(skill.selectionId).then((result) => {
      if (!cancelled) setDetail(result.markdown)
    }).catch((cause) => {
      if (!cancelled) setError(cause instanceof Error ? cause.message : String(cause))
    })
    return () => { cancelled = true }
  }, [open, skill?.selectionId])
  const invocation = skill ? `/${skill.name}` : ''
  const start = text.length - text.trimStart().length
  if (!skill?.selectionId || text.slice(start, start + invocation.length) !== invocation
    || (text[start + invocation.length] !== undefined && !/\s/.test(text[start + invocation.length]!))) {
    if (USER_MARKDOWN_IMAGE_RE.test(text)) {
      return <MarkdownLite text={text} {...(onOpenLink ? { onOpenLink } : {})} />
    }
    return <>{text}</>
  }
  const info = `${skill.displayName ?? skill.name} — ${skill.description} — ${skill.source ?? 'ND skill'} — ${invocation}`
  const rest = text.slice(start + invocation.length)
  return <>
    {text.slice(0, start)}
    <span className="group/skill relative inline-block">
      <button type="button" className="rounded bg-info/10 px-1 font-medium text-info hover:bg-info/20 focus-visible:outline focus-visible:outline-2 focus-visible:outline-info" title={info} aria-label={`Read skill: ${info}`} onClick={() => setOpen(true)}>
        /{skill.displayName ?? skill.name}
      </button>
      <span role="tooltip" className="pointer-events-none absolute bottom-full right-0 z-50 hidden w-64 whitespace-normal rounded-md border border-border bg-background p-2 text-xs text-foreground shadow-lg group-hover/skill:block group-focus-within/skill:block">{info}</span>
    </span>
    {USER_MARKDOWN_IMAGE_RE.test(rest) ? <MarkdownLite text={rest} {...(onOpenLink ? { onOpenLink } : {})} /> : rest}
    <Dialog open={open} onOpenChange={setOpen}>
      <DialogContent className="max-w-2xl">
        <DialogHeader>
          <DialogTitle>{skill.displayName ?? skill.name}</DialogTitle>
          <DialogDescription>{skill.description} · {skill.source ?? 'ND skill'} · {invocation}</DialogDescription>
        </DialogHeader>
        <div className="max-h-[65vh] overflow-auto whitespace-normal" aria-live="polite">
          {error ? <p role="alert">{error}</p> : detail === null ? <p>Loading skill…</p> : <MarkdownLite text={detail} />}
        </div>
        <DialogFooter><DialogClose asChild><Button type="button" variant="outline" size="sm">Close</Button></DialogClose></DialogFooter>
      </DialogContent>
    </Dialog>
  </>
}

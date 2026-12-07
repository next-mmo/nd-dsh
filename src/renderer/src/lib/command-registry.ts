import type { QaSuiteState } from '../../../shared/contracts.js'
import type { LauncherLiveItem, LauncherWorkspaceView } from '../../../shared/launcher-live.js'
import type { NdCommandView } from '../../../shared/nd-invocations.js'
import type { OrganizationSnapshot } from '../../../shared/organization.js'
import type { TerminalStatus } from '../../../shared/terminal.js'
import type { ContextOption } from './nd-context-model.js'
import { commandSearchText, describeContextForUi } from './nd-context-model.js'
import { compactLauncherText, recentLauncherProjects } from './quick-launcher-model.js'

export type ProjectScriptKind = 'test' | 'lint' | 'typecheck' | 'build' | 'dev' | 'custom'
export type ProjectScriptPackageManager = 'pnpm' | 'yarn' | 'bun' | 'npm'

export interface ProjectScriptCommand {
  /** Stable script id, e.g. "script:test", "script:dev". */
  id: string
  /** package.json script name, e.g. "test", "lint", "typecheck", "build", "dev". */
  name: string
  /** Human-readable label shown in the terminal strip and Quick Launcher. */
  label: string
  /** Shell command executed inside the active thread's PTY, e.g. "pnpm run test". */
  command: string
  /** Optional plain-language description for tooltips and launcher search. */
  description?: string | undefined
  /** Curated script category for canonical ordering. */
  kind?: ProjectScriptKind | undefined
}

export interface ExtractProjectScriptsInput {
  /** Project suites detected by main-process `detectProjectChecks` via `qa.state()`. */
  qaSuites?: readonly QaSuiteState[] | undefined
  /** Raw contents of the active workspace's `package.json`, used for `dev` and fallbacks. */
  packageJsonText?: string | undefined
  /** Top-level workspace file names used to infer the package manager from lockfiles. */
  rootFileNames?: readonly string[] | undefined
  /** Explicit package manager override when already known. */
  packageManager?: ProjectScriptPackageManager | undefined
}

export interface TerminalFailureHint {
  /** Short human-readable summary shown in tooltips and aria labels. */
  reason: string
  /** ANSI-stripped tail excerpt around the failure. */
  excerpt: string
  /** Failed script name, if a script triggered the failure. */
  scriptName?: string | undefined
  /** Non-zero exit code when available. */
  exitCode?: number | undefined
}

export interface DetectTerminalFailureInput {
  outputTail: string
  exitCode?: number | undefined
  status?: TerminalStatus | undefined
  lastScript?: ProjectScriptCommand | null | undefined
}

export interface FixInChatPromptInput {
  script?: ProjectScriptCommand | null | undefined
  cwd?: string | undefined
  outputTail: string
  exitCode?: number | undefined
  maxOutputChars?: number | undefined
}

export type LauncherCommandIcon =
  | 'task'
  | 'note'
  | 'agent'
  | 'chat'
  | 'run'
  | 'keepalive'
  | 'tab'
  | 'workspace'
  | 'context'
  | 'kanban'
  | 'capture-screen'
  | 'capture-tools'
  | 'clipboard'
  | 'link'
  | 'extension'
  | 'project'
  | 'company'

export interface LauncherCommandItem {
  id: string
  sourceId: string
  group: string
  icon: LauncherCommandIcon
  title: string
  searchText: string
  shortcut?: string
  /** Context switches stay open; normal actions close the launcher before running. */
  closeOnRun?: boolean
  run(): void | Promise<void>
}

export interface LauncherCommandSource {
  id: string
  group: string
  order: number
  commands(input: LauncherCommandRegistryInput): LauncherCommandItem[]
}

export interface LauncherCommandActions {
  selectContext(id: string): void | Promise<void>
  openLiveItem(item: LauncherLiveItem): void | Promise<void>
  openWorkspace(id: string): void | Promise<void>
  openKanban(): void | Promise<void>
  openAgent(): void | Promise<void>
  activateProject(projectId: string): void | Promise<void>
  switchCompany(companyId: string): void | Promise<void>
  createTask(text: string): void | Promise<void>
  quickNote(text: string): void | Promise<void>
  askAgent(text: string): void | Promise<void>
  captureScreen(): void | Promise<void>
  openCaptureTools(): void | Promise<void>
  captureClipboard(): void | Promise<void>
  captureUrl(url: string): void | Promise<void>
  runExtension(command: NdCommandView, typed: string): void | Promise<void>
  /** Runs a detected project script (test, lint, typecheck, build, dev) in the active thread terminal. */
  runProjectScript?(script: ProjectScriptCommand): void | Promise<void>
}

export interface LauncherCommandRegistryInput {
  query: string
  organization: OrganizationSnapshot | null
  currentUrl?: string
  contexts: ContextOption[]
  activeContextId?: string
  extensionCommands: NdCommandView[]
  /** Everything alive the launcher can jump back into. */
  liveItems?: LauncherLiveItem[]
  workspaces?: LauncherWorkspaceView | null
  /** Detected project scripts runnable from the Quick Launcher (`core.scripts`). */
  projectScripts?: readonly ProjectScriptCommand[] | undefined
  actions: LauncherCommandActions
}

/**
 * Small ActionSource-style registry inspired by Magibar/Raycast launchers.
 *
 * The launcher no longer owns one giant hard-coded list. Core, organization,
 * and extension sources all contribute the same command shape, making future
 * native extensions/widgets/search providers additive rather than requiring a
 * central launcher rewrite.
 */
export class LauncherCommandRegistry {
  private readonly sources = new Map<string, LauncherCommandSource>()

  constructor(sources: readonly LauncherCommandSource[] = []) {
    for (const source of sources) this.register(source)
  }

  register(source: LauncherCommandSource): this {
    if (this.sources.has(source.id)) throw new Error(`Launcher command source already registered: ${source.id}`)
    this.sources.set(source.id, source)
    return this
  }

  list(input: LauncherCommandRegistryInput): LauncherCommandItem[] {
    return [...this.sources.values()]
      .sort((left, right) => left.order - right.order || left.id.localeCompare(right.id))
      .flatMap((source) =>
        source.commands(input).map((command) => ({
          ...command,
          sourceId: source.id,
          group: source.group,
        })),
      )
  }
}

function item(
  sourceId: string,
  group: string,
  command: Omit<LauncherCommandItem, 'sourceId' | 'group'>,
): LauncherCommandItem {
  return { ...command, sourceId, group }
}

const typedSource: LauncherCommandSource = {
  id: 'core.typed',
  group: 'Use what you typed',
  order: 10,
  commands(input) {
    const text = input.query.trim()
    if (!text) return []
    return [
      item(this.id, this.group, {
        id: 'create-task',
        icon: 'task',
        title: `Create task · ${compactLauncherText(text)}`,
        searchText: `task ${text}`,
        shortcut: 'Task',
        run: () => input.actions.createTask(text),
      }),
      item(this.id, this.group, {
        id: 'quick-note',
        icon: 'note',
        title: `Quick note · ${compactLauncherText(text)}`,
        searchText: `note ${text}`,
        shortcut: 'Note',
        run: () => input.actions.quickNote(text),
      }),
      item(this.id, this.group, {
        id: 'ask-agent',
        icon: 'agent',
        title: `Ask agent · ${compactLauncherText(text)}`,
        searchText: `ask agent ${text}`,
        shortcut: 'Agent',
        run: () => input.actions.askAgent(text),
      }),
    ]
  },
}

/**
 * Everything alive right now: running chats and agent runs, retained extension
 * views, and open browser tabs. Selecting a row jumps back to it.
 */
const activeSource: LauncherCommandSource = {
  id: 'core.active',
  group: 'Active',
  order: 15,
  commands(input) {
    return (input.liveItems ?? []).map((live) => {
      const contextLabel = live.context ? describeContextForUi(live.context, input.organization) : ''
      return item(this.id, this.group, {
        id: live.id,
        icon: live.kind === 'chat' ? 'chat' : live.kind === 'run' ? 'run' : live.kind === 'keepalive' ? 'keepalive' : 'tab',
        title: live.title,
        searchText: ['active', 'running', live.kind, live.title, live.status, live.url ?? '', contextLabel].join(' ').toLowerCase(),
        shortcut: live.status,
        run: () => input.actions.openLiveItem(live),
      })
    })
  },
}

const contextSource: LauncherCommandSource = {
  id: 'core.context',
  group: 'Context',
  order: 20,
  commands(input) {
    return input.contexts.map((option) =>
      item(this.id, this.group, {
        id: option.id,
        icon: 'context',
        title: option.label,
        searchText: `context ${option.label} ${option.detail}`,
        shortcut: option.id === input.activeContextId ? 'Active' : option.detail,
        closeOnRun: false,
        run: () => input.actions.selectContext(option.id),
      }),
    )
  },
}

/** Pinned workspace folders; selecting one opens that folder as the workspace. */
const workspaceSource: LauncherCommandSource = {
  id: 'core.workspaces',
  group: 'Workspaces',
  order: 25,
  commands(input) {
    const workspace = input.workspaces
    if (!workspace) return []
    return workspace.saved.map((saved) => {
      const active = saved.id === workspace.activeId || saved.root === workspace.activeRoot
      return item(this.id, this.group, {
        id: saved.id,
        icon: 'workspace',
        title: saved.name,
        searchText: `workspace folder ${saved.name} ${saved.root}`.toLowerCase(),
        shortcut: active ? 'Active' : 'Workspace',
        run: () => input.actions.openWorkspace(saved.id),
      })
    })
  },
}

const quickActionsSource: LauncherCommandSource = {
  id: 'core.quick-actions',
  group: 'Quick actions',
  order: 30,
  commands(input) {
    return [
      item(this.id, this.group, {
        id: 'open-kanban',
        icon: 'kanban',
        title: 'Open Kanban',
        searchText: 'open kanban work board tasks',
        shortcut: 'Board',
        run: input.actions.openKanban,
      }),
      item(this.id, this.group, {
        id: 'open-agent',
        icon: 'agent',
        title: 'Ask Agent',
        searchText: 'ask agent chat workbench',
        shortcut: 'Agent',
        run: input.actions.openAgent,
      }),
    ]
  },
}

const scriptsSource: LauncherCommandSource = {
  id: 'core.scripts',
  group: 'Project scripts',
  order: 35,
  commands(input) {
    const scripts = input.projectScripts ?? []
    if (scripts.length === 0) return []
    return scripts.map((script) =>
      item(this.id, this.group, {
        id: script.id,
        icon: 'run',
        title: `Run ${script.label}`,
        searchText: [
          'script',
          'run',
          'terminal',
          'project',
          script.id,
          script.name,
          script.label,
          script.command,
          script.description ?? '',
        ]
          .join(' ')
          .toLowerCase(),
        shortcut: script.command,
        run: () => input.actions.runProjectScript?.(script),
      }),
    )
  },
}

const captureSource: LauncherCommandSource = {
  id: 'core.capture',
  group: 'Capture',
  order: 40,
  commands(input) {
    const commands: LauncherCommandItem[] = [
      item(this.id, this.group, {
        id: 'capture-screen',
        icon: 'capture-screen',
        title: 'Capture External Screen',
        searchText: 'capture external screen screenshot',
        shortcut: '3s',
        run: input.actions.captureScreen,
      }),
      item(this.id, this.group, {
        id: 'capture-tools',
        icon: 'capture-tools',
        title: 'External Capture Tools',
        searchText: 'external capture tools area annotate inspect',
        shortcut: 'Area · Annotate',
        run: input.actions.openCaptureTools,
      }),
      item(this.id, this.group, {
        id: 'capture-clipboard',
        icon: 'clipboard',
        title: 'Capture Clipboard',
        searchText: 'capture clipboard text paste',
        run: input.actions.captureClipboard,
      }),
    ]
    if (input.currentUrl) {
      const url = input.currentUrl
      commands.push(item(this.id, this.group, {
        id: 'capture-url',
        icon: 'link',
        title: 'Capture Current URL',
        searchText: `capture current url link ${url}`,
        shortcut: url,
        run: () => input.actions.captureUrl(url),
      }))
    }
    return commands
  },
}

const extensionSource: LauncherCommandSource = {
  id: 'extensions',
  group: 'Extensions',
  order: 50,
  commands(input) {
    const typed = input.query.trim()
    return input.extensionCommands.map((command) =>
      item(this.id, this.group, {
        id: `${command.extensionId}:${command.contributionId}`,
        icon: 'extension',
        title: command.title,
        searchText: `extension ${commandSearchText(command)}`,
        shortcut: command.extensionId.replace(/^nd\./, ''),
        run: () => input.actions.runExtension(command, typed),
      }),
    )
  },
}

const recentProjectsSource: LauncherCommandSource = {
  id: 'organization.recent-projects',
  group: 'Recent projects',
  order: 60,
  commands(input) {
    const companies = input.organization?.companies ?? []
    return recentLauncherProjects(input.organization?.projects ?? []).map((project) => {
      const company = companies.find((candidate) => candidate.id === project.companyId)
      return item(this.id, this.group, {
        id: project.id,
        icon: 'project',
        title: project.name,
        searchText: `project ${project.name} ${company?.name ?? ''} ${project.objective}`,
        shortcut: company?.name ?? 'Project',
        run: () => input.actions.activateProject(project.id),
      })
    })
  },
}

const companiesSource: LauncherCommandSource = {
  id: 'organization.companies',
  group: 'Companies',
  order: 70,
  commands(input) {
    const companies = input.organization?.companies ?? []
    const active = companies.find((candidate) => candidate.id === input.organization?.activeCompanyId) ?? companies[0]
    return companies.map((company) =>
      item(this.id, this.group, {
        id: company.id,
        icon: 'company',
        title: company.name,
        searchText: `company ${company.name} ${company.mission}`,
        shortcut: company.id === active?.id ? 'Active' : 'Switch',
        run: () => input.actions.switchCompany(company.id),
      }),
    )
  },
}

export const DEFAULT_LAUNCHER_COMMAND_REGISTRY = new LauncherCommandRegistry([
  typedSource,
  activeSource,
  contextSource,
  workspaceSource,
  quickActionsSource,
  scriptsSource,
  captureSource,
  extensionSource,
  recentProjectsSource,
  companiesSource,
])

export function launcherCommandGroups(items: readonly LauncherCommandItem[]): Array<{ group: string; items: LauncherCommandItem[] }> {
  const groups = new Map<string, LauncherCommandItem[]>()
  for (const command of items) {
    const existing = groups.get(command.group)
    if (existing) existing.push(command)
    else groups.set(command.group, [command])
  }
  return [...groups].map(([group, commands]) => ({ group, items: commands }))
}

interface CuratedScriptSpec {
  name: string
  kind: Exclude<ProjectScriptKind, 'custom'>
  label: string
  description: string
  order: number
}

const CURATED_PROJECT_SCRIPTS: readonly CuratedScriptSpec[] = [
  { name: 'test', kind: 'test', label: 'Tests', description: "Runs this project's automated tests.", order: 0 },
  { name: 'lint', kind: 'lint', label: 'Lint', description: 'Scans the code for style issues and common mistakes.', order: 1 },
  { name: 'typecheck', kind: 'typecheck', label: 'Type check', description: 'Checks the code for type errors before runtime.', order: 2 },
  { name: 'type-check', kind: 'typecheck', label: 'Type check', description: 'Checks the code for type errors before runtime.', order: 2 },
  { name: 'build', kind: 'build', label: 'Build', description: 'Compiles the project end to end.', order: 3 },
  { name: 'dev', kind: 'dev', label: 'Dev', description: 'Starts the local development server in this terminal.', order: 4 },
]

const CURATED_BY_NAME = new Map<string, CuratedScriptSpec>(
  CURATED_PROJECT_SCRIPTS.map((spec) => [spec.name, spec]),
)

const KIND_ORDER: Record<ProjectScriptKind, number> = {
  test: 0,
  lint: 1,
  typecheck: 2,
  build: 3,
  dev: 4,
  custom: 5,
}

/** Picks the workspace package manager from top-level lockfiles; defaults to npm. */
export function detectPackageManagerFromFiles(fileNames: readonly string[]): ProjectScriptPackageManager {
  const names = new Set(fileNames.map((entry) => entry.trim().toLowerCase()))
  if (names.has('pnpm-lock.yaml')) return 'pnpm'
  if (names.has('yarn.lock')) return 'yarn'
  if (names.has('bun.lockb') || names.has('bun.lock')) return 'bun'
  return 'npm'
}

function asPackageManager(value: string | undefined): ProjectScriptPackageManager | null {
  const normalized = value?.trim().toLowerCase()
  if (normalized === 'pnpm' || normalized === 'yarn' || normalized === 'bun' || normalized === 'npm') {
    return normalized
  }
  return null
}

const SAFE_SCRIPT_NAME_PATTERN = /^[A-Za-z0-9:._-]+$/
// eslint-disable-next-line no-control-regex
const UNSAFE_SCRIPT_COMMAND_PATTERN = /[\r\n\x00-\x1f\x7f;&|`$<>]/

/** Validates a package.json script name before interpolating it into a command. */
export function isSafeProjectScriptName(name: string): boolean {
  return SAFE_SCRIPT_NAME_PATTERN.test(name.trim())
}

/** Rejects control characters (CR/LF/ESC) and shell command separators before PTY write. */
export function isSafeProjectScriptCommand(command: string): boolean {
  const trimmed = command.trim()
  return trimmed.length > 0 && !UNSAFE_SCRIPT_COMMAND_PATTERN.test(trimmed)
}

/**
 * Builds the canonical list of quick-run project scripts (`test`, `lint`,
 * `typecheck`, `build`, `dev`) by combining existing main-process `qa.state()`
 * project checks (`detectProjectChecks`) with optional `package.json` parsing.
 */
export function extractProjectScripts(input: ExtractProjectScriptsInput): ProjectScriptCommand[] {
  const scripts: ProjectScriptCommand[] = []
  const seenIds = new Set<string>()
  const seenKinds = new Set<Exclude<ProjectScriptKind, 'custom'>>()
  let inferredManager: ProjectScriptPackageManager | null = input.packageManager ?? null

  for (const suite of input.qaSuites ?? []) {
    if (suite.kind !== 'project') continue
    if (!suite.id.startsWith('script:')) continue
    const name = suite.id.slice('script:'.length).trim()
    if (!name || !isSafeProjectScriptName(name) || seenIds.has(suite.id)) continue
    const runner = asPackageManager(suite.runner)
    if (!inferredManager && runner) inferredManager = runner
    const command = suite.command.trim() || `${inferredManager ?? 'npm'} run ${name}`
    if (!isSafeProjectScriptCommand(command)) continue
    const curated = CURATED_BY_NAME.get(name)
    if (curated && seenKinds.has(curated.kind)) continue
    seenIds.add(suite.id)
    if (curated) seenKinds.add(curated.kind)
    scripts.push({
      id: suite.id,
      name,
      label: suite.label || curated?.label || name,
      command,
      ...(suite.description ? { description: suite.description } : curated ? { description: curated.description } : {}),
      kind: curated?.kind ?? 'custom',
    })
  }

  const packageManager: ProjectScriptPackageManager =
    inferredManager ?? detectPackageManagerFromFiles(input.rootFileNames ?? [])

  if (input.packageJsonText) {
    let rawScripts: Record<string, unknown> | null = null
    try {
      const parsed = JSON.parse(input.packageJsonText) as { scripts?: unknown }
      if (parsed && typeof parsed === 'object' && parsed.scripts && typeof parsed.scripts === 'object' && !Array.isArray(parsed.scripts)) {
        rawScripts = parsed.scripts as Record<string, unknown>
      }
    } catch {
      rawScripts = null
    }

    if (rawScripts) {
      for (const spec of CURATED_PROJECT_SCRIPTS) {
        const value = rawScripts[spec.name]
        if (typeof value !== 'string' || value.trim() === '') continue
        const id = `script:${spec.name}`
        if (seenIds.has(id) || seenKinds.has(spec.kind)) continue
        seenIds.add(id)
        seenKinds.add(spec.kind)
        scripts.push({
          id,
          name: spec.name,
          label: spec.label,
          command: `${packageManager} run ${spec.name}`,
          description: spec.description,
          kind: spec.kind,
        })
      }
    }
  }

  return scripts.sort((left, right) => {
    const leftOrder = KIND_ORDER[left.kind ?? 'custom']
    const rightOrder = KIND_ORDER[right.kind ?? 'custom']
    return leftOrder - rightOrder || left.name.localeCompare(right.name)
  })
}

// CSI / OSC / single-character ANSI escape stripper for terminal scrollback analysis.
// eslint-disable-next-line no-control-regex
const ANSI_ESCAPE_PATTERN = /\u001b(?:\][^\u0007\u001b]*(?:\u0007|\u001b\\)|\[[0-?]*[ -/]*[@-~]|[@-Z\\-_])/g

/** Removes ANSI escape codes and normalizes carriage returns for readable terminal excerpts. */
export function stripTerminalAnsi(text: string): string {
  return text
    .replace(ANSI_ESCAPE_PATTERN, '')
    .replace(/\r\n/g, '\n')
    .replace(/\r/g, '\n')
}

const TERMINAL_FAILURE_PATTERNS: ReadonlyArray<{ pattern: RegExp; reason: string }> = [
  { pattern: /\bELIFECYCLE\b/, reason: 'Script exited with non-zero status' },
  { pattern: /(?:^|\n)\s*ERR_PNPM_[A-Z0-9_]+/, reason: 'pnpm script failed' },
  { pattern: /(?:^|\n)\s*npm ERR!/, reason: 'npm script failed' },
  { pattern: /\bCommand failed with exit code [1-9]\d*/i, reason: 'Command failed with non-zero exit code' },
  { pattern: /\bexited with (?:code|status) [1-9]\d*/i, reason: 'Process exited with non-zero status' },
  { pattern: /\berror TS\d+:/, reason: 'TypeScript type errors detected' },
  { pattern: /(?:^|\n)\s*Test Files\s+[1-9]\d*\s+failed\b/, reason: 'Test suite failed' },
  { pattern: /(?:^|\n)\s*Tests\s+[1-9]\d*\s+failed\b/, reason: 'Tests failed' },
  { pattern: /(?:^|\n)\s*FAIL\s+\S+/, reason: 'Test failure detected' },
  { pattern: /(?:^|\n)\s*(?:Build|Compilation)\s+failed\b/i, reason: 'Build failed' },
  { pattern: /\bFound [1-9]\d* errors?\b/, reason: 'Errors reported in output' },
  { pattern: /[✖×]\s+[1-9]\d*\s+problems?\s+\([1-9]\d*\s+errors?/, reason: 'Lint errors detected' },
  { pattern: /(?:^|\n)\s*(?:SyntaxError|TypeError|ReferenceError|RangeError|AssertionError):/, reason: 'Runtime error detected' },
  { pattern: /(?:^|\n)\s*error(?:\[E\d+\])?:\s+\S/, reason: 'Compiler error detected' },
]

/**
 * Inspects recent terminal output and exit status to decide whether to show the
 * 1-click **Fix in chat** action in `TerminalDock`.
 */
export function detectTerminalFailure(input: DetectTerminalFailureInput): TerminalFailureHint | null {
  const cleaned = stripTerminalAnsi(input.outputTail).trim()
  const recentWindow = cleaned.length > 4_096 ? cleaned.slice(-4_096) : cleaned
  const excerpt = recentWindow.length > 1_600 ? recentWindow.slice(-1_600).trim() : recentWindow
  const scriptName = input.lastScript?.name

  if (input.status === 'error') {
    return {
      reason: scriptName ? `${input.lastScript?.label ?? scriptName} terminal error` : 'Terminal error',
      excerpt,
      ...(scriptName ? { scriptName } : {}),
      ...(input.exitCode !== undefined ? { exitCode: input.exitCode } : {}),
    }
  }

  if (input.exitCode !== undefined && input.exitCode !== 0) {
    return {
      reason: scriptName
        ? `${input.lastScript?.label ?? scriptName} exited with code ${input.exitCode}`
        : `Command exited with code ${input.exitCode}`,
      excerpt,
      ...(scriptName ? { scriptName } : {}),
      exitCode: input.exitCode,
    }
  }

  if (!recentWindow) return null
  for (const matcher of TERMINAL_FAILURE_PATTERNS) {
    if (matcher.pattern.test(recentWindow)) {
      return {
        reason: scriptName ? `${input.lastScript?.label ?? scriptName}: ${matcher.reason}` : matcher.reason,
        excerpt,
        ...(scriptName ? { scriptName } : {}),
      }
    }
  }
  return null
}

/**
 * Formats a concise, bounded **Fix in chat** prompt from a failed project script
 * or terminal error output.
 */
export function buildFixInChatPrompt(input: FixInChatPromptInput): string {
  const maxOutputChars = Math.max(200, Math.floor(input.maxOutputChars ?? 3_000))
  const cleaned = stripTerminalAnsi(input.outputTail).trim()
  const tail = cleaned.length > maxOutputChars
    ? `… [earlier output omitted]\n${cleaned.slice(-maxOutputChars).trimStart()}`
    : cleaned

  const header = input.script
    ? `Fix the failure from running \`${input.script.command}\` (${input.script.label}).`
    : 'Fix the failure from the active session terminal.'

  const meta: string[] = []
  if (input.cwd?.trim()) meta.push(`Working directory: \`${input.cwd.trim()}\``)
  if (input.exitCode !== undefined && input.exitCode !== 0) meta.push(`Exit code: ${input.exitCode}`)

  const sections: string[] = [header]
  if (meta.length > 0) sections.push(meta.join(' · '))
  if (tail) {
    sections.push(`Terminal output tail:\n\`\`\`text\n${tail}\n\`\`\``)
  }
  sections.push(
    input.script
      ? `Diagnose the root cause, apply the minimal fix, and re-run \`${input.script.command}\` to verify.`
      : 'Diagnose the root cause, apply the minimal fix, and re-run the failing command to verify.',
  )
  return sections.join('\n\n')
}

import { useEffect, useState } from 'react'
import {
  buildFixInChatPrompt,
  detectTerminalFailure,
  extractProjectScripts,
  type ProjectScriptCommand,
  type TerminalFailureHint,
} from '../lib/command-registry'
import { cn } from '../lib/utils'

export {
  buildFixInChatPrompt,
  detectTerminalFailure,
  extractProjectScripts,
  type ProjectScriptCommand,
  type TerminalFailureHint,
}

export interface ProjectScriptsBarProps {
  /** Pre-loaded scripts. When omitted, auto-detects from `qa.state()` + workspace `package.json`. */
  scripts?: readonly ProjectScriptCommand[] | undefined
  /** Optional custom async script loader override (for tests or custom worktree resolution). */
  loadScripts?: (() => Promise<ProjectScriptCommand[]>) | undefined
  /** Active working directory key; changing it triggers script re-detection. */
  cwd?: string | undefined
  /** Whether the target session terminal is ready to run commands (default: true). */
  canRun?: boolean | undefined
  /** Script id last launched in the active terminal, highlighted subtly. */
  activeScriptId?: string | null | undefined
  /** Detected failure in the active terminal; surfaces the 1-click "Fix in chat" button. */
  failureHint?: TerminalFailureHint | null | undefined
  /** Runs the chosen project script inside the active thread's PTY. */
  onRunScript(script: ProjectScriptCommand): void | Promise<void>
  /** Sends a bounded failure-fix prompt directly to the active chat session. */
  onFixInChat?: ((prompt: string) => void) | undefined
  /** Optional builder override for the fix prompt (used by TerminalDock with full scrollback tail). */
  buildFixPrompt?: (() => string) | undefined
  /** Optional handler to dismiss the current failure hint banner/button. */
  onDismissFailure?: (() => void) | undefined
  className?: string | undefined
}

/**
 * Default renderer adapter: combines main-process `qa.state()` checks
 * (`detectProjectChecks`) with workspace `package.json` (`dev` + fallbacks) and
 * lockfile inspection to produce the canonical project scripts list.
 */
export async function detectWorkspaceProjectScripts(): Promise<ProjectScriptCommand[]> {
  if (typeof window === 'undefined' || typeof window.ndDsh === 'undefined') return []
  const api = window.ndDsh
  const [qaState, packageFile, entries] = await Promise.all([
    api.qa.state().catch(() => null),
    api.workspace.read('package.json').catch(() => null),
    api.workspace.list().catch(() => []),
  ])
  return extractProjectScripts({
    qaSuites: qaState?.suites,
    packageJsonText: packageFile?.content,
    rootFileNames: entries.map((entry) => entry.name),
  })
}

export function ProjectScriptsBar({
  scripts: controlledScripts,
  loadScripts,
  cwd,
  canRun = true,
  activeScriptId,
  failureHint,
  onRunScript,
  onFixInChat,
  buildFixPrompt,
  onDismissFailure,
  className,
}: ProjectScriptsBarProps) {
  const [detectedScripts, setDetectedScripts] = useState<ProjectScriptCommand[]>([])
  const [launchingId, setLaunchingId] = useState<string | null>(null)

  useEffect(() => {
    if (controlledScripts !== undefined) return
    let alive = true
    const loader = loadScripts ?? detectWorkspaceProjectScripts
    const refresh = () => {
      void loader()
        .then((next) => {
          if (alive) setDetectedScripts(next)
        })
        .catch(() => {
          if (alive) setDetectedScripts([])
        })
    }

    refresh()

    // Stay in sync when workspace switches or QA refreshes project checks.
    const api = typeof window !== 'undefined' ? window.ndDsh : undefined
    const offQa = !loadScripts && api?.qa?.onState ? api.qa.onState(() => refresh()) : undefined
    const offWorkspace = !loadScripts && api?.workspace?.onState ? api.workspace.onState(() => refresh()) : undefined

    return () => {
      alive = false
      offQa?.()
      offWorkspace?.()
    }
  }, [controlledScripts, cwd, loadScripts])

  const scripts = controlledScripts ?? detectedScripts
  const showFixCta = Boolean(failureHint && onFixInChat)

  if (scripts.length === 0 && !showFixCta) return null

  const handleRun = async (script: ProjectScriptCommand) => {
    if (!canRun || launchingId !== null) return
    setLaunchingId(script.id)
    try {
      await onRunScript(script)
    } finally {
      setLaunchingId((current) => (current === script.id ? null : current))
    }
  }

  const handleFixInChat = () => {
    if (!onFixInChat || !failureHint) return
    const prompt = buildFixPrompt
      ? buildFixPrompt()
      : buildFixInChatPrompt({
          outputTail: failureHint.excerpt,
          ...(cwd ? { cwd } : {}),
          ...(failureHint.exitCode !== undefined ? { exitCode: failureHint.exitCode } : {}),
        })
    onFixInChat(prompt)
  }

  return (
    <div
      className={cn(
        'flex h-[28px] shrink-0 items-center gap-1.5 border-b border-border-soft bg-sidebar/65 px-2 text-[11px] backdrop-blur-xl',
        className,
      )}
      role="toolbar"
      aria-label="Project scripts"
    >
      {scripts.length > 0 ? (
        <div className="flex min-w-0 flex-1 items-center gap-1 overflow-x-auto [scrollbar-width:none]">
          <span className="shrink-0 select-none pr-0.5 text-[9.5px] font-semibold uppercase tracking-[0.07em] text-fainter">
            Scripts
          </span>
          {scripts.map((script) => {
            const isActive = activeScriptId === script.id
            const isLaunching = launchingId === script.id
            const isFailed = Boolean(failureHint && failureHint.scriptName === script.name)
            return (
              <button
                key={script.id}
                type="button"
                data-testid={`project-script-${script.name}`}
                disabled={!canRun || launchingId !== null}
                aria-label={`Run ${script.label} (${script.command})`}
                title={script.description ? `${script.command} — ${script.description}` : script.command}
                onClick={() => void handleRun(script)}
                className={cn(
                  'inline-flex h-[20px] shrink-0 items-center gap-1 rounded-[6px] border px-1.5 font-mono text-[10.5px] font-medium transition-colors focus-visible:outline-2 focus-visible:outline-primary disabled:cursor-not-allowed disabled:opacity-45',
                  isFailed
                    ? 'border-destructive/35 bg-destructive/[0.10] text-destructive hover:bg-destructive/[0.16]'
                    : isActive
                      ? 'border-primary/30 bg-primary/[0.10] text-primary hover:bg-primary/[0.16]'
                      : 'border-border-soft bg-surface-1/85 text-soft hover:border-border-strong hover:bg-accent hover:text-foreground',
                )}
              >
                <svg
                  viewBox="0 0 12 12"
                  fill="currentColor"
                  className={cn('size-2.5 shrink-0', isLaunching ? 'opacity-100' : 'opacity-75')}
                  aria-hidden="true"
                >
                  <path d="M3 2.25v7.5L9.5 6 3 2.25Z" />
                </svg>
                <span>{script.label}</span>
              </button>
            )
          })}
        </div>
      ) : (
        <div className="min-w-0 flex-1 truncate text-[10.5px] text-faint">
          {failureHint?.reason}
        </div>
      )}

      {showFixCta && failureHint ? (
        <div className="flex shrink-0 items-center gap-1">
          <button
            type="button"
            data-testid="terminal-fix-in-chat"
            onClick={handleFixInChat}
            title={`${failureHint.reason} — send terminal error output to chat`}
            className="inline-flex h-[20px] shrink-0 items-center gap-1 rounded-[6px] border border-destructive/35 bg-destructive/[0.10] px-2 text-[10.5px] font-medium text-destructive transition-colors hover:bg-destructive/[0.16] focus-visible:outline-2 focus-visible:outline-destructive"
          >
            <svg
              viewBox="0 0 16 16"
              fill="none"
              stroke="currentColor"
              strokeWidth="1.5"
              strokeLinecap="round"
              strokeLinejoin="round"
              className="size-3 shrink-0"
              aria-hidden="true"
            >
              <path d="M8 2.5 9.4 6l3.6 1.4-3.6 1.4L8 12.5 6.6 8.8 3 7.4 6.6 6 8 2.5Z" />
            </svg>
            <span>Fix in chat</span>
          </button>
          {onDismissFailure ? (
            <button
              type="button"
              onClick={onDismissFailure}
              title="Dismiss error hint"
              aria-label="Dismiss error hint"
              className="grid size-5 shrink-0 place-items-center rounded-[5px] text-xs text-faint transition-colors hover:bg-accent hover:text-foreground"
            >
              ×
            </button>
          ) : null}
        </div>
      ) : null}
    </div>
  )
}

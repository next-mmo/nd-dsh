import { useEffect, useState } from 'react'
import {
  shortWorktreeBranchLabel,
  type SessionWorktreeInfo,
  type SessionWorktreeStatus,
  type ThreadWorktreeMode,
} from '../../../shared/session-worktree'
import { CheckIcon, CloseIcon, GitIcon, ReloadIcon, SpinnerIcon, TrashIcon } from './Icons'
import { Button } from './ui/button'
import { cn } from '../lib/utils'

export interface ThreadWorktreeChipProps {
  /** Workspace isolation mode chosen before the thread's first send. */
  mode: ThreadWorktreeMode
  /** True once a local thread has started so the mode switch stays locked. */
  locked?: boolean
  /** Disable toggling/actions (for non-Git workspaces or active runs). */
  disabled?: boolean
  /** Tooltip explaining why isolation is unavailable. */
  disabledReason?: string
  /** Active worktree metadata attached to the current thread, if any. */
  worktree?: SessionWorktreeInfo | null
  /** Live ahead/behind/dirty counts for the active worktree. */
  status?: SessionWorktreeStatus | null
  /** True while create/apply/remove IPC is running. */
  busy?: boolean
  /** Optional inline error message from the last worktree operation. */
  error?: string | null
  onModeChange?(mode: ThreadWorktreeMode): void
  onApplyToBase?(): void | Promise<void>
  onRemove?(force?: boolean): void | Promise<void>
  onRefreshStatus?(): void | Promise<void>
  className?: string
}

export function ThreadWorktreeChip({
  mode,
  locked = false,
  disabled = false,
  disabledReason,
  worktree = null,
  status = null,
  busy = false,
  error = null,
  onModeChange,
  onApplyToBase,
  onRemove,
  onRefreshStatus,
  className,
}: ThreadWorktreeChipProps) {
  const [confirmRemove, setConfirmRemove] = useState(false)

  useEffect(() => {
    setConfirmRemove(false)
  }, [worktree?.sessionId])

  if (!worktree) {
    if (locked) {
      return (
        <span
          className={cn(
            'inline-flex h-6 items-center gap-1 rounded-md border border-border-soft bg-surface-1 px-2 text-[11px] text-faint',
            className,
          )}
          title="Running directly in the workspace checkout"
        >
          Local
        </span>
      )
    }

    const worktreeDisabled = disabled || busy
    const toggleTitle = worktreeDisabled
      ? (disabledReason ?? 'Git repository required for isolated thread worktrees')
      : 'Run this thread in its own isolated Git worktree branch'

    return (
      <div className={cn('inline-flex items-center gap-1.5', className)}>
        <div
          role="group"
          aria-label="Thread workspace mode"
          className="inline-flex h-6 items-center rounded-md border border-border-strong bg-inset p-0.5 text-[11px]"
        >
          <button
            type="button"
            disabled={busy}
            aria-pressed={mode === 'local'}
            onClick={() => onModeChange?.('local')}
            title="Edit directly in the active workspace checkout"
            className={cn(
              'h-5 rounded-[4px] px-2 font-medium transition-colors',
              mode === 'local'
                ? 'bg-secondary text-foreground shadow-xs'
                : 'text-faint hover:text-foreground',
            )}
          >
            Local
          </button>
          <button
            type="button"
            disabled={worktreeDisabled}
            aria-pressed={mode === 'worktree'}
            onClick={() => onModeChange?.('worktree')}
            title={toggleTitle}
            className={cn(
              'inline-flex h-5 items-center gap-1 rounded-[4px] px-2 font-medium transition-colors disabled:cursor-not-allowed disabled:opacity-45',
              mode === 'worktree'
                ? 'bg-primary/15 text-primary'
                : 'text-faint hover:text-foreground',
            )}
          >
            <GitIcon className="size-3 shrink-0" />
            <span>Worktree</span>
          </button>
        </div>
        {error ? (
          <span
            role="alert"
            className="max-w-[220px] truncate rounded border border-destructive/30 bg-destructive/10 px-1.5 py-0.5 text-[10px] text-destructive"
            title={error}
          >
            {error}
          </span>
        ) : null}
      </div>
    )
  }

  const branchShort = shortWorktreeBranchLabel(worktree.branch)
  const baseLabel = worktree.baseBranch && worktree.baseBranch !== 'HEAD' ? worktree.baseBranch : 'main'
  const ahead = status?.ahead ?? 0
  const behind = status?.behind ?? 0
  const dirtyCount = status?.dirtyCount ?? 0
  const baseDirty = status?.baseDirty === true
  const missing = status !== null && !status.exists
  const needsForceConfirm = dirtyCount > 0 || ahead > 0
  const canApply = !busy && !disabled && !missing && !baseDirty && Boolean(onApplyToBase)
  const applyTitle = missing
    ? 'Worktree folder is missing on disk'
    : baseDirty
      ? `Cannot apply: ${baseLabel} checkout has uncommitted changes`
      : `Merge ${worktree.branch} into ${baseLabel} (--no-ff)`

  return (
    <div className={cn('inline-flex flex-wrap items-center gap-1.5', className)}>
      <div
        className="inline-flex h-6 max-w-full items-center gap-1.5 rounded-md border border-primary/30 bg-primary/[0.08] px-2 text-[11px] text-foreground"
        title={`Isolated worktree: ${worktree.branch}\n${worktree.worktreePath}`}
      >
        <GitIcon className="size-3 shrink-0 text-primary" />
        <span className="max-w-[160px] truncate font-mono text-[10px] font-medium text-foreground">
          {branchShort}
        </span>

        {missing ? (
          <span className="rounded bg-destructive/15 px-1 py-px text-[9px] font-semibold text-destructive">
            missing
          </span>
        ) : (
          <span className="inline-flex items-center gap-1 font-mono text-[10px] tabular-nums">
            {ahead > 0 ? (
              <span className="text-primary" title={`${ahead} commit(s) ahead of ${baseLabel}`}>
                ↑{ahead}
              </span>
            ) : null}
            {behind > 0 ? (
              <span className="text-muted-foreground" title={`${behind} commit(s) behind ${baseLabel}`}>
                ↓{behind}
              </span>
            ) : null}
            {dirtyCount > 0 ? (
              <span
                className="rounded border border-warning/35 bg-warning/15 px-1 py-px text-[9px] font-semibold text-warning"
                title={`${dirtyCount} uncommitted change(s) in worktree`}
              >
                {dirtyCount} dirty
              </span>
            ) : ahead === 0 && status ? (
              <span className="text-[9px] text-faint">clean</span>
            ) : null}
          </span>
        )}

        {onRefreshStatus ? (
          <button
            type="button"
            disabled={busy}
            aria-label="Refresh worktree status"
            title="Refresh worktree status"
            onClick={() => void onRefreshStatus()}
            className="inline-flex size-4 items-center justify-center rounded text-faint transition-colors hover:bg-accent hover:text-foreground disabled:opacity-40"
          >
            <ReloadIcon className="size-2.5" />
          </button>
        ) : null}
      </div>

      {onApplyToBase ? (
        <Button
          variant="ghost"
          size="xs"
          disabled={!canApply}
          title={applyTitle}
          onClick={() => void onApplyToBase()}
          className="h-6 gap-1 rounded-md border border-border-strong bg-secondary px-2 text-[11px] text-soft hover:bg-accent hover:text-foreground disabled:opacity-45"
        >
          {busy ? <SpinnerIcon className="size-3" /> : <CheckIcon className="size-3 text-primary" />}
          <span>Apply to {baseLabel}</span>
        </Button>
      ) : null}

      {onRemove ? (
        confirmRemove ? (
          <div className="inline-flex items-center gap-1 rounded-md border border-destructive/35 bg-destructive/10 px-1.5 py-0.5 text-[10px]">
            <span className="text-destructive">Discard & remove?</span>
            <button
              type="button"
              disabled={busy}
              onClick={() => {
                setConfirmRemove(false)
                void onRemove(true)
              }}
              className="rounded bg-destructive px-1.5 py-0.5 font-semibold text-white hover:opacity-90 disabled:opacity-45"
            >
              Remove
            </button>
            <button
              type="button"
              disabled={busy}
              aria-label="Cancel worktree removal"
              onClick={() => setConfirmRemove(false)}
              className="inline-flex size-4 items-center justify-center rounded text-muted-foreground hover:bg-accent hover:text-foreground"
            >
              <CloseIcon className="size-2.5" />
            </button>
          </div>
        ) : (
          <Button
            variant="ghost"
            size="icon-xs"
            disabled={busy || disabled}
            aria-label={`Remove worktree ${branchShort}`}
            title={needsForceConfirm ? 'Remove worktree (will confirm before discarding changes)' : 'Remove worktree'}
            onClick={() => {
              if (needsForceConfirm) {
                setConfirmRemove(true)
              } else {
                void onRemove(false)
              }
            }}
            className="h-6 w-6 rounded-md border border-border-soft text-faint hover:border-destructive/35 hover:bg-destructive/10 hover:text-destructive disabled:opacity-45"
          >
            <TrashIcon className="size-3" />
          </Button>
        )
      ) : null}

      {error ? (
        <span
          role="alert"
          className="max-w-[260px] truncate rounded border border-destructive/30 bg-destructive/10 px-1.5 py-0.5 text-[10px] text-destructive"
          title={error}
        >
          {error}
        </span>
      ) : null}
    </div>
  )
}

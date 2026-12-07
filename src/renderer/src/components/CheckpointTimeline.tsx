import { useCallback, useEffect, useMemo, useRef, useState } from 'react'
import type { GitCheckpointRecord, GitCheckpointRestoreResult } from '../../../shared/contracts'
import { GitIcon, ReloadIcon, RotateIcon, SpinnerIcon } from './Icons'
import { Popover, PopoverContent, PopoverTrigger } from './ui/popover'
import { diffLineClass } from '../lib/diff-line-class'
import { cn } from '../lib/utils'

export interface GitCheckpointClient {
  list(sessionId?: string): Promise<GitCheckpointRecord[]>
  create?(sessionId: string, label?: string): Promise<GitCheckpointRecord>
  restore(input: {
    sessionId: string
    checkpointId: string
    createBackup?: boolean
    allowBranchMismatch?: boolean
  }): Promise<GitCheckpointRestoreResult>
  delete?(sessionId: string, checkpointId: string): Promise<boolean>
  diff?(checkpointId: string, sessionId?: string): Promise<string>
}

interface WindowGitCheckpointsApi {
  createCheckpoint?: (sessionId: string, label?: string) => Promise<GitCheckpointRecord>
  listCheckpoints?: (sessionId?: string) => Promise<GitCheckpointRecord[]>
  restoreCheckpoint?: (input: {
    sessionId: string
    checkpointId: string
    createBackup?: boolean
    allowBranchMismatch?: boolean
  }) => Promise<GitCheckpointRestoreResult>
  deleteCheckpoint?: (sessionId: string, checkpointId: string) => Promise<boolean>
  diffCheckpoint?: (checkpointId: string, sessionId?: string) => Promise<string>
}

/**
 * Resolve the preload Git checkpoint bridge when available on `window.ndDsh.git`.
 * Returns null cleanly before preload wiring or outside Electron.
 */
export function getWindowGitCheckpointClient(): GitCheckpointClient | null {
  if (typeof window === 'undefined') return null
  const git = (window as unknown as { ndDsh?: { git?: WindowGitCheckpointsApi } }).ndDsh?.git
  if (!git || typeof git.listCheckpoints !== 'function' || typeof git.restoreCheckpoint !== 'function') {
    return null
  }
  const listCheckpoints = git.listCheckpoints.bind(git)
  const restoreCheckpoint = git.restoreCheckpoint.bind(git)
  const createCheckpoint = typeof git.createCheckpoint === 'function' ? git.createCheckpoint.bind(git) : undefined
  const deleteCheckpoint = typeof git.deleteCheckpoint === 'function' ? git.deleteCheckpoint.bind(git) : undefined
  const diffCheckpoint = typeof git.diffCheckpoint === 'function' ? git.diffCheckpoint.bind(git) : undefined
  return {
    list: listCheckpoints,
    restore: restoreCheckpoint,
    ...(createCheckpoint ? { create: createCheckpoint } : {}),
    ...(deleteCheckpoint ? { delete: deleteCheckpoint } : {}),
    ...(diffCheckpoint ? { diff: diffCheckpoint } : {}),
  }
}

export function formatRelativeTime(timestampMs: number, nowMs = Date.now()): string {
  const diffMs = Math.max(0, nowMs - timestampMs)
  if (diffMs < 10_000) return 'just now'
  if (diffMs < 60_000) return `${Math.floor(diffMs / 1000)}s ago`
  if (diffMs < 3_600_000) return `${Math.floor(diffMs / 60_000)}m ago`
  if (diffMs < 86_400_000) return `${Math.floor(diffMs / 3_600_000)}h ago`
  return `${Math.floor(diffMs / 86_400_000)}d ago`
}

export interface PatchSummary {
  files: number
  adds: number
  dels: number
}

export function summarizePatch(patch: string): PatchSummary {
  let files = 0
  let adds = 0
  let dels = 0
  for (const line of patch.split('\n')) {
    if (line.startsWith('diff --git ')) {
      files += 1
      continue
    }
    if (line.startsWith('+++') || line.startsWith('---')) continue
    if (line.startsWith('+')) adds += 1
    else if (line.startsWith('-')) dels += 1
  }
  return { files, adds, dels }
}

export interface CheckpointTimelineProps {
  sessionId: string | null | undefined
  /** Optional pre-loaded checkpoints; refreshes automatically when opened. */
  checkpoints?: GitCheckpointRecord[] | undefined
  /** Optional checkpoint client override; defaults to `window.ndDsh.git` checkpoint APIs. */
  client?: GitCheckpointClient | undefined
  /** Optional active Git branch name to flag branch-mismatch checkpoints up front. */
  currentBranch?: string | null | undefined
  open?: boolean | undefined
  onOpenChange?: ((open: boolean) => void) | undefined
  onRestored?: ((result: GitCheckpointRestoreResult) => void) | undefined
  onError(message: string): void
  compact?: boolean | undefined
}

interface BackupUndoState {
  backup: GitCheckpointRecord
  restoredLabel: string
}

/**
 * Turn checkpoint popover listing hidden-ref Git snapshots for the active
 * thread, with 1-click Rewind (with automatic backup), 1-click Undo rewind,
 * optional diff preview, and fail-closed branch-mismatch visibility.
 */
export function CheckpointTimeline({
  sessionId,
  checkpoints: initialCheckpoints,
  client: clientProp,
  currentBranch,
  open,
  onOpenChange,
  onRestored,
  onError,
  compact = false,
}: CheckpointTimelineProps) {
  const [internalOpen, setInternalOpen] = useState(false)
  const [items, setItems] = useState<GitCheckpointRecord[]>(initialCheckpoints ?? [])
  const [loading, setLoading] = useState(false)
  const [restoringId, setRestoringId] = useState<string | null>(null)
  const [undoingBackup, setUndoingBackup] = useState(false)
  const [backupState, setBackupState] = useState<BackupUndoState | null>(null)
  const [localError, setLocalError] = useState<string | null>(null)
  const [expandedDiffId, setExpandedDiffId] = useState<string | null>(null)
  const [diffById, setDiffById] = useState<Record<string, string>>({})
  const [diffLoadingId, setDiffLoadingId] = useState<string | null>(null)
  const listReqIdRef = useRef(0)
  const diffReqIdRef = useRef(0)
  const activeSessionIdRef = useRef(sessionId)
  activeSessionIdRef.current = sessionId

  const client = useMemo(
    () => clientProp ?? getWindowGitCheckpointClient(),
    [clientProp],
  )
  const isOpen = open ?? internalOpen
  const setOpen = useCallback((next: boolean) => {
    if (open === undefined) setInternalOpen(next)
    onOpenChange?.(next)
  }, [open, onOpenChange])

  useEffect(() => {
    if (initialCheckpoints) {
      setItems(
        sessionId
          ? initialCheckpoints.filter((record) => record.sessionId === sessionId)
          : initialCheckpoints,
      )
    }
  }, [initialCheckpoints, sessionId])

  const hasInitialCheckpoints = initialCheckpoints !== undefined
  useEffect(() => {
    listReqIdRef.current += 1
    diffReqIdRef.current += 1
    if (!hasInitialCheckpoints) setItems([])
    setLoading(false)
    setBackupState(null)
    setLocalError(null)
    setExpandedDiffId(null)
    setDiffById({})
    setDiffLoadingId(null)
    return () => {
      listReqIdRef.current += 1
      diffReqIdRef.current += 1
    }
  }, [sessionId, hasInitialCheckpoints])

  const loadCheckpoints = useCallback(async () => {
    const reqId = ++listReqIdRef.current
    if (!sessionId || !client) {
      setItems([])
      setLoading(false)
      return
    }
    setLoading(true)
    setLocalError(null)
    try {
      const records = await client.list(sessionId)
      if (listReqIdRef.current !== reqId) return
      setItems(records)
    } catch (cause) {
      if (listReqIdRef.current !== reqId) return
      const message = cause instanceof Error ? cause.message : String(cause)
      setLocalError(message)
      onError(message)
    } finally {
      if (listReqIdRef.current === reqId) setLoading(false)
    }
  }, [sessionId, client, onError])

  useEffect(() => {
    if (isOpen) void loadCheckpoints()
  }, [isOpen, loadCheckpoints])

  const handleRewind = async (record: GitCheckpointRecord): Promise<void> => {
    if (!client) return
    const targetSessionId = record.sessionId
    setRestoringId(record.id)
    setLocalError(null)
    try {
      const result = await client.restore({
        sessionId: targetSessionId,
        checkpointId: record.id,
        createBackup: true,
      })
      onRestored?.(result)
      if (activeSessionIdRef.current !== targetSessionId) return
      if (result.backup) {
        setBackupState({ backup: result.backup, restoredLabel: record.label })
      } else {
        setBackupState(null)
      }
      setDiffById({})
      await loadCheckpoints()
    } catch (cause) {
      const message = cause instanceof Error ? cause.message : String(cause)
      if (activeSessionIdRef.current === targetSessionId) setLocalError(message)
      onError(message)
    } finally {
      setRestoringId((current) => (current === record.id ? null : current))
    }
  }

  const handleUndoRewind = async (): Promise<void> => {
    if (!client || !backupState) return
    const targetSessionId = backupState.backup.sessionId
    setUndoingBackup(true)
    setLocalError(null)
    try {
      const result = await client.restore({
        sessionId: targetSessionId,
        checkpointId: backupState.backup.id,
        createBackup: false,
      })
      onRestored?.(result)
      if (activeSessionIdRef.current !== targetSessionId) return
      setBackupState(null)
      setDiffById({})
      await loadCheckpoints()
    } catch (cause) {
      const message = cause instanceof Error ? cause.message : String(cause)
      if (activeSessionIdRef.current === targetSessionId) setLocalError(message)
      onError(message)
    } finally {
      setUndoingBackup(false)
    }
  }

  const handleToggleDiff = async (record: GitCheckpointRecord): Promise<void> => {
    if (!client?.diff) return
    if (expandedDiffId === record.id) {
      diffReqIdRef.current += 1
      setExpandedDiffId(null)
      setDiffLoadingId(null)
      return
    }
    setExpandedDiffId(record.id)
    if (diffById[record.id] !== undefined) return
    const reqId = ++diffReqIdRef.current
    setDiffLoadingId(record.id)
    try {
      const patch = await client.diff(record.id, record.sessionId)
      if (diffReqIdRef.current !== reqId) return
      setDiffById((current) => ({ ...current, [record.id]: patch }))
    } catch (cause) {
      if (diffReqIdRef.current !== reqId) return
      const message = cause instanceof Error ? cause.message : String(cause)
      setLocalError(message)
      onError(message)
    } finally {
      if (diffReqIdRef.current === reqId) {
        setDiffLoadingId((current) => (current === record.id ? null : current))
      }
    }
  }

  const busy = restoringId !== null || undoingBackup
  const count = items.length

  return (
    <Popover open={isOpen} onOpenChange={setOpen}>
      <PopoverTrigger asChild>
        <button
          type="button"
          aria-label={count > 0 ? `Turn checkpoints (${count})` : 'Turn checkpoints'}
          title="View turn checkpoints and rewind safely"
          className={cn(
            'flex shrink-0 cursor-pointer items-center gap-1 rounded-md border border-border-strong font-medium text-muted-foreground transition-colors hover:bg-accent hover:text-foreground focus-visible:outline-2 focus-visible:outline-primary',
            compact
              ? 'px-1.5 py-0.5 text-[9px] [&_svg]:size-[9px]'
              : 'h-6 rounded-full px-2 text-[10px] [&_svg]:size-3',
          )}
        >
          <RotateIcon />
          <span>Checkpoints</span>
          {count > 0 ? (
            <span className="rounded bg-foreground/10 px-1 font-mono text-[9px] tabular-nums text-foreground">
              {count}
            </span>
          ) : null}
        </button>
      </PopoverTrigger>
      <PopoverContent
        side="top"
        align="end"
        sideOffset={8}
        collisionPadding={12}
        aria-label="Turn checkpoints"
        className="z-[130] max-h-[min(480px,var(--radix-popover-content-available-height))] w-[390px] max-w-[calc(100vw-24px)] overflow-y-auto rounded-2xl border border-border-strong bg-surface-1 p-3 text-[11px] text-soft shadow-[0_12px_40px_rgba(0,0,0,0.35)]"
      >
        <div className="flex items-center justify-between gap-2 border-b border-border-soft pb-2">
          <div className="min-w-0">
            <h2 className="m-0 text-[12px] font-semibold text-foreground">Turn checkpoints</h2>
            <p className="m-0 text-[10px] text-muted-foreground">
              Rewind creates a backup snapshot first so you can undo.
            </p>
          </div>
          <button
            type="button"
            disabled={loading || !client || !sessionId}
            onClick={() => void loadCheckpoints()}
            title="Refresh checkpoints"
            aria-label="Refresh checkpoints"
            className="grid size-6 shrink-0 cursor-pointer place-items-center rounded-md border border-border-soft text-muted-foreground transition-colors hover:bg-accent hover:text-foreground disabled:cursor-default disabled:opacity-50 [&_svg]:size-3"
          >
            {loading ? <SpinnerIcon /> : <ReloadIcon />}
          </button>
        </div>

        {backupState ? (
          <div className="mt-2.5 flex items-center justify-between gap-2 rounded-lg border border-primary/30 bg-primary/10 px-2.5 py-2 text-[10px] text-foreground">
            <div className="min-w-0">
              <div className="truncate font-medium">Rewound to “{backupState.restoredLabel}”</div>
              <div className="text-[9px] text-muted-foreground">Previous state saved as a backup checkpoint.</div>
            </div>
            <button
              type="button"
              disabled={busy}
              onClick={() => void handleUndoRewind()}
              className="shrink-0 cursor-pointer rounded-md border border-primary/40 bg-surface-1 px-2 py-1 text-[10px] font-semibold text-primary transition-colors hover:bg-accent disabled:cursor-default disabled:opacity-50"
            >
              {undoingBackup ? 'Undoing…' : 'Undo rewind'}
            </button>
          </div>
        ) : null}

        {localError ? (
          <div
            role="alert"
            className="mt-2.5 rounded-lg border border-destructive/30 bg-destructive/10 px-2.5 py-2 text-[10px]/[1.45] text-destructive"
          >
            {localError}
          </div>
        ) : null}

        <div className="mt-2.5 flex flex-col gap-1.5">
          {!client ? (
            <p className="m-0 py-3 text-center text-[10px] text-muted-foreground">
              Turn checkpoints require an active Git repository bridge.
            </p>
          ) : !sessionId ? (
            <p className="m-0 py-3 text-center text-[10px] text-muted-foreground">
              Start a thread turn to record checkpoints.
            </p>
          ) : loading && items.length === 0 ? (
            <div className="flex items-center justify-center gap-2 py-4 text-[10px] text-muted-foreground [&_svg]:size-3.5">
              <SpinnerIcon />
              <span>Loading checkpoints…</span>
            </div>
          ) : items.length === 0 ? (
            <p className="m-0 py-3 text-center text-[10px] text-muted-foreground">
              No checkpoints recorded yet for this thread. Writable turns capture one automatically.
            </p>
          ) : (
            items.map((record) => {
              const branchMismatch = Boolean(
                currentBranch && record.branch && currentBranch !== record.branch,
              )
              const patch = diffById[record.id]
              const patchSummary = patch !== undefined ? summarizePatch(patch) : null
              const isExpanded = expandedDiffId === record.id
              const isRestoring = restoringId === record.id
              const skippedCount = record.skippedLargeFiles.length + record.skippedLargeDirs.length
              return (
                <div
                  key={record.id}
                  className="rounded-lg border border-border-soft bg-surface-0/70 p-2 transition-colors"
                >
                  <div className="flex items-start justify-between gap-2">
                    <div className="min-w-0 flex-1">
                      <div className="truncate font-medium text-foreground" title={record.label}>
                        {record.label}
                      </div>
                      <div className="mt-0.5 flex flex-wrap items-center gap-x-2 gap-y-0.5 text-[9px] text-muted-foreground">
                        <span title={new Date(record.timestampMs).toLocaleString()}>
                          {formatRelativeTime(record.timestampMs)}
                        </span>
                        <span
                          className={cn(
                            'inline-flex items-center gap-0.5 rounded px-1 py-px font-mono [&_svg]:size-2.5',
                            branchMismatch
                              ? 'bg-destructive/10 text-destructive'
                              : 'bg-foreground/5 text-soft',
                          )}
                          title={
                            branchMismatch
                              ? `Recorded on branch '${record.branch}', currently on '${currentBranch ?? ''}'`
                              : `Branch: ${record.branch}`
                          }
                        >
                          <GitIcon />
                          {record.branch}
                        </span>
                        {record.preexistingUntracked.length > 0 ? (
                          <span>
                            {record.preexistingUntracked.length} untracked
                          </span>
                        ) : null}
                        {skippedCount > 0 ? (
                          <span title="Large files/directories excluded from snapshot">
                            {skippedCount} skipped
                          </span>
                        ) : null}
                        {patchSummary ? (
                          patchSummary.files > 0 ? (
                            <span className="font-mono">
                              {patchSummary.files} file{patchSummary.files === 1 ? '' : 's'}{' '}
                              <span className="text-primary">+{patchSummary.adds}</span>{' '}
                              <span className="text-destructive">-{patchSummary.dels}</span>
                            </span>
                          ) : (
                            <span>Matches worktree</span>
                          )
                        ) : (
                          <span className="font-mono text-faint">{record.headSha.slice(0, 7)}</span>
                        )}
                      </div>
                    </div>
                    <div className="flex shrink-0 items-center gap-1">
                      {client.diff ? (
                        <button
                          type="button"
                          disabled={busy}
                          onClick={() => void handleToggleDiff(record)}
                          className={cn(
                            'cursor-pointer rounded-md border px-1.5 py-0.5 text-[9px] font-medium transition-colors disabled:cursor-default disabled:opacity-50',
                            isExpanded
                              ? 'border-primary/40 bg-primary/10 text-primary'
                              : 'border-border-strong text-muted-foreground hover:bg-accent hover:text-foreground',
                          )}
                        >
                          {isExpanded ? 'Hide diff' : 'Diff'}
                        </button>
                      ) : null}
                      <button
                        type="button"
                        disabled={busy}
                        onClick={() => void handleRewind(record)}
                        title={
                          branchMismatch
                            ? `Switch back to '${record.branch}' before rewinding to this checkpoint`
                            : `Rewind worktree to "${record.label}" (saves backup first)`
                        }
                        className={cn(
                          'cursor-pointer rounded-md border px-1.5 py-0.5 text-[9px] font-semibold transition-colors disabled:cursor-default disabled:opacity-50',
                          branchMismatch
                            ? 'border-destructive/40 bg-destructive/10 text-destructive hover:bg-destructive/20'
                            : 'border-primary/40 bg-primary/10 text-primary hover:bg-primary/20',
                        )}
                      >
                        {isRestoring ? 'Rewinding…' : 'Rewind'}
                      </button>
                    </div>
                  </div>
                  {isExpanded ? (
                    <div className="mt-2 border-t border-border-soft pt-1.5">
                      {diffLoadingId === record.id && patch === undefined ? (
                        <div className="text-[9px] text-faint">Loading checkpoint diff…</div>
                      ) : !patch || patch.trim() === '' ? (
                        <div className="text-[9px] text-faint">No tracked differences against current worktree.</div>
                      ) : (
                        <pre className="code-editor m-0 max-h-[180px] overflow-auto rounded bg-surface-0 px-2 py-1 font-mono text-[9px]/[1.5] text-soft whitespace-pre">
                          {patch.split('\n').map((line, index) => (
                            <span key={index} className={cn('block', diffLineClass(line))}>{`${line}\n`}</span>
                          ))}
                        </pre>
                      )}
                    </div>
                  ) : null}
                </div>
              )
            })
          )}
        </div>
      </PopoverContent>
    </Popover>
  )
}

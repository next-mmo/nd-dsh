import { useCallback, useEffect, useMemo, useState } from 'react'
import type { GitFileChange, GitStatusSnapshot } from '../../../shared/contracts'
import type { DiffRiskLevel } from '../../../shared/diff-risk'
import {
  ArrowLeftIcon,
  ArrowRightIcon,
  CheckIcon,
  CloseIcon,
  GitIcon,
  ReloadIcon,
  ShieldIcon,
} from './Icons'
import { DiffPatchRenderer, type NewInlineDiffCommentInput } from './DiffView'
import { ScmStatusChip, type ScmStatusKind } from './scm-status-chip'
import { Button } from './ui/button'
import {
  assessReviewFilesRisk,
  formatReviewCommentsPrompt,
  parseUnifiedDiff,
  type DiffViewMode,
  type InlineDiffComment,
  type ParsedUnifiedDiff,
} from '../lib/diff-hunks'
import { cn } from '../lib/utils'

export interface ReviewCockpitProps {
  /** Optional Git snapshot; if omitted, ReviewCockpit fetches and subscribes via `window.ndDsh.git`. */
  gitState?: GitStatusSnapshot | null
  /** Optional file path to focus initially when opening the cockpit. */
  initialPath?: string | null
  /** Called with the structured prompt containing all inline review comments. */
  onSendComments(formattedPrompt: string): void | Promise<void>
  /** Optional action to open the 1-click Ship / PR dialog. */
  onOpenShip?: () => void
  /** Called when closing the Review Cockpit. */
  onClose(): void
  /** Optional error callback. */
  onError?: (message: string) => void
}

interface ReviewFileItem {
  key: string
  path: string
  staged: boolean
  statusKind: ScmStatusKind
  statusLabel: string
  group: 'conflicts' | 'staged' | 'unstaged' | 'untracked'
}

interface LoadedPatchState {
  patch: string
  parsed: ParsedUnifiedDiff
  loading: boolean
}

function statusMetaFor(change: GitFileChange, group: ReviewFileItem['group']): { kind: ScmStatusKind; label: string } {
  if (group === 'conflicts') return { kind: 'conflict', label: '!' }
  if (group === 'untracked') return { kind: 'added', label: 'U' }
  const code = (group === 'staged' ? change.x : change.y).trim().toUpperCase()
  if (code === 'A') return { kind: 'added', label: 'A' }
  if (code === 'D') return { kind: 'deleted', label: 'D' }
  if (code === 'R' || code === 'C') return { kind: 'renamed', label: 'R' }
  return { kind: 'modified', label: 'M' }
}

function buildReviewFiles(snapshot: GitStatusSnapshot | null): ReviewFileItem[] {
  if (!snapshot) return []
  const items: ReviewFileItem[] = []
  const seen = new Set<string>()
  const addGroup = (changes: readonly GitFileChange[], group: ReviewFileItem['group'], staged: boolean): void => {
    for (const change of changes) {
      const key = `${staged ? 'staged' : 'working'}:${change.path}`
      if (seen.has(key)) continue
      seen.add(key)
      const meta = statusMetaFor(change, group)
      items.push({
        key,
        path: change.path,
        staged,
        statusKind: meta.kind,
        statusLabel: meta.label,
        group,
      })
    }
  }
  addGroup(snapshot.conflicts, 'conflicts', false)
  addGroup(snapshot.staged, 'staged', true)
  addGroup(snapshot.unstaged, 'unstaged', false)
  addGroup(snapshot.untracked, 'untracked', false)
  return items
}

function splitFilePath(path: string): { fileName: string; directory: string } {
  const normalized = path.replace(/\\/g, '/')
  const lastSlash = normalized.lastIndexOf('/')
  if (lastSlash === -1) return { fileName: normalized, directory: '' }
  return {
    fileName: normalized.slice(lastSlash + 1),
    directory: normalized.slice(0, lastSlash),
  }
}

function riskBadgeClasses(level: DiffRiskLevel): string {
  if (level === 'low') return 'border-primary/35 bg-primary/10 text-primary'
  if (level === 'medium') return 'border-warning/35 bg-warning/10 text-warning'
  return 'border-destructive/40 bg-destructive/15 text-destructive'
}

function riskLevelLabel(level: DiffRiskLevel): string {
  if (level === 'low') return 'Low'
  if (level === 'medium') return 'Medium'
  return 'High'
}

/**
 * Multi-file Review Cockpit: file sidebar with reviewed checkboxes & +/- stats,
 * live deterministic Risk Gate badge (`assessDiffRisk`), Unified/Split diff
 * view, clickable inline line-range comments, and 1-click batch send to agent.
 */
export function ReviewCockpit({
  gitState: externalGitState,
  initialPath,
  onSendComments,
  onOpenShip,
  onClose,
  onError,
}: ReviewCockpitProps) {
  const [internalGitState, setInternalGitState] = useState<GitStatusSnapshot | null>(null)
  const snapshot = externalGitState !== undefined ? externalGitState : internalGitState
  const [mode, setMode] = useState<DiffViewMode>('unified')
  const [selectedKey, setSelectedKey] = useState<string | null>(null)
  const [patches, setPatches] = useState<Record<string, LoadedPatchState>>({})
  const [reviewedKeys, setReviewedKeys] = useState<Set<string>>(() => new Set())
  const [comments, setComments] = useState<InlineDiffComment[]>([])
  const [riskDetailsOpen, setRiskDetailsOpen] = useState(false)
  const [sending, setSending] = useState(false)
  const [refreshNonce, setRefreshNonce] = useState(0)

  const reportError = useCallback((cause: unknown): void => {
    const message = cause instanceof Error ? cause.message : String(cause)
    onError?.(message)
  }, [onError])

  useEffect(() => {
    if (externalGitState !== undefined) return
    let mounted = true
    const off = window.ndDsh.git.onState((next) => {
      if (mounted) setInternalGitState(next)
    })
    void window.ndDsh.git.refresh()
      .then((next) => { if (mounted) setInternalGitState(next) })
      .catch(reportError)
    return () => {
      mounted = false
      off()
    }
  }, [externalGitState, reportError])

  const files = useMemo(() => buildReviewFiles(snapshot), [snapshot])

  useEffect(() => {
    if (files.length === 0) {
      setSelectedKey(null)
      return
    }
    setSelectedKey((current) => {
      if (current && files.some((item) => item.key === current)) return current
      if (initialPath) {
        const matched = files.find((item) => item.path === initialPath)
        if (matched) return matched.key
      }
      return files[0]?.key ?? null
    })
  }, [files, initialPath])

  useEffect(() => {
    let cancelled = false
    const activeKeys = new Set(files.map((item) => item.key))
    setPatches((current) => {
      const next: Record<string, LoadedPatchState> = {}
      for (const key of Object.keys(current)) {
        if (activeKeys.has(key)) next[key] = current[key]!
      }
      return next
    })

    const loadAll = async (): Promise<void> => {
      for (const file of files) {
        if (cancelled) return
        setPatches((current) => ({
          ...current,
          [file.key]: current[file.key]
            ? { ...current[file.key]!, loading: true }
            : { patch: '', parsed: parseUnifiedDiff(''), loading: true },
        }))
        try {
          const patch = await window.ndDsh.git.diff(file.path, file.staged)
          if (cancelled) return
          setPatches((current) => ({
            ...current,
            [file.key]: {
              patch,
              parsed: parseUnifiedDiff(patch),
              loading: false,
            },
          }))
        } catch (cause) {
          if (cancelled) return
          reportError(cause)
          setPatches((current) => ({
            ...current,
            [file.key]: {
              patch: '',
              parsed: parseUnifiedDiff(''),
              loading: false,
            },
          }))
        }
      }
    }

    void loadAll()
    return () => {
      cancelled = true
    }
  }, [files, refreshNonce, reportError])

  const selectedIndex = useMemo(
    () => files.findIndex((item) => item.key === selectedKey),
    [files, selectedKey],
  )
  const selectedFile = selectedIndex >= 0 ? (files[selectedIndex] ?? null) : null
  const selectedPatch = selectedFile ? patches[selectedFile.key] : undefined

  const riskAssessment = useMemo(() => {
    const inputs = files.map((file) => {
      const loaded = patches[file.key]
      if (!loaded || loaded.loading) return { path: file.path }
      return {
        path: file.path,
        additions: loaded.parsed.additions,
        deletions: loaded.parsed.deletions,
        binary: loaded.parsed.binary,
      }
    })
    return assessReviewFilesRisk(inputs, { exact: Boolean(snapshot?.repoRoot) })
  }, [files, patches, snapshot?.repoRoot])

  const commentCountsByPath = useMemo(() => {
    const counts = new Map<string, number>()
    for (const comment of comments) {
      counts.set(comment.path, (counts.get(comment.path) ?? 0) + 1)
    }
    return counts
  }, [comments])

  const reviewedCount = useMemo(
    () => files.filter((file) => reviewedKeys.has(file.key)).length,
    [files, reviewedKeys],
  )

  const handleToggleReviewed = (key: string): void => {
    setReviewedKeys((current) => {
      const next = new Set(current)
      if (next.has(key)) next.delete(key)
      else next.add(key)
      return next
    })
  }

  const handleAddComment = (input: NewInlineDiffCommentInput): void => {
    const next: InlineDiffComment = {
      id: typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function'
        ? crypto.randomUUID()
        : `comment-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`,
      path: input.path,
      side: input.side,
      startLine: input.startLine,
      endLine: input.endLine,
      snippet: input.snippet,
      body: input.body,
      createdAt: Date.now(),
    }
    setComments((current) => [...current, next])
  }

  const handleDeleteComment = (commentId: string): void => {
    setComments((current) => current.filter((item) => item.id !== commentId))
  }

  const handleRefresh = (): void => {
    if (externalGitState === undefined) {
      void window.ndDsh.git.refresh()
        .then((next) => setInternalGitState(next))
        .catch(reportError)
    }
    setRefreshNonce((n) => n + 1)
  }

  const handleSendAllComments = async (): Promise<void> => {
    const prompt = formatReviewCommentsPrompt(comments)
    if (!prompt || sending) return
    setSending(true)
    try {
      await onSendComments(prompt)
      setComments([])
    } catch (cause) {
      reportError(cause)
    } finally {
      setSending(false)
    }
  }

  const navigateFile = (delta: -1 | 1): void => {
    if (files.length === 0) return
    const currentIdx = selectedIndex >= 0 ? selectedIndex : 0
    const nextIdx = (currentIdx + delta + files.length) % files.length
    const target = files[nextIdx]
    if (target) setSelectedKey(target.key)
  }

  return (
    <div
      role="region"
      aria-label="Review Cockpit"
      className="code-editor flex h-full w-full min-h-0 flex-col overflow-hidden bg-surface-0 text-foreground"
    >
      {/* Header */}
      <header className="flex shrink-0 flex-wrap items-center gap-2 border-b border-border-soft bg-sidebar px-3 py-2">
        <div className="flex min-w-0 items-center gap-2">
          <GitIcon className="size-3.5 shrink-0 text-primary" />
          <strong className="text-xs font-semibold text-foreground">Review Cockpit</strong>
          {snapshot?.branch ? (
            <span className="truncate rounded border border-border-soft bg-surface-1 px-1.5 py-0.5 font-mono text-[10px] text-soft">
              {snapshot.branch}
            </span>
          ) : null}
          <span className="font-mono text-[10px] text-faint tabular-nums">
            {files.length} {files.length === 1 ? 'file' : 'files'}
          </span>
        </div>

        {/* Live deterministic Risk Gate badge */}
        {files.length > 0 ? (
          <button
            type="button"
            aria-expanded={riskDetailsOpen}
            title="Inspect deterministic diff risk safeguards"
            onClick={() => setRiskDetailsOpen((open) => !open)}
            className={cn(
              'inline-flex items-center gap-1.5 rounded-full border px-2 py-0.5 text-[10.5px] font-semibold transition-colors',
              riskBadgeClasses(riskAssessment.level),
            )}
          >
            <ShieldIcon className="size-3 shrink-0" />
            <span>{`Risk: ${riskLevelLabel(riskAssessment.level)} (${riskAssessment.score}/10)`}</span>
          </button>
        ) : null}

        <div className="ml-auto flex items-center gap-1.5">
          {/* Unified vs Split toggle */}
          <div className="inline-flex items-center rounded-md border border-border-soft bg-surface-1 p-0.5 text-[10.5px]">
            <button
              type="button"
              aria-pressed={mode === 'unified'}
              className={cn(
                'rounded px-2 py-0.5 font-medium transition-colors',
                mode === 'unified'
                  ? 'bg-accent text-foreground'
                  : 'text-faint hover:text-foreground',
              )}
              onClick={() => setMode('unified')}
            >
              Unified
            </button>
            <button
              type="button"
              aria-pressed={mode === 'split'}
              className={cn(
                'rounded px-2 py-0.5 font-medium transition-colors',
                mode === 'split'
                  ? 'bg-accent text-foreground'
                  : 'text-faint hover:text-foreground',
              )}
              onClick={() => setMode('split')}
            >
              Split
            </button>
          </div>

          {onOpenShip ? (
            <Button type="button" variant="secondary" size="xs" onClick={onOpenShip}>
              Ship / PR
            </Button>
          ) : null}

          <Button
            type="button"
            variant="ghost"
            size="icon-xs"
            title="Refresh diffs"
            aria-label="Refresh diffs"
            onClick={handleRefresh}
          >
            <ReloadIcon className="size-3" />
          </Button>
          <Button
            type="button"
            variant="ghost"
            size="icon-xs"
            title="Close Review Cockpit"
            aria-label="Close Review Cockpit"
            onClick={onClose}
          >
            <CloseIcon className="size-3" />
          </Button>
        </div>
      </header>

      {/* Expandable risk safeguard details */}
      {riskDetailsOpen && files.length > 0 ? (
        <div className="shrink-0 border-b border-border-soft bg-surface-1 px-3 py-2 text-[11px]">
          <div className="mb-1 flex items-center justify-between gap-2">
            <strong className="font-semibold text-foreground">{riskAssessment.reason}</strong>
            {riskAssessment.changedLines !== null ? (
              <span className="font-mono text-[10px] text-faint tabular-nums">
                {riskAssessment.changedLines} changed lines
              </span>
            ) : null}
          </div>
          {riskAssessment.safeguards.length > 0 ? (
            <ul className="m-0 list-disc space-y-0.5 pl-4 text-[10.5px] text-muted-foreground">
              {riskAssessment.safeguards.map((safeguard, index) => (
                <li key={index}>{safeguard}</li>
              ))}
            </ul>
          ) : (
            <p className="m-0 text-[10.5px] text-faint">All deterministic risk checks passed within the low-risk floor.</p>
          )}
        </div>
      ) : null}

      {/* Main split body: file sidebar + diff pane */}
      {files.length === 0 ? (
        <div className="flex min-h-0 flex-1 flex-col items-center justify-center gap-2 p-6 text-center">
          <CheckIcon className="size-6 text-primary" />
          <strong className="text-xs font-semibold text-foreground">Working tree is clean</strong>
          <p className="m-0 max-w-xs text-[11px] text-faint">
            No staged, unstaged, or untracked changes to review in this repository.
          </p>
        </div>
      ) : (
        <div className="grid min-h-0 flex-1 grid-cols-[240px_minmax(0,1fr)] overflow-hidden">
          {/* File list sidebar */}
          <aside className="flex min-h-0 flex-col border-r border-border-soft bg-sidebar/70">
            <div className="flex shrink-0 items-center justify-between border-b border-border-soft px-2.5 py-1.5 text-[10px] text-faint">
              <span className="font-semibold uppercase tracking-[0.04em]">Changed files</span>
              <span className="font-mono tabular-nums">{`${reviewedCount}/${files.length} reviewed`}</span>
            </div>
            <ul className="m-0 min-h-0 flex-1 list-none overflow-y-auto p-1">
              {files.map((file) => {
                const isSelected = file.key === selectedKey
                const isReviewed = reviewedKeys.has(file.key)
                const loaded = patches[file.key]
                const fileCommentCount = commentCountsByPath.get(file.path) ?? 0
                const { fileName, directory } = splitFilePath(file.path)
                return (
                  <li key={file.key} className="mb-0.5 last:mb-0">
                    <div
                      className={cn(
                        'flex items-center gap-1.5 rounded-md border px-1.5 py-1 transition-colors',
                        isSelected
                          ? 'border-border-strong bg-accent text-foreground'
                          : 'border-transparent text-soft hover:bg-accent/55 hover:text-foreground',
                      )}
                    >
                      <input
                        type="checkbox"
                        checked={isReviewed}
                        aria-label={`Mark ${file.path} as reviewed`}
                        onChange={() => handleToggleReviewed(file.key)}
                        className="size-3.5 shrink-0 cursor-pointer accent-primary"
                      />
                      <button
                        type="button"
                        onClick={() => setSelectedKey(file.key)}
                        className="flex min-w-0 flex-1 items-center gap-1.5 text-left"
                        title={file.path}
                      >
                        <ScmStatusChip kind={file.statusKind} label={file.statusLabel} />
                        <span className="min-w-0 flex-1">
                          <span className={cn('block truncate text-[11px] font-medium', isReviewed && 'line-through opacity-65')}>
                            {fileName}
                          </span>
                          {directory ? (
                            <span className="block truncate text-[9.5px] text-faint">{directory}</span>
                          ) : null}
                        </span>
                        <span className="flex shrink-0 flex-col items-end gap-0.5 font-mono text-[9.5px] tabular-nums">
                          {loaded && !loaded.loading ? (
                            loaded.parsed.binary ? (
                              <span className="text-faint">bin</span>
                            ) : (
                              <span>
                                <span className="text-primary">{`+${loaded.parsed.additions}`}</span>
                                <span className="ml-1 text-destructive">{`-${loaded.parsed.deletions}`}</span>
                              </span>
                            )
                          ) : (
                            <span className="text-fainter">…</span>
                          )}
                          <span className="flex items-center gap-1">
                            {file.staged ? (
                              <span className="rounded bg-primary/10 px-1 text-[8.5px] text-primary">staged</span>
                            ) : null}
                            {fileCommentCount > 0 ? (
                              <span className="rounded bg-info/15 px-1 text-[8.5px] font-semibold text-info">
                                {fileCommentCount}
                              </span>
                            ) : null}
                          </span>
                        </span>
                      </button>
                    </div>
                  </li>
                )
              })}
            </ul>
          </aside>

          {/* Active file diff pane */}
          <section className="flex min-h-0 min-w-0 flex-col overflow-hidden bg-surface-0">
            {selectedFile ? (
              <>
                <div className="flex shrink-0 items-center justify-between gap-2 border-b border-border-soft bg-sidebar/40 px-3 py-1.5 text-[11px]">
                  <div className="flex min-w-0 items-center gap-2">
                    <ScmStatusChip kind={selectedFile.statusKind} label={selectedFile.statusLabel} />
                    <span className="truncate font-mono text-soft" title={selectedFile.path}>
                      {selectedFile.path}
                    </span>
                    {selectedFile.staged ? (
                      <span className="shrink-0 rounded bg-primary/10 px-1.5 py-0.5 text-[9.5px] font-medium text-primary">
                        Staged
                      </span>
                    ) : null}
                  </div>
                  <div className="flex shrink-0 items-center gap-1.5">
                    <label className="flex cursor-pointer items-center gap-1.5 text-[10.5px] text-muted-foreground select-none">
                      <input
                        type="checkbox"
                        checked={reviewedKeys.has(selectedFile.key)}
                        onChange={() => handleToggleReviewed(selectedFile.key)}
                        className="size-3.5 accent-primary"
                      />
                      Reviewed
                    </label>
                  </div>
                </div>
                <div className="min-h-0 flex-1 overflow-auto">
                  {!selectedPatch || selectedPatch.loading ? (
                    <div className="grid h-full min-h-[120px] place-items-center">
                      <div className="size-6 animate-spin rounded-full border border-border-strong border-t-primary" />
                    </div>
                  ) : (
                    <DiffPatchRenderer
                      relativePath={selectedFile.path}
                      patch={selectedPatch.patch}
                      mode={mode}
                      comments={comments}
                      onAddComment={handleAddComment}
                      onDeleteComment={handleDeleteComment}
                    />
                  )}
                </div>
              </>
            ) : null}
          </section>
        </div>
      )}

      {/* Footer action bar */}
      <footer className="flex shrink-0 items-center justify-between gap-2 border-t border-border-soft bg-sidebar px-3 py-2">
        <div className="flex items-center gap-1.5">
          {files.length > 1 ? (
            <>
              <Button
                type="button"
                variant="ghost"
                size="xs"
                onClick={() => navigateFile(-1)}
                aria-label="Previous file"
              >
                <ArrowLeftIcon className="size-3" />
                Prev
              </Button>
              <Button
                type="button"
                variant="ghost"
                size="xs"
                onClick={() => navigateFile(1)}
                aria-label="Next file"
              >
                Next
                <ArrowRightIcon className="size-3" />
              </Button>
            </>
          ) : null}
          <span className="text-[11px] text-faint">
            {comments.length === 0
              ? 'Hover any diff line and click + to add inline comments (Shift-click for range).'
              : `${comments.length} inline ${comments.length === 1 ? 'comment' : 'comments'} queued across ${commentCountsByPath.size} ${commentCountsByPath.size === 1 ? 'file' : 'files'}.`}
          </span>
        </div>

        <div className="flex items-center gap-2">
          {comments.length > 0 ? (
            <Button
              type="button"
              variant="ghost"
              size="xs"
              disabled={sending}
              onClick={() => setComments([])}
            >
              Clear
            </Button>
          ) : null}
          <Button
            type="button"
            variant="default"
            size="sm"
            disabled={comments.length === 0 || sending}
            onClick={() => void handleSendAllComments()}
          >
            {sending
              ? 'Sending…'
              : `Send ${comments.length} ${comments.length === 1 ? 'comment' : 'comments'} to agent`}
          </Button>
        </div>
      </footer>
    </div>
  )
}

import { Fragment, useEffect, useMemo, useState, type KeyboardEvent as ReactKeyboardEvent, type MouseEvent as ReactMouseEvent } from 'react'
import { CloseIcon, PlusIcon, TrashIcon } from './Icons'
import { ScmStatusChip } from './scm-status-chip'
import { Button } from './ui/button'
import { diffLineClass } from '../lib/diff-line-class'
import {
  buildSplitDiffRows,
  extractLineSnippet,
  normalizeLineRange,
  parseUnifiedDiff,
  type DiffLine,
  type DiffLineSide,
  type DiffViewMode,
  type InlineDiffComment,
} from '../lib/diff-hunks'
import { cn } from '../lib/utils'

export { diffLineClass }

export interface NewInlineDiffCommentInput {
  path: string
  side: DiffLineSide
  startLine: number
  endLine: number
  snippet: string
  body: string
}

export interface DiffPatchRendererProps {
  relativePath: string
  patch: string
  mode?: DiffViewMode
  comments?: readonly InlineDiffComment[]
  onAddComment?: (comment: NewInlineDiffCommentInput) => void
  onDeleteComment?: (commentId: string) => void
}

interface PendingRangeSelection {
  side: DiffLineSide
  anchorLine: number
  startLine: number
  endLine: number
}

function lineNumberFor(line: DiffLine, side: DiffLineSide): number | null {
  return side === 'old' ? line.oldLine : line.newLine
}

function defaultSideFor(line: DiffLine): DiffLineSide {
  return line.kind === 'remove' ? 'old' : 'new'
}

function lineRowBg(kind: DiffLine['kind'], selected: boolean): string {
  if (selected) return 'bg-info/15 text-foreground'
  if (kind === 'add') return 'bg-primary/10 text-foreground'
  if (kind === 'remove') return 'bg-destructive/15 text-foreground'
  if (kind === 'meta') return 'text-fainter italic'
  return 'text-soft'
}

function lineSigil(kind: DiffLine['kind']): string {
  if (kind === 'add') return '+'
  if (kind === 'remove') return '-'
  return ' '
}

function isLineInRange(
  selection: PendingRangeSelection | null,
  side: DiffLineSide,
  lineNumber: number | null,
): boolean {
  if (!selection || lineNumber === null || selection.side !== side) return false
  return lineNumber >= selection.startLine && lineNumber <= selection.endLine
}

function formatRangeBadge(side: DiffLineSide, startLine: number, endLine: number): string {
  const base = startLine === endLine ? `L${startLine}` : `L${startLine}-L${endLine}`
  return side === 'old' ? `${base} (old)` : base
}

/**
 * Interactive unified/split hunk renderer with optional inline line-range
 * comments (click `+` on a line, Shift-click another line on the same side to
 * extend the range).
 */
export function DiffPatchRenderer({
  relativePath,
  patch,
  mode = 'unified',
  comments = [],
  onAddComment,
  onDeleteComment,
}: DiffPatchRendererProps) {
  const parsed = useMemo(() => parseUnifiedDiff(patch), [patch])
  const [selection, setSelection] = useState<PendingRangeSelection | null>(null)
  const [draftBody, setDraftBody] = useState('')
  const commentingEnabled = Boolean(onAddComment)

  useEffect(() => {
    setSelection(null)
    setDraftBody('')
  }, [relativePath, patch])

  const fileComments = useMemo(
    () => comments.filter((comment) => comment.path === relativePath),
    [comments, relativePath],
  )

  const commentsByAnchor = useMemo(() => {
    const map = new Map<string, InlineDiffComment[]>()
    for (const comment of fileComments) {
      const key = `${comment.side}:${comment.endLine}`
      const existing = map.get(key)
      if (existing) existing.push(comment)
      else map.set(key, [comment])
    }
    return map
  }, [fileComments])

  const handleGutterClick = (
    side: DiffLineSide,
    lineNumber: number,
    event: ReactMouseEvent<HTMLButtonElement>,
  ): void => {
    if (!commentingEnabled) return
    setSelection((current) => {
      if (event.shiftKey && current && current.side === side) {
        const range = normalizeLineRange(current.anchorLine, lineNumber)
        return {
          side,
          anchorLine: current.anchorLine,
          startLine: range.startLine,
          endLine: range.endLine,
        }
      }
      return {
        side,
        anchorLine: lineNumber,
        startLine: lineNumber,
        endLine: lineNumber,
      }
    })
  }

  const submitDraft = (): void => {
    if (!selection || !onAddComment) return
    const body = draftBody.trim()
    if (!body) return
    const snippet = extractLineSnippet(parsed, selection.side, selection.startLine, selection.endLine)
    onAddComment({
      path: relativePath,
      side: selection.side,
      startLine: selection.startLine,
      endLine: selection.endLine,
      snippet,
      body,
    })
    setSelection(null)
    setDraftBody('')
  }

  const onComposerKeyDown = (event: ReactKeyboardEvent<HTMLTextAreaElement>): void => {
    if (event.key === 'Enter' && (event.ctrlKey || event.metaKey)) {
      event.preventDefault()
      submitDraft()
      return
    }
    if (event.key === 'Escape') {
      event.preventDefault()
      setSelection(null)
      setDraftBody('')
    }
  }

  const renderCommentCards = (anchorComments: readonly InlineDiffComment[]) => (
    <div className="space-y-1.5 border-y border-border-soft bg-sidebar/90 px-3 py-2 font-sans">
      {anchorComments.map((comment) => (
        <div
          key={comment.id}
          className="rounded-md border border-border-strong bg-surface-1 px-2.5 py-2 text-xs text-foreground"
        >
          <div className="mb-1 flex items-center justify-between gap-2">
            <span className="rounded bg-info/10 px-1.5 py-0.5 font-mono text-[10px] font-medium text-info">
              {formatRangeBadge(comment.side, comment.startLine, comment.endLine)}
            </span>
            {onDeleteComment ? (
              <button
                type="button"
                aria-label="Remove review comment"
                title="Remove comment"
                className="grid size-5 place-items-center rounded text-faint transition-colors hover:bg-accent hover:text-destructive [&_svg]:size-3"
                onClick={() => onDeleteComment(comment.id)}
              >
                <TrashIcon />
              </button>
            ) : null}
          </div>
          <p className="m-0 whitespace-pre-wrap text-[12px]/[1.45] text-foreground">{comment.body}</p>
        </div>
      ))}
    </div>
  )

  const renderComposer = (pending: PendingRangeSelection) => (
    <div className="border-y border-info/35 bg-surface-1 px-3 py-2.5 font-sans">
      <div className="mb-1.5 flex items-center justify-between gap-2">
        <div className="flex items-center gap-2 text-[11px]">
          <span className="rounded bg-info/15 px-1.5 py-0.5 font-mono text-[10px] font-semibold text-info">
            {formatRangeBadge(pending.side, pending.startLine, pending.endLine)}
          </span>
          <span className="text-faint">Shift-click another line to select a range</span>
        </div>
        <button
          type="button"
          aria-label="Cancel comment"
          className="grid size-5 place-items-center rounded text-faint hover:bg-accent hover:text-foreground [&_svg]:size-3"
          onClick={() => {
            setSelection(null)
            setDraftBody('')
          }}
        >
          <CloseIcon />
        </button>
      </div>
      <textarea
        autoFocus
        rows={3}
        value={draftBody}
        onChange={(event) => setDraftBody(event.target.value)}
        onKeyDown={onComposerKeyDown}
        placeholder="Write review feedback for the agent… (Ctrl/Cmd+Enter to add)"
        aria-label="Inline diff comment"
        className="w-full resize-y rounded-md border border-border-strong bg-inset px-2.5 py-1.5 text-xs text-foreground outline-none placeholder:text-faint focus:border-primary/50"
      />
      <div className="mt-2 flex items-center justify-end gap-1.5">
        <Button
          type="button"
          variant="ghost"
          size="xs"
          onClick={() => {
            setSelection(null)
            setDraftBody('')
          }}
        >
          Cancel
        </Button>
        <Button
          type="button"
          variant="default"
          size="xs"
          disabled={!draftBody.trim()}
          onClick={submitDraft}
        >
          Add comment
        </Button>
      </div>
    </div>
  )

  if (parsed.binary) {
    return <div className="p-4 text-xs text-faint">Binary file changed.</div>
  }

  if (parsed.hunks.length === 0) {
    if (patch.trim() === '') {
      return <div className="p-4 text-xs text-faint">No textual changes.</div>
    }
    return (
      <pre className="m-0 overflow-visible whitespace-pre bg-surface-0 px-4 pb-10 pt-3 font-mono text-[11px]/[1.62] text-soft">
        {patch.split('\n').map((line, index) => (
          <span key={index} className={cn('block', diffLineClass(line))}>{`${line}\n`}</span>
        ))}
      </pre>
    )
  }

  if (mode === 'split') {
    return (
      <div className="min-w-full bg-surface-0 pb-10 font-mono text-[11px]/[1.62]">
        {parsed.hunks.map((hunk, hunkIndex) => {
          const rows = buildSplitDiffRows(hunk)
          return (
            <div key={`${hunk.header}-${hunkIndex}`} className="border-b border-border-soft last:border-b-0">
              <div className="sticky top-0 z-10 border-y border-border-soft bg-sidebar/95 px-3 py-1 text-[10.5px] text-info">
                {hunk.header}
              </div>
              <table className="w-full table-fixed border-collapse">
                <tbody>
                  {rows.map((row, rowIndex) => {
                    const leftNum = row.left?.oldLine ?? null
                    const rightNum = row.right?.newLine ?? null
                    const leftSelected = isLineInRange(selection, 'old', leftNum)
                    const rightSelected = isLineInRange(selection, 'new', rightNum)
                    const leftComments = leftNum !== null ? (commentsByAnchor.get(`old:${leftNum}`) ?? []) : []
                    const rightComments = rightNum !== null ? (commentsByAnchor.get(`new:${rightNum}`) ?? []) : []
                    const combinedComments = [...leftComments, ...rightComments]
                    const showComposer = Boolean(
                      selection && (
                        (selection.side === 'old' && leftNum === selection.endLine)
                        || (selection.side === 'new' && rightNum === selection.endLine)
                      ),
                    )
                    return (
                      <Fragment key={rowIndex}>
                        <tr className="align-top">
                          <td className={cn('w-12 select-none border-r border-border-soft px-1.5 text-right text-[10px] text-fainter', row.left ? lineRowBg(row.left.kind, leftSelected) : 'bg-surface-1/40')}>
                            <div className="group flex items-center justify-end gap-1">
                              {commentingEnabled && leftNum !== null && row.left?.kind !== 'meta' ? (
                                <button
                                  type="button"
                                  aria-label={`Comment on old line ${leftNum}`}
                                  title="Add comment (Shift-click for range)"
                                  onClick={(event) => handleGutterClick('old', leftNum, event)}
                                  className="grid size-4 shrink-0 place-items-center rounded bg-primary/15 text-primary opacity-0 transition-opacity group-hover:opacity-100 focus:opacity-100 [&_svg]:size-2.5"
                                >
                                  <PlusIcon />
                                </button>
                              ) : null}
                              <span className="tabular-nums">{leftNum ?? ''}</span>
                            </div>
                          </td>
                          <td className={cn('w-1/2 overflow-x-auto whitespace-pre-wrap break-all border-r border-border-soft px-2', row.left ? lineRowBg(row.left.kind, leftSelected) : 'bg-surface-1/40')}>
                            {row.left ? `${lineSigil(row.left.kind)}${row.left.content}` : ''}
                          </td>
                          <td className={cn('w-12 select-none border-r border-border-soft px-1.5 text-right text-[10px] text-fainter', row.right ? lineRowBg(row.right.kind, rightSelected) : 'bg-surface-1/40')}>
                            <div className="group flex items-center justify-end gap-1">
                              {commentingEnabled && rightNum !== null && row.right?.kind !== 'meta' ? (
                                <button
                                  type="button"
                                  aria-label={`Comment on line ${rightNum}`}
                                  title="Add comment (Shift-click for range)"
                                  onClick={(event) => handleGutterClick('new', rightNum, event)}
                                  className="grid size-4 shrink-0 place-items-center rounded bg-primary/15 text-primary opacity-0 transition-opacity group-hover:opacity-100 focus:opacity-100 [&_svg]:size-2.5"
                                >
                                  <PlusIcon />
                                </button>
                              ) : null}
                              <span className="tabular-nums">{rightNum ?? ''}</span>
                            </div>
                          </td>
                          <td className={cn('w-1/2 overflow-x-auto whitespace-pre-wrap break-all px-2', row.right ? lineRowBg(row.right.kind, rightSelected) : 'bg-surface-1/40')}>
                            {row.right ? `${lineSigil(row.right.kind)}${row.right.content}` : ''}
                          </td>
                        </tr>
                        {combinedComments.length > 0 ? (
                          <tr>
                            <td colSpan={4} className="p-0">{renderCommentCards(combinedComments)}</td>
                          </tr>
                        ) : null}
                        {showComposer && selection ? (
                          <tr>
                            <td colSpan={4} className="p-0">{renderComposer(selection)}</td>
                          </tr>
                        ) : null}
                      </Fragment>
                    )
                  })}
                </tbody>
              </table>
            </div>
          )
        })}
      </div>
    )
  }

  return (
    <div className="min-w-full bg-surface-0 pb-10 font-mono text-[11px]/[1.62]">
      {parsed.hunks.map((hunk, hunkIndex) => (
        <div key={`${hunk.header}-${hunkIndex}`} className="border-b border-border-soft last:border-b-0">
          <div className="sticky top-0 z-10 border-y border-border-soft bg-sidebar/95 px-3 py-1 text-[10.5px] text-info">
            {hunk.header}
          </div>
          <table className="w-full border-collapse">
            <tbody>
              {hunk.lines.map((line, lineIndex) => {
                const side = defaultSideFor(line)
                const activeNum = lineNumberFor(line, side)
                const selected = isLineInRange(selection, side, activeNum)
                const anchorComments = [
                  ...(line.oldLine !== null ? (commentsByAnchor.get(`old:${line.oldLine}`) ?? []) : []),
                  ...(line.newLine !== null ? (commentsByAnchor.get(`new:${line.newLine}`) ?? []) : []),
                ]
                const showComposer = Boolean(
                  selection && activeNum !== null && selection.side === side && selection.endLine === activeNum,
                )
                return (
                  <Fragment key={lineIndex}>
                    <tr className={cn('group align-top', lineRowBg(line.kind, selected))}>
                      <td className="w-7 select-none px-1 text-center align-middle">
                        {commentingEnabled && activeNum !== null && line.kind !== 'meta' ? (
                          <button
                            type="button"
                            aria-label={`Comment on ${side === 'old' ? 'old ' : ''}line ${activeNum}`}
                            title="Add comment (Shift-click for range)"
                            onClick={(event) => handleGutterClick(side, activeNum, event)}
                            className="mx-auto grid size-4 place-items-center rounded bg-primary/15 text-primary opacity-0 transition-opacity group-hover:opacity-100 focus:opacity-100 [&_svg]:size-2.5"
                          >
                            <PlusIcon />
                          </button>
                        ) : null}
                      </td>
                      <td className="w-10 select-none border-r border-border-soft/60 px-1.5 text-right text-[10px] text-fainter tabular-nums">
                        {line.oldLine ?? ''}
                      </td>
                      <td className="w-10 select-none border-r border-border-soft px-1.5 text-right text-[10px] text-fainter tabular-nums">
                        {line.newLine ?? ''}
                      </td>
                      <td className="whitespace-pre px-3">
                        <span className="select-none pr-1 opacity-75">{lineSigil(line.kind)}</span>
                        <span>{line.content}</span>
                      </td>
                    </tr>
                    {anchorComments.length > 0 ? (
                      <tr>
                        <td colSpan={4} className="p-0">{renderCommentCards(anchorComments)}</td>
                      </tr>
                    ) : null}
                    {showComposer && selection ? (
                      <tr>
                        <td colSpan={4} className="p-0">{renderComposer(selection)}</td>
                      </tr>
                    ) : null}
                  </Fragment>
                )
              })}
            </tbody>
          </table>
        </div>
      ))}
    </div>
  )
}

export interface DiffViewProps {
  relativePath: string
  staged: boolean
  onClose(): void
  onError(message: string): void
  mode?: DiffViewMode
  onModeChange?: (mode: DiffViewMode) => void
  comments?: readonly InlineDiffComment[]
  onAddComment?: (comment: NewInlineDiffCommentInput) => void
  onDeleteComment?: (commentId: string) => void
}

/** Unified/split diff view rendered from `git diff` output for one file. */
export function DiffView({
  relativePath,
  staged,
  onClose,
  onError,
  mode: controlledMode,
  onModeChange,
  comments,
  onAddComment,
  onDeleteComment,
}: DiffViewProps) {
  const [patch, setPatch] = useState<string | null>(null)
  const [internalMode, setInternalMode] = useState<DiffViewMode>('unified')
  const activeMode = controlledMode ?? internalMode

  const setMode = (next: DiffViewMode): void => {
    if (onModeChange) onModeChange(next)
    else setInternalMode(next)
  }

  useEffect(() => {
    let mounted = true
    setPatch(null)
    void window.ndDsh.git.diff(relativePath, staged)
      .then((result) => {
        if (mounted) setPatch(result)
      })
      .catch((cause) => {
        if (!mounted) return
        setPatch('')
        onError(cause instanceof Error ? cause.message : String(cause))
      })
    return () => {
      mounted = false
    }
  }, [relativePath, staged, onError])

  return (
    // code-editor keeps the VS Code-style ::selection treatment.
    <div className="code-editor relative grid h-full w-full grid-rows-[34px_minmax(0,1fr)] bg-surface-0">
      <div className="flex items-center gap-2 border-b border-border-soft bg-sidebar/80 pr-2">
        <div className="flex h-full min-w-0 items-center gap-2 border-r border-border-soft px-3 text-[12px] font-medium text-soft">
          <ScmStatusChip kind={staged ? 'added' : 'modified'} label={staged ? 'S' : 'D'} />
          <span className="truncate" title={relativePath}>{`Diff · ${relativePath}${staged ? ' (staged)' : ''}`}</span>
        </div>
        <div className="ml-auto inline-flex items-center rounded-md border border-border-soft bg-surface-1 p-0.5 text-[10px]">
          <button
            type="button"
            aria-pressed={activeMode === 'unified'}
            className={cn(
              'rounded px-2 py-0.5 font-medium transition-colors',
              activeMode === 'unified'
                ? 'bg-accent text-foreground'
                : 'text-faint hover:text-foreground',
            )}
            onClick={() => setMode('unified')}
          >
            Unified
          </button>
          <button
            type="button"
            aria-pressed={activeMode === 'split'}
            className={cn(
              'rounded px-2 py-0.5 font-medium transition-colors',
              activeMode === 'split'
                ? 'bg-accent text-foreground'
                : 'text-faint hover:text-foreground',
            )}
            onClick={() => setMode('split')}
          >
            Split
          </button>
        </div>
        <button
          type="button"
          className="grid size-6 shrink-0 place-items-center rounded-[6px] text-faint transition-colors hover:bg-accent hover:text-foreground [&_svg]:size-3"
          title="Close diff"
          aria-label="Close diff"
          onClick={onClose}
        >
          <CloseIcon />
        </button>
      </div>
      {patch === null ? (
        <div className="grid min-h-0 place-items-center">
          <div className="size-[34px] animate-spin rounded-full border border-border-strong border-t-primary" />
        </div>
      ) : (
        <div className="min-h-0 overflow-auto">
          <DiffPatchRenderer
            relativePath={relativePath}
            patch={patch}
            mode={activeMode}
            {...(comments !== undefined ? { comments } : {})}
            {...(onAddComment !== undefined ? { onAddComment } : {})}
            {...(onDeleteComment !== undefined ? { onDeleteComment } : {})}
          />
        </div>
      )}
    </div>
  )
}

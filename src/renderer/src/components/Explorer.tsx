import { useCallback, useEffect, useRef, useState } from 'react'
import type { WorkspaceEntry, WorkspaceState, WorkspaceSuggestion } from '../../../shared/contracts'
import { FOLDER_ACCENT, fileAccent } from '../lib/file-accents'
import { ChevronDownIcon, ChevronRightIcon, FileIcon, FilesIcon, FolderIcon, GitIcon, RotateIcon, SearchIcon } from './Icons'
import { SourceControlPanel } from './SourceControlPanel'
import { cn } from '../lib/utils'

interface ExplorerProps {
  workspace: WorkspaceState | null
  /**
   * Whether the active root was selected by the user. The boot fallback root is
   * a runtime cwd, never a project, so it is never listed as one here.
   */
  workspaceSelected: boolean
  selectedPath: string | undefined
  onWorkspaceChanged(workspace: WorkspaceState): void
  onOpenFile(path: string): void
  onOpenDiff(relativePath: string, staged: boolean): void
  onError(message: string): void
  onReviewAll?: (() => void) | undefined
  onOpenUrl?: ((url: string) => void) | undefined
}

type ExplorerTab = 'files' | 'search' | 'git'

/**
 * Agent runs can create files outside React. Refresh filesystem state only
 * while the visible Explorer is in use; focus/visibility recovery refreshes
 * immediately, while CSS-hidden product surfaces perform no filesystem IPC.
 */
const ROOT_REFRESH_INTERVAL_MS = 5_000

const tabButtonClasses = (active: boolean): string =>
  cn(
    'relative grid size-[24px] shrink-0 place-items-center rounded-[6px] border transition-all duration-150 [&_svg]:size-[13.5px]',
    active
      ? 'border-(--segmented-thumb-border) bg-(--segmented-thumb) text-strong shadow-(--segmented-thumb-shadow)'
      : 'border-transparent text-muted-foreground hover:text-foreground',
  )

function sameEntries(current: WorkspaceEntry[], next: WorkspaceEntry[]): boolean {
  return current.length === next.length && current.every((entry, index) => {
    const candidate = next[index]
    return candidate?.name === entry.name
      && candidate.relativePath === entry.relativePath
      && candidate.kind === entry.kind
  })
}

export function Explorer({ workspace, workspaceSelected, selectedPath, onWorkspaceChanged, onOpenFile, onOpenDiff, onError, onReviewAll, onOpenUrl }: ExplorerProps) {
  const [rootEntries, setRootEntries] = useState<WorkspaceEntry[]>([])
  const [error, setError] = useState<string>()
  const [activeTab, setActiveTab] = useState<ExplorerTab>('files')
  const [searchQuery, setSearchQuery] = useState('')
  const [searchResults, setSearchResults] = useState<WorkspaceSuggestion[]>([])
  const [searching, setSearching] = useState(false)
  const refreshBusy = useRef(false)
  const explorerRef = useRef<HTMLElement | null>(null)
  const searchInputRef = useRef<HTMLInputElement | null>(null)

  const refresh = useCallback(async () => {
    // A slow network-mounted workspace must never stack list requests every
    // interval. The next focus/visibility/timer tick will pick up fresh state.
    if (refreshBusy.current) return
    refreshBusy.current = true
    try {
      const entries = await window.ndDsh.workspace.list('.')
      setRootEntries((current) => sameEntries(current, entries) ? current : entries)
      setError(undefined)
    } catch {
      // Transient failures (a mid-switch workspace) keep the last good listing.
    } finally {
      refreshBusy.current = false
    }
  }, [])

  useEffect(() => {
    if (!workspace || !workspaceSelected || activeTab !== 'files') return

    let timer: ReturnType<typeof window.setTimeout> | undefined
    let disposed = false

    const isDocumentVisible = (): boolean => document.visibilityState === 'visible'
    const isExplorerVisible = (): boolean => (
      isDocumentVisible()
      && Boolean(explorerRef.current?.getClientRects().length)
    )

    const cancelTimer = (): void => {
      if (timer !== undefined) window.clearTimeout(timer)
      timer = undefined
    }

    // Keep only a cheap visibility wake while another product surface hides
    // Explorer. This avoids filesystem IPC yet guarantees polling resumes when
    // CSS visibility changes without relying on a window focus event.
    const schedule = (): void => {
      cancelTimer()
      if (disposed || !isDocumentVisible()) return
      timer = window.setTimeout(() => {
        if (!isDocumentVisible()) {
          cancelTimer()
          return
        }
        if (!isExplorerVisible()) {
          schedule()
          return
        }
        void refresh().finally(schedule)
      }, ROOT_REFRESH_INTERVAL_MS)
    }

    const refreshNow = (): void => {
      if (!isExplorerVisible()) {
        schedule()
        return
      }
      cancelTimer()
      void refresh().finally(schedule)
    }

    const resume = (): void => {
      if (!isDocumentVisible()) {
        cancelTimer()
        return
      }
      refreshNow()
    }

    resume()
    window.addEventListener('focus', resume)
    document.addEventListener('visibilitychange', resume)
    return () => {
      disposed = true
      cancelTimer()
      window.removeEventListener('focus', resume)
      document.removeEventListener('visibilitychange', resume)
    }
  }, [activeTab, refresh, workspace?.root, workspaceSelected])

  useEffect(() => {
    const focusSearch = (): void => searchInputRef.current?.focus()
    const onShortcut = (event: KeyboardEvent): void => {
      if (!(event.ctrlKey || event.metaKey) || event.key.toLowerCase() !== 'k') return
      event.preventDefault()
      setActiveTab('search')
      window.setTimeout(focusSearch, 0)
    }
    window.addEventListener('keydown', onShortcut)
    return () => window.removeEventListener('keydown', onShortcut)
  }, [])

  useEffect(() => {
    if (activeTab === 'search') searchInputRef.current?.focus()
  }, [activeTab])

  useEffect(() => {
    if (activeTab !== 'search') return
    const query = searchQuery.trim()
    if (!query || !workspace || !workspaceSelected) {
      setSearchResults([])
      setSearching(false)
      return
    }
    let cancelled = false
    const timer = window.setTimeout(() => {
      setSearching(true)
      void window.ndDsh.workspace.suggest(query)
        .then((results) => { if (!cancelled) setSearchResults(results) })
        .catch(() => { if (!cancelled) setSearchResults([]) })
        .finally(() => { if (!cancelled) setSearching(false) })
    }, 120)
    return () => {
      cancelled = true
      window.clearTimeout(timer)
    }
  }, [activeTab, searchQuery, workspace?.root, workspaceSelected])

  const pickWorkspace = async (): Promise<void> => {
    const next = await window.ndDsh.workspace.pick()
    onWorkspaceChanged(next)
  }

  return (
    <aside ref={explorerRef} className="flex h-full min-h-0 flex-col overflow-hidden bg-sidebar">
      <header className="flex h-[38px] shrink-0 items-center justify-between border-b border-border-soft bg-sidebar px-2.5">
        <span className="text-[11px] font-semibold tracking-[0.06em] text-muted-foreground">
          {activeTab === 'files' ? 'EXPLORER' : activeTab === 'search' ? 'SEARCH' : 'SOURCE CONTROL'}
        </span>
        <div className="flex items-center gap-0.5 rounded-[8px] border border-border-soft bg-(--segmented-track) p-[2px]">
          <button aria-label="Explorer" aria-pressed={activeTab === 'files'} className={tabButtonClasses(activeTab === 'files')} title="Explorer" onClick={() => setActiveTab('files')}>
            <FilesIcon />
          </button>
          <button aria-label="Search" aria-pressed={activeTab === 'search'} className={tabButtonClasses(activeTab === 'search')} title="Search" onClick={() => setActiveTab('search')}>
            <SearchIcon />
          </button>
          <button aria-label="Source Control" aria-pressed={activeTab === 'git'} className={tabButtonClasses(activeTab === 'git')} title="Source Control" onClick={() => setActiveTab('git')}>
            <GitIcon />
          </button>
        </div>
      </header>

      {activeTab === 'files' && (
        <>
          <div className="flex h-8 items-stretch border-b border-border-soft">
            <button
              className="flex min-w-0 flex-1 items-center gap-1.5 px-2.5 text-left text-[11px] font-semibold tracking-[0.04em] text-soft [&_svg]:size-3 [&_svg]:shrink-0"
              onClick={() => void pickWorkspace()}
              title={workspaceSelected && workspace ? workspace.root : 'Open workspace'}
            >
              <ChevronDownIcon />
              <span className="min-w-0 truncate">{workspaceSelected && workspace ? workspace.name.toUpperCase() : 'NO WORKSPACE'}</span>
            </button>
            <button
              aria-label="Refresh files"
              title="Refresh files"
              className="grid w-7 shrink-0 place-items-center border-l border-border-soft text-faint transition-colors hover:bg-accent/50 hover:text-foreground [&_svg]:size-3.5"
              onClick={() => void refresh()}
            >
              <RotateIcon />
            </button>
          </div>
          <div className="min-h-0 flex-1 overflow-auto py-[3px] pb-2.5">
            {workspaceSelected ? (
              <>
                {error ? <div className="p-3 text-[10px]/[1.45] text-destructive">{error}</div> : null}
                {rootEntries.map((entry) => (
                  <TreeEntry key={entry.relativePath} entry={entry} depth={0} selectedPath={selectedPath} onOpenFile={onOpenFile} />
                ))}
                {rootEntries.length === 0 && !error ? <div className="p-3 text-[10px]/[1.45] text-faint">This folder is empty.</div> : null}
              </>
            ) : (
              // Never list the boot fallback root as a project: the Explorer only
              // shows a folder the user opened or the active project's workspace.
              <div className="flex flex-col items-start gap-2 p-3">
                <p className="m-0 text-[10px]/[1.45] text-faint">No project selected. Open a folder to browse its files.</p>
                <button
                  className="h-[22px] rounded-md border border-border-strong px-2 text-[10px] font-semibold text-soft transition-colors hover:bg-accent hover:text-foreground"
                  onClick={() => void pickWorkspace()}
                >
                  Open folder
                </button>
              </div>
            )}
          </div>
        </>
      )}

      {activeTab === 'search' && (
        <div className="flex min-h-0 flex-1 flex-col gap-2 p-2.5">
          <div className="relative">
            <SearchIcon className="pointer-events-none absolute left-2.5 top-1/2 size-3.5 -translate-y-1/2 text-faint" />
            <input
              ref={searchInputRef}
              value={searchQuery}
              onChange={(event) => setSearchQuery(event.target.value)}
              placeholder="Search files"
              aria-label="Search files"
              className="h-[30px] w-full rounded-[8px] border border-input bg-inset pl-8 pr-2.5 text-[12.5px] text-foreground shadow-[inset_0_1px_2px_rgba(0,0,0,0.10)] outline-none placeholder:text-faint focus:border-ring focus:bg-surface-1 focus:ring-[3px] focus:ring-ring/20"
            />
          </div>
          {!workspace || !workspaceSelected ? <p className="m-0 px-1 text-[10px] leading-relaxed text-faint">Open a workspace to search files.</p> : null}
          {workspace && workspaceSelected && !searchQuery.trim() ? <p className="m-0 px-1 text-[10px] leading-relaxed text-faint">Type a filename or folder to search. Press Ctrl/Cmd+K from anywhere to focus.</p> : null}
          {searching ? <div className="px-1 text-[10px] text-faint">Searching…</div> : null}
          {!searching && searchQuery.trim() && searchResults.length === 0 ? <div className="px-1 text-[10px] text-faint">No matching files.</div> : null}
          <div className="min-h-0 flex-1 overflow-auto">
            {searchResults.map((entry) => (
              <button
                key={entry.relativePath}
                type="button"
                disabled={entry.kind === 'directory'}
                onClick={() => onOpenFile(entry.relativePath)}
                className="flex w-full items-center gap-2 rounded px-1.5 py-1.5 text-left text-xs text-soft transition-colors hover:bg-accent/50 hover:text-foreground disabled:cursor-default disabled:hover:bg-transparent"
                title={entry.relativePath}
              >
                {entry.kind === 'directory' ? <FolderIcon className="size-3 shrink-0" style={{ color: FOLDER_ACCENT }} /> : <FileIcon className="size-3 shrink-0" style={{ color: fileAccent(entry.relativePath) }} />}
                <span className="min-w-0 flex-1 truncate">{entry.relativePath}</span>
                <span className="shrink-0 text-[9px] uppercase tracking-wide text-fainter">{entry.kind}</span>
              </button>
            ))}
          </div>
        </div>
      )}

      {activeTab === 'git' && (
        <SourceControlPanel
          workspace={workspaceSelected ? workspace : null}
          onOpenFile={onOpenFile}
          onOpenDiff={onOpenDiff}
          onError={onError}
          onReviewAll={onReviewAll}
          onOpenUrl={onOpenUrl}
        />
      )}
    </aside>
  )
}

function TreeEntry({ entry, depth, selectedPath, onOpenFile }: {
  entry: WorkspaceEntry
  depth: number
  selectedPath: string | undefined
  onOpenFile(path: string): void
}) {
  const [open, setOpen] = useState(false)
  const [children, setChildren] = useState<WorkspaceEntry[]>()
  const [loading, setLoading] = useState(false)

  const toggle = async (): Promise<void> => {
    if (entry.kind === 'file') {
      onOpenFile(entry.relativePath)
      return
    }
    const nextOpen = !open
    setOpen(nextOpen)
    if (nextOpen && !children) {
      setLoading(true)
      try {
        setChildren(await window.ndDsh.workspace.list(entry.relativePath))
      } finally {
        setLoading(false)
      }
    }
  }

  const isSelected = selectedPath === entry.relativePath
  return (
    <>
      <button
        className={cn(
          'mx-1.5 flex h-[26px] w-[calc(100%-12px)] min-w-0 items-center gap-[5px] rounded-[7px] pr-2 text-left text-[12.5px] text-soft transition-colors hover:bg-accent/55 hover:text-foreground [&_svg]:size-3.5 [&_svg]:shrink-0',
          isSelected && 'bg-selected-row font-medium text-selected-row-foreground hover:bg-selected-row hover:text-selected-row-foreground',
        )}
        style={{ paddingLeft: 6 + depth * 14 }}
        onClick={() => void toggle()}
        title={entry.relativePath}
      >
        <span className="grid w-3 shrink-0 place-items-center [&_svg]:size-3">
          {entry.kind === 'directory' ? open ? <ChevronDownIcon /> : <ChevronRightIcon /> : null}
        </span>
        {entry.kind === 'directory'
          ? <FolderIcon style={{ color: FOLDER_ACCENT }} />
          : <FileIcon style={{ color: fileAccent(entry.name) }} />}
        <span className="min-w-0 truncate">{entry.name}</span>
        {loading ? <span className="ml-auto text-primary">…</span> : null}
      </button>
      {open ? children?.map((child) => (
        <TreeEntry key={child.relativePath} entry={child} depth={depth + 1} selectedPath={selectedPath} onOpenFile={onOpenFile} />
      )) : null}
    </>
  )
}

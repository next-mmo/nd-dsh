import type { ReactNode } from 'react'
import type { BrowserState } from '../../../shared/contracts'
import { BrowserIcon, SparkIcon } from './Icons'
import { BrowserPane } from './BrowserPane'
import { SurfaceErrorBoundary } from './surface-error-boundary'
import { cn } from '../lib/utils'

/** The two full-size panes of the Personal space, mirroring the Agent workbench. */
export type PersonalPane = 'records' | 'browser'

interface PersonalSurfaceProps {
  /** True while the app is presenting Personal; the browser pane only owns the native view then. */
  active: boolean
  pane: PersonalPane
  onPaneChange(pane: PersonalPane): void
  state: BrowserState | null
  /** The browser pane's new-tab page — the dialpad, Personal only. */
  newTabPage?: ReactNode | undefined
  /** Saves the site the browser pane is showing to the dialpad. */
  onSaveSite?: (() => void) | undefined
  siteSaved?: boolean | undefined
  onSnapshot(result: string): void
  onError(message: string): void
  onOpenSettings(): void
  children: ReactNode
}

const paneTabClasses = (active: boolean): string =>
  cn(
    'flex h-[26px] shrink-0 items-center gap-1.5 rounded-[7px] border px-2.5 text-[12px] font-medium whitespace-nowrap transition-all duration-150 [&_svg]:size-3.5',
    active
      ? 'border-(--segmented-thumb-border) bg-(--segmented-thumb) text-strong shadow-(--segmented-thumb-shadow)'
      : 'border-transparent text-muted-foreground hover:text-foreground',
  )

/**
 * The Personal space: ND Home records and the ND browser as two full-size panes
 * behind a pane strip, exactly like the Agent workbench's Files/Browser pair.
 *
 * Personal is a place you can be, so it carries its own surfaces. A Personal
 * extension (the Mini Browser, for example) opens its tabs in this browser pane
 * at full size — never squeezed into a company's or a project's workbench. The
 * browser profile is shared app-wide, so the pane is labeled with its context
 * instead of inheriting whatever company or project is active.
 */
export function PersonalSurface({
  active,
  pane,
  onPaneChange,
  state,
  newTabPage,
  onSaveSite,
  siteSaved,
  onSnapshot,
  onError,
  onOpenSettings,
  children,
}: PersonalSurfaceProps): ReactNode {
  return (
    <div className="flex h-full min-h-0 w-full flex-col overflow-hidden">
      <div className="flex h-[38px] shrink-0 items-center gap-2.5 border-b border-border-soft bg-sidebar/80 px-2.5 backdrop-blur-xl">
        <div className="flex items-center gap-0.5 rounded-[9px] border border-border-soft bg-(--segmented-track) p-[2px]" role="tablist" aria-label="Personal panes">
          <button className={paneTabClasses(pane === 'records')} onClick={() => onPaneChange('records')}>
            <SparkIcon />
            <span>Records</span>
          </button>
          <button className={paneTabClasses(pane === 'browser')} onClick={() => onPaneChange('browser')}>
            <BrowserIcon />
            <span>Browser</span>
          </button>
        </div>
        <span className="truncate text-[11.5px] text-faint">
          {pane === 'browser' ? 'Personal browsing — your own, not company work' : 'Notes, captures, and chats'}
        </span>
      </div>
      <div className="flex min-h-0 min-w-0 flex-1 flex-col overflow-hidden">
        <section
          aria-hidden={pane !== 'records'}
          className={cn('h-full w-full min-h-0 min-w-0 overflow-hidden', pane === 'records' ? 'block' : 'hidden')}
        >
          {children}
        </section>
        <section
          aria-hidden={pane !== 'browser'}
          role="region"
          aria-label="Personal browser"
          className={cn('h-full w-full min-h-0 min-w-0 overflow-hidden', pane === 'browser' ? 'flex flex-col' : 'hidden')}
        >
          <SurfaceErrorBoundary label="Personal browser" resetKey={`personal-browser:${state?.url ?? ''}`} onError={onError}>
            <BrowserPane
              active={active && pane === 'browser'}
              state={state}
              newTabPage={newTabPage}
              onSaveSite={onSaveSite}
              siteSaved={siteSaved}
              onSnapshot={onSnapshot}
              onError={onError}
              onOpenSettings={onOpenSettings}
            />
          </SurfaceErrorBoundary>
        </section>
      </div>
    </div>
  )
}

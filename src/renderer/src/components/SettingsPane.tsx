import { useState } from 'react'
import type { BrowserState, HarnessStatus, ThemeMode, ThemeState, WorkspaceState } from '../../../shared/contracts'
import {
  BlocksIcon,
  BoxIcon,
  BrainIcon,
  CloseIcon,
  GridIcon,
  PlugIcon,
  PuzzleIcon,
  SearchIcon,
  SettingsIcon,
  SparkIcon,
  SunIcon,
} from './Icons'
import { AboutSettings } from './AboutSettings'
import { AppearanceSettings } from './AppearanceSettings'
import { BrowserSettings } from './BrowserSettings'
import { CapabilitySettings } from './CapabilitySettings'
import { EngineSettings } from './EngineSettings'
import { ExtensionSettings } from './ExtensionSettings'
import { ModelSettings } from './ModelSettings'
import { PresetSettings } from './PresetSettings'
import { PromptShieldSettings } from './PromptShieldSettings'
import { RouterSettings } from './RouterSettings'
import { RuntimeSettings } from './RuntimeSettings'
import { ShortcutSettings } from './ShortcutSettings'
import { SuperagentPrototypeCard } from './SuperagentPrototypeCard'
import { WorkspaceSettings } from './WorkspaceSettings'
import { searchSettings, type SettingsSearchEntry } from '../lib/settings-search'
import { cn } from '../lib/utils'
import {
  enginesSubTabFromLocation,
  generalSubTabFromLocation,
  type CapabilitySubTab,
  type EnginesSubTab,
  type GeneralSubTab,
  type RouterSubTab,
  type SettingsTab,
} from '../lib/settings-route'

interface SettingsPaneProps {
  theme: ThemeState | null
  onSelectTheme(mode: ThemeMode): void
  workspace: WorkspaceState | null
  onWorkspaceChanged(workspace: WorkspaceState): void
  harness: HarnessStatus | null
  browser: BrowserState | null
  onError(message: string): void
  onOpenBrowser(): void
  tab: SettingsTab
  onSelectTab(tab: SettingsTab): void
  subTab?: GeneralSubTab
  onSelectSubTab?: (subTab: GeneralSubTab) => void
  capabilitySubTab?: CapabilitySubTab
  onSelectCapabilitySubTab?: (subTab: CapabilitySubTab) => void
  enginesSubTab?: EnginesSubTab
  onSelectEnginesSubTab?: (subTab: EnginesSubTab) => void
  routerSubTab?: RouterSubTab
  onSelectRouterSubTab?: (subTab: RouterSubTab) => void
  /** Opens an existing chat session in the Agent workbench. */
  onOpenSession?(sessionId: string): void
  /** ND extension packages management, rendered above the agent-capability catalog. */
  extensionsExtra?: React.ReactNode
}

const TABS: { id: SettingsTab; label: string; Icon: typeof SettingsIcon; badgeClass: string }[] = [
  { id: 'general', label: 'General', Icon: SettingsIcon, badgeClass: 'bg-[#8e8e93]/20 text-foreground dark:text-[#d1d1d6]' },
  { id: 'appearance', label: 'Appearance', Icon: SunIcon, badgeClass: 'bg-sky-500/18 text-sky-600 dark:text-sky-400' },
  { id: 'models', label: 'Models', Icon: BrainIcon, badgeClass: 'bg-violet-500/18 text-violet-600 dark:text-violet-400' },
  { id: 'capabilities', label: 'Capabilities', Icon: BoxIcon, badgeClass: 'bg-amber-500/18 text-amber-600 dark:text-amber-400' },
  { id: 'extensions', label: 'Extensions', Icon: PuzzleIcon, badgeClass: 'bg-emerald-500/18 text-emerald-600 dark:text-emerald-400' },
  { id: 'plugins', label: 'Plugins', Icon: BlocksIcon, badgeClass: 'bg-indigo-500/18 text-indigo-600 dark:text-indigo-400' },
  { id: 'engines', label: 'Coding engines', Icon: PlugIcon, badgeClass: 'bg-orange-500/18 text-orange-600 dark:text-orange-400' },
  { id: 'router', label: 'ND Router', Icon: GridIcon, badgeClass: 'bg-cyan-500/18 text-cyan-600 dark:text-cyan-400' },
  { id: 'presets', label: 'Agent presets', Icon: SparkIcon, badgeClass: 'bg-rose-500/18 text-rose-600 dark:text-rose-400' },
]

const GENERAL_SUB_TABS: { id: GeneralSubTab; label: string }[] = [
  { id: 'runtime', label: 'Runtime' },
  { id: 'workspace', label: 'Workspace' },
  { id: 'browser', label: 'Browser' },
  { id: 'privacy', label: 'Privacy' },
  { id: 'shortcuts', label: 'Shortcuts' },
  { id: 'about', label: 'About' },
]

export function SettingsPane({
  theme,
  onSelectTheme,
  workspace,
  onWorkspaceChanged,
  harness,
  browser,
  onError,
  onOpenBrowser,
  tab,
  onSelectTab,
  subTab: propSubTab,
  onSelectSubTab,
  capabilitySubTab,
  onSelectCapabilitySubTab,
  enginesSubTab: propEnginesSubTab,
  onSelectEnginesSubTab,
  routerSubTab,
  onSelectRouterSubTab,
  onOpenSession,
  extensionsExtra,
}: SettingsPaneProps) {
  const [internalSubTab, setInternalSubTab] = useState<GeneralSubTab>(generalSubTabFromLocation)
  const [search, setSearch] = useState('')

  const activeSubTab = propSubTab ?? internalSubTab
  const handleSelectSubTab = (selected: GeneralSubTab): void => {
    if (onSelectSubTab) {
      onSelectSubTab(selected)
    } else {
      setInternalSubTab(selected)
    }
  }

  const results = searchSettings(search)
  const openSearchResult = (entry: SettingsSearchEntry): void => {
    onSelectTab(entry.tab)
    if (entry.subTab) handleSelectSubTab(entry.subTab)
    if (entry.capabilitySubTab && onSelectCapabilitySubTab) onSelectCapabilitySubTab(entry.capabilitySubTab)
    if (entry.enginesSubTab && onSelectEnginesSubTab) onSelectEnginesSubTab(entry.enginesSubTab)
    if (entry.routerSubTab && onSelectRouterSubTab) onSelectRouterSubTab(entry.routerSubTab)
    setSearch('')
  }

  const activeTabLabel = TABS.find((item) => item.id === tab)?.label ?? 'Settings'

  return (
    <section
      aria-label="Settings"
      className="grid h-full w-full grid-cols-[238px_minmax(0,1fr)] min-h-0 min-w-0 bg-surface-0"
    >
      <aside className="flex min-h-0 flex-col gap-3 border-r border-border-soft bg-sidebar/85 px-3 py-3.5 backdrop-blur-2xl">
        <div className="relative shrink-0">
          <SearchIcon className="pointer-events-none absolute left-2.5 top-1/2 size-3.5 -translate-y-1/2 text-faint" />
          <input
            aria-label="Search settings"
            placeholder="Search settings"
            value={search}
            onChange={(event) => setSearch(event.target.value)}
            onKeyDown={(event) => {
              if (event.key === 'Escape') setSearch('')
              if (event.key === 'Enter' && results[0]) openSearchResult(results[0])
            }}
            spellCheck={false}
            className="h-[32px] w-full rounded-[9px] border border-input bg-inset pl-8 pr-7 text-[12.5px] text-foreground shadow-[inset_0_1px_2px_rgba(0,0,0,0.12)] outline-none placeholder:text-faint focus:border-ring focus:bg-surface-1 focus:ring-[3px] focus:ring-ring/25"
          />
          {search.trim() ? (
            <button
              type="button"
              aria-label="Clear search"
              onClick={() => setSearch('')}
              className="absolute right-1.5 top-1/2 grid size-5 -translate-y-1/2 place-items-center rounded-full text-faint transition-colors hover:bg-accent hover:text-foreground [&_svg]:size-3"
            >
              <CloseIcon />
            </button>
          ) : null}
        </div>
        {search.trim() ? (
          <div aria-label="Settings search results" className="flex min-h-0 flex-1 flex-col gap-0.5 overflow-auto">
            {results.length ? results.map((entry) => (
              <button
                key={entry.id}
                className="flex w-full flex-col items-start gap-0.5 rounded-[9px] px-2.5 py-2 text-left transition-colors hover:bg-accent"
                onClick={() => openSearchResult(entry)}
              >
                <span className="text-[12.5px] font-medium text-strong">{entry.title}</span>
                <span className="text-[11px] text-faint">{entry.section}</span>
              </button>
            )) : (
              <p className="px-2.5 py-2 text-[11.5px] text-faint">No settings match “{search.trim()}”.</p>
            )}
          </div>
        ) : (
          <nav
            role="tablist"
            aria-label="Settings sections"
            aria-orientation="vertical"
            className="flex min-h-0 flex-1 flex-col gap-0.5 overflow-auto"
          >
            {TABS.map(({ id, label, Icon, badgeClass }) => {
              const active = tab === id
              return (
                <button
                  key={id}
                  role="tab"
                  aria-selected={active}
                  className={cn(
                    'flex shrink-0 items-center gap-2.5 rounded-[9px] px-2.5 py-[7px] text-left text-[13px] font-medium transition-all duration-150',
                    active
                      ? 'bg-primary text-primary-foreground font-semibold shadow-[0_1px_3px_rgba(10,132,255,0.28),inset_0_1px_0_rgba(255,255,255,0.22)]'
                      : 'text-soft hover:bg-accent hover:text-strong',
                  )}
                  onClick={() => onSelectTab(id)}
                >
                  <span
                    className={cn(
                      'grid size-[22px] shrink-0 place-items-center rounded-[6px] [&_svg]:size-[13px]',
                      active ? 'bg-white/20 text-primary-foreground' : badgeClass,
                    )}
                  >
                    <Icon />
                  </span>
                  <span className="truncate">{label}</span>
                </button>
              )
            })}
          </nav>
        )}
      </aside>

      {/* Single-row grid: gives every tab surface a definite height so its own overflow-auto scrolls. */}
      <div className="grid min-h-0 min-w-0 grid-rows-[auto_minmax(0,1fr)] overflow-hidden">
        <header className="flex shrink-0 flex-wrap items-center justify-between gap-3 border-b border-border-soft bg-surface-0/85 px-[28px] py-3 backdrop-blur-xl">
          <h1 className="m-0 text-[17px] font-semibold tracking-[-0.02em] text-strong">{activeTabLabel}</h1>
          {tab === 'general' ? (
            <nav
              role="tablist"
              aria-label="General sub-tabs"
              className="flex shrink-0 gap-0.5 rounded-[9px] border border-border-soft bg-(--segmented-track) p-[2.5px] shadow-[inset_0_1px_2px_rgba(0,0,0,0.10)]"
            >
              {GENERAL_SUB_TABS.map(({ id, label }) => (
                <button
                  key={id}
                  role="tab"
                  aria-selected={activeSubTab === id}
                  className={cn(
                    'rounded-[7px] border px-3 py-1 text-[12px] font-medium transition-all duration-150',
                    activeSubTab === id
                      ? 'border-(--segmented-thumb-border) bg-(--segmented-thumb) text-strong shadow-(--segmented-thumb-shadow)'
                      : 'border-transparent text-muted-foreground hover:text-foreground',
                  )}
                  onClick={() => handleSelectSubTab(id)}
                >
                  {label}
                </button>
              ))}
            </nav>
          ) : null}
        </header>

        <div className="grid min-h-0 min-w-0 grid-rows-[minmax(0,1fr)] overflow-hidden">
          {tab === 'models' ? (
            <ModelSettings onError={onError} />
          ) : tab === 'capabilities' ? (
            <CapabilitySettings
              onError={onError}
              {...(capabilitySubTab !== undefined ? { subTab: capabilitySubTab } : {})}
              {...(onSelectCapabilitySubTab !== undefined ? { onSelectSubTab: onSelectCapabilitySubTab } : {})}
            />
          ) : tab === 'extensions' ? (
            <div className="min-h-0 overflow-auto px-[28px] pb-[42px] pt-4">
              {extensionsExtra ?? (
                <p className="mt-6 text-[12px] text-faint">ND extension packages appear here once the extension runtime is available in this environment.</p>
              )}
            </div>
          ) : tab === 'plugins' ? (
            <div className="min-h-0 overflow-auto">
              <div className="mx-auto w-full max-w-[1040px] px-[28px] pt-5">
                <SuperagentPrototypeCard onError={onError} onOpenBrowser={onOpenBrowser} />
              </div>
              <ExtensionSettings onError={onError} />
            </div>
          ) : tab === 'engines' ? (
            <EngineSettings
              onError={onError}
              {...(propEnginesSubTab !== undefined ? { subTab: propEnginesSubTab } : {})}
              {...(onSelectEnginesSubTab !== undefined ? { onSelectSubTab: onSelectEnginesSubTab } : {})}
            />
          ) : tab === 'router' ? (
            <RouterSettings
              onError={onError}
              onSelectTab={onSelectTab}
              {...(routerSubTab !== undefined ? { subTab: routerSubTab } : {})}
              {...(onSelectRouterSubTab !== undefined ? { onSelectSubTab: onSelectRouterSubTab } : {})}
            />
          ) : tab === 'presets' ? (
            <PresetSettings onError={onError} {...(onOpenSession ? { onOpenSession } : {})} />
          ) : tab === 'appearance' ? (
            <div className="min-h-0 overflow-auto px-[28px] pb-[42px] pt-2">
              <AppearanceSettings theme={theme} onSelectTheme={onSelectTheme} />
            </div>
          ) : (
            <div className="min-h-0 overflow-auto px-[28px] pb-[42px] pt-2">
              {activeSubTab === 'runtime' && <RuntimeSettings harness={harness} onError={onError} />}
              {activeSubTab === 'workspace' && (
                <WorkspaceSettings workspace={workspace} onWorkspaceChanged={onWorkspaceChanged} onError={onError} />
              )}
              {activeSubTab === 'browser' && (
                <BrowserSettings browser={browser} onError={onError} onOpenBrowser={onOpenBrowser} />
              )}
              {activeSubTab === 'privacy' && <PromptShieldSettings onError={onError} />}
              {activeSubTab === 'shortcuts' && <ShortcutSettings onError={onError} />}
              {activeSubTab === 'about' && (
                <AboutSettings workspace={workspace} harness={harness} browser={browser} onError={onError} />
              )}
            </div>
          )}
        </div>
      </div>
    </section>
  )
}

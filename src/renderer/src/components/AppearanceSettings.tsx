import type { ThemeMode, ThemeState } from '../../../shared/contracts'
import { SettingsRow, SettingsSection, rowDesc, rowStack, rowTitle } from './settings-primitives'
import { cn } from '../lib/utils'

interface AppearanceSettingsProps {
  theme: ThemeState | null
  onSelectTheme(mode: ThemeMode): void
}

const THEME_OPTIONS: { mode: ThemeMode; label: string }[] = [
  { mode: 'light', label: 'Light' },
  { mode: 'dark', label: 'Dark' },
  { mode: 'system', label: 'System' },
]

function ThemePreviewCard({ mode }: { mode: ThemeMode }) {
  if (mode === 'light') {
    return (
      <div className="relative h-[50px] w-[76px] overflow-hidden rounded-[8px] border border-black/12 bg-gradient-to-br from-[#dce8ff] via-[#eef3ff] to-[#dfe4f0] p-1.5">
        <div className="flex h-full w-full flex-col overflow-hidden rounded-[5px] border border-black/10 bg-white shadow-sm">
          <div className="flex items-center gap-1 border-b border-black/8 bg-[#f3f3f6] px-1.5 py-1">
            <span className="size-1.5 rounded-full bg-[#ff5f57]" />
            <span className="size-1.5 rounded-full bg-[#febc2e]" />
            <span className="size-1.5 rounded-full bg-[#28c840]" />
          </div>
          <div className="flex flex-1 gap-1 p-1">
            <div className="w-3.5 rounded-[2px] bg-[#ececef]" />
            <div className="flex-1 rounded-[2px] bg-[#f7f7fa]" />
          </div>
        </div>
      </div>
    )
  }
  if (mode === 'dark') {
    return (
      <div className="relative h-[50px] w-[76px] overflow-hidden rounded-[8px] border border-white/14 bg-gradient-to-br from-[#1b2842] via-[#171c26] to-[#111318] p-1.5">
        <div className="flex h-full w-full flex-col overflow-hidden rounded-[5px] border border-white/12 bg-[#1c1d22] shadow-sm">
          <div className="flex items-center gap-1 border-b border-white/10 bg-[#25262c] px-1.5 py-1">
            <span className="size-1.5 rounded-full bg-[#ff5f57]" />
            <span className="size-1.5 rounded-full bg-[#febc2e]" />
            <span className="size-1.5 rounded-full bg-[#28c840]" />
          </div>
          <div className="flex flex-1 gap-1 p-1">
            <div className="w-3.5 rounded-[2px] bg-white/10" />
            <div className="flex-1 rounded-[2px] bg-white/5" />
          </div>
        </div>
      </div>
    )
  }
  return (
    <div className="relative h-[50px] w-[76px] overflow-hidden rounded-[8px] border border-border-strong">
      <div className="absolute inset-y-0 left-0 w-1/2 overflow-hidden bg-gradient-to-br from-[#dce8ff] to-[#eef3ff] p-1.5 pr-0">
        <div className="flex h-full w-[64px] flex-col overflow-hidden rounded-l-[5px] border border-r-0 border-black/10 bg-white">
          <div className="flex items-center gap-1 border-b border-black/8 bg-[#f3f3f6] px-1.5 py-1">
            <span className="size-1.5 rounded-full bg-[#ff5f57]" />
            <span className="size-1.5 rounded-full bg-[#febc2e]" />
          </div>
          <div className="m-1 flex-1 rounded-[2px] bg-[#ececef]" />
        </div>
      </div>
      <div className="absolute inset-y-0 right-0 w-1/2 overflow-hidden bg-gradient-to-br from-[#1b2842] to-[#111318] p-1.5 pl-0">
        <div className="ml-auto flex h-full w-[32px] flex-col overflow-hidden rounded-r-[5px] border border-l-0 border-white/12 bg-[#1c1d22]">
          <div className="h-[11px] border-b border-white/10 bg-[#25262c]" />
          <div className="m-1 flex-1 rounded-[2px] bg-white/8" />
        </div>
      </div>
    </div>
  )
}

/** Appearance tab: follow the OS, or pin light or dark mode. */
export function AppearanceSettings({ theme, onSelectTheme }: AppearanceSettingsProps) {
  return (
    <SettingsSection title="Appearance" className="mt-3.5">
      <SettingsRow className="items-start py-4">
        <div className={rowStack}>
          <strong className={rowTitle}>Theme</strong>
          <span className={rowDesc}>Follow the OS, or pin light or dark mode.</span>
        </div>
        <div role="radiogroup" aria-label="Theme" className="flex shrink-0 items-center gap-3">
          {THEME_OPTIONS.map(({ mode, label }) => {
            const active = theme?.mode === mode
            return (
              <button
                key={mode}
                type="button"
                role="radio"
                aria-checked={active}
                aria-label={label}
                title={label}
                className="group flex flex-col items-center gap-1.5 outline-none"
                onClick={() => onSelectTheme(mode)}
              >
                <span
                  className={cn(
                    'rounded-[10px] p-0.5 transition-all duration-150',
                    active
                      ? 'ring-2 ring-primary ring-offset-2 ring-offset-surface-1'
                      : 'opacity-85 group-hover:opacity-100',
                  )}
                >
                  <ThemePreviewCard mode={mode} />
                </span>
                <span
                  className={cn(
                    'text-[11.5px] font-medium transition-colors',
                    active ? 'font-semibold text-strong' : 'text-muted-foreground group-hover:text-foreground',
                  )}
                >
                  {label}
                </span>
              </button>
            )
          })}
        </div>
      </SettingsRow>
    </SettingsSection>
  )
}

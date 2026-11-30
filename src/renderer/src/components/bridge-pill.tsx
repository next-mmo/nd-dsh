import type { ReactNode } from 'react'
import { cn } from '../lib/utils'

interface BridgePillProps {
  state?: 'ready' | 'binding' | 'unavailable' | (string & {}) | undefined
  onClick?: (() => void) | undefined
  title?: string | undefined
  children: ReactNode
  className?: string
}

// Status pill describing the pinned browser/agent bridge; rendered as a
// button when clickable (clear selection / finish annotation).
export function BridgePill({ state, onClick, title, children, className }: BridgePillProps) {
  const classes = cn(
    'inline-flex h-[24px] shrink-0 items-center gap-1.5 rounded-full border border-border-soft bg-surface-1/85 px-2.5 text-[10.5px] font-medium whitespace-nowrap text-soft shadow-[0_1px_2px_rgba(0,0,0,0.06),var(--glass-rim)]',
    '[&>span]:size-[6px] [&>span]:shrink-0 [&>span]:rounded-full [&>span]:bg-faint',
    state === 'ready' && '[&>span]:bg-primary',
    state === 'binding' && '[&>span]:bg-info',
    state === 'unavailable' && 'border-destructive/40 bg-destructive/10 text-destructive [&>span]:bg-destructive',
    onClick && 'transition-colors hover:border-(--border-focus) hover:text-foreground',
    className,
  )

  if (onClick) {
    return (
      <button type="button" title={title} onClick={onClick} className={classes}>
        <span />
        {children}
      </button>
    )
  }
  return (
    <span title={title} className={classes}>
      <span />
      {children}
    </span>
  )
}

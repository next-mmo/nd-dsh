import type { ButtonHTMLAttributes } from 'react'
import { cn } from '../lib/utils'

interface TitlebarIconButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  active?: boolean
}

// 28px ghost icon button used across the draggable titlebar; every instance
// must stay click-through inside the drag region (app-no-drag).
export function TitlebarIconButton({ className, active = false, type = 'button', ...props }: TitlebarIconButtonProps) {
  return (
    <button
      type={type}
      className={cn(
        'app-no-drag grid size-[28px] shrink-0 place-items-center rounded-[7px] text-faint transition-[background-color,color,box-shadow] duration-150',
        'hover:bg-accent hover:text-foreground active:scale-[0.96]',
        'disabled:pointer-events-none disabled:opacity-45',
        '[&_svg]:size-3.5',
        active && 'bg-primary/12 text-primary shadow-[inset_0_0_0_1px_rgba(var(--primary-rgb),0.18)] hover:bg-primary/15 hover:text-primary',
        className,
      )}
      {...props}
    />
  )
}

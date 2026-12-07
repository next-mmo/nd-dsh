import type { DshEventFrame } from '../shared/contracts.js'

const BACKGROUND_DROPPED_EVENT_TYPES = new Set([
  'assistant/chunk',
  'assistant/message',
  'agent/thought',
  'agent/reasoning',
  'agent/status',
  'tool/call',
  'tool/result',
])

export const MAX_VISIBLE_SESSIONS = 16

/**
 * Tracks which chat sessions are currently visible in the renderer (either a
 * single active chat or multiple panes in Split View) so live streaming deltas
 * reach every visible pane while hidden/background sessions stay throttled.
 */
export class SessionSubscriptionTracker {
  private readonly subscribed = new Set<string>()

  selectSingle(sessionId: string | undefined): void {
    this.subscribed.clear()
    const trimmed = sessionId?.trim()
    if (trimmed) this.subscribed.add(trimmed)
  }

  setVisible(sessionIds: readonly string[]): void {
    this.subscribed.clear()
    for (const raw of sessionIds) {
      const trimmed = raw.trim()
      if (!trimmed) continue
      this.subscribed.add(trimmed)
      if (this.subscribed.size >= MAX_VISIBLE_SESSIONS) break
    }
  }

  visibleSessionIds(): string[] {
    return [...this.subscribed]
  }

  has(sessionId: string): boolean {
    return this.subscribed.has(sessionId)
  }

  shouldDropFrame(frame: DshEventFrame, isOrganizationRun: (sessionId: string) => boolean): boolean {
    const sessionId = frame.sessionId
    if (sessionId === undefined) return false
    if (this.subscribed.has(sessionId)) return false
    const isBackgroundSession = this.subscribed.size > 0 || isOrganizationRun(sessionId)
    if (!isBackgroundSession) return false
    return frame.kind === 'session-event'
      && frame.event !== undefined
      && BACKGROUND_DROPPED_EVENT_TYPES.has(frame.event.type)
  }
}

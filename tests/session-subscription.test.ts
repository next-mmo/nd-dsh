import { describe, expect, it } from 'vitest'
import type { DshEventFrame } from '../src/shared/contracts.js'
import { SessionSubscriptionTracker } from '../src/main/session-subscription.js'

function sessionEvent(sessionId: string, type: string): DshEventFrame {
  return {
    kind: 'session-event',
    sessionId,
    event: { type, seq: 1, time: 1, data: {} },
  }
}

describe('SessionSubscriptionTracker', () => {
  it('forwards live streaming deltas for all visible split panes while dropping hidden sessions', () => {
    const tracker = new SessionSubscriptionTracker()
    tracker.setVisible(['pane-1', 'pane-2', 'pane-3'])

    const streamingTypes = [
      'assistant/chunk',
      'assistant/message',
      'agent/thought',
      'agent/reasoning',
      'agent/status',
      'tool/call',
      'tool/result',
    ]

    for (const type of streamingTypes) {
      expect(tracker.shouldDropFrame(sessionEvent('pane-1', type), () => false)).toBe(false)
      expect(tracker.shouldDropFrame(sessionEvent('pane-2', type), () => false)).toBe(false)
      expect(tracker.shouldDropFrame(sessionEvent('pane-3', type), () => false)).toBe(false)
      expect(tracker.shouldDropFrame(sessionEvent('hidden-4', type), () => false)).toBe(true)
    }

    // Non-delta frames for background sessions still pass through (status, user turns, errors).
    expect(tracker.shouldDropFrame({ kind: 'session-status', sessionId: 'hidden-4', running: true }, () => false)).toBe(false)
    expect(tracker.shouldDropFrame(sessionEvent('hidden-4', 'user/message'), () => false)).toBe(false)
    expect(tracker.shouldDropFrame({ kind: 'agent-error', sessionId: 'hidden-4', message: 'boom' }, () => false)).toBe(false)
  })

  it('preserves single-session backward compatibility via selectSingle', () => {
    const tracker = new SessionSubscriptionTracker()
    tracker.selectSingle('single-1')
    expect(tracker.visibleSessionIds()).toEqual(['single-1'])
    expect(tracker.shouldDropFrame(sessionEvent('single-1', 'assistant/chunk'), () => false)).toBe(false)
    expect(tracker.shouldDropFrame(sessionEvent('other-2', 'assistant/chunk'), () => false)).toBe(true)

    tracker.selectSingle(undefined)
    expect(tracker.visibleSessionIds()).toEqual([])
  })

  it('keeps draft personal sessions streaming when nothing is selected while dropping background org runs', () => {
    const tracker = new SessionSubscriptionTracker()
    tracker.setVisible([])

    expect(tracker.shouldDropFrame(sessionEvent('draft-session', 'assistant/chunk'), () => false)).toBe(false)
    expect(tracker.shouldDropFrame(sessionEvent('org-run-session', 'assistant/chunk'), (id) => id === 'org-run-session')).toBe(true)
  })

  it('trims, dedupes, and caps visible session subscriptions', () => {
    const tracker = new SessionSubscriptionTracker()
    tracker.setVisible([' s1 ', '', 's1', 's2', ...Array.from({ length: 20 }, (_, i) => `extra-${i}`)])
    expect(tracker.visibleSessionIds()).toHaveLength(16)
    expect(tracker.has('s1')).toBe(true)
    expect(tracker.has('s2')).toBe(true)
  })
})

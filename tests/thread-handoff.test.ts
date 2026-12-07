import { describe, expect, it } from 'vitest'
import type { ThreadEntry } from '../src/shared/chat-types.js'
import {
  DEFAULT_HANDOFF_MAX_CHARS,
  IMPLEMENT_MODE_PERMISSION_MODE,
  PLAN_MODE_PERMISSION_MODE,
  buildApprovePlanPrompt,
  buildThreadHandoffCapsule,
  hasHandoffContent,
  isCompletedPlanEntryInThread,
  isCompletedPlanMessage,
  isPlanModePrompt,
  stripPlanModeWrapper,
  wrapPlanModePrompt,
} from '../src/renderer/src/lib/thread-handoff.js'

function userEntry(id: string, text: string): ThreadEntry {
  return { kind: 'user', id, text }
}

function assistantEntry(id: string, text: string, streaming?: boolean): ThreadEntry {
  return { kind: 'assistant', id, text, ...(streaming !== undefined ? { streaming } : {}) }
}

describe('buildThreadHandoffCapsule', () => {
  it('preserves goal, engine metadata, branch/worktree, changed files, latest checkpoint, and recent turns', () => {
    const entries: ThreadEntry[] = [
      userEntry('u1', 'Add per-thread worktree isolation and wire checkpoints into the composer.'),
      assistantEntry('a1', 'Inspected GitService and ChatPanel. Found checkpoint backend ready in Rust.'),
      { kind: 'tool', id: 't1', name: 'fs_read', status: 'done', result: 'ok' },
      userEntry('u2', 'Now hand off to Codex to finish the unit tests.'),
      assistantEntry('a2', 'Prepared the IPC contracts and pending UI hooks.'),
    ]

    const capsule = buildThreadHandoffCapsule({
      entries,
      sourceEngine: 'Claude Code',
      targetEngine: 'Codex',
      sessionId: 'sess-42',
      branch: 'feat/thread-worktrees',
      worktreePath: 'C:/repo/.nd-worktrees/sess-42',
      changedFiles: ['src/main/git/git-service.ts', 'src/renderer/src/components/ChatPanel.tsx', 'src/main/git/git-service.ts'],
      latestCheckpointId: 'chk-9f3a12',
      latestCheckpointLabel: 'Before composer refactor',
      nextInstruction: 'Finish remaining tests and verify typecheck.',
    })

    expect(capsule.prompt).toContain('[Thread Handoff: Claude Code -> Codex]')
    expect(capsule.prompt).toContain('## Goal')
    expect(capsule.prompt).toContain('Add per-thread worktree isolation')
    expect(capsule.prompt).toContain('- Branch: feat/thread-worktrees')
    expect(capsule.prompt).toContain('- Worktree: C:/repo/.nd-worktrees/sess-42')
    expect(capsule.prompt).toContain('- Latest checkpoint: chk-9f3a12 (Before composer refactor)')
    expect(capsule.prompt).toContain('- Source session: sess-42')
    expect(capsule.prompt).toContain('## Changed Files (2)')
    expect(capsule.prompt).toContain('- src/main/git/git-service.ts')
    expect(capsule.prompt).toContain('## Recent Turns (4 of 4)')
    expect(capsule.prompt).toContain('## Next Step')
    expect(capsule.prompt).toContain('Finish remaining tests and verify typecheck.')
    // Chronological order inside Recent Turns
    expect(capsule.prompt.indexOf('User: Add per-thread worktree isolation')).toBeLessThan(
      capsule.prompt.indexOf('Assistant: Prepared the IPC contracts'),
    )
    expect(capsule.changedFilesCount).toBe(2)
    expect(capsule.includedTurns).toBe(4)
    expect(capsule.omittedTurns).toBe(0)
    expect(capsule.totalTurns).toBe(4)
    expect(capsule.truncated).toBe(false)
    expect(capsule.charCount).toBe(capsule.prompt.length)
    expect(capsule.charCount).toBeLessThanOrEqual(DEFAULT_HANDOFF_MAX_CHARS)
  })

  it('strictly enforces custom maxChars budget and retains the newest turns when truncating', () => {
    const entries: ThreadEntry[] = []
    for (let i = 1; i <= 14; i += 1) {
      entries.push(userEntry(`u${i}`, `Turn ${i} user request: ${'alpha '.repeat(40)}`))
      entries.push(assistantEntry(`a${i}`, `Turn ${i} assistant reply: ${'beta '.repeat(60)}`))
    }

    const manyFiles = Array.from({ length: 40 }, (_, i) => `src/module-${i}/index.ts`)
    const maxChars = 1_200
    const capsule = buildThreadHandoffCapsule({
      entries,
      sourceEngine: 'ND Agent',
      targetEngine: 'Gemini',
      branch: 'main',
      changedFiles: manyFiles,
      latestCheckpointId: 'chk-latest',
      maxChars,
    })

    expect(capsule.prompt.length).toBeLessThanOrEqual(maxChars)
    expect(capsule.charCount).toBe(capsule.prompt.length)
    expect(capsule.truncated).toBe(true)
    expect(capsule.totalTurns).toBe(28)
    expect(capsule.includedTurns).toBeGreaterThan(0)
    expect(capsule.omittedTurns).toBe(capsule.totalTurns - capsule.includedTurns)
    // Latest turn should survive ahead of oldest turns
    expect(capsule.prompt).toContain('Turn 14 assistant reply')
    expect(capsule.prompt).not.toContain('Turn 2 assistant reply')
  })

  it('strictly honors tiny budgets without overflowing', () => {
    const entries: ThreadEntry[] = [
      userEntry('u1', 'Refactor the entire authentication pipeline and add OAuth PKCE support.'),
      assistantEntry('a1', 'Started auditing token storage and session refresh paths.'),
    ]
    const capsule = buildThreadHandoffCapsule({
      entries,
      branch: 'feat/auth-pkce',
      worktreePath: '/tmp/wt/auth',
      changedFiles: ['src/auth.ts', 'src/session.ts'],
      latestCheckpointId: 'chk-1',
      maxChars: 240,
    })

    expect(capsule.prompt.length).toBeLessThanOrEqual(240)
    expect(capsule.charCount).toBe(capsule.prompt.length)
    expect(capsule.truncated).toBe(true)
  })

  it('strips Plan Mode wrapper boilerplate when extracting goal and turns for handoff', () => {
    const wrapped = wrapPlanModePrompt('Design the review cockpit diff parser', { branch: 'feat/review' })
    const capsule = buildThreadHandoffCapsule({
      entries: [
        userEntry('u1', wrapped),
        assistantEntry('a1', '## Implementation Plan\n1. Add diff parser\n2. Add inline comment rail'),
      ],
      sourceEngine: 'Claude Code',
      targetEngine: 'Codex',
    })

    expect(capsule.goal).toBe('Design the review cockpit diff parser')
    expect(capsule.prompt).not.toContain('[ND Plan Mode — Read-Only Planning]')
    expect(capsule.prompt).toContain('User: Design the review cockpit diff parser')
  })

  it('detects whether a thread has meaningful handoff content', () => {
    expect(hasHandoffContent([])).toBe(false)
    expect(hasHandoffContent([
      { kind: 'notice', id: 'n1', text: 'Session started' },
      userEntry('u1', '   '),
    ])).toBe(false)
    expect(hasHandoffContent([userEntry('u1', 'Fix failing build')])).toBe(true)
    expect(hasHandoffContent([assistantEntry('a1', 'Ready to help')])).toBe(true)
  })
})

describe('Plan Mode helpers', () => {
  it('wraps user prompts with read-only structured plan instructions idempotently', () => {
    expect(PLAN_MODE_PERMISSION_MODE).toBe('read-only')
    expect(IMPLEMENT_MODE_PERMISSION_MODE).toBe('workspace-write')
    expect(wrapPlanModePrompt('   ')).toBe('')

    const wrapped = wrapPlanModePrompt('Add dark/light theme parity to ProjectScriptsBar', {
      branch: 'feat/scripts-bar',
      focusFiles: ['src/renderer/src/components/ProjectScriptsBar.tsx'],
    })

    expect(isPlanModePrompt(wrapped)).toBe(true)
    expect(wrapped).toContain('read-only')
    expect(wrapped).toContain('## Implementation Plan')
    expect(wrapped).toContain('Branch: feat/scripts-bar')
    expect(wrapped).toContain('Focus files: src/renderer/src/components/ProjectScriptsBar.tsx')
    expect(stripPlanModeWrapper(wrapped)).toBe('Add dark/light theme parity to ProjectScriptsBar')

    // Idempotent if called again on an already-wrapped prompt
    expect(wrapPlanModePrompt(wrapped)).toBe(wrapped)
  })

  it('builds an approval prompt with optional extra guidance and bounded plan reference', () => {
    const basic = buildApprovePlanPrompt()
    expect(basic).toContain('Plan approved')
    expect(basic).toContain('Execute the approved plan')

    const detailed = buildApprovePlanPrompt({
      extraNotes: 'Skip the E2E run until Wave 2.',
      planText: '1. Create module\n2. Add tests\n' + 'x'.repeat(600),
      maxPlanExcerptChars: 220,
    })
    expect(detailed).toContain('Additional guidance:\nSkip the E2E run until Wave 2.')
    expect(detailed).toContain('Approved plan reference:')
    expect(detailed).toContain('… [plan truncated]')
  })

  it('recognizes completed plan responses and ignores streaming, non-assistant, or error turns', () => {
    const structuredPlan = [
      '## Implementation Plan',
      '1. Add `thread-handoff.ts` with bounded capsule builder.',
      '2. Add `ProjectScriptsBar.tsx` with theme-aware pills.',
      '## Verification',
      '- Run `pnpm typecheck` and `pnpm test`.',
    ].join('\n')

    expect(isCompletedPlanMessage(userEntry('u1', structuredPlan))).toBe(false)
    expect(isCompletedPlanMessage(assistantEntry('a1', structuredPlan, true))).toBe(false)
    expect(isCompletedPlanMessage(assistantEntry('a2', 'Short reply'))).toBe(false)
    expect(isCompletedPlanMessage(assistantEntry('a3', 'Error: API key missing for provider route.', false), { planModeTurn: true })).toBe(false)

    // Standalone heuristic detects structured plan headings + steps
    expect(isCompletedPlanMessage(assistantEntry('a4', structuredPlan, false))).toBe(true)
    // Explicit non-plan turn suppresses false positives
    expect(isCompletedPlanMessage(assistantEntry('a4', structuredPlan, false), { planModeTurn: false })).toBe(false)
    // Explicit plan-mode turn accepts concise non-error plans even without strict markdown headings
    expect(isCompletedPlanMessage(
      assistantEntry('a5', 'Here is my plan: first update command-registry.ts, then integrate into TerminalDock.tsx and add unit tests.'),
      { planModeTurn: true },
    )).toBe(true)
  })

  it('detects completed plan entries in a thread from the preceding wrapped user prompt', () => {
    const thread: ThreadEntry[] = [
      userEntry('u1', wrapPlanModePrompt('Refactor TerminalDock header')),
      { kind: 'tool', id: 't1', name: 'fs_read', status: 'done' },
      assistantEntry('a1', 'Plan: inspect TerminalDock, add ProjectScriptsBar strip, wire Fix in chat callback.'),
      userEntry('u2', 'Thanks, looks good!'),
      assistantEntry('a2', 'Glad to help! Let me know if you need anything else today.'),
    ]

    expect(isCompletedPlanEntryInThread(thread, 2)).toBe(true)
    expect(isCompletedPlanEntryInThread(thread, 4)).toBe(false)
    expect(isCompletedPlanEntryInThread(thread, 4, true)).toBe(true)
    expect(isCompletedPlanEntryInThread(thread, 0)).toBe(false)
  })
})

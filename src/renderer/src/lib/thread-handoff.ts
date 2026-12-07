import type { ThreadEntry } from '../../../shared/chat-types.js'

/** Default upper bound for a generated engine-handoff capsule prompt. */
export const DEFAULT_HANDOFF_MAX_CHARS = 6_000
/** Default maximum number of recent user/assistant turns included in a capsule. */
export const DEFAULT_HANDOFF_MAX_RECENT_TURNS = 8
/** Default cap for how many changed file paths are listed individually. */
export const DEFAULT_HANDOFF_MAX_FILES = 25

/** Permission mode enforced while Plan Mode is active (engine-agnostic). */
export const PLAN_MODE_PERMISSION_MODE = 'read-only' as const
/** Permission mode applied when the user approves a plan for implementation. */
export const IMPLEMENT_MODE_PERMISSION_MODE = 'workspace-write' as const

const PLAN_MODE_HEADER = '[ND Plan Mode — Read-Only Planning]'
const PLAN_MODE_REQUEST_MARKER = '### User Request'

export interface ThreadHandoffInput {
  /** Thread entries from the source session. */
  entries: readonly ThreadEntry[]
  /** Explicit goal override; defaults to the first non-empty user turn. */
  goal?: string | undefined
  /** Human-readable label of the engine being handed off from. */
  sourceEngine?: string | undefined
  /** Human-readable label of the target engine receiving this capsule. */
  targetEngine?: string | undefined
  /** Source session id for traceability. */
  sessionId?: string | undefined
  /** Active Git branch name, if known. */
  branch?: string | undefined
  /** Active worktree path for this thread, if isolated in a worktree. */
  worktreePath?: string | undefined
  /** Workspace root fallback when no dedicated worktree path is set. */
  workspaceRoot?: string | undefined
  /** Relative paths of changed/untracked files in the thread or repository. */
  changedFiles?: readonly string[] | undefined
  /** Latest hidden-ref checkpoint id associated with this thread. */
  latestCheckpointId?: string | undefined
  /** Optional human-readable label for the latest checkpoint. */
  latestCheckpointLabel?: string | undefined
  /** Optional immediate instruction to append for the target engine. */
  nextInstruction?: string | undefined
  /** Hard character budget for the generated handoff prompt (default: 6000). */
  maxChars?: number | undefined
  /** Maximum number of recent conversational turns to include (default: 8). */
  maxRecentTurns?: number | undefined
  /** Maximum number of changed file paths to list individually (default: 25). */
  maxChangedFiles?: number | undefined
}

export interface ThreadHandoffCapsule {
  /** Bounded structured prompt ready to seed the target engine session. */
  prompt: string
  /** Concise extracted goal for UI confirmation copy. */
  goal: string
  /** Number of recent turns included in `prompt`. */
  includedTurns: number
  /** Number of conversational turns omitted due to count or char budget. */
  omittedTurns: number
  /** Total non-empty conversational turns found in the source thread. */
  totalTurns: number
  /** Number of deduplicated changed files referenced in the capsule. */
  changedFilesCount: number
  /** True when any section or turn was trimmed to stay within `maxChars`. */
  truncated: boolean
  /** Exact length of `prompt` (`prompt.length`). */
  charCount: number
}

interface ConversationalTurn {
  role: 'User' | 'Assistant'
  text: string
}

/**
 * Returns true when a thread has at least one meaningful user or assistant
 * message worth preserving across an engine switch.
 */
export function hasHandoffContent(entries: readonly ThreadEntry[]): boolean {
  return extractConversationalTurns(entries).length > 0
}

/**
 * Builds a bounded, engine-agnostic handoff capsule from an existing thread so
 * switching engines preserves goal, workspace/worktree state, changed files,
 * latest checkpoint id, and recent turns without blowing context windows.
 */
export function buildThreadHandoffCapsule(input: ThreadHandoffInput): ThreadHandoffCapsule {
  const rawMax = input.maxChars ?? DEFAULT_HANDOFF_MAX_CHARS
  const budget = Number.isFinite(rawMax) && rawMax > 0
    ? Math.max(1, Math.floor(rawMax))
    : DEFAULT_HANDOFF_MAX_CHARS
  const maxRecentTurns = Math.max(
    1,
    Math.floor(input.maxRecentTurns ?? DEFAULT_HANDOFF_MAX_RECENT_TURNS),
  )
  const maxChangedFiles = Math.max(
    1,
    Math.floor(input.maxChangedFiles ?? DEFAULT_HANDOFF_MAX_FILES),
  )

  const turns = extractConversationalTurns(input.entries)
  const firstUserTurn = turns.find((turn) => turn.role === 'User')
  const rawGoal = normalizeBlock(input.goal ?? firstUserTurn?.text ?? '')
  const goal = clipText(rawGoal || 'Continue the active thread.', Math.min(480, Math.max(80, Math.floor(budget * 0.25))))
  let truncated = rawGoal.length > goal.length

  const files = deduplicateNonEmpty(input.changedFiles ?? [])
  const sourceLabel = input.sourceEngine?.trim()
  const targetLabel = input.targetEngine?.trim()
  const headingParts: string[] = ['Thread Handoff']
  if (sourceLabel && targetLabel) headingParts.push(`${sourceLabel} -> ${targetLabel}`)
  else if (targetLabel) headingParts.push(`to ${targetLabel}`)
  else if (sourceLabel) headingParts.push(`from ${sourceLabel}`)

  const headerLines = [
    `[${headingParts.join(': ')}]`,
    'Continue this task without repeating completed work. Verify current files on disk before editing.',
  ]

  const stateLines: string[] = []
  const branch = input.branch?.trim()
  const worktreePath = input.worktreePath?.trim()
  const workspaceRoot = input.workspaceRoot?.trim()
  const checkpointId = input.latestCheckpointId?.trim()
  const checkpointLabel = input.latestCheckpointLabel?.trim()
  const sessionId = input.sessionId?.trim()

  if (branch) stateLines.push(`- Branch: ${branch}`)
  if (worktreePath) stateLines.push(`- Worktree: ${worktreePath}`)
  else if (workspaceRoot) stateLines.push(`- Workspace: ${workspaceRoot}`)
  if (checkpointId) {
    stateLines.push(
      checkpointLabel
        ? `- Latest checkpoint: ${checkpointId} (${checkpointLabel})`
        : `- Latest checkpoint: ${checkpointId}`,
    )
  }
  if (sessionId) stateLines.push(`- Source session: ${sessionId}`)

  const nextInstruction = normalizeBlock(input.nextInstruction ?? '')

  // Build static sections first, progressively shrinking file lists if needed
  // so metadata + goal always survive before allocating space to recent turns.
  const buildStaticPrompt = (
    goalText: string,
    fileLimit: number,
    includeState: boolean,
    includeNext: boolean,
  ): { prefix: string; suffix: string; filesTrimmed: boolean } => {
    const sections: string[] = [headerLines.join('\n')]
    sections.push(`## Goal\n${goalText}`)

    if (includeState && stateLines.length > 0) {
      sections.push(`## Workspace & State\n${stateLines.join('\n')}`)
    }

    let filesTrimmed = false
    if (files.length > 0 && fileLimit > 0) {
      const shown = files.slice(0, fileLimit)
      const omitted = files.length - shown.length
      const lines = shown.map((file) => `- ${file}`)
      if (omitted > 0) {
        lines.push(`- … (+${omitted} more)`)
        filesTrimmed = true
      }
      sections.push(`## Changed Files (${files.length})\n${lines.join('\n')}`)
    } else if (files.length > 0) {
      sections.push(`## Changed Files (${files.length})\n- ${files.length} file(s) modified`)
      filesTrimmed = true
    }

    const prefix = sections.join('\n\n')
    const suffix = includeNext && nextInstruction ? `\n\n## Next Step\n${nextInstruction}` : ''
    return { prefix, suffix, filesTrimmed }
  }

  let fileLimit = Math.min(files.length, maxChangedFiles)
  let currentGoal = goal
  let staticParts = buildStaticPrompt(currentGoal, fileLimit, true, true)

  if (staticParts.filesTrimmed) truncated = true

  // Reserve a modest turn budget if possible; if static metadata alone is large,
  // shrink file list and goal before dropping turns.
  const minTurnReserve = turns.length > 0 ? Math.min(240, Math.floor(budget * 0.35)) : 0
  if (staticParts.prefix.length + staticParts.suffix.length + minTurnReserve > budget && fileLimit > 5) {
    fileLimit = 5
    staticParts = buildStaticPrompt(currentGoal, fileLimit, true, true)
    truncated = true
  }
  if (staticParts.prefix.length + staticParts.suffix.length + minTurnReserve > budget && fileLimit > 0) {
    fileLimit = 0
    staticParts = buildStaticPrompt(currentGoal, fileLimit, true, true)
    truncated = true
  }
  if (staticParts.prefix.length + staticParts.suffix.length > budget) {
    const allowedGoal = Math.max(40, budget - (staticParts.prefix.length - currentGoal.length) - staticParts.suffix.length - 16)
    if (allowedGoal < currentGoal.length) {
      currentGoal = clipText(currentGoal, allowedGoal)
      staticParts = buildStaticPrompt(currentGoal, fileLimit, true, true)
      truncated = true
    }
  }

  // Fit as many recent turns as possible inside the remaining character budget,
  // preferring the newest turns and presenting them in chronological order.
  const candidateTurns = turns.slice(-maxRecentTurns)
  if (candidateTurns.length < turns.length) truncated = true

  const turnSectionHeader = (included: number, total: number): string =>
    `\n\n## Recent Turns (${included} of ${total})\n`

  const maxHeaderOverhead = turnSectionHeader(turns.length, turns.length).length + 4
  const remainingForTurns = budget - staticParts.prefix.length - staticParts.suffix.length - maxHeaderOverhead

  const selectedReversed: string[] = []
  let usedTurnChars = 0

  if (candidateTurns.length > 0 && remainingForTurns >= 32) {
    // Cap each turn so a single giant assistant message does not starve newer context.
    const perTurnSoftCap = Math.max(120, Math.min(1_200, Math.floor(remainingForTurns * 0.6)))
    for (let index = candidateTurns.length - 1; index >= 0; index -= 1) {
      const turn = candidateTurns[index]
      if (!turn) continue
      const separatorCost = selectedReversed.length > 0 ? 1 : 0
      const available = remainingForTurns - usedTurnChars - separatorCost
      if (available < 28) {
        truncated = true
        break
      }
      const prefix = `${turn.role}: `
      const maxBody = Math.min(perTurnSoftCap, available - prefix.length)
      if (maxBody < 16) {
        truncated = true
        break
      }
      const singleLineBody = compactWhitespace(turn.text)
      const clippedBody = clipText(singleLineBody, maxBody, '… [truncated]')
      if (clippedBody.length < singleLineBody.length) truncated = true
      const formatted = `${prefix}${clippedBody}`
      selectedReversed.push(formatted)
      usedTurnChars += separatorCost + formatted.length
    }
  } else if (candidateTurns.length > 0) {
    truncated = true
  }

  const includedTurnLines = selectedReversed.reverse()
  const includedTurns = includedTurnLines.length
  const omittedTurns = Math.max(0, turns.length - includedTurns)
  if (omittedTurns > 0) truncated = true

  let prompt = staticParts.prefix
  if (includedTurns > 0) {
    prompt += `${turnSectionHeader(includedTurns, turns.length)}${includedTurnLines.join('\n')}`
  }
  prompt += staticParts.suffix

  // Hard invariant: never exceed `budget` characters under any input.
  if (prompt.length > budget) {
    prompt = clipText(prompt, budget)
    truncated = true
  }

  return {
    prompt,
    goal: currentGoal,
    includedTurns,
    omittedTurns,
    totalTurns: turns.length,
    changedFilesCount: files.length,
    truncated,
    charCount: prompt.length,
  }
}

export interface PlanModePromptOptions {
  /** Optional workspace/branch hint so the plan stays grounded in the current checkout. */
  branch?: string | undefined
  /** Optional relative file paths already relevant to the request. */
  focusFiles?: readonly string[] | undefined
}

/**
 * Wraps a user prompt with structured, engine-agnostic Plan Mode instructions
 * (`read-only` exploration -> concrete implementation plan -> wait for approval).
 * Idempotent: already-wrapped prompts are returned unchanged.
 */
export function wrapPlanModePrompt(userPrompt: string, options?: PlanModePromptOptions): string {
  const trimmed = userPrompt.trim()
  if (!trimmed) return ''
  if (isPlanModePrompt(trimmed)) return trimmed

  const contextLines: string[] = []
  const branch = options?.branch?.trim()
  if (branch) contextLines.push(`- Branch: ${branch}`)
  const focusFiles = deduplicateNonEmpty(options?.focusFiles ?? []).slice(0, 10)
  if (focusFiles.length > 0) contextLines.push(`- Focus files: ${focusFiles.join(', ')}`)

  const parts: string[] = [
    PLAN_MODE_HEADER,
    [
      'You are in **Plan Mode** (read-only). Do **not** edit files, write patches, or run mutating commands yet.',
      'Inspect the codebase as needed and respond with a concise, actionable plan using this structure:',
      '## Implementation Plan',
      '1. Concrete numbered steps in execution order (naming the exact files/symbols to touch).',
      '## Risks & Edge Cases',
      '- Key constraints, regressions, or open questions to watch out for.',
      '## Verification',
      '- Exact commands or checks to run after implementation.',
      'Stop after presenting the plan and wait for user approval before making changes.',
    ].join('\n'),
  ]

  if (contextLines.length > 0) {
    parts.push(`### Context\n${contextLines.join('\n')}`)
  }

  parts.push(`${PLAN_MODE_REQUEST_MARKER}\n${trimmed}`)
  return parts.join('\n\n')
}

/** Detects whether a user prompt was wrapped by `wrapPlanModePrompt`. */
export function isPlanModePrompt(text: string): boolean {
  return text.trimStart().startsWith(PLAN_MODE_HEADER)
}

/** Extracts the original user request from a Plan Mode wrapped prompt. */
export function stripPlanModeWrapper(text: string): string {
  const trimmed = text.trim()
  if (!isPlanModePrompt(trimmed)) return trimmed
  const markerIndex = trimmed.indexOf(PLAN_MODE_REQUEST_MARKER)
  if (markerIndex < 0) return trimmed.slice(PLAN_MODE_HEADER.length).trim()
  return trimmed.slice(markerIndex + PLAN_MODE_REQUEST_MARKER.length).trim()
}

export interface ApprovePlanPromptOptions {
  /** Optional plan text to reference when approving after a long gap or handoff. */
  planText?: string | undefined
  /** Optional extra user adjustments applied while approving the plan. */
  extraNotes?: string | undefined
  /** Maximum characters of `planText` to embed when supplied (default: 2400). */
  maxPlanExcerptChars?: number | undefined
}

/**
 * Builds the engine-agnostic execution prompt sent when the user clicks
 * **Approve Plan & Implement** (after switching from `read-only` to `workspace-write`).
 */
export function buildApprovePlanPrompt(options?: ApprovePlanPromptOptions): string {
  const lines: string[] = [
    'Plan approved. Switch from planning to implementation now.',
    'Execute the approved plan step by step, keep edits minimal and clean, run the planned verification checks, and report the concrete results.',
  ]

  const notes = options?.extraNotes?.trim()
  if (notes) {
    lines.push('', `Additional guidance:\n${notes}`)
  }

  const rawPlan = options?.planText?.trim()
  if (rawPlan) {
    const cap = Math.max(200, Math.floor(options?.maxPlanExcerptChars ?? 2_400))
    const excerpt = clipText(rawPlan, cap, '\n… [plan truncated]')
    lines.push('', `Approved plan reference:\n${excerpt}`)
  }

  return lines.join('\n')
}

export interface CompletedPlanCheckOptions {
  /**
   * True when the preceding user turn was sent in Plan Mode; false when known
   * not to be a Plan Mode turn. When omitted, falls back to structural plan
   * detection on the assistant message itself.
   */
  planModeTurn?: boolean | undefined
}

const ERROR_ONLY_RESPONSE = /^(?:error|failed|unable to|cannot|can't|sorry,?\s+i\s+(?:cannot|can't)|api key|authentication failed|rate limit|timed out)\b/i
const PLAN_HEADING_PATTERN = /(?:^|\n)\s*(?:#{1,4}\s+|\*\*)(?:implementation\s+plan|proposed\s+plan|execution\s+plan|action\s+plan|plan\s+overview|plan)\b/i
const NUMBERED_STEP_PATTERN = /(?:^|\n)\s*(?:\d+[.)]|-\s+\[\s*\])\s+\S+/g

/**
 * Determines whether a thread entry is a completed plan response eligible for
 * the 1-click **Approve Plan & Implement** action.
 */
export function isCompletedPlanMessage(
  entry: ThreadEntry,
  options?: CompletedPlanCheckOptions,
): boolean {
  if (entry.kind !== 'assistant') return false
  if (entry.streaming === true) return false

  const text = entry.text.trim()
  if (text.length < 24) return false
  if (ERROR_ONLY_RESPONSE.test(text) && !PLAN_HEADING_PATTERN.test(text)) return false

  if (options?.planModeTurn === false) return false
  if (options?.planModeTurn === true) return true

  // Standalone structural check when caller didn't pass explicit turn mode:
  // require a plan heading plus at least two actionable steps.
  if (!PLAN_HEADING_PATTERN.test(text)) return false
  const steps = text.match(NUMBERED_STEP_PATTERN)
  return (steps?.length ?? 0) >= 2
}

/**
 * Thread-level convenience helper for `ChatPanel`: checks whether `entries[index]`
 * is a completed plan message by inspecting the nearest preceding user turn for
 * a Plan Mode wrapper (or falling back to `planModeActive` when specified).
 */
export function isCompletedPlanEntryInThread(
  entries: readonly ThreadEntry[],
  index: number,
  planModeActive?: boolean,
): boolean {
  const entry = entries[index]
  if (!entry || entry.kind !== 'assistant') return false

  let precedingUserText: string | null = null
  for (let cursor = index - 1; cursor >= 0; cursor -= 1) {
    const candidate = entries[cursor]
    if (!candidate) continue
    if (candidate.kind === 'user') {
      precedingUserText = candidate.text
      break
    }
  }

  if (precedingUserText !== null && isPlanModePrompt(precedingUserText)) {
    return isCompletedPlanMessage(entry, { planModeTurn: true })
  }
  if (planModeActive === true) {
    return isCompletedPlanMessage(entry, { planModeTurn: true })
  }
  return isCompletedPlanMessage(entry)
}

function extractConversationalTurns(entries: readonly ThreadEntry[]): ConversationalTurn[] {
  const turns: ConversationalTurn[] = []
  for (const entry of entries) {
    if (entry.kind === 'user') {
      const cleaned = stripPlanModeWrapper(entry.text).trim()
      if (cleaned) turns.push({ role: 'User', text: cleaned })
    } else if (entry.kind === 'assistant') {
      const cleaned = entry.text.trim()
      if (cleaned) turns.push({ role: 'Assistant', text: cleaned })
    }
  }
  return turns
}

function deduplicateNonEmpty(values: readonly string[]): string[] {
  const seen = new Set<string>()
  const result: string[] = []
  for (const raw of values) {
    const trimmed = raw.trim()
    if (!trimmed || seen.has(trimmed)) continue
    seen.add(trimmed)
    result.push(trimmed)
  }
  return result
}

function normalizeBlock(value: string): string {
  return value.replace(/\r\n/g, '\n').trim()
}

function compactWhitespace(value: string): string {
  return value.replace(/\s+/g, ' ').trim()
}

function clipText(value: string, maxChars: number, ellipsis = '…'): string {
  if (maxChars <= 0) return ''
  if (value.length <= maxChars) return value
  if (maxChars <= ellipsis.length) return value.slice(0, maxChars)
  return `${value.slice(0, maxChars - ellipsis.length).trimEnd()}${ellipsis}`
}

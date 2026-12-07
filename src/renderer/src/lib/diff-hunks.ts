import {
  assessDiffRisk,
  type DiffRiskFootprint,
  type OrganizationDiffRiskAssessment,
} from '../../../shared/diff-risk.js'

export type DiffViewMode = 'unified' | 'split'
export type DiffLineSide = 'old' | 'new'
export type DiffLineKind = 'context' | 'add' | 'remove' | 'meta'

export interface DiffLine {
  kind: DiffLineKind
  oldLine: number | null
  newLine: number | null
  /** Line content without the leading unified diff sigil (`+`, `-`, or space). */
  content: string
  /** Original raw line from the unified diff patch. */
  raw: string
}

export interface DiffHunk {
  header: string
  oldStart: number
  oldCount: number
  newStart: number
  newCount: number
  section: string
  lines: DiffLine[]
}

export interface ParsedUnifiedDiff {
  hunks: DiffHunk[]
  headers: string[]
  additions: number
  deletions: number
  binary: boolean
}

export interface SplitDiffRow {
  left: DiffLine | null
  right: DiffLine | null
}

export interface InlineDiffComment {
  id: string
  path: string
  side: DiffLineSide
  startLine: number
  endLine: number
  snippet: string
  body: string
  createdAt: number
}

export interface ReviewFileFootprintInput {
  path: string
  additions?: number
  deletions?: number
  binary?: boolean
}

const HUNK_HEADER_RE = /^@@\s+-(\d+)(?:,(\d+))?\s+\+(\d+)(?:,(\d+))?\s+@@(.*)$/

/**
 * Parse a unified diff (`git diff`) string into structured hunks with exact
 * old/new line numbers, addition/deletion counts, and binary detection.
 */
export function parseUnifiedDiff(patch: string): ParsedUnifiedDiff {
  const normalized = patch.replace(/\r\n/g, '\n')
  if (!normalized.trim()) {
    return { hunks: [], headers: [], additions: 0, deletions: 0, binary: false }
  }

  const rawLines = normalized.split('\n')
  // Drop trailing empty line produced by final newline in git diff output.
  if (rawLines.length > 0 && rawLines[rawLines.length - 1] === '') {
    rawLines.pop()
  }

  const headers: string[] = []
  const hunks: DiffHunk[] = []
  let currentHunk: DiffHunk | null = null
  let oldLine = 0
  let newLine = 0
  let additions = 0
  let deletions = 0
  let binary = false

  for (const raw of rawLines) {
    if (raw.startsWith('Binary files ') || raw === 'GIT binary patch') {
      binary = true
      if (!currentHunk) headers.push(raw)
      continue
    }

    const hunkMatch = HUNK_HEADER_RE.exec(raw)
    if (hunkMatch) {
      oldLine = Number(hunkMatch[1] ?? '0')
      const oldCount = hunkMatch[2] !== undefined ? Number(hunkMatch[2]) : 1
      newLine = Number(hunkMatch[3] ?? '0')
      const newCount = hunkMatch[4] !== undefined ? Number(hunkMatch[4]) : 1
      const section = (hunkMatch[5] ?? '').trim()
      currentHunk = {
        header: raw,
        oldStart: oldLine,
        oldCount,
        newStart: newLine,
        newCount,
        section,
        lines: [],
      }
      hunks.push(currentHunk)
      continue
    }

    if (!currentHunk) {
      headers.push(raw)
      continue
    }

    if (raw.startsWith('\\')) {
      currentHunk.lines.push({
        kind: 'meta',
        oldLine: null,
        newLine: null,
        content: raw,
        raw,
      })
      continue
    }

    if (raw.startsWith('+')) {
      additions += 1
      currentHunk.lines.push({
        kind: 'add',
        oldLine: null,
        newLine,
        content: raw.slice(1),
        raw,
      })
      newLine += 1
      continue
    }

    if (raw.startsWith('-')) {
      deletions += 1
      currentHunk.lines.push({
        kind: 'remove',
        oldLine,
        newLine: null,
        content: raw.slice(1),
        raw,
      })
      oldLine += 1
      continue
    }

    // Context line (leading space or blank context line inside a hunk).
    currentHunk.lines.push({
      kind: 'context',
      oldLine,
      newLine,
      content: raw.startsWith(' ') ? raw.slice(1) : raw,
      raw,
    })
    oldLine += 1
    newLine += 1
  }

  return { hunks, headers, additions, deletions, binary }
}

/**
 * Align a unified diff hunk into side-by-side rows for Split mode.
 * Contiguous remove+add blocks are paired row-by-row; unbalanced lines pad the
 * shorter side with `null`.
 */
export function buildSplitDiffRows(hunk: DiffHunk): SplitDiffRow[] {
  const rows: SplitDiffRow[] = []
  let index = 0
  const lines = hunk.lines

  while (index < lines.length) {
    const line = lines[index]
    if (!line) break

    if (line.kind === 'context') {
      rows.push({ left: line, right: line })
      index += 1
      continue
    }

    if (line.kind === 'meta') {
      rows.push({ left: line, right: line })
      index += 1
      continue
    }

    // Collect contiguous remove lines followed by contiguous add lines.
    const removed: DiffLine[] = []
    const added: DiffLine[] = []

    while (index < lines.length) {
      const candidate = lines[index]
      if (!candidate || candidate.kind !== 'remove') break
      removed.push(candidate)
      index += 1
    }

    while (index < lines.length) {
      const candidate = lines[index]
      if (!candidate || candidate.kind !== 'add') break
      added.push(candidate)
      index += 1
    }

    const pairCount = Math.max(removed.length, added.length)
    for (let offset = 0; offset < pairCount; offset += 1) {
      rows.push({
        left: removed[offset] ?? null,
        right: added[offset] ?? null,
      })
    }
  }

  return rows
}

/** Normalize an unordered pair of line numbers into `[startLine, endLine]`. */
export function normalizeLineRange(a: number, b: number): { startLine: number; endLine: number } {
  const safeA = Math.max(1, Math.round(a))
  const safeB = Math.max(1, Math.round(b))
  return safeA <= safeB
    ? { startLine: safeA, endLine: safeB }
    : { startLine: safeB, endLine: safeA }
}

/**
 * Extract the code snippet covering `[startLine, endLine]` on `side` from a
 * parsed diff, bounded to `maxLines` lines so review prompts stay concise.
 */
export function extractLineSnippet(
  diff: ParsedUnifiedDiff,
  side: DiffLineSide,
  startLine: number,
  endLine: number,
  maxLines = 12,
): string {
  const range = normalizeLineRange(startLine, endLine)
  const collected: string[] = []

  for (const hunk of diff.hunks) {
    for (const line of hunk.lines) {
      const num = side === 'old' ? line.oldLine : line.newLine
      if (num === null) continue
      if (num < range.startLine || num > range.endLine) continue
      const prefix = line.kind === 'add' ? '+' : line.kind === 'remove' ? '-' : ' '
      collected.push(`${prefix}${line.content}`)
      if (collected.length >= maxLines) return collected.join('\n')
    }
  }

  return collected.join('\n')
}

/**
 * Format inline diff comments into a structured, file-grouped prompt ready to
 * send directly to the active coding agent (`path:Lstart-Lend` + snippet + note).
 */
export function formatReviewCommentsPrompt(
  comments: readonly InlineDiffComment[],
  options: { heading?: string } = {},
): string {
  const valid = comments
    .map((comment) => ({
      ...comment,
      path: comment.path.replace(/\\/g, '/').trim(),
      body: comment.body.trim(),
      snippet: comment.snippet.trimEnd(),
      ...normalizeLineRange(comment.startLine, comment.endLine),
    }))
    .filter((comment) => comment.path.length > 0 && comment.body.length > 0)

  if (valid.length === 0) return ''

  const sorted = [...valid].sort((a, b) => {
    const pathCmp = a.path.localeCompare(b.path)
    if (pathCmp !== 0) return pathCmp
    if (a.startLine !== b.startLine) return a.startLine - b.startLine
    if (a.endLine !== b.endLine) return a.endLine - b.endLine
    return a.createdAt - b.createdAt
  })

  const heading = options.heading?.trim()
    || `Please address these ${sorted.length === 1 ? 'review comment' : `${sorted.length} review comments`} across the current diff:`

  const blocks = sorted.map((comment, index) => {
    const lineRef = comment.startLine === comment.endLine
      ? `L${comment.startLine}`
      : `L${comment.startLine}-L${comment.endLine}`
    const sideNote = comment.side === 'old' ? ' (removed lines)' : ''
    const header = `${index + 1}. \`${comment.path}:${lineRef}\`${sideNote}`
    const snippetBlock = comment.snippet
      ? `\n\`\`\`diff\n${comment.snippet}\n\`\`\``
      : ''
    return `${header}${snippetBlock}\nFeedback: ${comment.body}`
  })

  return `${heading}\n\n${blocks.join('\n\n')}`
}

/**
 * Evaluate deterministic diff risk across all changed files in the Review
 * Cockpit using ND's shared `assessDiffRisk` floor.
 */
export function assessReviewFilesRisk(
  files: readonly ReviewFileFootprintInput[],
  options: { fingerprint?: string; exact?: boolean; assessedAt?: number } = {},
): OrganizationDiffRiskAssessment {
  const normalizedPaths = files
    .map((file) => file.path.replace(/\\/g, '/').trim())
    .filter(Boolean)

  let hasLineCounts = false
  let totalChangedLines = 0
  let binary = false
  for (const file of files) {
    if (file.binary) binary = true
    if (typeof file.additions === 'number' || typeof file.deletions === 'number') {
      hasLineCounts = true
      totalChangedLines += Math.max(0, file.additions ?? 0) + Math.max(0, file.deletions ?? 0)
    }
  }

  const fingerprint = options.fingerprint
    ?? `review:${[...new Set(normalizedPaths)].sort().join('|')}:${hasLineCounts ? totalChangedLines : 'na'}:${binary ? 'bin' : 'txt'}`

  const footprint: DiffRiskFootprint = {
    files: normalizedPaths,
    changedLines: hasLineCounts ? totalChangedLines : null,
    binary,
    fingerprint,
    exact: options.exact ?? true,
  }

  return assessDiffRisk(
    footprint,
    undefined,
    options.assessedAt !== undefined ? { assessedAt: options.assessedAt } : {},
  )
}

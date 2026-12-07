import { describe, expect, it } from 'vitest'
import {
  assessReviewFilesRisk,
  buildSplitDiffRows,
  extractLineSnippet,
  formatReviewCommentsPrompt,
  normalizeLineRange,
  parseUnifiedDiff,
  type InlineDiffComment,
} from '../src/renderer/src/lib/diff-hunks.js'

const SAMPLE_PATCH = [
  'diff --git a/src/app.ts b/src/app.ts',
  'index 1111111..2222222 100644',
  '--- a/src/app.ts',
  '+++ b/src/app.ts',
  '@@ -10,6 +10,7 @@ export function run() {',
  ' const a = 1',
  '-const b = 2',
  '-const c = 3',
  '+const b = 20',
  '+const c = 30',
  '+const d = 40',
  ' return a + b',
  '\\ No newline at end of file',
  '',
].join('\n')

describe('diff-hunks parser, split alignment, inline comments, and risk assessment', () => {
  it('parses unified diff hunks with exact old/new line numbers and counts', () => {
    const parsed = parseUnifiedDiff(SAMPLE_PATCH)
    expect(parsed.binary).toBe(false)
    expect(parsed.additions).toBe(3)
    expect(parsed.deletions).toBe(2)
    expect(parsed.headers).toHaveLength(4)
    expect(parsed.hunks).toHaveLength(1)

    const hunk = parsed.hunks[0]!
    expect(hunk.oldStart).toBe(10)
    expect(hunk.oldCount).toBe(6)
    expect(hunk.newStart).toBe(10)
    expect(hunk.newCount).toBe(7)
    expect(hunk.section).toBe('export function run() {')

    expect(hunk.lines.map((l) => [l.kind, l.oldLine, l.newLine, l.content])).toEqual([
      ['context', 10, 10, 'const a = 1'],
      ['remove', 11, null, 'const b = 2'],
      ['remove', 12, null, 'const c = 3'],
      ['add', null, 11, 'const b = 20'],
      ['add', null, 12, 'const c = 30'],
      ['add', null, 13, 'const d = 40'],
      ['context', 13, 14, 'return a + b'],
      ['meta', null, null, '\\ No newline at end of file'],
    ])
  })

  it('detects binary diffs and handles empty patches cleanly', () => {
    expect(parseUnifiedDiff('')).toEqual({
      hunks: [],
      headers: [],
      additions: 0,
      deletions: 0,
      binary: false,
    })

    const binary = parseUnifiedDiff('diff --git a/a.png b/a.png\nBinary files a/a.png and b/a.png differ\n')
    expect(binary.binary).toBe(true)
    expect(binary.hunks).toEqual([])
  })

  it('aligns contiguous remove/add runs side-by-side and pads unbalanced rows with null', () => {
    const parsed = parseUnifiedDiff(SAMPLE_PATCH)
    const rows = buildSplitDiffRows(parsed.hunks[0]!)

    expect(rows.map((row) => [
      row.left ? `${row.left.kind}:${row.left.oldLine ?? ''}:${row.left.content}` : null,
      row.right ? `${row.right.kind}:${row.right.newLine ?? ''}:${row.right.content}` : null,
    ])).toEqual([
      ['context:10:const a = 1', 'context:10:const a = 1'],
      ['remove:11:const b = 2', 'add:11:const b = 20'],
      ['remove:12:const c = 3', 'add:12:const c = 30'],
      [null, 'add:13:const d = 40'],
      ['context:13:return a + b', 'context:14:return a + b'],
      ['meta::\\ No newline at end of file', 'meta::\\ No newline at end of file'],
    ])
  })

  it('extracts snippets and formats single-line and multi-line review comments cleanly', () => {
    const parsed = parseUnifiedDiff(SAMPLE_PATCH)
    expect(normalizeLineRange(13, 11)).toEqual({ startLine: 11, endLine: 13 })

    const newSnippet = extractLineSnippet(parsed, 'new', 11, 13)
    expect(newSnippet).toBe('+const b = 20\n+const c = 30\n+const d = 40')

    const oldSnippet = extractLineSnippet(parsed, 'old', 11, 11)
    expect(oldSnippet).toBe('-const b = 2')

    const comments: InlineDiffComment[] = [
      {
        id: 'c2',
        path: 'src/b.ts',
        side: 'new',
        startLine: 5,
        endLine: 5,
        snippet: '+export const flag = true',
        body: 'Default this flag to false.',
        createdAt: 20,
      },
      {
        id: 'c1',
        path: 'src/app.ts',
        side: 'new',
        startLine: 13,
        endLine: 11,
        snippet: newSnippet,
        body: 'Avoid magic numbers here.',
        createdAt: 10,
      },
      {
        id: 'c3',
        path: 'src/app.ts',
        side: 'old',
        startLine: 11,
        endLine: 11,
        snippet: oldSnippet,
        body: 'Keep backward compat for `b`.',
        createdAt: 30,
      },
    ]

    const prompt = formatReviewCommentsPrompt(comments)
    expect(prompt).toContain('3 review comments')
    expect(prompt).toContain('1. `src/app.ts:L11` (removed lines)')
    expect(prompt).toContain('2. `src/app.ts:L11-L13`')
    expect(prompt).toContain('3. `src/b.ts:L5`')
    expect(prompt).toContain('Feedback: Avoid magic numbers here.')
    expect(prompt).toContain('Feedback: Default this flag to false.')
    expect(formatReviewCommentsPrompt([])).toBe('')
  })

  it('integrates with assessDiffRisk to classify low, medium, and high risk diffs', () => {
    const low = assessReviewFilesRisk(
      [{ path: 'README.md', additions: 4, deletions: 1 }],
      { assessedAt: 1_000 },
    )
    expect(low.level).toBe('low')
    expect(low.score).toBe(1)
    expect(low.changedLines).toBe(5)

    const medium = assessReviewFilesRisk(
      [{ path: 'src/renderer/src/components/DiffView.tsx', additions: 25, deletions: 5 }],
      { assessedAt: 1_000 },
    )
    expect(medium.level).toBe('medium')
    expect(medium.score).toBe(4)
    expect(medium.safeguards.length).toBeGreaterThan(0)

    const high = assessReviewFilesRisk(
      [{ path: 'src/main/security/auth-policy.ts', additions: 10, deletions: 2 }],
      { assessedAt: 1_000 },
    )
    expect(high.level).toBe('high')
    expect(high.score).toBe(7)
    expect(high.requiresHumanReview).toBe(true)
  })
})

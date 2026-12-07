import { useCallback, useEffect, useMemo, useState } from 'react'
import type { GitStatusSnapshot } from '../../../shared/contracts'
import {
  buildCompareUrl,
  generateGitShipDraftFromSnapshot,
  inferDefaultBaseBranch,
  type GitCreatePrResult,
  type GitPrStatus,
  type GitShipDesktopApiExtension,
  type GitShipResult,
} from '../../../shared/git-ship-draft'
import {
  CheckIcon,
  CopyIcon,
  ExternalIcon,
  GitIcon,
  ReloadIcon,
  ShieldIcon,
  SparkIcon,
  SpinnerIcon,
} from './Icons'
import { Badge } from './ui/badge'
import { Button } from './ui/button'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from './ui/dialog'
import { Input } from './ui/input'
import { Textarea } from './ui/textarea'
import { cn } from '../lib/utils'

export interface GitShipDialogProps {
  open: boolean
  onOpenChange(open: boolean): void
  snapshot: GitStatusSnapshot
  /** Optional diff line count if the caller already computed numstat. */
  changedLines?: number | null | undefined
  /** Optional binary diff flag if the caller already computed numstat. */
  binary?: boolean | undefined
  /** Optional remote URL if already resolved by the caller. */
  remoteUrl?: string | null | undefined
  /** Called whenever a stage/commit/push updates the repository snapshot. */
  onSnapshotChange?(snapshot: GitStatusSnapshot): void
  /** Called when a PR or compare URL should open in ND's canonical visible browser. */
  onOpenUrl?(url: string): void
}

type SecretScanStatus = 'idle' | 'scanning' | 'passed' | 'blocked'
type ShipActionKind = 'commit-push' | 'open-pr' | null

const SECRET_SCAN_BLOCK_PATTERN = /refusing to push.*(?:secret|sensitive credential)|secret scan failed/i

function getGitShipBridge(): GitShipDesktopApiExtension {
  const git = (window as { ndDsh?: { git?: unknown } }).ndDsh?.git
  return (git && typeof git === 'object' ? git : {}) as GitShipDesktopApiExtension
}

function errorMessage(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause)
}

export function GitShipDialog({
  open,
  onOpenChange,
  snapshot,
  changedLines,
  binary,
  remoteUrl: initialRemoteUrl,
  onSnapshotChange,
  onOpenUrl,
}: GitShipDialogProps) {
  const [prStatus, setPrStatus] = useState<GitPrStatus | null>(null)
  const [loadingStatus, setLoadingStatus] = useState(false)
  const [stageAll, setStageAll] = useState(false)
  const [baseBranch, setBaseBranch] = useState(() => inferDefaultBaseBranch(snapshot.branches))
  const [commitMessage, setCommitMessage] = useState('')
  const [prTitle, setPrTitle] = useState('')
  const [prBody, setPrBody] = useState('')
  const [draftPr, setDraftPr] = useState(false)
  const [runningAction, setRunningAction] = useState<ShipActionKind>(null)
  const [secretStatus, setSecretStatus] = useState<SecretScanStatus>('idle')
  const [errorText, setErrorText] = useState<string | null>(null)
  const [secretBlockedError, setSecretBlockedError] = useState<string | null>(null)
  const [shipResult, setShipResult] = useState<GitShipResult | null>(null)
  const [copiedUrl, setCopiedUrl] = useState(false)

  const resolvedRemoteUrl = prStatus?.remoteUrl ?? initialRemoteUrl ?? null

  const draft = useMemo(
    () =>
      generateGitShipDraftFromSnapshot(snapshot, {
        baseBranch,
        remoteUrl: resolvedRemoteUrl,
        changedLines,
        binary,
      }),
    [snapshot, baseBranch, resolvedRemoteUrl, changedLines, binary],
  )

  const hasUnstagedOrUntracked = snapshot.unstaged.length + snapshot.untracked.length > 0
  const hasStaged = snapshot.staged.length > 0
  const hasAnyWorkingChanges = hasStaged || hasUnstagedOrUntracked
  const willCommit = hasStaged || (stageAll && hasUnstagedOrUntracked)
  const hasConflicts = snapshot.conflicts.length > 0
  const hasRemote = snapshot.remotes.length > 0
  const isDetached = !snapshot.branch
  const sameAsBase = Boolean(snapshot.branch && baseBranch.trim() === snapshot.branch)

  const applyDraft = useCallback((nextBaseBranch?: string) => {
    const computed = generateGitShipDraftFromSnapshot(snapshot, {
      baseBranch: nextBaseBranch ?? baseBranch,
      remoteUrl: resolvedRemoteUrl,
      changedLines,
      binary,
    })
    setCommitMessage(computed.commitMessage)
    setPrTitle(computed.prTitle)
    setPrBody(computed.prBody)
  }, [snapshot, baseBranch, resolvedRemoteUrl, changedLines, binary])

  useEffect(() => {
    if (!open) return
    let active = true
    const defaultBase = inferDefaultBaseBranch(snapshot.branches)
    setBaseBranch(defaultBase)
    setStageAll(!hasStaged && hasUnstagedOrUntracked)
    setSecretStatus('idle')
    setErrorText(null)
    setSecretBlockedError(null)
    setShipResult(null)
    setCopiedUrl(false)

    const initialDraft = generateGitShipDraftFromSnapshot(snapshot, {
      baseBranch: defaultBase,
      remoteUrl: initialRemoteUrl ?? null,
      changedLines,
      binary,
    })
    setCommitMessage(initialDraft.commitMessage)
    setPrTitle(initialDraft.prTitle)
    setPrBody(initialDraft.prBody)

    const bridge = getGitShipBridge()
    if (typeof bridge.prStatus === 'function') {
      setLoadingStatus(true)
      void bridge
        .prStatus()
        .then((status) => {
          if (!active) return
          setPrStatus(status)
          if (status.defaultBaseBranch) {
            setBaseBranch(status.defaultBaseBranch)
          }
        })
        .catch(() => {
          if (active) setPrStatus(null)
        })
        .finally(() => {
          if (active) setLoadingStatus(false)
        })
    } else {
      setPrStatus(null)
      setLoadingStatus(false)
    }

    return () => {
      active = false
    }
    // Re-initialize form only when dialog opens.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [open])

  const openInCanonicalBrowser = useCallback(async (url: string) => {
    if (onOpenUrl) {
      onOpenUrl(url)
      return
    }
    try {
      await window.ndDsh.browser.navigate(url)
    } catch {
      // If embedded browser navigation is unavailable in a standalone test harness,
      // the URL remains clickable/copyable in the dialog success banner.
    }
  }, [onOpenUrl])

  const copyUrl = useCallback(async (url: string) => {
    try {
      await navigator.clipboard.writeText(url)
      setCopiedUrl(true)
      window.setTimeout(() => setCopiedUrl(false), 1_800)
    } catch {
      setCopiedUrl(false)
    }
  }, [])

  const runShip = useCallback(async (openPr: boolean) => {
    if (runningAction !== null) return
    setRunningAction(openPr ? 'open-pr' : 'commit-push')
    setErrorText(null)
    setSecretBlockedError(null)
    setShipResult(null)
    setSecretStatus('scanning')

    try {
      const bridge = getGitShipBridge()
      const trimmedCommit = commitMessage.trim()
      const trimmedTitle = prTitle.trim() || trimmedCommit.split(/\r?\n/)[0]?.trim() || ''
      const trimmedBase = baseBranch.trim() || inferDefaultBaseBranch(snapshot.branches)

      let result: GitShipResult
      if (typeof bridge.ship === 'function') {
        result = await bridge.ship({
          commitMessage: trimmedCommit,
          stageAll,
          push: true,
          openPr,
          prTitle: trimmedTitle,
          prBody,
          baseBranch: trimmedBase,
          draftPr,
        })
      } else {
        // Graceful fallback when Wave 2's git:ship IPC is not yet wired:
        // commit & push through existing window.ndDsh.git (which enforces assertNoCommittedSecrets).
        let current = snapshot
        let committed = false
        if (stageAll && hasUnstagedOrUntracked) {
          const paths = Array.from(new Set([
            ...current.unstaged.map((change) => change.path),
            ...current.untracked.map((change) => change.path),
          ]))
          if (paths.length > 0) {
            current = await window.ndDsh.git.stage(paths)
          }
        }
        if (current.staged.length > 0) {
          if (!trimmedCommit) {
            throw new Error('A commit message is required to commit staged changes.')
          }
          current = await window.ndDsh.git.commit(trimmedCommit)
          committed = true
        }
        current = await window.ndDsh.git.push()

        let pr: GitCreatePrResult | undefined
        if (openPr) {
          if (typeof bridge.createPr === 'function') {
            pr = await bridge.createPr({
              title: trimmedTitle,
              body: prBody,
              baseBranch: trimmedBase,
              ...(current.branch ? { headBranch: current.branch } : {}),
              draft: draftPr,
            })
          } else if (current.branch) {
            const fallbackCompare = buildCompareUrl({
              remoteUrl: resolvedRemoteUrl,
              headBranch: current.branch,
              baseBranch: trimmedBase,
              title: trimmedTitle,
              body: prBody,
            })
            if (fallbackCompare) {
              pr = {
                mode: 'compare-url',
                url: fallbackCompare,
                provider: prStatus?.provider ?? 'github',
                headBranch: current.branch,
                baseBranch: trimmedBase,
                fallbackReason: 'Opened compare URL in ND Browser.',
              }
            }
          }
        }

        result = {
          snapshot: current,
          committed,
          pushed: true,
          secretScanPassed: true,
          ...(pr ? { pr } : {}),
        }
      }

      setSecretStatus(result.secretScanPassed ? 'passed' : 'idle')
      setShipResult(result)
      onSnapshotChange?.(result.snapshot)

      if (result.pr?.url && result.pr.mode === 'compare-url') {
        await openInCanonicalBrowser(result.pr.url)
      }
    } catch (cause) {
      const msg = errorMessage(cause)
      if (SECRET_SCAN_BLOCK_PATTERN.test(msg)) {
        setSecretStatus('blocked')
        setSecretBlockedError(msg)
      } else {
        setSecretStatus('idle')
        setErrorText(msg)
      }
      // Refresh snapshot after partial steps (e.g. committed locally, push blocked by secret scan)
      try {
        const refreshed = await window.ndDsh.git.refresh()
        onSnapshotChange?.(refreshed)
      } catch {
        // Ignore refresh errors while surfacing the primary ship error.
      }
    } finally {
      setRunningAction(null)
    }
  }, [
    runningAction,
    commitMessage,
    prTitle,
    prBody,
    baseBranch,
    draftPr,
    stageAll,
    snapshot,
    hasUnstagedOrUntracked,
    resolvedRemoteUrl,
    prStatus?.provider,
    onSnapshotChange,
    openInCanonicalBrowser,
  ])

  const canPush =
    runningAction === null
    && !hasConflicts
    && hasRemote
    && !isDetached
    && (willCommit || (!hasAnyWorkingChanges && snapshot.ahead > 0) || (!hasAnyWorkingChanges && snapshot.heads.length > 0))
    && (!willCommit || commitMessage.trim().length > 0)

  const canOpenPr = canPush && !sameAsBase && prTitle.trim().length > 0

  const riskBadgeClass =
    draft.risk.level === 'low'
      ? 'border-success/35 bg-success/12 text-success'
      : draft.risk.level === 'medium'
        ? 'border-warning/35 bg-warning/12 text-warning'
        : 'border-destructive/35 bg-destructive/12 text-destructive'

  const secretBadgeClass =
    secretStatus === 'passed'
      ? 'border-success/35 bg-success/12 text-success'
      : secretStatus === 'blocked'
        ? 'border-destructive/40 bg-destructive/12 text-destructive'
        : 'border-primary/30 bg-primary/10 text-primary'

  const prTargetNote = loadingStatus
    ? 'Checking GitHub CLI (gh) authentication...'
    : prStatus
      ? prStatus.provider === 'gitlab'
        ? 'GitLab remote detected — will open a verified Merge Request compare URL in ND Browser.'
        : prStatus.ghAuthenticated && prStatus.provider === 'github'
          ? 'GitHub CLI (gh) authenticated — will create the pull request directly.'
          : prStatus.reason ?? 'GitHub CLI (gh) unavailable — will fall back to a verified compare URL in ND Browser.'
      : 'Will push through ND’s fail-closed secret scan and open a pull request or compare URL.'

  const busy = runningAction !== null

  return (
    <Dialog open={open} onOpenChange={(next) => { if (!busy) onOpenChange(next) }}>
      <DialogContent
        data-testid="git-ship-dialog"
        className="z-[70] flex max-h-[88vh] flex-col gap-0 overflow-hidden p-0 sm:max-w-[610px]"
      >
        <DialogHeader className="border-b border-border-soft px-5 py-4">
          <div className="flex items-center gap-2 pr-7">
            <span className="grid size-7 shrink-0 place-items-center rounded-lg border border-primary/25 bg-primary/10 text-primary">
              <GitIcon className="size-4" />
            </span>
            <div className="min-w-0 flex-1">
              <DialogTitle className="text-[15px]">Ship &amp; Open Pull Request</DialogTitle>
              <DialogDescription className="mt-0.5 flex flex-wrap items-center gap-1.5 text-[11.5px]">
                <span className="rounded bg-surface-2 px-1.5 py-0.5 font-mono text-[10.5px] text-soft">
                  {snapshot.branch ?? 'HEAD (detached)'}
                </span>
                <span className="text-faint">-&gt;</span>
                <span className="rounded bg-surface-2 px-1.5 py-0.5 font-mono text-[10.5px] text-soft">
                  {baseBranch.trim() || 'main'}
                </span>
                {prStatus?.remoteName ? (
                  <span className="text-faint">via {prStatus.remoteName}</span>
                ) : snapshot.remotes[0] ? (
                  <span className="text-faint">via {snapshot.remotes[0]}</span>
                ) : null}
              </DialogDescription>
            </div>
          </div>
        </DialogHeader>

        <div className="flex min-h-0 flex-1 flex-col gap-3.5 overflow-y-auto px-5 py-4">
          {/* Pre-flight Risk Gate + Push Secret Scan Strip */}
          <div className="grid gap-2.5 sm:grid-cols-2">
            <div
              data-testid="git-ship-risk-badge"
              data-risk-level={draft.risk.level}
              className="flex flex-col gap-1.5 rounded-xl border border-border-soft bg-surface-1 p-3"
            >
              <div className="flex items-center justify-between gap-2">
                <span className="text-[11px] font-semibold tracking-wide text-muted-foreground uppercase">
                  Risk Gate
                </span>
                <Badge variant="outline" className={cn('text-[10px] font-semibold uppercase', riskBadgeClass)}>
                  {draft.risk.level} · {draft.risk.score}/10
                </Badge>
              </div>
              <p className="m-0 text-[11.5px] leading-snug text-soft">{draft.risk.reason}</p>
              {draft.risk.safeguards.length > 1 ? (
                <ul className="m-0 list-disc space-y-0.5 pl-4 text-[10.5px] text-muted-foreground">
                  {draft.risk.safeguards.slice(1, 3).map((item) => (
                    <li key={item}>{item}</li>
                  ))}
                </ul>
              ) : null}
            </div>

            <div
              data-testid="git-ship-secret-status"
              data-secret-status={secretStatus}
              className="flex flex-col gap-1.5 rounded-xl border border-border-soft bg-surface-1 p-3"
            >
              <div className="flex items-center justify-between gap-2">
                <span className="inline-flex items-center gap-1 text-[11px] font-semibold tracking-wide text-muted-foreground uppercase">
                  <ShieldIcon className="size-3.5" />
                  Push Secret Scan
                </span>
                <Badge variant="outline" className={cn('text-[10px] font-semibold', secretBadgeClass)}>
                  {secretStatus === 'scanning' ? (
                    <>
                      <SpinnerIcon className="size-2.5" />
                      Scanning
                    </>
                  ) : secretStatus === 'passed' ? (
                    <>
                      <CheckIcon className="size-2.5" />
                      Passed
                    </>
                  ) : secretStatus === 'blocked' ? (
                    'Blocked'
                  ) : (
                    'Fail-Closed'
                  )}
                </Badge>
              </div>
              <p className="m-0 text-[11.5px] leading-snug text-soft">
                {secretStatus === 'passed'
                  ? 'Committed tree passed ND secret and sensitive-file checks before push.'
                  : secretStatus === 'blocked'
                    ? 'Push halted before upload because secret material or credential files were detected.'
                    : 'Every push is scanned by ND GitService for keys, tokens, and credential files.'}
              </p>
            </div>
          </div>

          {/* Working Tree Summary */}
          <div className="flex flex-col gap-2 rounded-xl border border-border-soft bg-surface-1 px-3 py-2.5">
            <div className="flex flex-wrap items-center gap-1.5 text-[11px]">
              <span className="font-semibold text-soft">Changes</span>
              <Badge variant="secondary" className="text-[10px]">
                {snapshot.staged.length} staged
              </Badge>
              <Badge variant="secondary" className="text-[10px]">
                {snapshot.unstaged.length} unstaged
              </Badge>
              <Badge variant="secondary" className="text-[10px]">
                {snapshot.untracked.length} untracked
              </Badge>
              {snapshot.conflicts.length > 0 ? (
                <Badge variant="destructive" className="text-[10px]">
                  {snapshot.conflicts.length} conflicts
                </Badge>
              ) : null}
              {snapshot.ahead > 0 ? (
                <Badge variant="outline" className="border-primary/30 bg-primary/10 text-[10px] text-primary">
                  ↑ {snapshot.ahead} ahead
                </Badge>
              ) : null}
              {draft.stats.changedLines !== null ? (
                <span className="ml-auto text-[10.5px] text-muted-foreground">
                  {draft.stats.changedLines} lines
                </span>
              ) : null}
            </div>

            {hasUnstagedOrUntracked ? (
              <label className="flex cursor-pointer items-center gap-2 text-[11.5px] text-soft select-none">
                <input
                  type="checkbox"
                  checked={stageAll}
                  disabled={busy}
                  onChange={(event) => setStageAll(event.target.checked)}
                  className="size-3.5 accent-primary"
                />
                <span>
                  Stage all unstaged &amp; untracked files ({snapshot.unstaged.length + snapshot.untracked.length}) before committing
                </span>
              </label>
            ) : !hasStaged ? (
              <p className="m-0 text-[11px] text-muted-foreground">
                Working tree is clean. Ship will push committed changes on <code className="font-mono">{snapshot.branch ?? 'HEAD'}</code>.
              </p>
            ) : null}
          </div>

          {/* Pre-flight blockers */}
          {hasConflicts ? (
            <div className="rounded-lg border border-destructive/35 bg-destructive/10 px-3 py-2 text-[11.5px] text-destructive">
              Resolve all {snapshot.conflicts.length} merge conflicts before shipping.
            </div>
          ) : null}
          {!hasRemote ? (
            <div className="rounded-lg border border-warning/35 bg-warning/10 px-3 py-2 text-[11.5px] text-warning">
              No Git remote is configured for this repository. Connect a remote before pushing or opening a PR.
            </div>
          ) : null}
          {isDetached ? (
            <div className="rounded-lg border border-warning/35 bg-warning/10 px-3 py-2 text-[11.5px] text-warning">
              HEAD is detached. Create or check out a branch before pushing or opening a PR.
            </div>
          ) : null}

          {/* Secret Scan Block Callout */}
          {secretBlockedError ? (
            <div
              role="alert"
              data-testid="git-ship-error"
              data-error-kind="secret-scan"
              className="flex flex-col gap-1 rounded-xl border border-destructive/45 bg-destructive/12 px-3.5 py-2.5 text-[12px] text-destructive"
            >
              <strong className="flex items-center gap-1.5 font-semibold">
                <ShieldIcon className="size-3.5 shrink-0" />
                Push Blocked by Secret Scan
              </strong>
              <p className="m-0 leading-relaxed text-foreground/90">{secretBlockedError}</p>
              <p className="m-0 text-[11px] text-muted-foreground">
                Remove the secret or sensitive file from Git, rotate any exposed credential, recommit, and retry.
              </p>
            </div>
          ) : null}

          {/* General Error Callout */}
          {errorText ? (
            <div
              role="alert"
              data-testid="git-ship-error"
              data-error-kind="general"
              className="rounded-xl border border-destructive/40 bg-destructive/10 px-3.5 py-2.5 text-[12px] leading-relaxed text-destructive"
            >
              {errorText}
            </div>
          ) : null}

          {/* Success Callout */}
          {shipResult ? (
            <div
              data-testid="git-ship-success"
              className="flex flex-col gap-2 rounded-xl border border-success/35 bg-success/10 px-3.5 py-2.5 text-[12px]"
            >
              <div className="flex flex-wrap items-center gap-1.5 font-medium text-success">
                <CheckIcon className="size-3.5 shrink-0" />
                <span>
                  {[
                    shipResult.committed ? 'Committed' : null,
                    shipResult.secretScanPassed ? 'Secret scan passed' : null,
                    shipResult.pushed ? 'Pushed' : null,
                    shipResult.pr
                      ? shipResult.pr.mode === 'gh-pr'
                        ? 'Pull request created'
                        : 'Compare URL ready'
                      : null,
                  ]
                    .filter(Boolean)
                    .join(' · ')}
                </span>
              </div>
              {shipResult.pr ? (
                <div className="flex flex-col gap-1.5">
                  {shipResult.pr.fallbackReason ? (
                    <p className="m-0 text-[11px] text-muted-foreground">{shipResult.pr.fallbackReason}</p>
                  ) : null}
                  <div className="flex items-center gap-1.5">
                    <code className="min-w-0 flex-1 truncate rounded bg-surface-2 px-2 py-1 text-[11px] text-foreground">
                      {shipResult.pr.url}
                    </code>
                    <Button
                      type="button"
                      variant="secondary"
                      size="xs"
                      onClick={() => void openInCanonicalBrowser(shipResult.pr!.url)}
                    >
                      <ExternalIcon className="size-3" />
                      Open in ND Browser
                    </Button>
                    <Button
                      type="button"
                      variant="ghost"
                      size="xs"
                      onClick={() => void copyUrl(shipResult.pr!.url)}
                    >
                      {copiedUrl ? <CheckIcon className="size-3 text-success" /> : <CopyIcon className="size-3" />}
                      {copiedUrl ? 'Copied' : 'Copy'}
                    </Button>
                  </div>
                </div>
              ) : null}
            </div>
          ) : null}

          {/* Commit Message */}
          <div className="flex flex-col gap-1.5">
            <div className="flex items-center justify-between gap-2">
              <label htmlFor="git-ship-commit-input" className="text-[11.5px] font-medium text-soft">
                Commit message
              </label>
              <Button
                type="button"
                variant="ghost"
                size="xs"
                disabled={busy}
                onClick={() => applyDraft()}
                className="h-5 px-1.5 text-[10.5px]"
              >
                <SparkIcon className="size-3" />
                Regenerate draft
              </Button>
            </div>
            <Textarea
              id="git-ship-commit-input"
              data-testid="git-ship-commit-input"
              value={commitMessage}
              disabled={busy}
              onChange={(event) => setCommitMessage(event.target.value)}
              placeholder="feat(scope): summarize changes"
              className="min-h-[56px] resize-none rounded-lg border-border-strong bg-composer px-2.5 py-2 font-mono text-[11.5px] leading-relaxed"
            />
          </div>

          {/* PR Title + Base Branch */}
          <div className="grid gap-2.5 sm:grid-cols-[1fr_130px]">
            <div className="flex flex-col gap-1.5">
              <label htmlFor="git-ship-pr-title-input" className="text-[11.5px] font-medium text-soft">
                Pull request title
              </label>
              <Input
                id="git-ship-pr-title-input"
                data-testid="git-ship-pr-title-input"
                value={prTitle}
                disabled={busy}
                onChange={(event) => setPrTitle(event.target.value)}
                placeholder="Pull request title"
                className="h-8 rounded-lg border-border-strong bg-composer px-2.5 text-[12px]"
              />
            </div>

            <div className="flex flex-col gap-1.5">
              <label htmlFor="git-ship-base-branch-input" className="text-[11.5px] font-medium text-soft">
                Base branch
              </label>
              <Input
                id="git-ship-base-branch-input"
                data-testid="git-ship-base-branch-input"
                value={baseBranch}
                disabled={busy}
                onChange={(event) => setBaseBranch(event.target.value)}
                placeholder="main"
                className="h-8 rounded-lg border-border-strong bg-composer px-2.5 font-mono text-[11.5px]"
              />
            </div>
          </div>

          {/* PR Body */}
          <div className="flex flex-col gap-1.5">
            <div className="flex items-center justify-between gap-2">
              <label htmlFor="git-ship-pr-body-input" className="text-[11.5px] font-medium text-soft">
                Pull request description
              </label>
              <label className="flex cursor-pointer items-center gap-1.5 text-[11px] text-muted-foreground select-none">
                <input
                  type="checkbox"
                  checked={draftPr}
                  disabled={busy}
                  onChange={(event) => setDraftPr(event.target.checked)}
                  className="size-3 accent-primary"
                />
                Draft PR
              </label>
            </div>
            <Textarea
              id="git-ship-pr-body-input"
              data-testid="git-ship-pr-body-input"
              value={prBody}
              disabled={busy}
              onChange={(event) => setPrBody(event.target.value)}
              className="min-h-[132px] resize-y rounded-lg border-border-strong bg-composer px-2.5 py-2 font-mono text-[11px] leading-relaxed"
            />
            <div className="flex items-center justify-between gap-2 text-[10.5px] text-muted-foreground">
              <span>{prTargetNote}</span>
              {sameAsBase ? (
                <span className="shrink-0 text-warning">Switch off {baseBranch} to open a PR</span>
              ) : null}
            </div>
          </div>
        </div>

        <DialogFooter className="border-t border-border-soft bg-surface-1/60 px-5 py-3">
          <Button
            type="button"
            variant="ghost"
            size="sm"
            disabled={busy}
            onClick={() => onOpenChange(false)}
          >
            {shipResult ? 'Close' : 'Cancel'}
          </Button>
          <Button
            type="button"
            variant="secondary"
            size="sm"
            data-testid="git-ship-commit-push-btn"
            disabled={!canPush}
            onClick={() => void runShip(false)}
          >
            {runningAction === 'commit-push' ? <SpinnerIcon className="size-3.5" /> : <ReloadIcon className="size-3.5" />}
            {willCommit ? 'Commit & Push' : 'Push'}
          </Button>
          <Button
            type="button"
            variant="default"
            size="sm"
            data-testid="git-ship-open-pr-btn"
            disabled={!canOpenPr}
            onClick={() => void runShip(true)}
          >
            {runningAction === 'open-pr' ? <SpinnerIcon className="size-3.5" /> : <GitIcon className="size-3.5" />}
            {willCommit ? 'Commit, Push & Open PR' : 'Push & Open PR'}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  )
}

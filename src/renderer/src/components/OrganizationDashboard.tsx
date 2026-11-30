import { useEffect, useState } from 'react'
import type { WorkspaceState } from '../../../shared/contracts'
import type { OrganizationSnapshot } from '../../../shared/organization'
import { OrganizationControlCenter } from './OrganizationControlCenter'
import { OrganizationDashboard as OrganizationDashboardLegacy } from './OrganizationDashboardLegacy'
import { OrganizationCollaborationCenter } from './OrganizationCollaborationCenter'
import { OrganizationStrategyCenter } from './OrganizationStrategyCenter'

interface Props {
  workspace: WorkspaceState | null
  onOpenDeepSeek(): void
  /** Hands a prepared prompt to the agent console (prefills the chat). */
  onAskAgent?(prompt: string): void
  onError(message: string): void
  companyView: CompanyView
  onCompanyViewChange(view: CompanyView): void
}

export type CompanyView = 'workspace' | 'collaboration' | 'operations' | 'strategy'

export function OrganizationDashboard({ workspace, onOpenDeepSeek, onAskAgent, onError, companyView, onCompanyViewChange }: Props) {
  const [state, setState] = useState<OrganizationSnapshot | null>(null)
  const [cancelingRunId, setCancelingRunId] = useState<string | null>(null)

  useEffect(() => {
    let mounted = true
    void window.ndDshOrganization.state()
      .then((next) => { if (mounted) setState(next) })
      .catch((cause) => onError(errorMessage(cause)))
    const off = window.ndDshOrganization.onChanged((next) => {
      if (mounted) setState(next)
    })
    return () => {
      mounted = false
      off()
    }
  }, [onError])

  const company = state?.companies.find((item) => item.id === state.activeCompanyId) ?? state?.companies[0]
  const project = state?.projects.find((item) => item.id === state.activeProjectId && item.companyId === company?.id)
  const activeRun = state?.runs.find((run) => run.status === 'running'
    && run.companyId === company?.id
    && (!project || run.projectId === project.id))
  const activeRunLabel = state?.tasks.find((task) => task.id === activeRun?.taskId)?.title
    ?? (activeRun?.kind === 'pm-plan' ? 'project planning' : activeRun?.kind ?? 'run')
  const agents = state?.agents
    .filter((agent) => agent.companyId === company?.id)
    .map((agent) => ({ id: agent.id, name: agent.name })) ?? []

  async function cancelActiveRun(): Promise<void> {
    if (!activeRun || cancelingRunId) return
    setCancelingRunId(activeRun.id)
    try {
      await window.ndDshOrganization.cancelRun(activeRun.id)
    } catch (cause) {
      onError(errorMessage(cause))
    } finally {
      setCancelingRunId(null)
    }
  }

  return (
    <div className="flex h-full min-h-0 flex-col bg-background">
      <div className="flex h-[48px] shrink-0 items-center justify-between border-b border-border-soft bg-sidebar/80 px-4 backdrop-blur-xl">
        <div className="min-w-0">
          <strong className="block truncate text-[15px] font-semibold tracking-[-0.015em] text-strong">{company?.name ?? 'AI Company'}</strong>
          <span className="block truncate text-[11.5px] text-faint">{project?.name ?? 'Company-wide'} · software delivery operating system</span>
        </div>
        <div className="flex items-center gap-2">
          {activeRun ? (
            <button
              type="button"
              className="h-7 rounded-[8px] border border-destructive/30 bg-destructive/[0.08] px-2.5 text-[12px] font-medium text-destructive transition-colors hover:bg-destructive/[0.14] disabled:pointer-events-none disabled:opacity-50"
              disabled={cancelingRunId !== null}
              aria-label={`Cancel ${activeRunLabel}`}
              title={`Cancel ${activeRunLabel} (${activeRun.kind}, session ${activeRun.sessionId}); other workers continue.`}
              onClick={() => void cancelActiveRun()}
            >
              <span className="block max-w-[190px] truncate">{cancelingRunId === activeRun.id ? 'Canceling…' : `Cancel ${activeRunLabel}`}</span>
            </button>
          ) : null}
          <div className="flex items-center gap-0.5 rounded-[9px] border border-border-soft bg-(--segmented-track) p-[2.5px]">
            <button type="button" className={viewButton(companyView === 'workspace')} onClick={() => onCompanyViewChange('workspace')}>Company Workspace</button>
            <button type="button" className={viewButton(companyView === 'collaboration')} onClick={() => onCompanyViewChange('collaboration')}>Team</button>
            <button type="button" className={viewButton(companyView === 'operations')} onClick={() => onCompanyViewChange('operations')}>Operations</button>
            <button type="button" className={viewButton(companyView === 'strategy')} onClick={() => onCompanyViewChange('strategy')}>Strategy</button>
          </div>
        </div>
      </div>

      <div className="min-h-0 flex-1">
        {companyView === 'workspace' ? (
          <OrganizationDashboardLegacy workspace={workspace} onOpenDeepSeek={onOpenDeepSeek} {...(onAskAgent ? { onAskAgent } : {})} onError={onError} />
        ) : company ? (
          <div className="h-full overflow-auto p-[14px]">
            {companyView === 'collaboration' ? (
              <OrganizationCollaborationCenter
                companyId={company.id}
                {...(project ? { projectId: project.id } : {})}
                {...(onAskAgent ? { onAskAgent } : {})}
                onError={onError}
              />
            ) : companyView === 'operations' ? (
              <OrganizationControlCenter
                companyId={company.id}
                {...(project ? { projectId: project.id } : {})}
                agents={agents}
                onError={onError}
              />
            ) : (
              <OrganizationStrategyCenter
                companyId={company.id}
                {...(project ? { projectId: project.id } : {})}
                agents={agents}
                onError={onError}
              />
            )}
          </div>
        ) : (
          <div className="grid h-full place-items-center p-6 text-center text-sm text-muted-foreground">
            Create a company first, then use Operations and Strategy to manage verified autonomous delivery.
          </div>
        )}
      </div>
    </div>
  )
}

function viewButton(active: boolean): string {
  return active
    ? 'h-[26px] rounded-[7px] border border-(--segmented-thumb-border) bg-(--segmented-thumb) px-2.5 text-[12px] font-medium text-strong shadow-(--segmented-thumb-shadow)'
    : 'h-[26px] rounded-[7px] border border-transparent px-2.5 text-[12px] font-medium text-muted-foreground transition-colors hover:text-foreground'
}

function errorMessage(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause)
}

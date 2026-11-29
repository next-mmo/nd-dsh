import { describe, expect, it } from 'vitest'
import { EngineSessionRouter } from '../src/main/engines/engine-session-router.js'
import { CHATGPT_WEB_ENGINE_ID, CODEX_CLI_ENGINE_ID } from '../src/shared/coding-engines.js'
import type { DshEventFrame, EngineSessionSummary, WorkspaceState } from '../src/shared/contracts.js'

const ROOT_A = 'C:/formal-workspaces/repo-a'
const ROOT_B = 'C:/formal-workspaces/repo-b'

type SessionId = 's1' | 's2'
type Action =
  | { kind: 'start-direct'; sessionId: SessionId }
  | { kind: 'emit-approval'; sessionId: SessionId }
  | { kind: 'respond-approval'; sessionId: SessionId }
  | { kind: 'finish-direct'; sessionId: SessionId; outcome: 'ok' | 'fail' }
  | { kind: 'stop-session'; sessionId: SessionId }
  | { kind: 'start-harness' }
  | { kind: 'finish-harness' }
  | { kind: 'stop-harness-session' }
  | { kind: 'start-web' }
  | { kind: 'finish-web' }
  | { kind: 'switch-workspace'; root: typeof ROOT_A | typeof ROOT_B }

interface PendingTurn {
  resolve: (value: { sessionId: string }) => void
  reject: (error: Error) => void
  settled: boolean
}

const flushMicrotasks = async (): Promise<void> => {
  await Promise.resolve()
  await Promise.resolve()
  await Promise.resolve()
}

function createSteppedRouterEnv() {
  let activeRoot: typeof ROOT_A | typeof ROOT_B = ROOT_A
  const workspaceState = (): WorkspaceState => ({
    root: activeRoot,
    name: activeRoot.endsWith('repo-a') ? 'repo-a' : 'repo-b',
    binding: 'project',
    projectId: activeRoot.endsWith('repo-a') ? 'proj-a' : 'proj-b',
    projectName: activeRoot.endsWith('repo-a') ? 'Repo A' : 'Repo B',
  })

  const directSessions = new Map<string, EngineSessionSummary & { runCount: number; lastCwd?: string }>([
    ['s1', { sessionId: 's1', engineId: CODEX_CLI_ENGINE_ID, cwd: ROOT_A, title: 's1', createdAt: 1, updatedAt: 1, running: false, runCount: 0 }],
    ['s2', { sessionId: 's2', engineId: CODEX_CLI_ENGINE_ID, cwd: ROOT_A, title: 's2', createdAt: 2, updatedAt: 2, running: false, runCount: 0 }],
  ])
  const directPending = new Map<string, PendingTurn>()
  const directApprovals = new Map<string, { sessionId: string; resolved: number }>()
  let approvalSeq = 0

  const directEngine = {
    run: (prompt: string, options?: { sessionId?: string; cwd?: string }) => {
      const sessionId = options?.sessionId ?? 's1'
      const session = directSessions.get(sessionId)
      if (!session) throw new Error(`Unknown direct session ${sessionId}`)
      if (session.running) throw new Error(`Direct session ${sessionId} already running`)
      session.running = true
      session.runCount += 1
      if (options?.cwd !== undefined) session.lastCwd = options.cwd
      return new Promise<{ sessionId: string }>((resolve, reject) => {
        directPending.set(sessionId, { resolve, reject, settled: false })
      })
    },
    createSession: async (input?: { cwd?: string }) => {
      const sessionId = `direct-${directSessions.size + 1}`
      directSessions.set(sessionId, {
        sessionId,
        engineId: CODEX_CLI_ENGINE_ID,
        cwd: input?.cwd ?? activeRoot,
        title: sessionId,
        createdAt: 10,
        updatedAt: 10,
        running: false,
        runCount: 0,
      })
      return { sessionId }
    },
    stop: async (sessionId?: string) => {
      const ids = sessionId ? [sessionId] : [...directSessions.keys()]
      for (const id of ids) {
        const s = directSessions.get(id)
        if (!s || !s.running) continue
        s.running = false
        const pending = directPending.get(id)
        if (pending && !pending.settled) {
          pending.settled = true
          pending.reject(new Error(`stopped:${id}`))
        }
        directPending.delete(id)
        for (const [rpcId, entry] of directApprovals) {
          if (entry.sessionId === id && entry.resolved === 0) {
            directApprovals.delete(rpcId)
          }
        }
      }
    },
    listSessions: () => [...directSessions.values()],
    transcript: (sessionId: string) => ({ sessionId, engineId: CODEX_CLI_ENGINE_ID, events: [] }),
    ownsSession: (id: string) => directSessions.has(id),
    handlesApproval: (rpcId: string) => directApprovals.has(rpcId),
    respond: async (rpcId: string, _value: unknown) => {
      const entry = directApprovals.get(rpcId)
      if (!entry) throw new Error(`Unknown direct approval ${rpcId}`)
      entry.resolved += 1
      directApprovals.delete(rpcId)
    },
    listModels: async () => [{ id: 'codex/test' }],
    setEmitter: (_emit: (frame: DshEventFrame) => void) => {},
  }

  let harnessState: 'idle' | 'running' = 'idle'
  let harnessPending: PendingTurn | undefined
  let harnessRespondCalls = 0
  let harnessCancelCalls = 0
  const harness = {
    run: async () => {
      harnessState = 'running'
      return new Promise<{ sessionId: string }>((resolve, reject) => {
        harnessPending = { resolve, reject, settled: false }
      })
    },
    stop: async () => {
      harnessState = 'idle'
      if (harnessPending && !harnessPending.settled) {
        harnessPending.settled = true
        harnessPending.reject(new Error('harness stopped'))
      }
      harnessPending = undefined
      return { state: 'idle' }
    },
    createSession: async () => 'harness-1',
    renameSession: async () => {},
    gatewayRpc: async (method: string) => {
      if (method === 'session.cancel') {
        harnessCancelCalls += 1
        harnessState = 'idle'
        if (harnessPending && !harnessPending.settled) {
          harnessPending.settled = true
          harnessPending.reject(new Error('harness canceled'))
        }
        harnessPending = undefined
      }
      return { ok: true }
    },
    respond: async () => {
      harnessRespondCalls += 1
    },
    status: () => ({ state: harnessState }),
  }

  const webSession: EngineSessionSummary = {
    sessionId: 'web-1',
    engineId: CHATGPT_WEB_ENGINE_ID,
    cwd: ROOT_A,
    title: 'web-1',
    createdAt: 1,
    updatedAt: 1,
    running: false,
  }
  let webPending: PendingTurn | undefined
  const chatGptWeb = {
    run: async (_prompt: string, _opts?: { sessionId?: string; cwd?: string }) => {
      webSession.running = true
      return new Promise<{ sessionId: string }>((resolve, reject) => {
        webPending = { resolve, reject, settled: false }
      })
    },
    createSession: async () => ({ sessionId: 'web-1' }),
    stop: async () => {
      webSession.running = false
      if (webPending && !webPending.settled) {
        webPending.settled = true
        webPending.reject(new Error('web stopped'))
      }
      webPending = undefined
    },
    listSessions: () => [webSession],
    transcript: async (sessionId: string) => ({ sessionId, engineId: CHATGPT_WEB_ENGINE_ID, events: [] }),
    ownsSession: (id: string) => id === 'web-1',
    handlesApproval: () => false,
    respond: async () => {},
    ensureBrowserTab: async () => 'tab-1',
    setEmitter: () => {},
    close: async () => {},
  }

  const browser = {
    activeProfileId: () => 'default',
    activeTabId: () => 'tab-1',
    tabUrl: () => 'https://example.invalid',
    activateTab: async () => {},
    switchProfile: async () => {},
  }
  const workspace = {
    state: workspaceState,
    assertUsable: () => {},
  }

  const activeTokens = new Set<string>()
  const router = new EngineSessionRouter(
    harness as never,
    directEngine as never,
    workspace as never,
    undefined,
    { browser: browser as never, engine: chatGptWeb as never },
  )
  router.setBrowserAccessProvider({
    issueSessionAccess: (sessionId: string) => {
      activeTokens.add(sessionId)
      return `tok-${sessionId}`
    },
    revokeSessionAccess: (sessionId: string) => {
      activeTokens.delete(sessionId)
    },
  })

  // Seed router-owned session workspace bindings just as createSession() does.
  const trackedRuns: Promise<unknown>[] = []
  const violations: string[] = []
  let webRejectedOnMismatch = false
  let doubleApprovalDetected = false

  async function initBindings(): Promise<void> {
    const c1 = await router.createSession(CODEX_CLI_ENGINE_ID, ROOT_A)
    const c2 = await router.createSession(CODEX_CLI_ENGINE_ID, ROOT_A)
    // Remap created ids onto s1/s2 aliases? No: use the real created session ids!
    void c1
    void c2
  }
  void initBindings

  const activeRunPromises = new Map<string, Promise<void>>()

  function trackRun(key: string, promise: Promise<unknown>): void {
    const wrapped = promise.then(
      () => undefined,
      () => undefined,
    )
    activeRunPromises.set(key, wrapped)
  }

  async function step(action: Action): Promise<void> {
    switch (action.kind) {
      case 'start-direct': {
        const s = directSessions.get(action.sessionId)!
        if (!s.running) {
          const p = router.run('work', { sessionId: action.sessionId })
          trackRun(action.sessionId, p)
          await flushMicrotasks()
          if (s.lastCwd && s.lastCwd !== ROOT_A) {
            violations.push(`workspace binding drifted for ${action.sessionId}: got ${s.lastCwd}`)
          }
        }
        break
      }
      case 'emit-approval': {
        const s = directSessions.get(action.sessionId)!
        if (s.running) {
          approvalSeq += 1
          directApprovals.set(`rpc-${action.sessionId}-${approvalSeq}`, {
            sessionId: action.sessionId,
            resolved: 0,
          })
        }
        break
      }
      case 'respond-approval': {
        const target = [...directApprovals.entries()].find(
          ([, entry]) => entry.sessionId === action.sessionId,
        )
        if (target) {
          const [rpcId, entry] = target
          const beforeHarness = harnessRespondCalls
          await router.respond(rpcId, { approved: true })
          if (harnessRespondCalls !== beforeHarness) {
            violations.push(`approval ${rpcId} leaked to harness.respond`)
          }
          if (entry.resolved > 1) {
            doubleApprovalDetected = true
          }
        }
        break
      }
      case 'finish-direct': {
        const s = directSessions.get(action.sessionId)!
        const pending = directPending.get(action.sessionId)
        if (s.running && pending && !pending.settled) {
          s.running = false
          pending.settled = true
          if (action.outcome === 'ok') pending.resolve({ sessionId: action.sessionId })
          else pending.reject(new Error(`failed:${action.sessionId}`))
          directPending.delete(action.sessionId)
          for (const [rpcId, entry] of directApprovals) {
            if (entry.sessionId === action.sessionId) directApprovals.delete(rpcId)
          }
          await flushMicrotasks()
        }
        break
      }
      case 'stop-session': {
        const peerId: SessionId = action.sessionId === 's1' ? 's2' : 's1'
        const peerRunningBefore = directSessions.get(peerId)!.running
        const harnessRunningBefore = harnessState === 'running'
        await router.stopSession(action.sessionId)
        await flushMicrotasks()
        if (activeTokens.has(action.sessionId)) {
          violations.push(`stopSession(${action.sessionId}) left browser access token active`)
        }
        if (directSessions.get(peerId)!.running !== peerRunningBefore) {
          violations.push(`stopSession(${action.sessionId}) altered peer ${peerId} running state`)
        }
        if ((harnessState === 'running') !== harnessRunningBefore) {
          violations.push(`stopSession(${action.sessionId}) altered harness running state`)
        }
        break
      }
      case 'start-harness': {
        if (harnessState === 'idle') {
          const p = router.run('harness task')
          trackRun('harness', p)
          await flushMicrotasks()
        }
        break
      }
      case 'finish-harness': {
        if (harnessState === 'running' && harnessPending && !harnessPending.settled) {
          harnessState = 'idle'
          harnessPending.settled = true
          harnessPending.resolve({ sessionId: 'harness-1' })
          harnessPending = undefined
          await flushMicrotasks()
        }
        break
      }
      case 'stop-harness-session': {
        const s1Before = directSessions.get('s1')!.running
        const s2Before = directSessions.get('s2')!.running
        await router.stopSession('harness-1')
        await flushMicrotasks()
        if (directSessions.get('s1')!.running !== s1Before || directSessions.get('s2')!.running !== s2Before) {
          violations.push('stopSession(harness-1) interfered with direct sessions')
        }
        break
      }
      case 'start-web': {
        if (!webSession.running) {
          const p = router.run('web task', { sessionId: 'web-1' })
          p.catch((err: unknown) => {
            const msg = err instanceof Error ? err.message : String(err)
            if (activeRoot !== ROOT_A && msg.includes('different project workspace')) {
              webRejectedOnMismatch = true
            }
          })
          trackRun('web', p)
          await flushMicrotasks()
        }
        break
      }
      case 'finish-web': {
        if (webSession.running && webPending && !webPending.settled) {
          webSession.running = false
          webPending.settled = true
          webPending.resolve({ sessionId: 'web-1' })
          webPending = undefined
          await flushMicrotasks()
        }
        break
      }
      case 'switch-workspace': {
        activeRoot = action.root
        break
      }
    }
  }

  function checkSafetyInvariants(): string | undefined {
    if (harnessState === 'running' && webSession.running) {
      return 'browser mutual exclusion violated: harness and web engine running simultaneously'
    }
    if (doubleApprovalDetected) {
      return 'approval resolved more than once'
    }
    if (violations.length > 0) {
      return violations[0]
    }
    return undefined
  }

  async function drainToQuiescence(): Promise<string | undefined> {
    for (const sessionId of ['s1', 's2'] as const) {
      await step({ kind: 'finish-direct', sessionId, outcome: 'ok' })
    }
    await step({ kind: 'finish-harness' })
    await step({ kind: 'finish-web' })
    await Promise.all(activeRunPromises.values())

    if (directSessions.get('s1')!.running || directSessions.get('s2')!.running || webSession.running || harnessState === 'running') {
      return 'quiescence failed: session still running after drain'
    }
    if (directApprovals.size > 0) {
      return `quiescence failed: ${directApprovals.size} pending approvals left unresolved`
    }
    return checkSafetyInvariants()
  }

  function canonicalKey(): string {
    return JSON.stringify({
      root: activeRoot === ROOT_A ? 'A' : 'B',
      s1: directSessions.get('s1')!.running ? 1 : 0,
      s2: directSessions.get('s2')!.running ? 1 : 0,
      h: harnessState === 'running' ? 1 : 0,
      w: webSession.running ? 1 : 0,
      app: [...directApprovals.values()].map((a) => a.sessionId).sort(),
      tok: [...activeTokens].sort(),
      hc: harnessCancelCalls,
      wr: webRejectedOnMismatch ? 1 : 0,
    })
  }

  function availableActions(): Action[] {
    const actions: Action[] = []
    for (const sessionId of ['s1', 's2'] as const) {
      const running = directSessions.get(sessionId)!.running
      if (!running) {
        actions.push({ kind: 'start-direct', sessionId })
      } else {
        actions.push({ kind: 'emit-approval', sessionId })
        actions.push({ kind: 'finish-direct', sessionId, outcome: 'ok' })
        actions.push({ kind: 'finish-direct', sessionId, outcome: 'fail' })
        actions.push({ kind: 'stop-session', sessionId })
      }
      if ([...directApprovals.values()].some((entry) => entry.sessionId === sessionId)) {
        actions.push({ kind: 'respond-approval', sessionId })
      }
    }
    if (harnessState === 'idle') actions.push({ kind: 'start-harness' })
    else {
      actions.push({ kind: 'finish-harness' })
      actions.push({ kind: 'stop-harness-session' })
    }
    if (!webSession.running) actions.push({ kind: 'start-web' })
    else actions.push({ kind: 'finish-web' })

    actions.push({ kind: 'switch-workspace', root: activeRoot === ROOT_A ? ROOT_B : ROOT_A })
    return actions
  }

  return {
    step,
    checkSafetyInvariants,
    drainToQuiescence,
    canonicalKey,
    availableActions,
    trackedRuns,
  }
}

function formatTrace(trace: Action[], reason: string): string {
  const lines = trace.map((action, index) => `${index + 1}. ${JSON.stringify(action)}`)
  lines.push(`=> VIOLATION: ${reason}`)
  return lines.join('\n')
}

async function replayTrace(trace: Action[]): Promise<{
  env: ReturnType<typeof createSteppedRouterEnv>
  violation?: string
}> {
  const env = createSteppedRouterEnv()
  for (const action of trace) {
    await env.step(action)
    const v = env.checkSafetyInvariants()
    if (v) return { env, violation: v }
  }
  return { env }
}

describe('EngineSessionRouter formal state machine', () => {
  it('explores interleaved direct, harness, web, approval, stop, and workspace transitions without invariant violations', async () => {
    const maxDepth = process.env.ND_FORMAL_FULL === '1' ? 7 : 5
    const maxStates = process.env.ND_FORMAL_FULL === '1' ? 4_000 : 800
    const initial = await replayTrace([])
    const visited = new Set<string>([initial.env.canonicalKey()])
    const queue: Action[][] = [[]]
    let exploredStates = 1
    let checkedDeterminism = 0

    while (queue.length > 0 && exploredStates < maxStates) {
      const trace = queue.shift()!
      if (trace.length >= maxDepth) continue

      const { env: baseEnv } = await replayTrace(trace)
      const actions = baseEnv.availableActions()

      for (const action of actions) {
        if (exploredStates >= maxStates) break
        const nextTrace = [...trace, action]
        const { env, violation } = await replayTrace(nextTrace)
        if (violation) {
          throw new Error(formatTrace(nextTrace, violation))
        }

        const key = env.canonicalKey()
        if (checkedDeterminism < 25) {
          const second = await replayTrace(nextTrace)
          expect(second.env.canonicalKey()).toBe(key)
          checkedDeterminism += 1
        }

        const quiescenceViolation = await env.drainToQuiescence()
        if (quiescenceViolation) {
          throw new Error(formatTrace(nextTrace, quiescenceViolation))
        }

        if (!visited.has(key)) {
          visited.add(key)
          exploredStates += 1
          queue.push(nextTrace)
        }
      }
    }

    expect(exploredStates).toBeGreaterThanOrEqual(200)
  }, 30_000)
})

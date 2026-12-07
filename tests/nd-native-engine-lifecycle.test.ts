import { EventEmitter } from 'node:events'
import { PassThrough } from 'node:stream'
import type { ChildProcess } from 'node:child_process'
import { describe, expect, it } from 'vitest'
import { NdNativeEngine } from '../src/main/engines/nd-native/nd-native-engine.js'
import type { DshEventFrame } from '../src/shared/contracts.js'

class FakeNativeChild {
  readonly child: ChildProcess
  readonly stdin = new PassThrough()
  readonly stdout = new PassThrough()
  readonly stderr = new PassThrough()
  readonly writes: Array<Record<string, unknown>> = []
  killed = false
  autoEmitExitOnKill = true
  private buffer = ''

  constructor(private readonly onRpc?: (msg: Record<string, unknown>, child: FakeNativeChild) => void) {
    this.stdin.setEncoding('utf8')
    this.stdin.on('data', (chunk: string) => {
      this.buffer += chunk
      let idx = this.buffer.indexOf('\n')
      while (idx >= 0) {
        const line = this.buffer.slice(0, idx).trim()
        this.buffer = this.buffer.slice(idx + 1)
        if (line) {
          const parsed = JSON.parse(line) as Record<string, unknown>
          this.writes.push(parsed)
          this.onRpc?.(parsed, this)
        }
        idx = this.buffer.indexOf('\n')
      }
    })
    const emitter = new EventEmitter() as unknown as Record<string, unknown>
    emitter.stdin = this.stdin
    emitter.stdout = this.stdout
    emitter.stderr = this.stderr
    emitter.pid = 51_000
    emitter.killed = false
    emitter.kill = () => {
      this.killed = true
      emitter.killed = true
      if (this.autoEmitExitOnKill) {
        queueMicrotask(() => this.emitExit(null, 'SIGTERM'))
      }
      return true
    }
    this.child = emitter as unknown as ChildProcess
  }

  sendJson(payload: Record<string, unknown>): void {
    this.stdout.write(`${JSON.stringify(payload)}\n`)
  }

  emitExit(code: number | null = 1, signal: NodeJS.Signals | null = null): void {
    this.child.emit('exit', code, signal)
  }
}

const mockProviders = {
  list: () => [],
  nativeAgentRoute: () => ({ provider: 'test', model: 'm', baseUrl: 'http://127.0.0.1:1', apiKey: 'sk-test-placeholder' }),
}

const tick = (): Promise<void> => new Promise((resolve) => setTimeout(resolve, 10))

describe('NdNativeEngine lifecycle hardening', () => {
  it('handles stdin EPIPE during host.tool response without crashing and does not leak to a respawned child', async () => {
    const children: FakeNativeChild[] = []
    let releaseTool!: (value: unknown) => void
    const toolPromise = new Promise<unknown>((resolve) => { releaseTool = resolve })

    const spawnProcess = () => {
      const fake = new FakeNativeChild((msg, self) => {
        if (msg.method === 'initialize') {
          self.sendJson({ jsonrpc: '2.0', id: msg.id, result: { protocolVersion: 1 } })
        } else if (msg.method === 'session.list') {
          self.sendJson({ jsonrpc: '2.0', id: msg.id, result: { items: [] } })
        }
      })
      children.push(fake)
      return fake.child
    }

    const engine = new NdNativeEngine({
      providers: mockProviders as never,
      dataDir: '/tmp/nd-native-test',
      binaryPath: process.execPath,
      spawnProcess: spawnProcess as never,
      tool: () => toolPromise,
    })

    await engine.start()
    expect(children).toHaveLength(1)
    const first = children[0]!

    // Request a host.tool call, then simulate a broken pipe (EPIPE) before the tool resolves.
    first.sendJson({
      jsonrpc: '2.0',
      id: 'tool-req-1',
      method: 'host.tool',
      params: { sessionId: 'nd-native-1', cwd: '/ws', name: 'echo', arguments: {} },
    })
    await tick()

    // Emitting EPIPE directly on stdin must be absorbed by the attached error listener.
    expect(() => first.stdin.emit('error', Object.assign(new Error('write EPIPE'), { code: 'EPIPE' }))).not.toThrow()

    // Now the first child exits and a second child starts while the first tool promise is still pending.
    first.emitExit(1, null)
    await engine.start()
    expect(children).toHaveLength(2)
    const second = children[1]!

    // Resolving the stale tool request must neither throw nor write to the respawned child.
    releaseTool({ ok: true })
    await tick()

    expect(second.writes.some((entry) => entry.id === 'tool-req-1')).toBe(false)
    await engine.close()
  })

  it('ignores a delayed exit from a stale child without clobbering a respawned child or its live RPCs', async () => {
    const children: FakeNativeChild[] = []
    let pendingSecondSessionId: string | undefined

    const spawnProcess = () => {
      const idx = children.length
      const fake = new FakeNativeChild((msg, self) => {
        if (msg.method === 'initialize') {
          if (idx === 0) {
            // Fail first child's initialize while keeping its exit delayed.
            self.autoEmitExitOnKill = false
            self.sendJson({ jsonrpc: '2.0', id: msg.id, error: { message: 'init failed' } })
            return
          }
          self.sendJson({ jsonrpc: '2.0', id: msg.id, result: { protocolVersion: 1 } })
        } else if (msg.method === 'session.list') {
          self.sendJson({ jsonrpc: '2.0', id: msg.id, result: { items: [] } })
        } else if (msg.method === 'session.create') {
          pendingSecondSessionId = msg.id as string
        }
      })
      children.push(fake)
      return fake.child
    }

    const engine = new NdNativeEngine({
      providers: mockProviders as never,
      dataDir: '/tmp/nd-native-test',
      binaryPath: process.execPath,
      spawnProcess: spawnProcess as never,
      tool: async () => ({}),
    })

    await expect(engine.start()).rejects.toThrow('init failed')
    expect(children).toHaveLength(1)
    const staleFirst = children[0]!
    expect(staleFirst.killed).toBe(true)

    // Second child starts cleanly and has a live in-flight RPC.
    await engine.start()
    expect(children).toHaveLength(2)
    const liveSecond = children[1]!

    const createPromise = engine.createSession({ cwd: '/workspace' })
    await tick()
    expect(pendingSecondSessionId).toBeDefined()

    // Delayed exit from the first child must be ignored completely.
    staleFirst.emitExit(null, 'SIGTERM')
    await tick()

    // Complete the second child's live RPC and confirm it resolves cleanly.
    liveSecond.sendJson({
      jsonrpc: '2.0',
      id: pendingSecondSessionId,
      result: {
        sessionId: 'nd-native-live',
        engineId: 'nd-native',
        title: 'Live',
        cwd: '/workspace',
        createdAt: Date.now(),
        updatedAt: Date.now(),
        running: false,
      },
    })
    await expect(createPromise).resolves.toEqual({ sessionId: 'nd-native-live' })
    await engine.close()
  })

  it('suppresses spurious agent-error frames on intentional close()', async () => {
    const frames: DshEventFrame[] = []
    let fake!: FakeNativeChild

    const engine = new NdNativeEngine({
      providers: mockProviders as never,
      dataDir: '/tmp/nd-native-test',
      binaryPath: process.execPath,
      spawnProcess: (() => {
        fake = new FakeNativeChild((msg, self) => {
          if (msg.method === 'initialize') {
            self.sendJson({ jsonrpc: '2.0', id: msg.id, result: { protocolVersion: 1 } })
          } else if (msg.method === 'session.list') {
            self.sendJson({
              jsonrpc: '2.0',
              id: msg.id,
              result: {
                items: [{
                  sessionId: 'nd-native-s1',
                  engineId: 'nd-native',
                  title: 'Running session',
                  cwd: '/workspace',
                  createdAt: Date.now(),
                  updatedAt: Date.now(),
                  running: true,
                }],
              },
            })
          }
        })
        return fake.child
      }) as never,
      tool: async () => ({}),
    })
    engine.setEmitter((frame) => frames.push(frame))

    await engine.start()
    expect(engine.listSessions()[0]?.running).toBe(true)

    await engine.close()
    await tick()

    expect(frames.filter((frame) => frame.kind === 'agent-error')).toEqual([])
    expect(engine.listSessions()[0]?.running).toBe(false)
  })
})

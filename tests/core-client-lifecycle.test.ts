import { decode, encode } from '@msgpack/msgpack'
import { EventEmitter } from 'node:events'
import { PassThrough } from 'node:stream'
import type { ChildProcessWithoutNullStreams } from 'node:child_process'
import { describe, expect, it } from 'vitest'
import { CoreClient } from '../src/main/core/core-client.js'
import { ND_CORE_PROTOCOL_VERSION } from '../src/main/core/core-protocol.js'

class FakeCoreChild {
  readonly child: ChildProcessWithoutNullStreams
  readonly stdin = new PassThrough()
  readonly stdout = new PassThrough()
  readonly stderr = new PassThrough()
  readonly requests: Array<{ id: string; method: string; params: unknown }> = []
  killed = false
  autoExitOnStdinEnd = true
  autoExitOnKill = true
  autoExitDelayMs = 0
  private buffer = Buffer.alloc(0)

  constructor(private readonly onRequest?: (req: { id: string; method: string; params: unknown }, self: FakeCoreChild) => void) {
    this.stdin.on('end', () => {
      if (this.autoExitOnStdinEnd) {
        queueMicrotask(() => this.emitExit(0, null))
      }
    })
    this.stdin.on('data', (chunk: Buffer) => {
      this.buffer = Buffer.concat([this.buffer, chunk])
      while (this.buffer.length >= 4) {
        const len = this.buffer.readUInt32BE(0)
        if (this.buffer.length < 4 + len) break
        const payload = this.buffer.subarray(4, 4 + len)
        this.buffer = this.buffer.subarray(4 + len)
        const frame = decode(payload) as { id: string; method: string; params: unknown }
        this.requests.push(frame)
        this.onRequest?.(frame, this)
      }
    })
    const emitter = new EventEmitter() as unknown as Record<string, unknown>
    emitter.stdin = this.stdin
    emitter.stdout = this.stdout
    emitter.stderr = this.stderr
    emitter.pid = 62_000
    emitter.killed = false
    emitter.exitCode = null
    emitter.signalCode = null
    emitter.kill = () => {
      this.killed = true
      emitter.killed = true
      if (this.autoExitOnKill) {
        if (this.autoExitDelayMs > 0) {
          setTimeout(() => this.emitExit(null, 'SIGTERM'), this.autoExitDelayMs)
        } else {
          queueMicrotask(() => this.emitExit(null, 'SIGTERM'))
        }
      }
      return true
    }
    this.child = emitter as unknown as ChildProcessWithoutNullStreams
  }

  respondOk(id: string, result: unknown): void {
    const encoded = Buffer.from(encode({
      version: ND_CORE_PROTOCOL_VERSION,
      kind: 'response',
      id,
      result,
    }))
    const header = Buffer.allocUnsafe(4)
    header.writeUInt32BE(encoded.length, 0)
    this.stdout.write(Buffer.concat([header, encoded]))
  }

  emitExit(code: number | null, signal: NodeJS.Signals | null): void {
    const raw = this.child as unknown as Record<string, unknown>
    if (raw.exitCode !== null || raw.signalCode !== null) return
    raw.exitCode = code
    raw.signalCode = signal
    this.child.emit('exit', code, signal)
  }
}

const healthPayload = {
  protocolVersion: ND_CORE_PROTOCOL_VERSION,
  binaryVersion: '0.1.1-test',
  pid: 62_000,
  platform: process.platform,
  arch: process.arch,
}

describe('CoreClient lifecycle hardening', () => {
  it('kills and detaches a hung child when core.health times out and allows clean restart', async () => {
    const spawned: FakeCoreChild[] = []
    let unexpectedExits = 0

    const client = new CoreClient({
      binaryPath: process.execPath,
      handshakeTimeoutMs: 250,
      onUnexpectedExit: () => { unexpectedExits += 1 },
      spawnProcess: (() => {
        const index = spawned.length
        const fake = new FakeCoreChild((req, self) => {
          if (index === 0) {
            // Never answer core.health on first launch; simulate hung startup.
            return
          }
          if (req.method === 'core.health') {
            self.respondOk(req.id, healthPayload)
          }
        })
        spawned.push(fake)
        return fake.child
      }) as never,
    })

    await expect(client.start()).rejects.toThrow(/timed out/i)
    expect(spawned).toHaveLength(1)
    expect(spawned[0]!.killed).toBe(true)
    expect(client.running).toBe(false)
    expect(unexpectedExits).toBe(0)

    const health = await client.start()
    expect(health.protocolVersion).toBe(ND_CORE_PROTOCOL_VERSION)
    expect(spawned).toHaveLength(2)
    expect(client.running).toBe(true)

    await client.close()
  })

  it('cancels a pending automatic restart timer when close() is called', async () => {
    const spawned: FakeCoreChild[] = []

    const client = new CoreClient({
      binaryPath: process.execPath,
      spawnProcess: (() => {
        const fake = new FakeCoreChild((req, self) => {
          if (req.method === 'core.health') self.respondOk(req.id, healthPayload)
        })
        spawned.push(fake)
        return fake.child
      }) as never,
    })

    await client.start()
    expect(spawned).toHaveLength(1)

    // Crash the child so handleExit schedules the 100ms automatic restart timer,
    // then immediately call close() before it fires.
    spawned[0]!.emitExit(1, null)
    await client.close()

    await new Promise((resolve) => setTimeout(resolve, 200))
    expect(spawned).toHaveLength(1)
  })

  it('waits briefly for child exit after fallback child.kill() in close()', async () => {
    let fake!: FakeCoreChild
    let exitedBeforeResolve = false

    const client = new CoreClient({
      binaryPath: process.execPath,
      closeGraceMs: 40,
      closeKillWaitMs: 300,
      spawnProcess: (() => {
        fake = new FakeCoreChild((req, self) => {
          if (req.method === 'core.health') self.respondOk(req.id, healthPayload)
        })
        // Ignore stdin.end(), then exit 60ms after child.kill().
        fake.autoExitOnStdinEnd = false
        fake.autoExitDelayMs = 60
        fake.child.once('exit', () => { exitedBeforeResolve = true })
        return fake.child
      }) as never,
    })

    await client.start()
    await client.close()

    expect(fake.killed).toBe(true)
    expect(exitedBeforeResolve).toBe(true)
  })
})

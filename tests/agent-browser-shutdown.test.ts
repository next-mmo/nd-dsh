import { spawn } from 'node:child_process'
import { existsSync } from 'node:fs'
import { mkdtemp, mkdir, rm, writeFile } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { afterEach, describe, expect, it, vi } from 'vitest'

const electronState = vi.hoisted(() => ({ userData: '', isPackaged: false }))
vi.mock('electron', () => ({
  app: {
    getPath: () => electronState.userData,
    get isPackaged() { return electronState.isPackaged },
  },
}))

import {
  AGENT_BROWSER_DAEMON_NAMESPACE,
  AgentBrowserClient,
  appBrowserSocketDir,
  hasWindowsAgentBrowserTasklistMatch,
  isAgentBrowserDaemonCommand,
  listWindowsProcesses,
  parseWindowsProcessRows,
  selectOwnedAgentBrowserDaemons,
  stopAgentBrowserDaemonProcesses,
  stopAppOwnedBrowserDaemons,
} from '../src/main/browser/agent-browser-client.js'

const temporary: string[] = []

afterEach(async () => {
  electronState.isPackaged = false
  await Promise.all(temporary.splice(0).map((path) => rm(path, { recursive: true, force: true })))
})

describe('AgentBrowserClient shutdown ownership', () => {
  it('resolves its packaged MCP entry beside app.asar in extraResources', async () => {
    const root = await mkdtemp(join(tmpdir(), 'nd-agent-browser-packaged-path-'))
    temporary.push(root)
    electronState.userData = root
    electronState.isPackaged = true
    const previousResourcesPath = Object.getOwnPropertyDescriptor(process, 'resourcesPath')
    Object.defineProperty(process, 'resourcesPath', { configurable: true, value: root })

    try {
      const client = new AgentBrowserClient(9_222, join(root, 'resources', 'app.asar'))
      expect(client.entryPath).toBe(process.platform === 'win32'
        ? join(root, 'scripts', 'nd-agent-browser-cli.mjs')
        : join(root, 'node_modules', 'agent-browser', 'bin', 'agent-browser.js'))
      expect(client.environment()).toMatchObject({
        ND_DSH_AGENT_BROWSER_BIN: process.execPath,
        ND_DSH_AGENT_BROWSER_ENTRY: client.entryPath,
        ND_DSH_AGENT_BROWSER_CONFIG: client.configPath,
        ND_DSH_AGENT_BROWSER_SESSION: client.sessionName,
      })
    } finally {
      if (previousResourcesPath) Object.defineProperty(process, 'resourcesPath', previousResourcesPath)
      else Reflect.deleteProperty(process, 'resourcesPath')
    }
  })

  it('cleans an app-owned daemon even when another client started it before this wrapper touched the session', async () => {
    const root = await mkdtemp(join(tmpdir(), 'nd-agent-browser-external-daemon-'))
    temporary.push(root)
    electronState.userData = root

    const client = new AgentBrowserClient(9_222, root)
    await mkdir(client.socketDir, { recursive: true })
    const pidPath = join(client.socketDir, `${client.sessionName}.pid`)
    const daemon = spawn(process.execPath, ['-e', 'setInterval(() => {}, 1000)'], {
      stdio: 'ignore',
      windowsHide: true,
    })
    if (!daemon.pid) throw new Error('test daemon did not start')
    const daemonPid = daemon.pid
    await writeFile(pidPath, String(daemonPid), 'utf8')

    const internal = client as unknown as {
      sessionTouched: boolean
      run: (command: string[], globalArguments?: string[], timeoutMs?: number) => Promise<{ stdout: string; stderr: string }>
    }
    expect(internal.sessionTouched).toBe(false)
    internal.run = vi.fn(async () => {
      await rm(pidPath, { force: true })
      return { stdout: '', stderr: '' }
    })

    try {
      await client.close()
      await waitForExit(daemon, 2_000)
      expect(isAlive(daemonPid)).toBe(false)
      expect(internal.run).toHaveBeenCalledWith(['close', '--all'], [], expect.any(Number), expect.any(Object))
    } finally {
      if (isAlive(daemonPid)) {
        try { process.kill(daemonPid, 'SIGKILL') } catch { /* already exited */ }
      }
    }
  }, 8_000)

  it('kills the daemon captured before close even when the CLI removes its pid file', async () => {
    const root = await mkdtemp(join(tmpdir(), 'nd-agent-browser-shutdown-'))
    temporary.push(root)
    electronState.userData = root

    const client = new AgentBrowserClient(9_222, root)
    await mkdir(client.socketDir, { recursive: true })
    const pidPath = join(client.socketDir, `${client.sessionName}.pid`)
    const daemon = spawn(process.execPath, ['-e', 'setInterval(() => {}, 1000)'], {
      stdio: 'ignore',
      windowsHide: true,
    })
    if (!daemon.pid) throw new Error('test daemon did not start')
    const daemonPid = daemon.pid
    await writeFile(pidPath, String(daemonPid), 'utf8')

    const internal = client as unknown as {
      sessionTouched: boolean
      run: (command: string[], globalArguments?: string[], timeoutMs?: number) => Promise<{ stdout: string; stderr: string }>
    }
    internal.sessionTouched = true
    internal.run = vi.fn(async () => {
      // Reproduce agent-browser close: its ownership file disappears while the
      // daemon remains alive. The client must retain the pre-close pid.
      await rm(pidPath, { force: true })
      return { stdout: '', stderr: '' }
    })

    try {
      await client.close()
      await waitForExit(daemon, 2_000)
      expect(isAlive(daemonPid)).toBe(false)
      expect(internal.run).toHaveBeenCalledWith(['close', '--all'], [], expect.any(Number), expect.any(Object))
    } finally {
      if (isAlive(daemonPid)) {
        try { process.kill(daemonPid, 'SIGKILL') } catch { /* already exited */ }
      }
    }
  }, 8_000)

  it('stops a daemon another app-owned session left in this app socket directory', async () => {
    const root = await mkdtemp(join(tmpdir(), 'nd-agent-browser-other-session-'))
    temporary.push(root)
    electronState.userData = root

    const client = new AgentBrowserClient(9_222, root)
    await mkdir(client.socketDir, { recursive: true })
    // The Harness browser MCP names its own session, so its daemon lives behind
    // a sidecar this wrapper's session name never matches. The app still owns
    // it, and a daemon that outlives the app is what stalls e2e teardown.
    const otherPidPath = join(client.socketDir, 'harness-browser-mcp.pid')
    const daemon = spawn(process.execPath, ['-e', 'setInterval(() => {}, 1000)'], {
      stdio: 'ignore',
      windowsHide: true,
    })
    if (!daemon.pid) throw new Error('test daemon did not start')
    const daemonPid = daemon.pid
    await writeFile(otherPidPath, String(daemonPid), 'utf8')

    const internal = client as unknown as {
      sessionTouched: boolean
      run: (command: string[], globalArguments?: string[], timeoutMs?: number) => Promise<{ stdout: string; stderr: string }>
    }
    expect(internal.sessionTouched).toBe(false)
    internal.run = vi.fn(async () => {
      await rm(otherPidPath, { force: true })
      return { stdout: '', stderr: '' }
    })

    try {
      await client.close()
      await waitForExit(daemon, 2_000)
      expect(isAlive(daemonPid)).toBe(false)
      expect(internal.run).toHaveBeenCalledWith(['close', '--all'], [], expect.any(Number), expect.any(Object))
    } finally {
      if (isAlive(daemonPid)) {
        try { process.kill(daemonPid, 'SIGKILL') } catch { /* already exited */ }
      }
    }
  }, 8_000)
  it('stops a config-only consumer daemon in the namespaced home state directory', async () => {
    const root = await mkdtemp(join(tmpdir(), 'nd-agent-browser-config-only-'))
    temporary.push(root)
    electronState.userData = root

    const client = new AgentBrowserClient(9_222, root)
    // A consumer that reads only the config file — the Harness browser MCP — has
    // no AGENT_BROWSER_SOCKET_DIR, so its daemon lands under the user's home state
    // directory rather than the app's socket directory. The pinned namespace is
    // what makes that location predictable enough to clean up.
    const configOnlyRoot = join(root, '.agent-browser', 'namespaces', AGENT_BROWSER_DAEMON_NAMESPACE, 'run')
    await mkdir(configOnlyRoot, { recursive: true })
    const pidPath = join(configOnlyRoot, 'harness-browser-mcp.pid')
    const daemon = spawn(process.execPath, ['-e', 'setInterval(() => {}, 1000)'], {
      stdio: 'ignore',
      windowsHide: true,
    })
    if (!daemon.pid) throw new Error('test daemon did not start')
    const daemonPid = daemon.pid
    await writeFile(pidPath, String(daemonPid), 'utf8')

    const internal = client as unknown as {
      sessionTouched: boolean
      run: (command: string[], globalArguments?: string[], timeoutMs?: number, options?: object) => Promise<{ stdout: string; stderr: string }>
    }
    expect(internal.sessionTouched).toBe(false)
    internal.run = vi.fn(async () => {
      await rm(pidPath, { force: true })
      return { stdout: '', stderr: '' }
    })

    try {
      await client.close()
      await waitForExit(daemon, 2_000)
      expect(isAlive(daemonPid)).toBe(false)
      expect(internal.run).toHaveBeenCalledWith(['close', '--all'], [], expect.any(Number), { withoutSocketDir: true })
    } finally {
      if (isAlive(daemonPid)) {
        try { process.kill(daemonPid, 'SIGKILL') } catch { /* already exited */ }
      }
    }
  }, 8_000)

  it('stops owned daemons on the app-wide sweep, which runs after every service closes', async () => {
    const root = await mkdtemp(join(tmpdir(), 'nd-agent-browser-app-sweep-'))
    temporary.push(root)
    electronState.userData = root

    // A daemon can be started while the app is already shutting down; the final
    // sweep has no session state to consult and must still stop it.
    const runDir = join(appBrowserSocketDir(), 'namespaces', AGENT_BROWSER_DAEMON_NAMESPACE, 'run')
    await mkdir(runDir, { recursive: true })
    const daemon = spawn(process.execPath, ['-e', 'setInterval(() => {}, 1000)'], {
      stdio: 'ignore',
      windowsHide: true,
    })
    if (!daemon.pid) throw new Error('test daemon did not start')
    const daemonPid = daemon.pid
    await writeFile(join(runDir, 'leftover.pid'), String(daemonPid), 'utf8')

    try {
      expect(await stopAppOwnedBrowserDaemons()).toBe(1)
      await waitForExit(daemon, 2_000)
      expect(isAlive(daemonPid)).toBe(false)
    } finally {
      if (isAlive(daemonPid)) {
        try { process.kill(daemonPid, 'SIGKILL') } catch { /* already exited */ }
      }
    }
  }, 8_000)
})

describe('agent-browser daemon process matching', () => {
  it('matches the development CLI binary and the packaged entry script', () => {
    expect(isAgentBrowserDaemonCommand(
      String.raw`C:\Program Files\ND\resources\node_modules\agent-browser\bin\agent-browser-win32-x64.exe`,
    )).toBe(true)
    expect(isAgentBrowserDaemonCommand(
      '/repo/node_modules/.pnpm/agent-browser@0.34.0/node_modules/agent-browser/bin/agent-browser-linux-x64',
    )).toBe(true)
    expect(isAgentBrowserDaemonCommand(
      'C:\\Program Files\\ND\\resources\\app.asar\\node_modules\\agent-browser\\bin\\agent-browser.js',
    )).toBe(true)
  })

  it('does not match this app, a package shim, or another agent-browser install', () => {
    // The app itself runs the Electron binary; the packaged daemon adds the
    // entry script, which is matched above. The binary alone must not match.
    expect(isAgentBrowserDaemonCommand('/repo/node_modules/electron/dist/electron --type=renderer')).toBe(false)
    // A shim only relays to the real binary, which is matched on its own.
    expect(isAgentBrowserDaemonCommand('/repo/node_modules/.bin/agent-browser --config x get url')).toBe(false)
    // Someone else's installation is not this app's daemon.
    expect(isAgentBrowserDaemonCommand('/usr/local/bin/agent-browser open https://example.com')).toBe(false)
  })

  it('parses Windows Win32_Process JSON output (single object, array, ExecutablePath fallback, CreationDate)', () => {
    const single = parseWindowsProcessRows(JSON.stringify({
      ProcessId: 4100,
      ParentProcessId: 3000,
      CommandLine: null,
      ExecutablePath: String.raw`C:\Program Files\ND\resources\node_modules\agent-browser\bin\agent-browser-win32-x64.exe`,
      CreationDate: '/Date(1700000001000)/',
    }))
    expect(single).toEqual([{
      pid: 4100,
      ppid: 3000,
      command: String.raw`C:\Program Files\ND\resources\node_modules\agent-browser\bin\agent-browser-win32-x64.exe`,
      startedAt: 1700000001000,
    }])

    const list = parseWindowsProcessRows(JSON.stringify([
      { ProcessId: 1000, ParentProcessId: 4, CommandLine: 'electron.exe', CreationDate: '/Date(1700000000000)/' },
      { ProcessId: -1, ParentProcessId: 0, CommandLine: 'invalid' },
      { ProcessId: 1001, ParentProcessId: 1000, CommandLine: '', ExecutablePath: '' },
    ]))
    expect(list).toEqual([{ pid: 1000, ppid: 4, command: 'electron.exe', startedAt: 1700000000000 }])
    expect(parseWindowsProcessRows('not-json')).toEqual([])
  })

  it('scopes Windows daemon sweeps to ND-owned configPath/socketDir or verified descendants only', async () => {
    const socketDir = String.raw`C:\Users\alice\AppData\Roaming\ND-DSH\agent-browser-runtime`
    const configPath = String.raw`C:\Users\alice\AppData\Roaming\ND-DSH\agent-browser.visible.json`
    const rows = parseWindowsProcessRows(JSON.stringify([
      {
        ProcessId: 1000,
        ParentProcessId: 4,
        CommandLine: String.raw`"C:\Program Files\ND\ND.exe"`,
        CreationDate: '/Date(1700000005000)/',
      },
      {
        // Detached daemon whose short-lived CLI parent (PID 9999) already exited,
        // carrying ND's configPath in mixed case on Windows.
        ProcessId: 2001,
        ParentProcessId: 9999,
        CommandLine: String.raw`"C:\Program Files\ND\resources\node_modules\agent-browser\bin\agent-browser-win32-x64.exe" --config "c:\users\alice\appdata\roaming\nd-dsh\agent-browser.visible.json" daemon`,
        CreationDate: '/Date(1700000006000)/',
      },
      {
        // Descendant daemon spawned through a child harness process still alive.
        ProcessId: 2002,
        ParentProcessId: 1000,
        CommandLine: String.raw`"C:\Program Files\ND\resources\node_modules\agent-browser\bin\agent-browser-win32-x64.exe" daemon`,
        CreationDate: '/Date(1700000007000)/',
      },
      {
        // Unrelated agent-browser daemon belonging to another userData/session.
        ProcessId: 3001,
        ParentProcessId: 8888,
        CommandLine: String.raw`"C:\Other\node_modules\agent-browser\bin\agent-browser-win32-x64.exe" --config "C:\Other\other.json" daemon`,
        CreationDate: '/Date(1700000008000)/',
      },
      {
        // PID-reuse false positive: claims ppid=1000 but started BEFORE PID 1000.
        ProcessId: 3002,
        ParentProcessId: 1000,
        CommandLine: String.raw`"C:\Other\node_modules\agent-browser\bin\agent-browser-win32-x64.exe" daemon`,
        CreationDate: '/Date(1700000001000)/',
      },
    ]))

    const { matched, owned } = selectOwnedAgentBrowserDaemons(rows, socketDir, configPath, {
      selfPid: 1000,
      platform: 'win32',
    })
    expect(matched.map((r) => r.pid)).toEqual([2001, 2002, 3001, 3002])
    expect(owned.map((r) => r.pid)).toEqual([2001, 2002])

    const stoppedPids: number[] = []
    const count = await stopAgentBrowserDaemonProcesses(socketDir, configPath, {
      list: async () => rows,
      stop: async (pid) => { stoppedPids.push(pid) },
      selfPid: 1000,
      platform: 'win32',
    })
    expect(count).toBe(2)
    expect(stoppedPids).toEqual([2001, 2002])
  })

  it('uses the fast tasklist pre-check to skip PowerShell when no agent-browser process exists and falls back safely', async () => {
    expect(hasWindowsAgentBrowserTasklistMatch('INFO: No tasks are running which match the specified criteria.\r\n')).toBe(false)
    expect(hasWindowsAgentBrowserTasklistMatch('')).toBe(false)
    expect(hasWindowsAgentBrowserTasklistMatch('"agent-browser-win32-x64.exe","38988","Console","1","10,488 K"\r\n')).toBe(true)
    expect(hasWindowsAgentBrowserTasklistMatch('"AGENT-BROWSER-WIN32-ARM64.EXE","4012","Services","0","9,120 K"')).toBe(true)

    const queryProcesses = vi.fn(async () => [{ pid: 38988, ppid: 1000, command: 'agent-browser/bin/agent-browser-win32-x64.exe' }])

    // Stage 1 finds no matching processes -> Stage 2 PowerShell is skipped entirely.
    await expect(listWindowsProcesses({
      checkPresent: async () => false,
      queryProcesses,
    })).resolves.toEqual([])
    expect(queryProcesses).not.toHaveBeenCalled()

    // Stage 1 finds a match -> Stage 2 runs and returns full rows.
    const found = await listWindowsProcesses({
      checkPresent: async () => true,
      queryProcesses,
    })
    expect(found).toHaveLength(1)
    expect(queryProcesses).toHaveBeenCalledTimes(1)

    // Stage 1 returns unknown (e.g. tasklist error/timeout) -> fails safe into Stage 2.
    await listWindowsProcesses({
      checkPresent: async () => 'unknown',
      queryProcesses,
    })
    expect(queryProcesses).toHaveBeenCalledTimes(2)
  })
})

describe('AgentBrowserClient bindTarget resilience', () => {
  it('prunes stale dead-daemon sidecars before binding and uses a 30s bind timeout', async () => {
    const root = await mkdtemp(join(tmpdir(), 'nd-agent-browser-stale-bind-'))
    temporary.push(root)
    electronState.userData = root

    // Spawn a short-lived process and wait for it to exit so we have a guaranteed dead PID.
    const deadChild = spawn(process.execPath, ['-e', 'process.exit(0)'], { stdio: 'ignore', windowsHide: true })
    if (!deadChild.pid) throw new Error('test helper did not start')
    const deadPid = deadChild.pid
    await waitForExit(deadChild, 2_000)

    const client = new AgentBrowserClient(9_222, process.cwd())
    const runDir = join(client.socketDir, 'namespaces', AGENT_BROWSER_DAEMON_NAMESPACE, 'run')
    await mkdir(runDir, { recursive: true })
    const stalePid = join(runDir, `${client.sessionName}.pid`)
    const stalePort = join(runDir, `${client.sessionName}.port`)
    await writeFile(stalePid, String(deadPid), 'utf8')
    await writeFile(stalePort, '55555', 'utf8')

    const internal = client as unknown as {
      run: (command: string[], globalArguments?: string[], timeoutMs?: number) => Promise<{ stdout: string; stderr: string }>
    }
    const calls: Array<{ command: string[]; timeoutMs: number | undefined }> = []
    internal.run = vi.fn(async (command: string[], _globalArgs?: string[], timeoutMs?: number) => {
      calls.push({ command, timeoutMs })
      return { stdout: '{}', stderr: '' }
    })

    await client.bindTarget('TARGET-1')

    expect(existsSync(stalePid)).toBe(false)
    expect(existsSync(stalePort)).toBe(false)
    expect(calls[0]).toEqual({ command: ['tab', 'TARGET-1'], timeoutMs: 30_000 })
    expect(calls[1]).toEqual({ command: ['get', 'url'], timeoutMs: 30_000 })
    expect(client.status().state).toBe('ready')
  })

  it('preserves live daemon sidecars during bindTarget', async () => {
    const root = await mkdtemp(join(tmpdir(), 'nd-agent-browser-live-bind-'))
    temporary.push(root)
    electronState.userData = root

    const liveChild = spawn(process.execPath, ['-e', 'setInterval(() => {}, 1000)'], {
      stdio: 'ignore',
      windowsHide: true,
    })
    if (!liveChild.pid) throw new Error('test helper did not start')
    const livePid = liveChild.pid

    try {
      const client = new AgentBrowserClient(9_222, process.cwd())
      const runDir = join(client.socketDir, 'namespaces', AGENT_BROWSER_DAEMON_NAMESPACE, 'run')
      await mkdir(runDir, { recursive: true })
      const livePidPath = join(runDir, `${client.sessionName}.pid`)
      const livePortPath = join(runDir, `${client.sessionName}.port`)
      await writeFile(livePidPath, String(livePid), 'utf8')
      await writeFile(livePortPath, '55556', 'utf8')

      const internal = client as unknown as {
        run: (command: string[], globalArguments?: string[], timeoutMs?: number) => Promise<{ stdout: string; stderr: string }>
      }
      internal.run = vi.fn(async () => ({ stdout: '{}', stderr: '' }))

      await client.bindTarget('TARGET-2')

      expect(existsSync(livePidPath)).toBe(true)
      expect(existsSync(livePortPath)).toBe(true)
    } finally {
      if (isAlive(livePid)) {
        try { process.kill(livePid, 'SIGKILL') } catch { /* already exited */ }
      }
    }
  })
})

function isAlive(pid: number): boolean {
  try {
    process.kill(pid, 0)
    return true
  } catch {
    return false
  }
}

async function waitForExit(child: ReturnType<typeof spawn>, timeoutMs: number): Promise<void> {
  if (child.exitCode !== null || child.signalCode !== null) return
  await new Promise<void>((resolve, reject) => {
    const timer = setTimeout(() => {
      child.off('exit', onExit)
      reject(new Error('captured test daemon did not exit'))
    }, timeoutMs)
    const onExit = (): void => {
      clearTimeout(timer)
      resolve()
    }
    child.once('exit', onExit)
  })
}

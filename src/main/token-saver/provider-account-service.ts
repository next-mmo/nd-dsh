import { spawn } from 'node:child_process'
import { existsSync } from 'node:fs'
import { join } from 'node:path'
import process from 'node:process'
import type { TokenSaverAccountId, TokenSaverAccountState } from '../../shared/token-saver.js'
import { bundledResourceRoot, codexBinPath } from '../app-paths.js'
import { backgroundProcessEnvironment } from '../core/background-process-environment.js'

const CODEX_LOGIN_TIMEOUT_MS = 10 * 60_000
export class ProviderAccountService {
  private onChanged: (() => void) | undefined

  setOnChanged(listener: (() => void) | undefined): void {
    this.onChanged = listener
  }

  accounts(): TokenSaverAccountState[] {
    const codexBin = codexBinPath()
    const codexConnected = codexAuthExists()
    return [
      {
        id: 'codex',
        name: 'Codex',
        kind: 'native',
        available: Boolean(codexBin),
        connectable: Boolean(codexBin),
        connected: codexConnected,
        detail: codexConnected
          ? 'Uses Codex native ChatGPT authentication. ND never copies the Codex credential.'
          : codexBin
            ? 'Connect with the official Codex sign-in flow from inside ND.'
            : 'Codex runtime is not installed in this ND build.',
      },
    ]
  }

  async connect(id: TokenSaverAccountId): Promise<void> {
    if (id === 'codex') await this.connectCodex()
    else throw new Error('Sign in through the official Antigravity CLI for ND Chat.')
    this.onChanged?.()
  }

  async disconnect(id: TokenSaverAccountId): Promise<void> {
    if (id === 'codex') await this.disconnectCodex()
    else throw new Error('Manage your Antigravity account in the official CLI.')
    this.onChanged?.()
  }

  async refresh(): Promise<void> {
    this.onChanged?.()
  }

  private async connectCodex(): Promise<void> {
    const bin = codexBinPath()
    if (!bin) throw new Error('Codex runtime is not installed in this ND build')
    if (codexAuthExists()) return
    await runCodex(bin, ['login'])
    if (!codexAuthExists()) throw new Error('Codex sign-in finished but no native Codex account was detected')
  }

  private async disconnectCodex(): Promise<void> {
    const bin = codexBinPath()
    if (!bin) return
    await runCodex(bin, ['logout'])
  }

}

function codexAuthExists(): boolean {
  const base = process.env.CODEX_HOME?.trim()
    || (process.env.HOME ? join(process.env.HOME, '.codex') : process.env.USERPROFILE ? join(process.env.USERPROFILE, '.codex') : '')
  return Boolean(base) && existsSync(join(base, 'auth.json'))
}

function runCodex(bin: string, args: string[]): Promise<void> {
  const runAsNode = /\.[cm]?js$/i.test(bin)
  const preload = join(bundledResourceRoot(), 'scripts', 'nd-background-process.cjs')
  const nodePolicyArgs = process.platform === 'win32' ? ['--require', preload] : []
  const argv = runAsNode ? [process.execPath, ...nodePolicyArgs, bin, ...args] : [bin, ...args]
  const environment = { ...process.env }
  delete environment.ELECTRON_RUN_AS_NODE
  if (runAsNode) environment.ELECTRON_RUN_AS_NODE = '1'
  return new Promise((resolve, reject) => {
    const child = spawn(argv[0] as string, argv.slice(1), {
      env: backgroundProcessEnvironment(
        environment,
        preload,
      ),
      stdio: ['ignore', 'pipe', 'pipe'],
      windowsHide: true,
    })
    let output = ''
    let settled = false
    const finishReject = (error: Error): void => {
      if (settled) return
      settled = true
      reject(error)
    }
    const timer = setTimeout(() => {
      try { child.kill() } catch { /* already stopped */ }
      finishReject(new Error('Codex sign-in timed out'))
    }, CODEX_LOGIN_TIMEOUT_MS)
    child.stdout?.setEncoding('utf8')
    child.stderr?.setEncoding('utf8')
    child.stdout?.on('data', (chunk: string) => { output += chunk })
    child.stderr?.on('data', (chunk: string) => { output += chunk })
    child.once('error', (error) => {
      clearTimeout(timer)
      finishReject(error)
    })
    child.once('exit', (code) => {
      clearTimeout(timer)
      if (settled) return
      settled = true
      if (code === 0) resolve()
      else reject(new Error(output.trim() || `Codex account command exited with code ${String(code)}`))
    })
  })
}

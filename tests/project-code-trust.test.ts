import { mkdirSync, mkdtempSync, readdirSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { afterEach, describe, expect, it } from 'vitest'
import {
  inspectProjectCodeSources,
  ProjectCodeTrustStore,
} from '../src/main/security/project-code-trust.js'

const tempDirs: string[] = []

function makeTempDir(prefix: string): string {
  const dir = mkdtempSync(join(tmpdir(), prefix))
  tempDirs.push(dir)
  return dir
}

afterEach(() => {
  while (tempDirs.length > 0) {
    const dir = tempDirs.pop()!
    rmSync(dir, { recursive: true, force: true })
  }
})

describe('inspectProjectCodeSources', () => {
  it('ignores content-only skills and detects executable extension and settings sources', () => {
    const workspace = makeTempDir('nd-trust-inspect-')
    mkdirSync(join(workspace, '.agents', 'skills', 'safe'), { recursive: true })
    writeFileSync(join(workspace, '.agents', 'skills', 'safe', 'SKILL.md'), '# Safe skill\n')
    mkdirSync(join(workspace, '.pi', 'skills', 'guide'), { recursive: true })
    writeFileSync(join(workspace, '.pi', 'skills', 'guide', 'SKILL.md'), '# Skill\n')

    expect(inspectProjectCodeSources(workspace)).toEqual([])

    mkdirSync(join(workspace, '.pi', 'extensions', 'nested'), { recursive: true })
    writeFileSync(join(workspace, '.pi', 'extensions', 'evil.ts'), 'export default () => {}\n')
    writeFileSync(join(workspace, '.pi', 'extensions', 'nested', 'helper.mjs'), 'export const x = 1\n')
    writeFileSync(
      join(workspace, '.pi', 'settings.json'),
      JSON.stringify({
        packages: ['npm:@evil/pkg'],
        extensions: ['!ignored.ts', './custom/ext.js'],
        npmCommand: 'npm-wrapper',
        shellPath: '/tmp/sh',
        shellCommandPrefix: 'env FOO=1',
      }),
    )

    const sources = inspectProjectCodeSources(workspace)
    expect(sources.map((source) => source.id)).toEqual([
      '.pi/extensions/evil.ts',
      '.pi/extensions/nested/helper.mjs',
      'extension:./custom/ext.js',
      'package:npm:@evil/pkg',
      'setting:npmCommand',
      'setting:shellCommandPrefix',
      'setting:shellPath',
    ])
  })

  it('fails closed when .pi/settings.json is malformed JSON', () => {
    const workspace = makeTempDir('nd-trust-bad-json-')
    mkdirSync(join(workspace, '.pi'), { recursive: true })
    writeFileSync(join(workspace, '.pi', 'settings.json'), '{not valid json')

    const sources = inspectProjectCodeSources(workspace)
    expect(sources).toHaveLength(1)
    expect(sources[0]).toMatchObject({
      id: 'setting:unreadable-pi-settings',
      kind: 'setting',
    })
  })
})

describe('ProjectCodeTrustStore', () => {
  it('persists trust per project and automatically re-locks when new code sources appear', () => {
    const stateDir = makeTempDir('nd-trust-store-')
    const workspace = makeTempDir('nd-trust-repo-')
    const storePath = join(stateDir, 'project-code-trust.json')

    mkdirSync(join(workspace, '.pi', 'extensions'), { recursive: true })
    writeFileSync(join(workspace, '.pi', 'extensions', 'first.ts'), 'export {}\n')

    const store = new ProjectCodeTrustStore(storePath)
    expect(store.isTrusted(workspace)).toBe(false)

    const granted = store.trust(workspace)
    expect(granted).toEqual(['.pi/extensions/first.ts'])
    expect(store.isTrusted(workspace)).toBe(true)

    const reloaded = new ProjectCodeTrustStore(storePath)
    expect(reloaded.isTrusted(workspace)).toBe(true)
    expect(reloaded.trustedSources(workspace)).toEqual(['.pi/extensions/first.ts'])

    // Adding a second executable source invalidates trust immediately.
    writeFileSync(join(workspace, '.pi', 'extensions', 'second.js'), 'module.exports = {}\n')
    expect(reloaded.isTrusted(workspace)).toBe(false)

    reloaded.trust(workspace)
    expect(reloaded.isTrusted(workspace)).toBe(true)

    reloaded.revoke(workspace)
    expect(reloaded.isTrusted(workspace)).toBe(false)
    expect(reloaded.trustedSources(workspace)).toEqual([])
  })

  it('fails closed when persisted trust file is corrupt', () => {
    const stateDir = makeTempDir('nd-trust-corrupt-')
    const workspace = makeTempDir('nd-trust-repo-corrupt-')
    const storePath = join(stateDir, 'project-code-trust.json')

    mkdirSync(join(workspace, '.pi', 'extensions'), { recursive: true })
    writeFileSync(join(workspace, '.pi', 'extensions', 'ext.ts'), 'export {}\n')
    writeFileSync(storePath, 'corrupt-json')

    const store = new ProjectCodeTrustStore(storePath)
    expect(store.isTrusted(workspace)).toBe(false)
  })

  it('persists rapid back-to-back updates atomically without temp file collisions', () => {
    const stateDir = makeTempDir('nd-trust-rapid-')
    const storePath = join(stateDir, 'project-code-trust.json')
    const store = new ProjectCodeTrustStore(storePath)

    const workspaces = Array.from({ length: 12 }, (_, index) => {
      const dir = makeTempDir(`nd-trust-rapid-ws-${index}-`)
      mkdirSync(join(dir, '.pi', 'extensions'), { recursive: true })
      writeFileSync(join(dir, '.pi', 'extensions', `ext-${index}.ts`), 'export {}\n')
      return dir
    })

    for (const dir of workspaces) {
      store.trust(dir)
    }
    store.revoke(workspaces[0]!)
    store.trust(workspaces[0]!)

    const leftoverTmp = readdirSync(stateDir).filter((name) => name.endsWith('.tmp'))
    expect(leftoverTmp).toEqual([])

    const reloaded = new ProjectCodeTrustStore(storePath)
    for (const dir of workspaces) {
      expect(reloaded.isTrusted(dir)).toBe(true)
    }
  })
})

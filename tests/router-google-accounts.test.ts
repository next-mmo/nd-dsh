import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { expect, it } from 'vitest'
import { retireAntigravityCredentials } from '../src/main/router/retire-antigravity-credentials.js'

it('retires only ND-owned legacy credential files and tolerates repeated startup', () => {
  const root = mkdtempSync(join(tmpdir(), 'nd-retirement-'))
  try {
    const router = join(root, 'nd-router', 'google-oauth')
    const saver = join(root, 'token-saver')
    mkdirSync(router, { recursive: true })
    mkdirSync(saver)
    const managed = [join(router, 'a'.repeat(24) + '.json'), join(saver, 'provider-account-secrets.json')]
    const unrelated = join(router, 'other.json')
    for (const file of [...managed, unrelated]) writeFileSync(file, 'fixture')
    retireAntigravityCredentials(root)
    retireAntigravityCredentials(root)
    expect(managed.some(file => existsSync(file))).toBe(false)
    expect(existsSync(unrelated)).toBe(true)
  } finally {
    rmSync(root, { recursive: true, force: true })
  }
})

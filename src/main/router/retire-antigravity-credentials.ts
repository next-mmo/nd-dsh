import { lstatSync, readdirSync, unlinkSync } from 'node:fs'
import { join } from 'node:path'

/** Remove only files created by ND's retired OAuth flows, without opening credentials. */
export function retireAntigravityCredentials(userData: string): void {
  for (const parts of [['nd-router', 'google-oauth'], ['token-saver']]) {
    try {
      let directory = userData
      for (const part of parts) {
        directory = join(directory, part)
        if (!lstatSync(directory, { throwIfNoEntry: false })?.isDirectory()) break
        if (part !== parts.at(-1)) continue
        const managed = part === 'google-oauth'
          ? /^[a-f0-9]{24}\.json(?:\.\d+\.[a-f0-9-]{36}\.tmp)?$/
          : /^provider-account(?:s|-secrets)\.json(?:\.\d+\.[a-f0-9-]{36}\.tmp)?$/
        for (const entry of readdirSync(directory, { withFileTypes: true })) {
          if (entry.isFile() && managed.test(entry.name)) unlinkSync(join(directory, entry.name))
        }
      }
    } catch {
      console.warn('ND could not remove all retired Antigravity credential files. Cleanup will retry on startup.')
    }
  }
}

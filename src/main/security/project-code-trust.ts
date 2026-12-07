import { randomUUID } from 'node:crypto'
import {
  existsSync,
  lstatSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  renameSync,
  rmSync,
  writeFileSync,
} from 'node:fs'
import { dirname, join, relative, resolve, sep } from 'node:path'

export interface ProjectCodeSource {
  id: string
  kind: 'extension' | 'package' | 'setting'
  detail: string
}

interface PersistedTrustFile {
  version: 1
  trustedByRoot: Record<string, string[]>
}

const CODE_EXTENSION_SUFFIXES = new Set(['.ts', '.js', '.mjs', '.cjs'])
const SETTING_KEYS = ['npmCommand', 'shellPath', 'shellCommandPrefix'] as const
const MAX_EXTENSION_SCAN_DEPTH = 4
const MAX_EXTENSION_SCAN_ENTRIES = 256

function isCodeExtensionFile(name: string): boolean {
  const lower = name.toLowerCase()
  for (const suffix of CODE_EXTENSION_SUFFIXES) {
    if (lower.endsWith(suffix)) return true
  }
  return false
}

function normalizeRootKey(cwd: string): string {
  const resolved = resolve(cwd)
  return process.platform === 'win32' ? resolved.toLowerCase() : resolved
}

function formatPackageOrExtensionEntry(entry: unknown): string | undefined {
  if (typeof entry === 'string') {
    const trimmed = entry.trim()
    return trimmed || undefined
  }
  if (entry && typeof entry === 'object' && !Array.isArray(entry)) {
    const source = (entry as Record<string, unknown>).source
    if (typeof source === 'string' && source.trim()) {
      return source.trim()
    }
    try {
      return JSON.stringify(entry)
    } catch {
      return undefined
    }
  }
  return undefined
}

/**
 * Inspect a workspace directory for executable Pi project code sources.
 * Content-only resources (`.agents/skills`, `.pi/skills`, `.pi/prompts`) are
 * intentionally excluded so normal skills work without extra trust friction.
 */
export function inspectProjectCodeSources(cwd: string): ProjectCodeSource[] {
  const sources: ProjectCodeSource[] = []
  const seenIds = new Set<string>()
  const addSource = (source: ProjectCodeSource) => {
    if (seenIds.has(source.id)) return
    seenIds.add(source.id)
    sources.push(source)
  }

  const extensionsDir = join(cwd, '.pi', 'extensions')
  if (existsSync(extensionsDir)) {
    let scanned = 0
    const walk = (dir: string, depth: number): void => {
      if (depth > MAX_EXTENSION_SCAN_DEPTH || scanned >= MAX_EXTENSION_SCAN_ENTRIES) return
      let entries
      try {
        entries = readdirSync(dir, { withFileTypes: true })
      } catch {
        addSource({
          id: 'extension:unreadable-pi-extensions',
          kind: 'extension',
          detail: '.pi/extensions could not be read',
        })
        return
      }
      for (const entry of entries) {
        if (scanned >= MAX_EXTENSION_SCAN_ENTRIES) break
        scanned += 1
        const full = join(dir, entry.name)
        try {
          if (lstatSync(full).isSymbolicLink()) continue
        } catch {
          continue
        }
        if (entry.isDirectory()) {
          walk(full, depth + 1)
          continue
        }
        if (entry.isFile() && isCodeExtensionFile(entry.name)) {
          const relPosix = relative(cwd, full).split(sep).join('/')
          addSource({
            id: relPosix,
            kind: 'extension',
            detail: `Project extension file ${relPosix}`,
          })
        }
      }
    }
    walk(extensionsDir, 0)
  }

  const settingsPath = join(cwd, '.pi', 'settings.json')
  if (existsSync(settingsPath)) {
    let parsed: unknown
    try {
      parsed = JSON.parse(readFileSync(settingsPath, 'utf8'))
    } catch {
      addSource({
        id: 'setting:unreadable-pi-settings',
        kind: 'setting',
        detail: '.pi/settings.json could not be parsed',
      })
      return sources.sort((left, right) => left.id.localeCompare(right.id))
    }

    if (!parsed || typeof parsed !== 'object' || Array.isArray(parsed)) {
      addSource({
        id: 'setting:unreadable-pi-settings',
        kind: 'setting',
        detail: '.pi/settings.json must be a JSON object',
      })
      return sources.sort((left, right) => left.id.localeCompare(right.id))
    }

    const record = parsed as Record<string, unknown>
    if (Array.isArray(record.packages)) {
      for (const item of record.packages) {
        const entry = formatPackageOrExtensionEntry(item)
        if (!entry) continue
        addSource({
          id: `package:${entry}`,
          kind: 'package',
          detail: `Pi package configured in .pi/settings.json: ${entry}`,
        })
      }
    }

    if (Array.isArray(record.extensions)) {
      for (const item of record.extensions) {
        const entry = formatPackageOrExtensionEntry(item)
        if (!entry || entry.startsWith('!')) continue
        addSource({
          id: `extension:${entry}`,
          kind: 'extension',
          detail: `Pi extension configured in .pi/settings.json: ${entry}`,
        })
      }
    }

    for (const key of SETTING_KEYS) {
      const value = record[key]
      const present =
        typeof value === 'string'
          ? value.trim().length > 0
          : Boolean(value)
      if (present) {
        addSource({
          id: `setting:${key}`,
          kind: 'setting',
          detail: `Pi setting ${key} in .pi/settings.json`,
        })
      }
    }
  }

  return sources.sort((left, right) => left.id.localeCompare(right.id))
}

/**
 * Persistent per-workspace trust registry for Pi executable project code.
 * Adding any new code source in `.pi/extensions` or `.pi/settings.json`
 * automatically invalidates trust until the new set is approved.
 */
export class ProjectCodeTrustStore {
  private loaded = false
  private trustedByRoot = new Map<string, string[]>()

  constructor(private readonly filePath: string) {}

  listSources(cwd: string): ProjectCodeSource[] {
    return inspectProjectCodeSources(cwd)
  }

  trustedSources(cwd: string): string[] {
    this.ensureLoaded()
    return [...(this.trustedByRoot.get(normalizeRootKey(cwd)) ?? [])]
  }

  isTrusted(cwd: string): boolean {
    const sources = inspectProjectCodeSources(cwd)
    if (sources.length === 0) return true
    const trusted = new Set(this.trustedSources(cwd))
    return sources.every((source) => trusted.has(source.id))
  }

  trust(cwd: string, sourceIds?: string[]): string[] {
    this.ensureLoaded()
    const ids = sourceIds ?? inspectProjectCodeSources(cwd).map((source) => source.id)
    const normalized = [...new Set(ids.filter((id) => typeof id === 'string' && id.length > 0))].sort()
    this.trustedByRoot.set(normalizeRootKey(cwd), normalized)
    this.persist()
    return [...normalized]
  }

  revoke(cwd: string): void {
    this.ensureLoaded()
    if (this.trustedByRoot.delete(normalizeRootKey(cwd))) {
      this.persist()
    }
  }

  private ensureLoaded(): void {
    if (this.loaded) return
    this.loaded = true
    if (!existsSync(this.filePath)) return
    try {
      const raw = JSON.parse(readFileSync(this.filePath, 'utf8')) as unknown
      if (!raw || typeof raw !== 'object' || Array.isArray(raw)) return
      const record = raw as Partial<PersistedTrustFile>
      if (record.version !== 1 || !record.trustedByRoot || typeof record.trustedByRoot !== 'object' || Array.isArray(record.trustedByRoot)) {
        return
      }
      for (const [root, ids] of Object.entries(record.trustedByRoot)) {
        if (!Array.isArray(ids)) continue
        const validIds = [...new Set(ids.filter((id): id is string => typeof id === 'string' && id.length > 0))].sort()
        this.trustedByRoot.set(normalizeRootKey(root), validIds)
      }
    } catch {
      // Fail closed: corrupt trust state leaves all code-bearing workspaces untrusted.
      this.trustedByRoot.clear()
    }
  }

  private persist(): void {
    const dir = dirname(this.filePath)
    mkdirSync(dir, { recursive: true })
    const payload: PersistedTrustFile = {
      version: 1,
      trustedByRoot: Object.fromEntries(
        [...this.trustedByRoot.entries()].sort(([left], [right]) => left.localeCompare(right)),
      ),
    }
    const tempPath = `${this.filePath}.${process.pid}.${randomUUID()}.tmp`
    try {
      writeFileSync(tempPath, `${JSON.stringify(payload, null, 2)}\n`, 'utf8')
      renameSync(tempPath, this.filePath)
    } catch (error) {
      try { rmSync(tempPath, { force: true }) } catch { /* best effort */ }
      throw error
    }
  }
}

/** Everything that touches the file system: reading a checkout, staging a copy, writing an approved proposal. */
import { createHash } from "node:crypto"
import {
  cpSync,
  existsSync,
  lstatSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  realpathSync,
  renameSync,
  statSync,
  symlinkSync,
  writeFileSync
} from "node:fs"
import { basename, dirname, join } from "node:path"
import { type FileChange, HARNESS, IGNORE, type Inputs, type Plan, plan, SCRIPT, type Tree } from "./wiring.ts"

export const sha256 = (text: string): string => createHash("sha256").update(text).digest("hex")

/** What the author asked for. Travels through the flow as its payload. */
export interface Settings {
  /** Real path of the `blood/` directory. */
  readonly root: string
  readonly inputs: Inputs
  /** Names of checks the requester accepts not running. Part of what is approved. */
  readonly waived: ReadonlyArray<string>
}

export interface Proposal {
  /** Pins the checkout, the diff, the base and result of every file, the sources read, and the waived checks. */
  readonly digest: string
  readonly plan: Plan
  readonly request: Request
}

/** Output directories, which are never read and never staged. */
const GENERATED = new Set([".blood", "target", "node_modules"])

const walk = (root: string, dir: string): Array<string> =>
  readdirSync(join(root, dir), { withFileTypes: true }).flatMap((entry) => {
    const path = `${dir}/${entry.name}`
    if (entry.isDirectory()) return GENERATED.has(entry.name) ? [] : walk(root, path)
    return entry.isFile() ? [path] : []
  })

export const openRoot = (path: string): string => {
  const root = realpathSync(path)
  for (const file of ["workspace.blood", HARNESS, SCRIPT]) {
    if (!existsSync(join(root, file))) throw new Error(`${root} is not the Blood workspace: ${file} is missing`)
  }
  return root
}

export const diskTree = (root: string): Tree => {
  const texts = new Map<string, string | undefined>()
  let files: ReadonlyArray<string> | undefined
  return {
    read: (path) => {
      if (!texts.has(path)) {
        const full = join(root, path)
        texts.set(path, existsSync(full) ? readFileSync(full, "utf8") : undefined)
      }
      return texts.get(path)
    },
    verifyFiles: () => files ??= walk(root, "verify").sort(),
    traceBytes: (name) => {
      const path = join(root, ".blood/reference", `${name}.bin`)
      const size = existsSync(path) ? statSync(path).size : 0
      return size > 0 ? size : undefined
    }
  }
}

/** The saved form of a proposal. Everything a decision covers is in here. */
export interface Request {
  readonly settings: Settings
  readonly diff: string
  readonly changes: ReadonlyArray<FileChange>
  /** Path and SHA-256 of each source file the registration was derived from. */
  readonly sources: ReadonlyArray<readonly [string, string]>
}

/** Recomputed from a request's content, so an edited request no longer matches its approval. */
export const digestOfRequest = ({ changes, diff, settings, sources }: Request): string =>
  sha256(JSON.stringify({
    version: 1,
    root: settings.root,
    diff,
    files: changes.map(({ after, before, path }) => [path, sha256(before), sha256(after)]),
    sources,
    waived: [...settings.waived].sort()
  }))

export const propose = (settings: Settings): Proposal => {
  const tree = diskTree(settings.root)
  const result = plan(tree, settings.inputs)
  const request: Request = {
    settings,
    diff: result.diff,
    changes: result.changes,
    sources: result.evidence.map((path) => [path, sha256(tree.read(path) ?? "")])
  }
  return { digest: digestOfRequest(request), plan: result, request }
}

/** Only registration files may ever be written. */
const writable = (path: string): boolean =>
  path === HARNESS || path === SCRIPT || path === IGNORE || /^verify\/\w+\/Cargo\.toml$/.test(path)

/** Compares each file with its approved base and result, and refuses anything else before the first write. */
export const pendingWrites = (root: string, changes: ReadonlyArray<FileChange>): ReadonlyArray<FileChange> =>
  changes.filter(({ after, before, path }) => {
    const full = join(root, path)
    if (!writable(path)) throw new Error(`${path} is not a registration file`)
    if (!lstatSync(full).isFile()) throw new Error(`${path} is not a regular file`)
    const now = readFileSync(full, "utf8")
    if (now === after) return false
    if (now !== before) throw new Error(`${path} changed since the proposal was made`)
    return true
  })

export const writeAll = (root: string, changes: ReadonlyArray<FileChange>): ReadonlyArray<string> => {
  const pending = pendingWrites(root, changes)
  for (const { after, path } of pending) {
    const full = join(root, path)
    const partial = `${full}.wire_parity`
    writeFileSync(partial, after, { mode: statSync(full).mode })
    renameSync(partial, full)
  }
  return pending.map(({ path }) => path)
}

/**
 * A copy of the workspace with `changes` applied, for tools that need files.
 * Sibling directories the port reads (`../crates`, `../assets`) are linked, not copied.
 */
export const stage = (root: string, changes: ReadonlyArray<FileChange>, state: string): string => {
  const parent = join(state, "stage")
  mkdirSync(parent, { recursive: true })
  const repo = mkdtempSync(join(parent, "run-"))
  const copy = join(repo, basename(root))
  mkdirSync(copy)
  // Entry by entry: the state directory is inside the root, and cpSync refuses
  // to copy a directory below itself even when a filter excludes the target.
  for (const entry of readdirSync(root).filter((name) => !GENERATED.has(name))) {
    cpSync(join(root, entry), join(copy, entry), { recursive: true, filter: (source) => !GENERATED.has(basename(source)) })
  }
  for (const entry of readdirSync(dirname(root))) {
    if (entry !== basename(root) && entry !== ".git") symlinkSync(join(dirname(root), entry), join(repo, entry))
  }
  for (const { after, path } of changes) writeFileSync(join(copy, path), after)
  return copy
}

// ---------------------------------------------------------------------------
// Proposals waiting for a decision
// ---------------------------------------------------------------------------

const requestPath = (state: string, runId: string): string => join(state, "requests", `${runId}.json`)

export const saveRequest = (state: string, runId: string, request: Request): void => {
  mkdirSync(join(state, "requests"), { recursive: true })
  writeFileSync(requestPath(state, runId), `${JSON.stringify(request, null, 2)}\n`)
}

export const loadRequest = (state: string, runId: string): Request => {
  if (!/^wire-[0-9a-f]{12}-\d+$/.test(runId)) throw new Error(`${runId} is not a run id`)
  const path = requestPath(state, runId)
  if (!existsSync(path)) throw new Error(`no request ${runId}`)
  return JSON.parse(readFileSync(path, "utf8")) as Request
}

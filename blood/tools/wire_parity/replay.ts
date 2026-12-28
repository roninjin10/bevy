/**
 * Replays the port's own history against the wiring rules. Read-only.
 *
 *   node replay.ts --repo <clone> [--split held-out|dev] [--verbose]
 *
 * For every downstream commit that added comparisons, take the tree of that
 * commit, remove only the registration of the new comparisons, and ask `plan`
 * to restore it. The author's own registration is the expected answer. The
 * untouched tree of every commit must produce no findings at all.
 *
 * The split is a hash of the commit id, fixed before the rules were tuned.
 */
import { spawnSync } from "node:child_process"
import { createHash } from "node:crypto"
import { parseArgs } from "node:util"
import { HARNESS, IGNORE, type Inputs, noInputs, type Plan, plan, SCRIPT, type Site, type Tree } from "./wiring.ts"

const UPSTREAM = "640b444543059a94fe39fc14692c9cdb5bff29ff"
/** Read in full while the rules were designed, so never held out. */
const SEEN = ["299440a00", "de46e0a1e", "8019196c1"]

const { values: args } = parseArgs({
  options: {
    repo: { type: "string" },
    split: { type: "string", default: "held-out" },
    head: { type: "string", default: "HEAD" },
    verbose: { type: "boolean", default: false }
  }
})
if (args.repo === undefined) {
  console.error("Usage: node replay.ts --repo <clone> [--split held-out|dev] [--verbose]")
  process.exit(2)
}

const git = (argv: ReadonlyArray<string>, input?: string): Buffer => {
  const run = spawnSync("git", ["-C", args.repo!, ...argv], { input, maxBuffer: 1 << 30 })
  if (run.status !== 0) throw new Error(`git ${argv[0]}: ${run.stderr}`)
  return run.stdout
}

const isHeld = (commit: string): boolean =>
  !SEEN.some((prefix) => commit.startsWith(prefix)) &&
  Number.parseInt(createHash("sha256").update(commit).digest("hex").slice(0, 8), 16) % 5 < 2

const blobs = new Map<string, string>()

/** Registration and source files of one commit, keyed by path below `blood/`. */
const load = (commit: string): Map<string, string> => {
  const entries = git(["ls-tree", "-r", commit, "--", "blood/verify", "blood/.gitignore"]).toString().split("\n").flatMap((line) => {
    const match = /^\d+ blob ([0-9a-f]+)\tblood\/(.*)$/.exec(line)
    return match === null || /\.txt$/.test(match[2]!) ? [] : [{ id: match[1]!, path: match[2]! }]
  })
  const wanted = [...new Set(entries.map(({ id }) => id))].filter((id) => !blobs.has(id))
  if (wanted.length > 0) {
    const out = git(["cat-file", "--batch"], `${wanted.join("\n")}\n`)
    let at = 0
    while (at < out.length) {
      const end = out.indexOf(10, at)
      const [id, , size] = out.subarray(at, end).toString().split(" ")
      blobs.set(id!, out.subarray(end + 1, end + 1 + Number(size)).toString())
      at = end + 1 + Number(size) + 1
    }
  }
  return new Map(entries.map(({ id, path }) => [path, blobs.get(id)!]))
}

const treeOf = (files: ReadonlyMap<string, string>): Tree => ({
  read: (path) => files.get(path),
  verifyFiles: () => [...files.keys()].filter((path) => path.startsWith("verify/")),
  traceBytes: () => undefined
})

interface Wired {
  readonly name: string
  readonly call: string
  readonly message: string
  readonly limit: string
  /** The function of parity.blood that makes the call. */
  readonly within: string
}

const CHECK = /^\s*(\w+)\(std\.sys\.Fs\.read_\w+\("\.blood\/reference\/(\w+)\.bin", (.*)\)\?\)\??$/
const checksIn = (files: ReadonlyMap<string, string>): Map<string, Wired> => {
  const lines = (files.get(HARNESS) ?? "").split("\n")
  let within = ""
  return new Map(lines.flatMap((line, index): Array<[string, Wired]> => {
    within = /^(?:pub |priv )?fn (\w+)\(/.exec(line)?.[1] ?? within
    const match = CHECK.exec(line)
    if (match === null) return []
    const message = /write_out\("(.*)\\n"\)\?$/.exec(lines[index + 1] ?? "")?.[1] ?? ""
    return [[match[2]!, { name: match[2]!, call: line, message, limit: match[3]!, within }]]
  }))
}

const ENUM = /(enum VerificationError \{ )(.*)( \})/
const variantsIn = (text: string | undefined): Array<string> =>
  (ENUM.exec(text ?? "")?.[2] ?? "").split(",").map((v) => v.trim()).filter((v) => v !== "")

/** Removes the registration of `fresh`, leaving everything else the commit changed. */
const unwire = (
  now: ReadonlyMap<string, string>,
  before: ReadonlyMap<string, string>,
  fresh: ReadonlyArray<Wired>
): { readonly files: Map<string, string>; readonly removed: Map<string, Set<Site>> } => {
  const files = new Map(now)
  const removed = new Map(fresh.map(({ name }) => [name, new Set<Site>(["check"])]))
  const harness = files.get(HARNESS)!.split("\n")
  const oldVariants = new Set(variantsIn(before.get(HARNESS)))
  const gone = new Set(variantsIn(now.get(HARNESS)).filter((variant) => !oldVariants.has(variant)))
  const kept: Array<string> = []
  for (let index = 0; index < harness.length; index++) {
    const line = harness[index]!
    if (fresh.some(({ call }) => call === line)) {
      if ((harness[index + 1] ?? "").includes("Stdio.write_out(")) index++
      continue
    }
    const arm = /^\s*(?:VerificationError)?\.(\w+) => \d+,$/.exec(line)
    if (arm !== null && gone.has(arm[1]!)) continue
    kept.push(line.replace(ENUM, (_, open, body, close) =>
      `${open}${(body as string).split(",").map((v) => v.trim()).filter((v) => v !== "" && !gone.has(v)).join(", ")}${close}`))
  }
  files.set(HARNESS, kept.join("\n"))
  for (const { name } of fresh) {
    const sites = removed.get(name)!
    const used = [...gone].filter((variant) => new RegExp(`\\.${variant}\\b`).test(now.get(`verify/${name}.blood`) ?? ""))
    if (used.length > 0) sites.add("variant").add("exit-code")
    let script = files.get(SCRIPT)!
    const run = new RegExp(`^.*--manifest-path verify/(\\w+)/Cargo\\.toml.*> \\.blood/reference/${name}\\.bin\\n`, "m").exec(script)
    const native = new RegExp(`^rustc [^\\n]*-o \\.blood/reference/${name}\\n\\.blood/reference/${name} > \\.blood/reference/${name}\\.bin\\n`, "m")
    let crate = "ecs"
    let bin = name
    if (run !== null) {
      crate = run[1]!
      bin = /--bin (\w+)/.exec(run[0])?.[1] ?? name
      script = script.replace(run[0], "")
    } else if (native.test(script)) {
      crate = ""
      script = script.replace(native, "")
    } else script = script.replace(/for suite in[\s\S]*?; do\n/, (block) => block.replace(new RegExp(` ${name}(?=[ ;\\n])`), ""))
    if (script !== files.get(SCRIPT)) sites.add("producer")
    files.set(SCRIPT, script)
    const manifest = `verify/${crate}/Cargo.toml`
    const block = `[[bin]]\nname = "${bin}"\npath = "${bin}.rs"\n`
    const text = files.get(manifest)
    if (crate !== "" && text?.includes(block) && !(before.get(manifest) ?? "").includes(block)) {
      files.set(manifest, text.includes(`\n${block}`) ? text.replace(`\n${block}`, "") : text.replace(block, ""))
      sites.add("manifest")
    }
    const exception = `!verify/${crate}/Cargo.lock\n`
    if (now.get(IGNORE)?.includes(exception) && !before.get(IGNORE)?.includes(exception)) {
      files.set(IGNORE, files.get(IGNORE)!.replace(exception, ""))
      sites.add("lockfile")
    }
  }
  return { files, removed }
}

const value = (expression: string): number | undefined =>
  /^[\d *+]+$/.test(expression)
    ? expression.split("+").map((term) => term.split("*").reduce((product, factor) => product * Number(factor), 1)).reduce((a, b) => a + b, 0)
    : undefined

const linesOf = (text: string | undefined): Array<string> => (text ?? "").split("\n").map((line) => line.trim()).filter((line) => line !== "")
const sameLines = (a: string | undefined, b: string | undefined): boolean => linesOf(a).sort().join("\n") === linesOf(b).sort().join("\n")

const commits = git(["rev-list", "--reverse", `${UPSTREAM}..${args.head}`]).toString().trim().split("\n")
const chosen = commits.filter((commit) => isHeld(commit) === (args.split === "held-out"))
const total = {
  commits: 0, cleanTrees: 0, falseFindings: 0, falseBlockers: 0, unreadable: 0, adding: 0, comparisons: 0, sites: 0, sitesFound: 0, sitesWrong: 0,
  restored: 0, needsLimit: 0, otherBlocked: 0,
  filesCompared: 0, filesIdentical: 0, filesSameLines: 0, checkCall: 0, sameFunction: 0, limitExact: 0, limitEnough: 0, exitCodes: 0,
  exitCodesAnyOrder: 0, producerLines: 0,
  singles: 0, singlesFound: 0, singlesExtra: 0, singlesRestored: 0, linesWritten: 0
}
const say = (...parts: ReadonlyArray<unknown>) => args.verbose ? console.log(...parts) : undefined

for (const commit of chosen) {
  const now = load(commit)
  if (!variantsIn(now.get(HARNESS)).length || !now.has(SCRIPT)) {
    total.unreadable++
    say(commit.slice(0, 9), "harness format predates VerificationError")
    continue
  }
  total.commits++
  const clean = plan(treeOf(now))
  if (clean.findings.length + clean.blockers.length + clean.faults.length === 0) total.cleanTrees++
  total.falseFindings += clean.findings.length + clean.faults.length
  total.falseBlockers += clean.blockers.length
  for (const { detail, name } of [...clean.findings, ...clean.blockers]) say(commit.slice(0, 9), "FALSE", name, detail)
  for (const fault of clean.faults) say(commit.slice(0, 9), "FAULT", fault)

  const before = load(`${commit}^`)
  const known = checksIn(before)
  const fresh = [...checksIn(now).values()].filter(({ name }) => !known.has(name))
  if (fresh.length === 0) continue
  total.adding++
  total.comparisons += fresh.length
  const { files, removed } = unwire(now, before, fresh)
  const bare = plan(treeOf(files))
  const messages = Object.fromEntries(fresh.map(({ message, name }) => [name, message]))
  const asked = fresh.filter(({ name }) => bare.blockers.some((b) => b.name === name && b.detail.startsWith("trace size unknown")))
  total.needsLimit += asked.length
  const inputs: Inputs = { ...noInputs, messages, limits: Object.fromEntries(asked.map(({ limit, name }) => [name, limit])) }
  const full = plan(treeOf(files), inputs)
  const sitesOf = (result: Plan, name: string) => new Set(result.findings.filter((f) => f.name === name).map((f) => f.site))
  for (const { call, limit, name, within } of fresh) {
    const expected = removed.get(name)!
    const found = sitesOf(full, name)
    total.sites += expected.size
    total.sitesFound += [...expected].filter((site) => found.has(site)).length
    total.sitesWrong += [...found].filter((site) => !expected.has(site)).length
    for (const site of expected) if (!found.has(site)) say(commit.slice(0, 9), "MISSED", name, site)
    for (const site of found) if (!expected.has(site)) say(commit.slice(0, 9), "EXTRA", name, site)
    const why = full.blockers.filter((b) => b.name === name)
    if (why.length > 0) {
      total.otherBlocked++
      say(commit.slice(0, 9), "BLOCKED", name, why.map(({ detail }) => detail).join("; "))
      continue
    }
    total.restored++
    const after = new Map(files)
    for (const change of full.changes) after.set(change.path, change.after)
    const proposed = checksIn(after).get(name)
    const strip = (text: string) => text.trim().replace(/", .*\)\?\)/, "\", N)?)")
    if (proposed !== undefined && strip(proposed.call) === strip(call)) total.checkCall++
    else say(commit.slice(0, 9), "CALL", name, proposed?.call.trim(), "!=", call.trim())
    if (proposed?.within === within) total.sameFunction++
    else say(commit.slice(0, 9), "FUNCTION", name, proposed?.within, "!=", within)
    if (proposed?.limit === limit) total.limitExact++
    const [want, got] = [value(limit), value(proposed?.limit ?? "")]
    if (proposed?.limit === limit || (want !== undefined && got !== undefined && got <= want)) total.limitEnough++
    else say(commit.slice(0, 9), "LIMIT", name, proposed?.limit, "!=", limit)
    const armOf = (text: string | undefined) => [...(text ?? "").matchAll(/\.(\w+Mismatch) => (\d+),/g)].map((m) => `${m[1]}=${m[2]}`)
    const own = armOf(now.get(HARNESS)).filter((arm) => new RegExp(`\\.${arm.split("=")[0]}\\b`).test(now.get(`verify/${name}.blood`) ?? ""))
    if (own.every((arm) => armOf(after.get(HARNESS)).includes(arm))) total.exitCodes++
    else say(commit.slice(0, 9), "CODE", name, own.join(" "))
    const numbers = (text: string | undefined) => armOf(text).map((arm) => arm.split("=")[1])
    if (numbers(after.get(HARNESS)).join() === numbers(now.get(HARNESS)).join()) total.exitCodesAnyOrder++
    const producer = (text: string | undefined) => linesOf(text).filter((line) => line.endsWith(`.blood/reference/${name}.bin`)).join("\n")
    if (producer(after.get(SCRIPT)) === producer(now.get(SCRIPT))) total.producerLines++
    else say(commit.slice(0, 9), "PRODUCER", name, producer(after.get(SCRIPT)), "!=", producer(now.get(SCRIPT)))
  }
  if (full.blockers.length === 0) {
    for (const change of full.changes) {
      total.filesCompared++
      const same = change.after === now.get(change.path)
      if (same) total.filesIdentical++
      if (sameLines(change.after, now.get(change.path))) total.filesSameLines++
      else say(commit.slice(0, 9), "DIFFERS", change.path)
      total.linesWritten += change.after.split("\n").length - change.before.split("\n").length
    }
  }
  // Single omissions: remove one site at a time from the finished tree.
  for (const wired of fresh) {
    for (const site of removed.get(wired.name)!) {
      if (site === "variant") continue
      const all = unwire(now, before, [wired]).files
      const partial = new Map(now)
      if (site === "manifest") {
        for (const [path, text] of all) if (path.endsWith("Cargo.toml")) partial.set(path, text)
      } else if (site === "lockfile") partial.set(IGNORE, all.get(IGNORE)!)
      else if (site === "producer") partial.set(SCRIPT, all.get(SCRIPT)!)
      else if (site === "check") {
        const lines = now.get(HARNESS)!.split("\n")
        const at = lines.indexOf(wired.call)
        lines.splice(at, lines[at + 1]!.includes("Stdio.write_out(") ? 2 : 1)
        partial.set(HARNESS, lines.join("\n"))
      } else {
        const variant = variantsIn(now.get(HARNESS)).find((v) =>
          !variantsIn(before.get(HARNESS)).includes(v) && new RegExp(`\\.${v}\\b`).test(now.get(`verify/${wired.name}.blood`) ?? ""))
        partial.set(HARNESS, now.get(HARNESS)!.split("\n").filter((line) => !new RegExp(`\\.${variant} => \\d+,$`).test(line)).join("\n"))
      }
      if ([...partial].every(([path, text]) => now.get(path) === text)) continue
      total.singles++
      const result = plan(treeOf(partial), { ...inputs, limits: { [wired.name]: wired.limit } })
      const hit = result.findings.some((f) => f.name === wired.name && f.site === site)
      if (hit) total.singlesFound++
      else say(commit.slice(0, 9), "SINGLE MISSED", wired.name, site)
      const extra = result.findings.filter((f) => f.name !== wired.name || f.site !== site)
      total.singlesExtra += extra.length
      for (const f of extra) say(commit.slice(0, 9), "SINGLE EXTRA", wired.name, site, "->", f.name, f.site)
      if (result.blockers.length === 0 && hit) total.singlesRestored++
      else for (const b of result.blockers) say(commit.slice(0, 9), "SINGLE BLOCKED", wired.name, site, b.detail)
    }
  }
}
console.log(JSON.stringify({ split: args.split, ...total }, null, 2))

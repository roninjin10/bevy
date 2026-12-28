/**
 * Finds reference comparisons that are not fully registered with the parity
 * harness, and computes the edits that register them.
 *
 * A comparison `x` is authored in two files: a reference program
 * (`verify/<crate>/x.rs` or `verify/x.rs`) and a verifier (`verify/x.blood`).
 * Everything else is registration, spread over up to four files:
 *
 *   manifest   `[[bin]]` in `verify/<crate>/Cargo.toml`
 *   lockfile   `!verify/<crate>/Cargo.lock` in `.gitignore`
 *   producer   the line in `verify/parity.sh` that writes `.blood/reference/x.bin`
 *   variant    the failure in `VerificationError`
 *   exit-code  the next free process exit code for that failure
 *   check      the bounded read, the call and its message in `verify/parity.blood`
 *
 * This module is pure: it reads through a `Tree` and returns text. It never
 * guesses what only the author knows. A comparison it cannot register
 * completely is reported as blocked and gets no edits at all.
 */
import { unifiedDiff } from "./diff.ts"

export const HARNESS = "verify/parity.blood"
export const SCRIPT = "verify/parity.sh"
export const IGNORE = ".gitignore"
/** The crate whose programs `parity.sh` builds from its `for suite in` list. */
const BATCH_CRATE = "ecs"
/** `main` returns `u8`, so a failure code above this cannot be represented. */
export const MAX_EXIT_CODE = 255

/** Read access to the Blood workspace. Paths are relative to `blood/`. */
export interface Tree {
  readonly read: (path: string) => string | undefined
  /** Every file under `verify/`, build output excluded. */
  readonly verifyFiles: () => ReadonlyArray<string>
  /** Size of a generated trace in `.blood/reference`, when it exists locally. */
  readonly traceBytes: (name: string) => number | undefined
}

/** What the author can state and the source files cannot. Keyed by comparison name. */
export interface Inputs {
  readonly messages: Readonly<Record<string, string>>
  readonly limits: Readonly<Record<string, string>>
  readonly groups: Readonly<Record<string, string>>
}

export const noInputs: Inputs = { messages: {}, limits: {}, groups: {} }

export type Site = "manifest" | "lockfile" | "producer" | "variant" | "exit-code" | "check"

export interface Finding {
  readonly name: string
  readonly site: Site
  readonly path: string
  readonly detail: string
}

export interface Blocker {
  readonly name: string
  readonly detail: string
}

export interface FileChange {
  readonly path: string
  readonly before: string
  readonly after: string
}

export interface Plan {
  readonly findings: ReadonlyArray<Finding>
  readonly blockers: ReadonlyArray<Blocker>
  /** Problems in the existing registration that no edit here repairs. */
  readonly faults: ReadonlyArray<string>
  readonly notes: ReadonlyArray<string>
  readonly changes: ReadonlyArray<FileChange>
  readonly diff: string
  /** Source files whose content the registration was derived from. */
  readonly evidence: ReadonlyArray<string>
}

// ---------------------------------------------------------------------------
// parity.blood
// ---------------------------------------------------------------------------

interface Call {
  readonly fn: string
  readonly trace: string
}

interface Group {
  readonly fn: string
  /** Undefined when the function has no `needs` clause to check against. */
  readonly needs: ReadonlyArray<string> | undefined
  readonly handles: ReadonlyArray<string>
  readonly calls: ReadonlyArray<Call>
  /** Line index after which the next check belongs. */
  readonly lastLine: number
  readonly indent: string
}

interface Arm {
  readonly variant: string
  readonly code: number
  readonly line: number
}

interface Harness {
  readonly variants: ReadonlyArray<string>
  readonly enumLine: number
  readonly arms: ReadonlyArray<Arm>
  readonly armPrefix: string
  /** Exit codes the other failure types already use. */
  readonly reserved: ReadonlySet<number>
  readonly groups: ReadonlyArray<Group>
}

const ENUM = /^((?:pub )?enum VerificationError \{ )(.*?)(,?) \}$/
const ARM = /^(\s*(?:VerificationError)?\.)(\w+) => (\d+),$/
const CHECK = /^(\s*)(\w+)\(std\.sys\.Fs\.read_\w+\("\.blood\/reference\/(\w+)\.bin", .*\)\?\)\??$/
const FUNCTION = /^(?:pub |priv )?fn (\w+)\(/
const list = (text: string | undefined): Array<string> =>
  (text ?? "").split(/[,\n]/).map((item) => item.trim()).filter((item) => item !== "")

/** `a.b.C` and `a.b.C.Variant` both name the failure type `a.b.C`. */
const failureType = (path: string): string => {
  const parts = path.split(".")
  const type = parts.findIndex((part) => /^[A-Z]/.test(part))
  return type < 0 ? path : parts.slice(0, type + 1).join(".")
}

const parseHarness = (text: string): Harness | string => {
  const lines = text.split("\n")
  const enumLine = lines.findIndex((line) => ENUM.test(line))
  if (enumLine < 0) return "VerificationError is not declared on one line"
  const variants = list(ENUM.exec(lines[enumLine]!)![2])
  const arms: Array<Arm> = []
  const reserved = new Set<number>()
  let armPrefix = ""
  const starts: Array<{ readonly fn: string; readonly line: number }> = []
  lines.forEach((line, index) => {
    const arm = ARM.exec(line)
    if (arm !== null && /Mismatch$/.test(arm[2]!)) {
      arms.push({ variant: arm[2]!, code: Number(arm[3]), line: index })
      armPrefix = arm[1]!
    } else {
      const other = / => (\d+),$/.exec(line)
      if (other !== null) reserved.add(Number(other[1]))
    }
    const start = FUNCTION.exec(line)
    if (start !== null) starts.push({ fn: start[1]!, line: index })
  })
  const groups: Array<Group> = []
  starts.forEach(({ fn, line }, index) => {
    const end = starts[index + 1]?.line ?? lines.length
    const body = lines.slice(line, end)
    const calls: Array<Call> = []
    let lastLine = -1
    let indent = ""
    body.forEach((text, offset) => {
      const call = CHECK.exec(text)
      if (call === null) return
      calls.push({ fn: call[2]!, trace: call[3]! })
      indent = call[1]!
      const next = body[offset + 1] ?? ""
      lastLine = line + offset + (next.includes("Stdio.write_out(") ? 1 : 0)
    })
    if (calls.length === 0) return
    const header = body[0]!
    const caught = body.slice(body.findIndex((text) => /\} catch \{/.test(text)))
    groups.push({
      fn,
      needs: /needs \{([^}]*)\}/.exec(header) === null ? undefined : list(/needs \{([^}]*)\}/.exec(header)![1]),
      handles: [
        ...list(/fails \{([^}]*)\}/.exec(header)?.[1]),
        ...caught.flatMap((text) => text.match(/\b[a-z]\w*(?:\.\w+)+|\bVerificationError\b/g) ?? []).map(failureType)
      ],
      calls,
      lastLine,
      indent
    })
  })
  if (arms.length === 0) return "no exit codes found for VerificationError"
  if (groups.length === 0) return "no checks found"
  return { variants, enumLine, arms, armPrefix, reserved, groups }
}

const highestCode = (harness: Harness): number => Math.max(...harness.arms.map(({ code }) => code), ...harness.reserved)

// ---------------------------------------------------------------------------
// parity.sh and the Cargo manifests
// ---------------------------------------------------------------------------

interface Producer {
  readonly trace: string
  readonly crate: string | undefined
  readonly bin: string
  readonly locked: boolean
  readonly line: number
}

const SUITES = /for suite in([\s\S]*?); do\n/
const CARGO_RUN = /^\s*cargo run .*--manifest-path verify\/(\w+)\/Cargo\.toml(.*?) > \.blood\/reference\/(\w+)\.bin$/
const RUSTC_RUN = /^\.blood\/reference\/(\w+) > \.blood\/reference\/(\w+)\.bin$/

/**
 * In clean mode the script empties one oversized trace before the batch and
 * regenerates it last, so its suite has to stay at the end of the list.
 */
const KEPT_LAST = /^\s*: > \.blood\/reference\/(\w+)\.bin$/m

const parseProducers = (script: string): Array<Producer> => {
  const found: Array<Producer> = []
  script.split("\n").forEach((line, index) => {
    const run = CARGO_RUN.exec(line)
    if (run !== null) {
      const bin = /--bin (\w+)/.exec(run[2]!)?.[1] ?? run[3]!
      found.push({ trace: run[3]!, crate: run[1]!, bin, locked: line.includes("--locked"), line: index })
    }
    const native = RUSTC_RUN.exec(line)
    if (native !== null) found.push({ trace: native[2]!, crate: undefined, bin: native[1]!, locked: false, line: index })
  })
  const suites = SUITES.exec(script)
  if (suites !== null) {
    const line = script.slice(0, suites.index + suites[0].length).split("\n").length - 2
    for (const name of suites[1]!.replaceAll("\\\n", " ").split(/\s+/).filter((word) => word !== "")) {
      found.push({ trace: name, crate: BATCH_CRATE, bin: name, locked: false, line })
    }
  }
  return found
}

const parseBins = (manifest: string): Array<string> =>
  [...manifest.matchAll(/^\[\[bin\]\]\n(?:(?!\[).*\n?)*/gm)].flatMap((block) => {
    const name = /^name = "([^"]+)"$/m.exec(block[0])
    return name === null ? [] : [name[1]!]
  })

// ---------------------------------------------------------------------------
// verify/*.blood and verify/**/*.rs
// ---------------------------------------------------------------------------

interface Verifier {
  readonly name: string
  readonly path: string
  readonly fn: string
  readonly needs: ReadonlyArray<string>
  readonly fails: ReadonlyArray<string>
  readonly variants: ReadonlyArray<string>
  /** The exact trace length the verifier insists on, as written there. */
  readonly length: string | undefined
}

interface Program {
  readonly name: string
  readonly path: string
  readonly crate: string | undefined
  /** Generated Rust this program includes from `.blood/reference`. */
  readonly includes: ReadonlyArray<string>
}

const ENTRY =
  /^(?:pub |priv )?fn (\w+)\(\s*data: \[u8\]\s*\)\s*(?:->\s*\w+\s*)?(?:needs\s*\{([^}]*)\}\s*)?(?:fails\s*\{([^}]*)\}\s*)?\{/gm
const LENGTH = /(?:assert (?:[^\n]*&& )?data\.len\(\) == |if data\.len\(\) != )([^\n{&|]+)/
/** Integer arithmetic over literals and named constants, nothing that depends on the data. */
const CONSTANT = /^(?:\d+|[A-Z][A-Z0-9_]*)(?: [*+] (?:\d+|[A-Z][A-Z0-9_]*))*$/

const parseVerifiers = (tree: Tree, files: ReadonlyArray<string>, called: ReadonlySet<string>): Array<Verifier> => {
  const sources = files
    .filter((path) => /^verify\/\w+\.blood$/.test(path) && path !== HARNESS && !path.endsWith("_tests.blood"))
    .map((path) => ({ path, text: tree.read(path) ?? "" }))
  const uses = new Map<string, number>()
  for (const { text } of sources) {
    for (const [, name] of text.matchAll(/\b(\w+)\(/g)) uses.set(name!, (uses.get(name!) ?? 0) + 1)
  }
  // A few existing verifiers live in the harness itself.
  sources.push({ path: HARNESS, text: tree.read(HARNESS) ?? "" })
  return sources.flatMap(({ path, text }) =>
    [...text.matchAll(ENTRY)]
      // A harness call identifies the entry point even if a method shares its name.
      .filter((match) => called.has(match[1]!) || (path !== HARNESS && uses.get(match[1]!) === 1))
      .map((match) => {
        const length = LENGTH.exec(text)?.[1]?.trim()
        return {
          name: path.slice("verify/".length, -".blood".length),
          path,
          fn: match[1]!,
          needs: list(match[2]),
          fails: list(match[3]),
          // The harness also contains the exit arms of every other comparison.
          variants: path === HARNESS ? [] : [...new Set([...text.matchAll(/(?:^|[\s(])(?:VerificationError)?\.(\w+Mismatch)\b/g)].map((m) => m[1]!))],
          length: length !== undefined && CONSTANT.test(length) ? length : undefined
        }
      })
  )
}

const parsePrograms = (tree: Tree, files: ReadonlyArray<string>): Array<Program> =>
  files.flatMap((path) => {
    const match = /^verify\/(?:(\w+)\/)?(\w+)\.rs$/.exec(path)
    const text = match === null ? undefined : tree.read(path)
    if (match === null || text === undefined || !/^(?:pub )?fn main\(/m.test(text)) return []
    const includes = [...text.matchAll(/include!\(\s*"(?:\.\.\/)+\.blood\/reference\/(\w+\.rs)"/g)].map((m) => m[1]!)
    return [{ name: match[2]!, path, crate: match[1], includes: [...new Set(includes)] }]
  })

/** The program that writes `name`'s trace, or why it cannot be told. */
const pair = (name: string, programs: ReadonlyArray<Program>, producers: ReadonlyArray<Producer>): Program | string => {
  const producer = producers.find(({ trace }) => trace === name)
  if (producer !== undefined) {
    return programs.find((p) => p.crate === producer.crate && p.name === producer.bin) ??
      `parity.sh runs ${producer.crate ?? "rustc"}:${producer.bin}, which has no source file`
  }
  const free = programs.filter((p) => !producers.some(({ bin, crate }) => bin === p.name && crate === p.crate))
  const exact = free.filter((p) => p.name === name)
  const candidates = exact.length > 0 ? exact : free.filter((p) => name.endsWith(`_${p.name}`))
  if (candidates.length === 1) return candidates[0]!
  return candidates.length === 0
    ? `no reference program: expected verify/<crate>/${name}.rs or verify/${name}.rs with fn main`
    : `ambiguous reference program: ${candidates.map(({ path }) => path).join(", ")}`
}

// ---------------------------------------------------------------------------
// Edits
// ---------------------------------------------------------------------------

const insertAfter = (text: string, line: number, added: ReadonlyArray<string>): string => {
  const lines = text.split("\n")
  lines.splice(line + 1, 0, ...added)
  return lines.join("\n")
}

const addBin = (manifest: string, name: string): string => {
  const block = `[[bin]]\nname = "${name}"\npath = "${name}.rs"\n`
  const last = [...manifest.matchAll(/^\[\[bin\]\]\n(?:(?!\[).*\S.*\n?)*/gm)].at(-1)
  const text = manifest.endsWith("\n") ? manifest : `${manifest}\n`
  if (last === undefined) return `${text}\n${block}`
  const end = last.index + last[0].length
  return `${text.slice(0, end)}\n${block}${text.slice(end)}`
}

const addProducer = (
  script: string,
  name: string,
  program: Program,
  producers: ReadonlyArray<Producer>
): string | { readonly blocked: string } => {
  const lines = script.split("\n")
  const generated = program.includes.map((file) =>
    lines.findLastIndex((line) => new RegExp(`>>? "?\\.blood/reference/${file.replace(".", "\\.")}"?(?:$|[ |;])`).test(line))
  )
  const absent = program.includes.filter((_, index) => generated[index]! < 0)
  if (absent.length > 0) {
    return { blocked: `${program.path} includes .blood/reference/${absent.join(", ")}, which parity.sh never writes` }
  }
  if (program.crate === BATCH_CRATE) {
    const suites = SUITES.exec(script)
    if (suites === null) return { blocked: "parity.sh has no suite list to extend" }
    if (program.name !== name) {
      return { blocked: `the suite list names traces after programs, but ${program.path} would have to write ${name}.bin` }
    }
    const tail = KEPT_LAST.exec(script)
    const suffix = tail !== null && suites[0].endsWith(` ${tail[1]}; do\n`) ? ` ${tail[1]}; do\n` : "; do\n"
    const end = suites.index + suites[0].length - suffix.length
    return `${script.slice(0, end)} ${name}${script.slice(end)}`
  }
  const output = `.blood/reference/${name}`
  const siblings = producers.filter(({ crate, line }) => crate === program.crate && CARGO_RUN.test(lines[line]!))
  const sibling = siblings.at(-1)
  let added: Array<string>
  if (program.crate === undefined) {
    added = [`rustc --edition=2024 ${program.path} -o ${output}`, `${output} > ${output}.bin`]
  } else if (sibling === undefined) {
    added = [
      `cargo run --quiet --locked --manifest-path verify/${program.crate}/Cargo.toml --bin ${program.name} > ${output}.bin`
    ]
  } else {
    const command = lines[sibling.line]!.replace(/ --bin \w+/, "").replace(/ > \S+$/, "")
    added = [`${command} --bin ${program.name} > ${output}.bin`]
  }
  // Run right after the sources it includes exist, else beside its crate, else
  // before the batch starts, where every generated source is available.
  const batch = lines.findIndex((line) => /^run_reference_batch\(\) \{$|^for suite in/.test(line))
  const mkdir = lines.findIndex((line) => line.startsWith("mkdir -p .blood/reference"))
  const anchor = generated.length > 0
    ? Math.max(...generated)
    : sibling !== undefined
    ? sibling.line
    : batch > 0
    ? batch - 1
    : mkdir
  if (anchor < 0) return { blocked: "parity.sh has no recognizable place for a new run" }
  return insertAfter(script, anchor, added)
}

const defaultMessage = (name: string): string => `Matched the ${name.replaceAll("_", " ")} reference trace against Bevy.`

/** Text that cannot leave the string literal or interpolate when pasted into Blood source. */
const PLAIN = /^[^"\\${}\u0000-\u001f\u007f]{1,400}$/

// ---------------------------------------------------------------------------
// Scan
// ---------------------------------------------------------------------------

export const plan = (tree: Tree, inputs: Inputs = noInputs): Plan => {
  const files = tree.verifyFiles()
  const texts = new Map<string, string>()
  const read = (path: string): string => texts.get(path) ?? tree.read(path) ?? ""
  const findings: Array<Finding> = []
  const blockers: Array<Blocker> = []
  const faults: Array<string> = []
  const notes: Array<string> = []
  const evidence = new Set<string>()

  const harness = parseHarness(read(HARNESS))
  if (typeof harness === "string" || read(SCRIPT) === "") {
    return {
      findings,
      blockers,
      faults: [`${HARNESS}: ${typeof harness === "string" ? harness : `${SCRIPT} is missing`}`],
      notes,
      changes: [],
      diff: "",
      evidence: []
    }
  }

  // The registration has to be sound before anything is added to it.
  const codes = new Map<number, string>()
  for (const { code, variant } of harness.arms) {
    if (codes.has(code)) faults.push(`${HARNESS}: exit code ${code} is shared by ${codes.get(code)} and ${variant}`)
    codes.set(code, variant)
    if (harness.reserved.has(code)) faults.push(`${HARNESS}: exit code ${code} of ${variant} also reports another failure type`)
    if (code > MAX_EXIT_CODE) faults.push(`${HARNESS}: exit code ${code} of ${variant} does not fit the u8 main returns`)
    if (!harness.variants.includes(variant)) faults.push(`${HARNESS}: exit code ${code} names unknown failure ${variant}`)
  }

  const calls = harness.groups.flatMap((group) => group.calls)
  const called = new Set(calls.map(({ fn }) => fn))
  const verifiers = parseVerifiers(tree, files, called)
  const programs = parsePrograms(tree, files)
  const producers = parseProducers(read(SCRIPT))
  const byName = new Map<string, Verifier>()
  for (const verifier of verifiers) {
    if (byName.has(verifier.name)) {
      blockers.push({ name: verifier.name, detail: `${verifier.path} has two entry points: ${byName.get(verifier.name)!.fn} and ${verifier.fn}` })
    } else byName.set(verifier.name, verifier)
  }
  const blocked = new Set(blockers.map(({ name }) => name))
  const claimed = new Set<string>()

  const names = new Set<string>([
    ...calls.map(({ trace }) => trace),
    ...producers.map(({ trace }) => trace),
    ...verifiers.filter(({ fn }) => !called.has(fn)).map(({ name }) => name)
  ])

  for (const name of [...names].sort()) {
    const wired = calls.find(({ trace }) => trace === name)
    const verifier = wired === undefined ? byName.get(name) : verifiers.find(({ fn }) => fn === wired.fn) ?? byName.get(name)
    const program = pair(name, programs, producers)
    if (typeof program !== "string") claimed.add(program.path)
    const produced = producers.some(({ trace }) => trace === name)
    const manifest = typeof program === "string" || program.crate === undefined
      ? undefined
      : `verify/${program.crate}/Cargo.toml`
    const locked = typeof program !== "string" && program.crate !== undefined && program.crate !== BATCH_CRATE
    const exception = locked ? `!verify/${program.crate}/Cargo.lock` : ""
    const unlisted = verifier?.variants.filter((variant) => !harness.variants.includes(variant)) ?? []
    const uncoded = verifier?.variants.filter((variant) => !harness.arms.some((arm) => arm.variant === variant)) ?? []

    const missing: Array<Finding> = []
    const miss = (site: Site, path: string, detail: string) => missing.push({ name, site, path, detail })
    if (manifest !== undefined && typeof program !== "string" && !parseBins(read(manifest)).includes(program.name)) {
      miss("manifest", manifest, `no [[bin]] for ${program.path}`)
    }
    if (locked && files.includes(`verify/${program.crate}/Cargo.lock`) && !read(IGNORE).split("\n").includes(exception)) {
      miss("lockfile", IGNORE, `verify/${program.crate}/Cargo.lock is ignored, so --locked fails in a fresh clone`)
    }
    if (!produced) miss("producer", SCRIPT, `nothing writes .blood/reference/${name}.bin`)
    for (const variant of unlisted) miss("variant", HARNESS, `VerificationError has no ${variant}`)
    for (const variant of uncoded) miss("exit-code", HARNESS, `${variant} has no exit code`)
    if (wired === undefined) miss("check", HARNESS, `the ${name} trace is never compared`)
    findings.push(...missing)
    if (blocked.has(name)) continue

    // From here on, either every missing site can be written or none is.
    const reasons: Array<string> = []
    if (verifier === undefined) reasons.push(`no verifier: expected verify/${name}.blood with one fn taking data: [u8]`)
    if (typeof program === "string") reasons.push(program)
    if (typeof program !== "string" && manifest !== undefined && !files.includes(manifest)) reasons.push(`${manifest} is missing`)
    if (locked && !files.includes(`verify/${program.crate}/Cargo.lock`)) {
      reasons.push(`verify/${program.crate}/Cargo.lock is missing and parity.sh runs with --locked`)
    }
    // A registered call and producer can outlive their source files.
    if (missing.length === 0 && reasons.length === 0) continue
    if (typeof program !== "string" && program.crate === undefined && !produced) {
      const external = [...read(program.path).matchAll(/^use (?!std\b|core\b|alloc\b|crate\b|self\b|super\b)(\w+)::/gm)]
        .map((m) => m[1]!)
        .filter((crate) => !new RegExp(`^\\s*(?:pub )?mod ${crate}\\b`, "m").test(read(program.path)))
      if (external.length > 0) reasons.push(`${program.path} links ${external.join(", ")}: add its rustc lines to parity.sh by hand`)
    }

    const current = parseHarness(read(HARNESS)) as Harness
    const next = new Map<string, string>()
    const get = (path: string): string => next.get(path) ?? read(path)

    if (verifier !== undefined && wired === undefined) {
      const fits = current.groups.filter((group) =>
        (group.needs === undefined || verifier.needs.every((need) => group.needs!.includes(need))) &&
        verifier.fails.every((failure) => group.handles.includes(failure))
      )
      const wanted = inputs.groups[name]
      const group = wanted === undefined ? fits.at(-1) : fits.find(({ fn }) => fn === wanted)
      const trace = tree.traceBytes(name)
      const limit = inputs.limits[name] ?? verifier.length ?? (trace === undefined ? undefined : String(trace))
      const message = inputs.messages[name] ?? defaultMessage(name)
      if (group === undefined) {
        reasons.push(
          `no check function${wanted === undefined ? "" : ` named ${wanted}`} in ${HARNESS} provides { ${verifier.needs.join(", ")} } ` +
            `and handles { ${verifier.fails.join(", ")} }`
        )
      }
      if (limit === undefined) {
        reasons.push(`trace size unknown: generate .blood/reference/${name}.bin, check data.len() in ${verifier.path}, or pass --limit ${name}=N`)
      } else if (!CONSTANT.test(limit)) reasons.push(`--limit ${name}=${JSON.stringify(limit)} is not a constant expression`)
      if (!PLAIN.test(message)) reasons.push(`--message ${name} has characters that are not plain text in a Blood string`)
      if (inputs.messages[name] === undefined) notes.push(`${name}: default message used, pass --message ${name}="Matched N ..." to state the case count`)
      if (group !== undefined && limit !== undefined) {
        const propagate = verifier.fails.length > 0 ? "?" : ""
        next.set(
          HARNESS,
          insertAfter(get(HARNESS), group.lastLine, [
            `${group.indent}${verifier.fn}(std.sys.Fs.read_regular_bounded(".blood/reference/${name}.bin", ${limit})?)${propagate}`,
            `${group.indent}std.sys.Stdio.write_out("${message}\\n")?`
          ])
        )
      }
    }
    if (unlisted.length > 0) {
      next.set(HARNESS, get(HARNESS).split("\n").map((line, index) =>
        index === current.enumLine ? line.replace(ENUM, (_, open, body) => `${open}${body}, ${unlisted.join(", ")} }`) : line
      ).join("\n"))
    }
    if (uncoded.length > 0) {
      const highest = highestCode(current)
      if (highest + uncoded.length > MAX_EXIT_CODE) {
        reasons.push(`exit codes are exhausted: ${uncoded.join(", ")} would need ${highest + uncoded.length}, above the u8 limit ${MAX_EXIT_CODE}`)
      }
      const edited = parseHarness(get(HARNESS)) as Harness
      next.set(HARNESS, insertAfter(
        get(HARNESS),
        edited.arms.at(-1)!.line,
        uncoded.map((variant, index) => `${edited.armPrefix}${variant} => ${highest + 1 + index},`)
      ))
    }
    if (typeof program !== "string" && !produced) {
      const script = addProducer(get(SCRIPT), name, program, parseProducers(get(SCRIPT)))
      if (typeof script === "string") next.set(SCRIPT, script)
      else reasons.push(script.blocked)
    }
    if (typeof program !== "string" && missing.some(({ site }) => site === "manifest")) next.set(manifest!, addBin(get(manifest!), program.name))
    if (missing.some(({ site }) => site === "lockfile")) next.set(IGNORE, `${get(IGNORE).replace(/\n*$/, "\n")}${exception}\n`)

    if (reasons.length > 0) blockers.push(...reasons.map((detail) => ({ name, detail })))
    else {
      for (const [path, text] of next) texts.set(path, text)
      for (const path of [verifier!.path, (program as Program).path]) evidence.add(path)
    }
  }

  for (const program of programs) {
    if (claimed.has(program.path)) continue
    if (producers.some(({ bin, crate }) => bin === program.name && crate === program.crate)) continue
    findings.push({ name: program.name, site: "check", path: HARNESS, detail: `${program.path} has no verifier` })
    blockers.push({ name: program.name, detail: `no verifier: expected verify/${program.name}.blood with one fn taking data: [u8]` })
  }

  const changes = [...texts].map(([path, after]) => ({ path, before: tree.read(path)!, after }))
    .filter(({ after, before }) => after !== before)
    .sort((a, b) => a.path < b.path ? -1 : 1)
  const highest = highestCode(parseHarness(read(HARNESS)) as Harness)
  notes.push(`${Math.max(0, MAX_EXIT_CODE - highest)} exit codes remain after ${highest} before main's u8 result runs out`)
  return {
    findings,
    blockers,
    faults,
    notes,
    changes,
    diff: changes.map(({ after, before, path }) => unifiedDiff(`blood/${path}`, before, after)).join(""),
    evidence: [...evidence].sort()
  }
}

/** The tree as it would look with `changes` written. */
export const overlay = (tree: Tree, changes: ReadonlyArray<FileChange>): Tree => ({
  ...tree,
  read: (path) => changes.find((change) => change.path === path)?.after ?? tree.read(path)
})

/** True when every character of `before` survives, in order, in `after`. */
export const onlyAdds = (before: string, after: string): boolean => {
  let at = 0
  for (let index = 0; index < after.length && at < before.length; index++) if (after[index] === before[at]) at++
  return at === before.length
}

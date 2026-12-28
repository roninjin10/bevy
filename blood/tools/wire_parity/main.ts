/**
 * Registers new reference comparisons with the parity harness.
 *
 *   node main.ts                            dry run: findings, checks and the proposed diff
 *   node main.ts request                    run every check, save the proposal, wait for a decision
 *   node main.ts approve --run R --digest D decide, at a terminal
 *   node main.ts deny    --run R --digest D
 *   node main.ts apply   --run R            write an approved proposal
 *
 * Exit codes: 0 done or nothing to do, 1 registration incomplete or refused,
 * 2 bad arguments, 3 waiting for a decision.
 */
import { Cause, Effect, Exit, References } from "effect"
import { mkdirSync } from "node:fs"
import { join, resolve } from "node:path"
import { createInterface } from "node:readline/promises"
import { parseArgs } from "node:util"
import { type CheckResult, WAIVABLE } from "./checks.ts"
import { decide, finish, host, preview, start, status, verdictOf } from "./flow.ts"
import { digestOfRequest, loadRequest, openRoot, propose, saveRequest, type Settings } from "./workspace.ts"

const say = (text: string): void => void process.stdout.write(`${text}\n`)

const run = async <A, E>(effect: Effect.Effect<A, E>): Promise<A> => {
  // Failures are reported once, by the caller.
  const exit = await Effect.runPromiseExit(Effect.provideService(effect, References.MinimumLogLevel, "None"))
  if (Exit.isSuccess(exit)) return exit.value
  const failure = Cause.squash(exit.cause)
  throw failure instanceof Error ? failure : new Error(String(failure))
}

const pairs = (option: string, values: ReadonlyArray<string>): Record<string, string> =>
  Object.fromEntries(values.map((value) => {
    const match = /^(\w+)=(.+)$/s.exec(value)
    if (match === null) throw new UsageError(`--${option} takes name=value, not ${JSON.stringify(value)}`)
    return [match[1]!, match[2]!]
  }))

class UsageError extends Error {}

const parse = () => {
  try {
    return parseArgs({
      allowPositionals: true,
      options: {
        root: { type: "string", default: resolve(import.meta.dirname, "../..") },
        state: { type: "string" },
        message: { type: "string", multiple: true, default: [] },
        limit: { type: "string", multiple: true, default: [] },
        group: { type: "string", multiple: true, default: [] },
        waive: { type: "string", multiple: true, default: [] },
        run: { type: "string" },
        digest: { type: "string" }
      }
    })
  } catch (error) {
    throw new UsageError((error as Error).message)
  }
}

const showChecks = (checks: ReadonlyArray<CheckResult>): void => {
  for (const { detail, name, status } of checks) say(`  ${status.padEnd(8)}${name}${detail === "" ? "" : `: ${detail}`}`)
}

const main = async (): Promise<number> => {
  const { positionals, values } = parse()
  const command = positionals[0] ?? "preview"
  if (positionals.length > 1) throw new UsageError(`unexpected argument ${positionals[1]}`)
  const root = openRoot(values.root)
  const state = resolve(values.state ?? join(root, ".blood/wire_parity"))
  const unknown = values.waive.find((name) => !(WAIVABLE as ReadonlyArray<string>).includes(name))
  if (unknown !== undefined) throw new UsageError(`--waive ${unknown}: only ${WAIVABLE.join(", ")} can be waived`)

  if (command === "preview" || command === "request") {
    const settings: Settings = {
      root,
      inputs: { messages: pairs("message", values.message), limits: pairs("limit", values.limit), groups: pairs("group", values.group) },
      waived: [...values.waive].sort()
    }
    const { checks, report } = await run(preview(settings))
    for (const fault of report.faults) say(`fault    ${fault}`)
    for (const { detail, name, path, site } of report.findings) say(`missing  ${name} [${site}] ${path}: ${detail}`)
    for (const { detail, name } of report.blockers) say(`blocked  ${name}: ${detail}`)
    for (const note of report.notes) say(`note     ${note}`)
    if (report.diff !== "") say(`\n${report.diff}`)
    say("checks on the proposed result")
    showChecks(checks)
    const bad = report.faults.length > 0 || checks.some(({ status }) => status !== "passed")
    if (bad) {
      say("\nNothing was written.")
      return 1
    }
    if (report.files.length === 0) {
      const complete = report.findings.length === 0 && report.blockers.length === 0
      say(complete ? "\nEvery comparison is registered." : "\nNothing can be proposed until the blocked items are resolved.")
      return complete ? 0 : 1
    }
    if (command === "preview") {
      say(`\ndigest ${report.digest}\nDry run, nothing was written. Use request to run the Cargo and Blood checks and ask for approval.`)
      return 1
    }
    mkdirSync(join(state, "engine"), { recursive: true })
    const proposal = propose(settings)
    if (proposal.digest !== report.digest) throw new Error("The tree changed while the proposal was made. Try again.")
    const parked = await run(Effect.gen(function*() {
      for (let attempt = 1;; attempt++) {
        const runId = `wire-${proposal.digest.slice(0, 12)}-${attempt}`
        const known = yield* status(runId)
        if (known !== undefined && known !== "waiting-approval") continue
        if (known === undefined) {
          saveRequest(state, runId, proposal.request)
          const reached = yield* start(runId, settings, proposal.digest)
          // Surfaces the failure of the checks that stopped it.
          if (reached !== "waiting-approval") yield* finish(runId, settings, proposal.digest)
        }
        return runId
      }
    }).pipe(Effect.provide(host(state)), Effect.scoped))
    const target = `--run ${parked} --digest ${proposal.digest}`
    if (settings.waived.length > 0) say(`\nNOT RUN if the tool is not installed, waived by the requester: ${settings.waived.join(", ")}`)
    say(`\nNo check failed. Waiting for a person to review the diff above.\n  node main.ts approve ${target}\n  node main.ts deny ${target}`)
    return 3
  }

  if (!["approve", "deny", "apply"].includes(command)) throw new UsageError(`unknown command ${command}`)
  if (values.run === undefined) throw new UsageError(`${command} needs --run`)
  const runId = values.run
  const request = loadRequest(state, runId)
  const digest = digestOfRequest(request)
  if (request.settings.root !== root) throw new Error(`${runId} was requested for ${request.settings.root}`)

  if (command === "apply") {
    const result = await run(Effect.gen(function*() {
      const verdict = yield* verdictOf(runId, digest)
      return verdict === "Approved" ? yield* finish(runId, request.settings, digest) : verdict
    }).pipe(Effect.provide(host(state)), Effect.scoped))
    if (typeof result === "string") {
      say(result === "Pending" ? `${runId} is not approved. Nothing was written.` : `${runId} was denied. Nothing was written.`)
      return result === "Pending" ? 3 : 1
    }
    for (const path of result.written) say(`wrote ${path}`)
    say(`${result.remaining} registration sites still missing`)
    for (const { detail, name } of result.blockers) say(`blocked  ${name}: ${detail}`)
    for (const fault of result.faults) say(`fault    ${fault}`)
    return result.remaining === 0 && result.blockers.length === 0 && result.faults.length === 0 ? 0 : 1
  }

  if (values.digest === undefined) throw new UsageError(`${command} needs --digest`)
  if (command === "approve") {
    if (!process.stdin.isTTY) throw new Error("approve needs a person at a terminal")
    say(request.diff)
    say(`waived checks: ${request.settings.waived.join(", ") || "none"}`)
    const prompt = createInterface({ input: process.stdin, output: process.stdout })
    const typed = await prompt.question(`Write this diff to ${root}? Type the first 12 characters of its digest: `)
    prompt.close()
    if (typed.trim() !== digest.slice(0, 12)) throw new Error("That is not the digest of this diff. Nothing was approved.")
  }
  await run(decide(command as "approve" | "deny", runId, values.digest).pipe(Effect.provide(host(state)), Effect.scoped))
  say(command === "approve" ? `Approved.\n  node main.ts apply --run ${runId}` : "Denied.")
  return 0
}

try {
  process.exitCode = await main()
} catch (error) {
  process.stderr.write(`${error instanceof Error ? error.message || error.name : String(error)}\n`)
  process.exitCode = error instanceof UsageError ? 2 : 1
}

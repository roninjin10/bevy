/** Checks on a proposed result. They read the proposal, or a staged copy, and never the live tree's output. */
import { spawn } from "node:child_process"
import { join } from "node:path"
import { HARNESS, MAX_EXIT_CODE, onlyAdds, overlay, type Plan, plan, SCRIPT } from "./wiring.ts"
import { diskTree, type Settings, stage } from "./workspace.ts"

export interface CheckResult {
  readonly name: string
  readonly status: "passed" | "failed" | "missing" | "waived"
  readonly detail: string
}

/** Checks a requester may waive when the tool is not installed. The digest records the waiver. */
export const WAIVABLE = ["cargo metadata", "blood check", "blood lint"] as const

const TIMEOUT_MS = 30 * 60_000

const run = (
  name: string,
  command: string,
  argv: ReadonlyArray<string>,
  options: { readonly cwd?: string; readonly input?: string } = {}
): Promise<CheckResult> =>
  new Promise((resolve) => {
    let output = ""
    const child = spawn(command, argv, { cwd: options.cwd, stdio: ["pipe", "ignore", "pipe"] })
    // Not spawn's own timeout: that timer outlives a program that never started.
    const timer = setTimeout(() => child.kill(), TIMEOUT_MS)
    const settle = (status: CheckResult["status"], detail: string): void => {
      clearTimeout(timer)
      resolve({ name, status, detail })
    }
    child.stderr.on("data", (chunk: Buffer) => {
      output = `${output}${chunk}`.slice(-4000)
    })
    child.on("error", (error: NodeJS.ErrnoException) =>
      error.code === "ENOENT" ? settle("missing", `${command} is not installed`) : settle("failed", error.message))
    child.on("close", (code, signal) =>
      code === 0 ? settle("passed", "") : settle("failed", `exit ${code ?? signal}: ${output.trim()}`))
    child.stdin.on("error", () => undefined)
    child.stdin.end(options.input ?? "")
  })

/** Re-derives the registration from the proposed text instead of trusting the edits. */
const registration = (settings: Settings, proposed: Plan): CheckResult => {
  const problems: Array<string> = []
  const tree = overlay(diskTree(settings.root), proposed.changes)
  const names = new Set(proposed.blockers.map(({ name }) => name))
  const again = plan(tree, settings.inputs)
  for (const { detail, name } of again.findings) if (!names.has(name)) problems.push(`${name} is still incomplete: ${detail}`)
  problems.push(...again.faults)
  for (const { after, before, path } of proposed.changes) {
    if (!onlyAdds(before, after)) problems.push(`${path} loses existing text`)
  }
  const codes = [...(tree.read(HARNESS) ?? "").matchAll(/\.\w+Mismatch => (\d+),/g)].map((m) => Number(m[1]))
  if (new Set(codes).size !== codes.length) problems.push("two failures share an exit code")
  if (codes.some((code) => code > MAX_EXIT_CODE)) problems.push(`an exit code is above ${MAX_EXIT_CODE}`)
  return problems.length === 0
    ? { name: "registration", status: "passed", detail: "" }
    : { name: "registration", status: "failed", detail: problems.join("; ") }
}

/** Checks that need no files on disk, so a dry run can use them. */
export const quickChecks = async (settings: Settings, proposed: Plan): Promise<ReadonlyArray<CheckResult>> => [
  registration(settings, proposed),
  await run("sh -n", "sh", ["-n"], { input: overlay(diskTree(settings.root), proposed.changes).read(SCRIPT) ?? "" })
]

/** The quick checks plus Cargo and the Blood toolchain, run in a staged copy under `state`. */
export const stagedChecks = async (settings: Settings, proposed: Plan, state: string): Promise<ReadonlyArray<CheckResult>> => {
  const results = [...await quickChecks(settings, proposed)]
  if (results.some(({ status }) => status !== "passed")) return results
  const copy = stage(settings.root, proposed.changes, state)
  for (const { path } of proposed.changes.filter((change) => change.path.endsWith("Cargo.toml"))) {
    const argv = ["metadata", "--no-deps", "--offline", "--format-version", "1", "--manifest-path", join(copy, path)]
    results.push(await run("cargo metadata", "cargo", argv, { cwd: copy }))
  }
  results.push(await run("blood check", "blood", ["check"], { cwd: copy }))
  results.push(await run("blood lint", "blood", ["lint"], { cwd: copy }))
  return results.map((result) =>
    result.status === "missing" && settings.waived.includes(result.name)
      ? { ...result, status: "waived", detail: `${result.detail}, waived by the requester` }
      : result
  )
}

export const blocks = ({ status }: CheckResult): boolean => status === "failed" || status === "missing"

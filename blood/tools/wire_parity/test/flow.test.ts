import { Effect, References } from "effect"
import assert from "node:assert/strict"
import { spawnSync } from "node:child_process"
import { existsSync, readFileSync, writeFileSync } from "node:fs"
import { dirname, join, resolve } from "node:path"
import { test } from "node:test"
import { decide, host } from "../flow.ts"
import { pendingWrites, propose, writeAll } from "../workspace.ts"
import { checkout, fakeTools, finished, program, treeHash, verifier, withTide } from "./fixture.ts"

const MAIN = resolve(import.meta.dirname, "../main.ts")

interface Ran {
  readonly code: number | null
  readonly out: string
}

const cli = (root: string, path: string, ...argv: ReadonlyArray<string>): Ran => {
  const ran = spawnSync(process.execPath, [MAIN, ...argv, "--root", root], {
    encoding: "utf8",
    timeout: 120_000,
    env: { HOME: dirname(root), NODE_NO_WARNINGS: "1", PATH: path }
  })
  return { code: ran.status, out: ran.stdout + ran.stderr }
}

const requested = ({ out }: Ran): { readonly run: string; readonly digest: string } => {
  const match = /approve --run (\S+) --digest ([0-9a-f]{64})/.exec(out)
  assert.ok(match, out)
  return { run: match[1]!, digest: match[2]! }
}

/** The test is the person here. The tool offers no way to approve without a terminal. */
const person = (root: string, verdict: "approve" | "deny", run: string, digest: string) =>
  Effect.runPromise(decide(verdict, run, digest).pipe(
    Effect.provide(host(join(root, ".blood/wire_parity"))),
    Effect.provideService(References.MinimumLogLevel, "None"),
    Effect.scoped
  ))

test("a dry run shows the diff and leaves the tree byte-identical", () => {
  const root = checkout(withTide())
  const before = treeHash(root)
  const ran = cli(root, fakeTools().path)
  assert.equal(ran.code, 1, "registration is incomplete")
  assert.match(ran.out, /missing {2}tide \[check\]/)
  assert.match(ran.out, /^\+ {8}\.TideMismatch => 11,$/m)
  assert.match(ran.out, /Dry run, nothing was written/)
  assert.equal(treeHash(root), before)
  assert.ok(!existsSync(join(root, ".blood")), "no state directory")
})

test("approve, apply, then rerun as a no-op", async () => {
  const root = checkout(withTide())
  const tools = fakeTools()
  const before = treeHash(root)
  const asked = cli(root, tools.path, "request")
  assert.equal(asked.code, 3, asked.out)
  const { digest, run } = requested(asked)
  assert.deepEqual(requested(cli(root, tools.path, "request")), { digest, run }, "asking twice keeps one request")

  // Undecided, unattended and mismatched decisions all leave the tree alone.
  const early = cli(root, tools.path, "apply", "--run", run)
  assert.deepEqual([early.code, /not approved/.test(early.out)], [3, true])
  const unattended = cli(root, tools.path, "approve", "--run", run, "--digest", digest)
  assert.deepEqual([unattended.code, /needs a person/.test(unattended.out)], [1, true])
  await assert.rejects(person(root, "approve", run, "0".repeat(64)), /PlanDigestMismatch/)
  assert.equal(cli(root, tools.path, "apply", "--run", run).code, 3)
  assert.equal(treeHash(root), before)

  await person(root, "approve", run, digest)
  const applied = cli(root, tools.path, "apply", "--run", run)
  assert.equal(applied.code, 0, applied.out)
  assert.deepEqual(applied.out.match(/^wrote .*$/gm), [
    "wrote verify/ecs/Cargo.toml",
    "wrote verify/parity.blood",
    "wrote verify/parity.sh"
  ])
  for (const { after, path } of propose({ root: checkout(withTide()), inputs: { messages: {}, limits: {}, groups: {} }, waived: [] }).plan.changes) {
    assert.equal(readFileSync(join(root, path), "utf8"), after, path)
  }
  const staged = readFileSync(join(tools.dir, "log"), "utf8").trim().split("\n")
  assert.deepEqual(staged.map((line) => line.split(" ")[0]), [
    ...["cargo", "check", "lint"], // before the gate
    ...["cargo", "check", "lint"] // again after the decision
  ])
  assert.ok(staged.every((line) => !line.includes(`${root}/verify`)), "tools never ran in the live tree")

  const after = treeHash(root)
  assert.notEqual(after, before)
  const rerun = cli(root, tools.path)
  assert.deepEqual([rerun.code, /missing|blocked|diff --git/.test(rerun.out)], [0, false], rerun.out)
  assert.match(cli(root, tools.path, "request").out, /Every comparison is registered/)
  assert.equal(cli(root, tools.path, "apply", "--run", run).code, 0)
  assert.equal(treeHash(root), after, "nothing changed on any rerun")
})

test("apply registers the ready comparison and reports the blocked one as incomplete", async () => {
  const root = checkout({ ...withTide(), "verify/ecs/foam.rs": program(), "verify/foam.blood": verifier("foam") })
  const { path } = fakeTools()
  const asked = cli(root, path, "request")
  assert.equal(asked.code, 3, asked.out)
  assert.match(asked.out, /blocked  foam: trace size unknown/)
  const { digest, run } = requested(asked)
  await person(root, "approve", run, digest)
  const applied = cli(root, path, "apply", "--run", run)
  const harness = readFileSync(join(root, "verify/parity.blood"), "utf8")
  assert.match(harness, /TideMismatch => 11/)
  assert.doesNotMatch(harness, /[Ff]oam/)
  assert.equal(applied.code, 1, applied.out)
  assert.match(applied.out, /5 registration sites still missing/)
  assert.match(applied.out, /blocked  foam: trace size unknown/)
})

test("registered comparisons still need their reference, verifier and lockfile", () => {
  const { path } = fakeTools()
  for (const [file, reason] of [
    ["verify/ui/flex.rs", /blocked  flex: .*has no source file/],
    ["verify/flex.blood", /blocked  flex: no verifier/],
    ["verify/ui/Cargo.lock", /blocked  flex: .*Cargo\.lock is missing/]
  ] as const) {
    const files = finished()
    delete files[file]
    const root = checkout(files)
    const before = treeHash(root)
    for (const command of ["preview", "request"]) {
      const ran = cli(root, path, command)
      assert.equal(ran.code, 1, ran.out)
      assert.match(ran.out, reason)
      assert.doesNotMatch(ran.out, /Every comparison is registered|approve --run/)
    }
    assert.equal(treeHash(root), before)
    assert.ok(!existsSync(join(root, ".blood")))
  }
})

test("an approval does not survive a change to the harness or to the sources", async () => {
  for (const path of ["verify/parity.sh", "verify/tide.blood", "verify/ecs/tide.rs"]) {
    const root = checkout(withTide())
    const tools = fakeTools()
    const { digest, run } = requested(cli(root, tools.path, "request"))
    await person(root, "approve", run, digest)
    writeFileSync(join(root, path), `${readFileSync(join(root, path), "utf8")}\n`)
    const edited = treeHash(root)
    const applied = cli(root, tools.path, "apply", "--run", run)
    assert.equal(applied.code, 1, applied.out)
    assert.match(applied.out, /no longer matches the proposal/)
    assert.equal(treeHash(root), edited)
    assert.notEqual(requested(cli(root, tools.path, "request")).digest, digest)
  }
})

test("an approval covers one run, and an edited request loses it", async () => {
  const root = checkout(withTide())
  const tools = fakeTools()
  const before = treeHash(root)
  const { digest, run } = requested(cli(root, tools.path, "request"))
  await person(root, "approve", run, digest)
  const saved = join(root, ".blood/wire_parity/requests", `${run}.json`)
  writeFileSync(saved, readFileSync(saved, "utf8").replaceAll("TideMismatch => 11", "TideMismatch => 99"))
  const applied = cli(root, tools.path, "apply", "--run", run)
  assert.equal(applied.code, 1, applied.out)
  assert.equal(treeHash(root), before)
  const inputs = { messages: {}, limits: {}, groups: {} }
  const [here, twin] = [checkout(withTide()), checkout(withTide())].map((at) => propose({ root: at, inputs, waived: [] }).digest)
  assert.notEqual(here, twin, "an equal checkout elsewhere is another decision")
  assert.equal(cli(root, tools.path, "apply", "--run", "wire-000000000000-1").code, 1)
  assert.equal(cli(root, tools.path, "apply", "--run", "../../x").code, 1)
})

test("a denied request writes nothing and cannot be approved later", async () => {
  const root = checkout(withTide())
  const tools = fakeTools()
  const before = treeHash(root)
  const { digest, run } = requested(cli(root, tools.path, "request"))
  await person(root, "deny", run, digest)
  const applied = cli(root, tools.path, "apply", "--run", run)
  assert.deepEqual([applied.code, /denied/.test(applied.out)], [1, true])
  await assert.rejects(person(root, "approve", run, digest))
  assert.equal(treeHash(root), before)
})

test("a failing check stops the request", () => {
  const root = checkout(withTide())
  const tools = fakeTools()
  const before = treeHash(root)
  writeFileSync(join(tools.dir, "fail"), "")
  const ran = cli(root, tools.path, "request")
  assert.equal(ran.code, 1, ran.out)
  assert.match(ran.out, /blood check failed: exit 1: type error in verify\/parity\.blood/)
  assert.doesNotMatch(ran.out, /approve --run/)
  assert.equal(treeHash(root), before)
})

test("a check that starts failing after the approval stops the write", async () => {
  const root = checkout(withTide())
  const tools = fakeTools()
  const before = treeHash(root)
  const { digest, run } = requested(cli(root, tools.path, "request"))
  await person(root, "approve", run, digest)
  writeFileSync(join(tools.dir, "fail"), "")
  const applied = cli(root, tools.path, "apply", "--run", run)
  assert.equal(applied.code, 1, applied.out)
  assert.match(applied.out, /Nothing was written\. blood check failed/)
  assert.equal(treeHash(root), before)
})

test("a missing toolchain blocks unless the approval says so", () => {
  const root = checkout(withTide())
  const { path } = fakeTools(["cargo"])
  const refused = cli(root, path, "request")
  assert.equal(refused.code, 1, `a missing program must not keep the process alive: ${refused.out}`)
  assert.match(refused.out, /blood check missing: blood is not installed/)
  const waived = cli(root, path, "request", "--waive", "blood check", "--waive", "blood lint")
  assert.equal(waived.code, 3, waived.out)
  assert.match(waived.out, /NOT RUN if the tool is not installed, waived by the requester: blood check, blood lint/)
  const strict = propose({ root, inputs: { messages: {}, limits: {}, groups: {} }, waived: [] }).digest
  assert.notEqual(requested(waived).digest, strict, "the waiver is part of what is approved")
  assert.equal(cli(root, path, "request", "--waive", "registration").code, 2)
})

test("an interrupted write is finished, and a foreign edit is never overwritten", () => {
  const root = checkout(withTide())
  const { plan } = propose({ root, inputs: { messages: {}, limits: {}, groups: {} }, waived: [] })
  const [first, ...rest] = plan.changes
  writeFileSync(join(root, first!.path), first!.after)
  assert.deepEqual(writeAll(root, plan.changes), rest.map(({ path }) => path))
  assert.deepEqual(writeAll(root, plan.changes), [])

  const other = checkout(withTide())
  writeFileSync(join(other, rest.at(-1)!.path), "someone else's edit\n")
  const edited = treeHash(other)
  assert.throws(() => writeAll(other, plan.changes), /changed since the proposal/)
  assert.equal(treeHash(other), edited, "refused before the first write")
  assert.throws(() => pendingWrites(root, [{ path: "engine/app.blood", before: "", after: "x" }]), /not a registration file/)
})

test("a finished workspace needs no approval", () => {
  const root = checkout(finished())
  const before = treeHash(root)
  for (const command of ["preview", "request"]) {
    const ran = cli(root, fakeTools().path, command)
    assert.equal(ran.code, 0, ran.out)
    assert.match(ran.out, /Every comparison is registered/)
  }
  assert.equal(treeHash(root), before)
  assert.ok(!existsSync(join(root, ".blood")))
})

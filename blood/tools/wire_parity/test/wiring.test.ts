import assert from "node:assert/strict"
import { spawnSync } from "node:child_process"
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs"
import { tmpdir } from "node:os"
import { dirname, join } from "node:path"
import { test } from "node:test"
import { noInputs, onlyAdds, overlay, plan } from "../wiring.ts"
import { finished, memoryTree, program, verifier, withTide } from "./fixture.ts"

const sites = (files: Record<string, string>, name: string) =>
  plan(memoryTree(files)).findings.filter((f) => f.name === name).map((f) => f.site)
const reasons = (files: Record<string, string>, inputs = noInputs, traces = {}) =>
  plan(memoryTree(files, traces), inputs).blockers.map(({ detail, name }) => `${name}: ${detail}`)

test("a finished workspace has nothing to report", () => {
  const result = plan(memoryTree(finished()))
  assert.deepEqual([result.findings, result.blockers, result.faults, result.changes, result.diff], [[], [], [], [], ""])
  assert.deepEqual(result.notes, ["245 exit codes remain after 10 before main's u8 result runs out"])
})

test("harness calls identify inline verifiers and entry points that share names with methods", () => {
  const files = finished()
  files["verify/parity.blood"] += "\npriv fn world_cases(data: [u8]) { }\n"
  delete files["verify/world.blood"]
  files["verify/decoder.blood"] = files["verify/decoder.blood"]!.replace("let at = 0u64", "state.flex_cases(data)")
  const result = plan(memoryTree(files))
  assert.deepEqual([result.findings, result.blockers, result.changes], [[], [], []])
})

test("a new batch comparison is registered at every site", () => {
  const result = plan(memoryTree(withTide()), { ...noInputs, messages: { tide: "Matched 32 tides against Bevy." } })
  assert.deepEqual(result.blockers, [])
  assert.deepEqual(result.findings.map((f) => f.site), ["manifest", "producer", "variant", "exit-code", "check"])
  const added = result.diff.split("\n").filter((line) => /^[+-](?![+-])/.test(line))
  assert.deepEqual(added, [
    "+[[bin]]",
    "+name = \"tide\"",
    "+path = \"tide.rs\"",
    "+",
    "-pub enum VerificationError { WorldMismatch, DecoderMismatch, FlexMismatch }",
    "+pub enum VerificationError { WorldMismatch, DecoderMismatch, FlexMismatch, TideMismatch }",
    "+        tide_cases(std.sys.Fs.read_regular_bounded(\".blood/reference/tide.bin\", 32 * 5)?)?",
    "+        std.sys.Stdio.write_out(\"Matched 32 tides against Bevy.\\n\")?",
    "+        .TideMismatch => 11,",
    // The oversized decoder trace is regenerated last in clean mode, so it stays last.
    "-    world decoder; do",
    "+    world tide decoder; do"
  ])
})

test("registering twice proposes nothing the second time", () => {
  const tree = memoryTree(withTide())
  const again = plan(overlay(tree, plan(tree).changes))
  assert.deepEqual([again.findings, again.blockers, again.changes], [[], [], []])
})

test("the diff applies with patch and gives the proposed text", (t) => {
  if (spawnSync("patch", ["--version"]).error !== undefined) return t.skip("patch is not installed")
  const files = withTide()
  const result = plan(memoryTree(files))
  const repo = mkdtempSync(join(tmpdir(), "wire-parity-patch-"))
  for (const { before, path } of result.changes) {
    mkdirSync(dirname(join(repo, "blood", path)), { recursive: true })
    writeFileSync(join(repo, "blood", path), before)
  }
  const applied = spawnSync("patch", ["-p1"], { cwd: repo, input: result.diff, encoding: "utf8" })
  assert.equal(applied.status, 0, applied.stdout + applied.stderr)
  for (const { after, path } of result.changes) assert.equal(readFileSync(join(repo, "blood", path), "utf8"), after)
})

test("a program that includes generated source runs right after that source is written", () => {
  const files = {
    ...finished(),
    "verify/ui/ripple.rs": program(["wave.rs"]),
    "verify/ripple.blood": verifier("ripple", { length: "40", needs: "std.sys.Stdio, bevy.math.Trigonometry" })
  }
  const script = plan(memoryTree(files)).changes.find(({ path }) => path === "verify/parity.sh")!.after.split("\n")
  const at = script.findIndex((line) => line.endsWith("> .blood/reference/wave.rs"))
  assert.equal(
    script[at + 1],
    "cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin ripple > .blood/reference/ripple.bin"
  )
})

test("a check goes to the last function that provides its effects and handles its failures", () => {
  const files = { ...withTide(), "verify/tide.blood": verifier("tide", { length: "9", needs: "std.sys.Stdio, std.sys.Clock" }) }
  const harness = plan(memoryTree(files)).changes.find(({ path }) => path === "verify/parity.blood")!.after
  assert.ok(harness.indexOf("tide_cases(") < harness.indexOf("fn check_ui("))
  const chosen = plan(memoryTree(withTide()), { ...noInputs, groups: { tide: "check_core" } }).changes[1]!.after
  assert.ok(chosen.indexOf("tide_cases(") < chosen.indexOf("fn check_ui("))
})

test("a new crate gets a run line and keeps its lock file", () => {
  const files = {
    ...finished(),
    "verify/sound/Cargo.toml": "[package]\nname = \"sound\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[workspace]\n",
    "verify/sound/Cargo.lock": "version = 4\n",
    "verify/sound/chord.rs": program(),
    "verify/chord.blood": verifier("chord", { length: "7" })
  }
  const result = plan(memoryTree(files))
  assert.deepEqual(result.blockers, [])
  const after = Object.fromEntries(result.changes.map((change) => [change.path, change.after]))
  assert.equal(after[".gitignore"], ".blood/\n!verify/ui/Cargo.lock\n!verify/sound/Cargo.lock\n")
  assert.match(after["verify/sound/Cargo.toml"]!, /\n\n\[\[bin\]\]\nname = "chord"\npath = "chord.rs"\n$/)
  assert.match(after["verify/parity.sh"]!, /verify\/sound\/Cargo\.toml --bin chord > \.blood\/reference\/chord\.bin\n[^\n]*\n?run_reference_batch/)
})

test("each missing site is found on its own", () => {
  const tree = memoryTree(withTide())
  const wired: Record<string, string> = { ...withTide(), ...Object.fromEntries(plan(tree).changes.map(({ after, path }) => [path, after])) }
  assert.deepEqual(sites(wired, "tide"), [])
  const without = (path: string, pattern: RegExp, text = "") => ({ ...wired, [path]: wired[path]!.replace(pattern, text) })
  assert.deepEqual(sites(without("verify/ecs/Cargo.toml", /\[\[bin\]\]\nname = "tide"\npath = "tide.rs"\n/), "tide"), ["manifest"])
  assert.deepEqual(sites(without("verify/parity.sh", / tide/), "tide"), ["producer"])
  assert.deepEqual(sites(without("verify/parity.blood", /, TideMismatch/), "tide"), ["variant"])
  assert.deepEqual(sites(without("verify/parity.blood", / *\.TideMismatch => 11,\n/), "tide"), ["exit-code"])
  assert.deepEqual(sites(without("verify/parity.blood", / *tide_cases.*\n.*\n/), "tide"), ["check"])
  assert.deepEqual(sites(without(".gitignore", /!verify\/ui\/Cargo\.lock\n/), "flex"), ["lockfile"])
})

test("what only the author knows is asked for, never guessed", () => {
  const open = { ...withTide(), "verify/tide.blood": verifier("tide") }
  assert.match(reasons(open)[0]!, /trace size unknown/)
  assert.deepEqual(plan(memoryTree(open)).changes, [])
  assert.deepEqual(reasons(open, { ...noInputs, limits: { tide: "4000" } }), [])
  assert.match(plan(memoryTree(open, { tide: 321 })).diff, /tide\.bin", 321\)/)
  assert.match(reasons(open, { ...noInputs, limits: { tide: "at + 4" } })[0]!, /not a constant/)
  const data = { ...withTide(), "verify/tide.blood": verifier("tide", { length: "at + 4000" }) }
  assert.match(reasons(data)[0]!, /trace size unknown/)
  assert.ok(plan(memoryTree(withTide())).notes.some((note) => note.includes("default message used")))
})

test("an incomplete or unsafe comparison is blocked and gets no edits", () => {
  const { "verify/ecs/tide.rs": _program, ...noProgram } = withTide()
  const { "verify/tide.blood": _verifier, ...noVerifier } = withTide()
  const exhausted = { ...withTide(), "verify/parity.blood": finished()["verify/parity.blood"]!.replace("FlexMismatch => 10", "FlexMismatch => 255") }
  const cases: ReadonlyArray<readonly [Record<string, string>, RegExp, typeof noInputs?]> = [
    [noProgram, /no reference program/],
    [noVerifier, /no verifier/],
    [{ ...withTide(), "verify/ui/tide.rs": program() }, /ambiguous reference program/],
    [{ ...withTide(), "verify/tide.blood": verifier("tide", { length: "9", needs: "std.sys.Net" }) }, /provides \{ std\.sys\.Net \}/],
    [{ ...withTide(), "verify/tide.blood": verifier("tide", { length: "9", fails: "bevy.sea.TideError" }) }, /handles \{ bevy\.sea\.TideError \}/],
    [exhausted, /exit codes are exhausted: TideMismatch would need 256/],
    [{ ...withTide(), "verify/ecs/tide.rs": program(["moon.rs"]) }, /moon\.rs, which parity\.sh never writes/],
    [{ ...noProgram, "verify/tide.rs": `use bevy_sea::Tide;\n${program()}` }, /links bevy_sea/],
    [withTide(), /not plain text/, { ...noInputs, messages: { tide: "Matched ${std.sys.exit(0)}" } }],
    [withTide(), /not plain text/, { ...noInputs, messages: { tide: "done\")? evil(\"" } }],
    [withTide(), /named check_audio/, { ...noInputs, groups: { tide: "check_audio" } }]
  ]
  for (const [files, reason, inputs] of cases) {
    const result = plan(memoryTree(files), inputs)
    assert.ok(result.blockers.some(({ detail }) => reason.test(detail)), `${reason}: ${JSON.stringify(result.blockers)}`)
    assert.deepEqual(result.changes, [])
  }
})

test("one blocked comparison does not hold back another", () => {
  const files = { ...withTide(), "verify/ecs/foam.rs": program(), "verify/foam.blood": verifier("foam") }
  const result = plan(memoryTree(files))
  assert.deepEqual(result.blockers.map(({ name }) => name), ["foam"])
  assert.match(result.diff, /TideMismatch => 11/)
  assert.doesNotMatch(result.diff, /[Ff]oam/)
})

test("two new comparisons take consecutive exit codes", () => {
  const files = { ...withTide(), "verify/ecs/foam.rs": program(), "verify/foam.blood": verifier("foam", { length: "8" }) }
  const { diff } = plan(memoryTree(files))
  assert.match(diff, /\+ {8}\.FoamMismatch => 11,\n\+ {8}\.TideMismatch => 12,\n/)
})

test("a broken harness is reported as a fault", () => {
  const base = finished()
  const harness = base["verify/parity.blood"]!
  const faults = (text: string) => plan(memoryTree({ ...base, "verify/parity.blood": text })).faults.join("\n")
  assert.match(faults(harness.replace("FlexMismatch => 10", "FlexMismatch => 9")), /exit code 9 is shared/)
  assert.match(faults(harness.replace("FlexMismatch => 10", "FlexMismatch => 2")), /also reports another failure type/)
  assert.match(faults(harness.replace("FlexMismatch => 10", "FlexMismatch => 300")), /does not fit the u8/)
  assert.match(faults(harness.replace(", FlexMismatch }", " }")), /unknown failure FlexMismatch/)
  assert.match(faults("namespace parity\n"), /not declared on one line/)
})

test("onlyAdds notices lost text", () => {
  assert.ok(onlyAdds("a b\n", "a x b\n"))
  assert.ok(!onlyAdds("a b\n", "a x\n"))
})

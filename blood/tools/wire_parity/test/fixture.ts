/**
 * An invented miniature of `blood/verify`, small enough to read whole.
 * Nothing here comes from Bevy or from the port: the comparisons are made up.
 */
import { createHash } from "node:crypto"
import { mkdirSync, mkdtempSync, readdirSync, readFileSync, writeFileSync } from "node:fs"
import { tmpdir } from "node:os"
import { delimiter, dirname, join } from "node:path"
import type { Tree } from "../wiring.ts"

export const verifier = (
  name: string,
  options: { readonly length?: string; readonly needs?: string; readonly fails?: string; readonly variant?: string } = {}
): string => {
  const variant = options.variant ?? `${name[0]!.toUpperCase()}${name.slice(1)}Mismatch`
  return `namespace parity

priv fn ${name}_cases(data: [u8]) needs { ${options.needs ?? "std.sys.Stdio"} } fails { ${options.fails ?? "VerificationError"} } {
${options.length === undefined ? "    let at = 0u64" : `    if data.len() != ${options.length} { fail .${variant} }`}
    if !${name}_ok(data, 0) { fail .${variant} }
}

priv fn ${name}_ok(data: [u8], at: u64) -> bool { at < data.len() }
`
}

export const program = (includes: ReadonlyArray<string> = []): string =>
  `use std::io::{self, Write};
${includes.map((file) => `include!("../../.blood/reference/${file}");\n`).join("")}
fn main() -> io::Result<()> {
    io::stdout().write_all(&[1, 2, 3])
}
`

const HARNESS = `namespace parity

@derive(Copy)
pub enum VerificationError { WorldMismatch, DecoderMismatch, FlexMismatch }

pub fn main() -> u8 {
    let first = core()
    if first != 0 { return first }
    interface_checks()
}

priv fn check_core() -> u8 needs { std.sys.Fs, std.sys.Stdio, std.sys.Clock } fails { VerificationError } {
    try {
        world_cases(std.sys.Fs.read_regular_bounded(".blood/reference/world.bin", 64 * 3)?)?
        std.sys.Stdio.write_out("Matched 64 world edits.\\n")?
        decoder_cases(std.sys.Fs.read_regular_bounded(".blood/reference/decoder.bin", 9000)?)?
        std.sys.Stdio.write_out("Matched 12 decoded pictures.\\n")?
        0
    } catch {
        std.sys.IoError { .. } => 1,
        bevy.ecs.EntityError.InvalidEntity => 2,
        _ => ?
    }
}

priv fn check_ui() -> u8 needs { std.sys.Fs, std.sys.Stdio, bevy.math.Trigonometry } fails { VerificationError } {
    try {
        flex_cases(std.sys.Fs.read_regular_bounded(".blood/reference/flex.bin", 128)?)?
        std.sys.Stdio.write_out("Matched 16 flex rows.\\n")?
        0
    } catch {
        std.sys.IoError { .. } => 1,
        _ => ?
    }
}

priv fn VerificationError.exit_code(e: VerificationError) -> u8 {
    match e {
        .WorldMismatch => 8,
        .DecoderMismatch => 9,
        .FlexMismatch => 10,
    }
}
`

const SCRIPT = `#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
clean_target=0
mkdir -p .blood/reference
cargo run --quiet --locked --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target --bin flex > .blood/reference/flex.bin
if [ "$clean_target" = 1 ]; then
    cargo clean --quiet --manifest-path verify/ui/Cargo.toml --target-dir verify/ui/target
fi
wave=../crates/tide/src/wave.rs
sed -n '/^pub fn wave(/,/^}/p' "$wave" > .blood/reference/wave.rs

run_reference_batch() {
    cargo build --quiet --manifest-path verify/ecs/Cargo.toml "$@"
}

if [ "$clean_target" = 1 ]; then
    : > .blood/reference/decoder.bin
fi

set --
for suite in \\
    world decoder; do
    set -- "$@" --bin "$suite"
done
run_reference_batch "$@"
blood run parity.main
`

const manifest = (name: string, bins: ReadonlyArray<string>): string =>
  `[package]
name = "${name}"
version = "0.0.0"
edition = "2024"

[workspace]
${bins.map((bin) => `\n[[bin]]\nname = "${bin}"\npath = "${bin}.rs"\n`).join("")}
[profile.dev]
debug = 0
`

/** A workspace whose three comparisons are all registered. */
export const finished = (): Record<string, string> => ({
  "workspace.blood": "Workspace {\n    toolchain: \"0.0.19\"\n}\n",
  ".gitignore": ".blood/\n!verify/ui/Cargo.lock\n",
  "verify/parity.blood": HARNESS,
  "verify/parity.sh": SCRIPT,
  "verify/ecs/Cargo.toml": manifest("reference", ["world", "decoder"]),
  "verify/ui/Cargo.toml": manifest("ui-reference", ["flex"]),
  "verify/ui/Cargo.lock": "version = 4\n",
  "verify/ecs/world.rs": program(),
  "verify/ecs/decoder.rs": program(),
  "verify/ecs/samples.rs": "pub const SAMPLES: [u8; 2] = [1, 2];\n",
  "verify/ui/flex.rs": program(),
  "verify/world.blood": verifier("world", { length: "64 * 3" }),
  "verify/decoder.blood": verifier("decoder", { fails: "VerificationError, bevy.ecs.EntityError" }),
  "verify/flex.blood": verifier("flex", { length: "128" })
})

/** `finished` plus the two files an author writes for one new batch comparison. */
export const withTide = (): Record<string, string> => ({
  ...finished(),
  "verify/ecs/tide.rs": program(),
  "verify/tide.blood": verifier("tide", { length: "32 * 5" })
})

export const memoryTree = (files: Readonly<Record<string, string>>, traces: Readonly<Record<string, number>> = {}): Tree => ({
  read: (path) => files[path],
  verifyFiles: () => Object.keys(files).filter((path) => path.startsWith("verify/")),
  traceBytes: (name) => traces[name]
})

/** Writes `files` to a new temporary checkout and returns its `blood` directory. */
export const checkout = (files: Readonly<Record<string, string>>): string => {
  const repo = mkdtempSync(join(tmpdir(), "wire-parity-"))
  mkdirSync(join(repo, "crates"))
  writeFileSync(join(repo, "crates/marker"), "upstream\n")
  for (const [path, text] of Object.entries(files)) {
    const full = join(repo, "blood", path)
    mkdirSync(dirname(full), { recursive: true })
    writeFileSync(full, text, { mode: path.endsWith(".sh") ? 0o755 : 0o644 })
  }
  return join(repo, "blood")
}

/** Hash of every path and byte below `root`, leaving out the tool's own state. */
export const treeHash = (root: string): string => {
  const hash = createHash("sha256")
  const visit = (dir: string): void => {
    for (const entry of readdirSync(join(root, dir), { withFileTypes: true }).sort((a, b) => a.name < b.name ? -1 : 1)) {
      const path = join(dir, entry.name)
      if (path === ".blood") continue
      if (entry.isDirectory()) visit(path)
      else hash.update(`${path}\0`).update(readFileSync(join(root, path))).update("\0")
    }
  }
  visit(".")
  return hash.digest("hex")
}

/**
 * Stand-ins for `blood` and `cargo`. They are not the real tools: `blood`
 * succeeds when it runs in a staged workspace that has its sibling directories,
 * unless the file `fail` exists next to it.
 */
export const fakeTools = (tools: ReadonlyArray<"blood" | "cargo"> = ["blood", "cargo"]): { readonly path: string; readonly dir: string } => {
  const dir = mkdtempSync(join(tmpdir(), "wire-parity-bin-"))
  const scripts = {
    blood: `#!/bin/sh
echo "$1 $PWD" >> "${dir}/log"
[ -e "${dir}/fail" ] && { echo "type error in verify/parity.blood" >&2; exit 1; }
[ -f workspace.blood ] && [ -f ../crates/marker ] || { echo "not a staged workspace" >&2; exit 9; }
`,
    cargo: `#!/bin/sh
echo "cargo $*" >> "${dir}/log"
`
  }
  for (const tool of tools) writeFileSync(join(dir, tool), scripts[tool], { mode: 0o755 })
  return { dir, path: [dir, "/usr/bin", "/bin"].join(delimiter) }
}

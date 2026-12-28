# wire_parity

Registers a new reference comparison with the parity harness.

A comparison is two files that someone writes: a Rust reference program and a
Blood verifier. The rest is bookkeeping spread over several files: a `[[bin]]`
in the crate manifest, a line or a suite name in `verify/parity.sh`, a
`VerificationError` variant, its exit code, the bounded read and its message in
`verify/parity.blood`, and for a new crate a lock file exception in
`.gitignore`. This tool works out what is missing, proposes it as one diff, and
writes it after a person approves that exact diff.

It is a [Smithers](https://www.npmjs.com/package/@smthrs/flows) flow. It runs on
Node 22.19 or later and is not part of the engine or of `./verify/parity.sh`.

## Use

```sh
cd blood/tools/wire_parity
npm install --ignore-scripts
node main.ts                 # dry run: findings, quick checks, proposed diff
node main.ts request         # every check in a staged copy, then wait
node main.ts approve --run R --digest D
node main.ts apply --run R
```

`node main.ts deny --run R --digest D` turns a request down. A dry run writes
nothing. Exit codes: 0 complete, 1 incomplete or refused, 2 bad arguments, 3
waiting for a decision.

A blocked comparison can share a request with one that is ready. In that
case, `apply` writes the approved changes, reports the remaining sites and
blockers, and exits with code 1. Restore missing reference programs, verifiers
or required lockfiles even if their registrations are already in place.

Some facts are the author's, and the tool asks for them instead of guessing:

| Option | Meaning |
| --- | --- |
| `--limit name=N` | Upper bound for reading the trace. Needed when the verifier has no exact length check and `.blood/reference/name.bin` does not exist. |
| `--message name="Matched ..."` | The success message. The default states no case count. |
| `--group name=check_core` | The function of `parity.blood` that makes the call. The default is the last one that provides the verifier's effects and handles its failures. |
| `--waive "blood check"` | Accept that a check does not run because its program is not installed. Also `blood lint` and `cargo metadata`. |

## What protects the tree

- The approval is stored by the Smithers control plane against a SHA-256 of the
  checkout's path, the diff, the text of each file before and after, every
  source file read, and the waived checks. A decision with another digest is refused.
- `approve` shows the diff and needs a terminal and the typed digest. That stops
  scripts and accidents. It does not stop a program that runs as the same user
  and calls the control plane itself.
- `apply` proposes and checks again. If any of those files changed, or a check
  now fails, it writes nothing and a new request is needed.
- Only `verify/parity.blood`, `verify/parity.sh`, `verify/<crate>/Cargo.toml`
  and `.gitignore` can be written, and an edit may only add text.
- State is kept in `.blood/wire_parity`, which Git ignores.

## Measured on this port's history

`node replay.ts --repo <clone>` takes each downstream commit that added a
comparison, removes the registration in memory, and compares what the tool
proposes with what the author wrote. Commits were split by a hash of their id
before the rules were tuned. The rules did not change after the held-out run.

| | Tuned on | Held out |
| --- | --- | --- |
| Commits replayed, comparisons | 136, 116 | 108, 114 |
| Finished trees with a false finding | 0 | 0 |
| Registration sites found | 580 of 580 | 560 of 572 |
| Same call in the same function | 115 of 116 | 112 of 114 |
| Comparisons that needed `--limit` | 71 | 56 |
| Same exit code as the author | 104 of 116 | 78 of 114 |

The replay supplies the author's messages, and the author's limit where the tool
asks for one. Exit codes differ mostly in order: comparisons added together get
codes alphabetically. In 7 held-out and 10 other commits the harness predates
`VerificationError`, so they are not counted.

The 12 held-out misses:

- 5 in `2365865f8`, where the replay itself removed the whole failure enum. The
  tool reported a broken harness and proposed nothing.
- 4 in `b2c8baff1`. The entry point `nurbs` shares its name with a method that
  the verifier calls, so the tool takes it for a helper and reports that there
  is no verifier. Rename the entry point, for example `nurbs_cases`.
- 3 in `e48c1fd54`, where one lock file exception serves four comparisons and
  the tool lists it once. The proposed line was right.

## Limits

- `main` returns a `u8`. At `299440a00` the highest exit code is 244, so 11
  comparisons fit. After that the tool blocks, and the harness needs another way
  to report failures.
- It does not write the reference program, the verifier, the dependencies of a
  new crate, or the README entry.
- It reads the harness by its present layout. A reshaped harness is reported as
  a fault, not edited.
- It has never run with the real Blood toolchain. The tests use stand-ins for
  `blood` and `cargo` and an invented miniature workspace. The manifest check
  was also run by hand with the real `cargo`.

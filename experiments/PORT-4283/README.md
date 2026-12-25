# PORT-4283 — keyed, field-level scene parity

This is a standalone CPU pilot for the Blood scene parity verifier, not an
engine change. The end user is a Blood developer investigating whether a
scene edit changed Ready callbacks, parents or ordered children.

Run from here with Python 3.10+ and no dependencies:

    python3 -B -m unittest -v
    python3 -B scene_check.py demo
    python3 -B scene_check.py bench --repeat 9

The demo prints a tiny BSN-shaped replay and runs it in two simulated allocator
spaces. Swap two indistinguishable subtrees in the queued Ready order: the old
observable bytes are identical, while the keyed protocols identify different
input occurrences. The number is an input occurrence ordinal, never an ECS ID
or a Ready ordinal. An adapter must carry the occurrence independently through
creation, or its output is not evidence. Only the synthetic plain-tree subset
is defined; merges, binding reuse, observer mutation, and asset loading are out.

The legacy proxy models a single cached fixture's linear rank lookup and wire
limits (u16 blocks and a reserved rank byte); it does not run Blood or the Rust
oracle, reproduce a real command queue, or time parsing/spawn/IO. The packed
proxy is a stronger same-stack alternative: cache a wide, explicit-key binary
record, with direct keyed lookups and an exact byte comparison. Its timed path
does not decode diagnostics. The stream compares fields as needed, without
building trace byte buffers, using two retained post-spawn snapshots to resolve
references. This is streaming comparison, not constant-memory engine capture.
Fixtures, snapshots and cached bytes are created before timing, and Python
tracemalloc measures incremental allocations separately after timing. Timings
are CPU reference measurements, not engine speedups or CI predictions.

Before integrating, carry independent occurrence keys through both real engines
and validate the 128 existing fixtures unchanged. Require exact rank, key and
field on all injected one-sided faults, no more than 15% small-case regression
versus the cached approach, and <=250 ms end-to-end p95 for a 100,001-node
queued scene on a supported native target (including capture, not just compare).
If stable occurrence identity cannot be exported without changing scene
semantics, keep existing parity and try only wide framing for larger fixtures.

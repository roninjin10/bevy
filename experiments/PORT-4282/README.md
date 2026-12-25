# PORT-4282: Inspector checkpoint queries

Mark a paused world, step a system or several frames, and ask, after the fact,
which entities entered or left a component query. An entity recycled at the same
slot is two identities, not a stable match. The prototype reports exact totals
and the lowest 500 slot/generation handles per side. It deliberately reports
net membership, not transient events, payload writes, or causality.

Run from this directory with Python 3.10+ and its standard library:

    python3 inspector.py demo 'Lamp !Pose'
    python3 -m unittest -v
    python3 inspector.py bench

The demo, tests and timed fixture all use the same post-parse API. The fixture
adapter accepts a fixed vocabulary; keep Blood's real component resolver and
diagnostics. Disabled entities participate. Resource and observer kinds must
match the explicit markers; inspector UI roots/descendants are excluded. The
fixture feeds effective per-entity visibility; it doesn't traverse hierarchy.
Only one pinned checkpoint and the current local world are modeled. Marking
again discards the prior checkpoint.

Three implementations receive identical initial worlds, ordered after-image
batches, then six reusable plans at every step. SnapshotScan approximates the
current row-oriented design extended with an explicit checkpoint; the shipped
Query panel cannot run a historical query. Journal is a low-overhead extension:
track the earliest state only for net-changed slots, evaluate late-bound
predicates over those slots, and retain bounded top results with heaps.
PostingIndex is a different read model: copy a page on its first edit after a
mark, reuse unchanged checkpoint pages, intersect component postings and subtract result
sets a word at a time. Generation bit planes keep slot reuse exact.

Bench uses a seeded 131,072-slot fixture, one mark and eight batches per trial,
three trials per workload. Static, sparse and burst traces have 0, 64, and
8,192 after-images per batch, respectively. Initial index creation, mark, ingest,
and queries are timed separately; ingest includes updating the latest state.
Every timed result is compared with both other engines before reporting.
Nearest-rank p95 uses 24 batches or 144 pooled query samples per workload;
per-query p95 uses 24 samples. No UI, compiler, ECS event production, memory
benchmark, or rendering time is measured. Initial timings are three samples.

For a Blood pilot, capture complete committed mutations at world boundaries
(including commands, despawns, generation reuse, and descendant visibility).
Do not infer that observation hooks cover every path. If a stream is missing,
out of order, or crosses a world reset, invalidate the checkpoint instead of
reporting a guessed diff. Supply the existing parser, selected world, and
Feathers summary and rows; a removed handle is not selectable in the live world.
Slots are fixed and events trusted in this scratch API; validate and bound
growth, retained pages and generations in any integrated version.

Advance the posting design only if a native Blood pilot produces identical
answers on captured structural traces, including reparent and generation
reuse, at 1M live entities; the compare-to-painted p95 after stepping must
be under 16.7 ms and 2x faster than the journal, with capture/ingest p95 at
most 2 ms per running frame and total extra resident memory at most 128 MiB.
Require a p95 regression of at most 1 ms on a 10k-entity sparse trace. Otherwise
prefer the journal for the capability and keep the existing live Query.

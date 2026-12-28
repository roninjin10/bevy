# PORT-4285 — rank-addressed Blood TreeView viewport (CPU pilot)

A developer working on an editor hierarchy wants to navigate and edit a six-figure
scene tree with the same keyboard semantics as a small tree. The pinned Blood
TreeView derives levels, visibility and tab stops by visiting every row, then
keeps a flat visible list. The Feathers tree wraps it in a scroll column. The
pinned UI parity package is a private Rust fixture generator, not the end-user
widget. Its tree fixture exercises six rows, two positions for a reparented
wrapper and 8,192 flag combinations; it does not measure large-tree interaction.

This pilot tests one narrow path: one fixed-height hierarchy, expand/collapse
or disable, a slice of stable IDs with indentation, and roving focus with
Home/End/Up/Down. It models today's Blood traversal over normalized rows (no
ECS, tab-component writes, or layout), a flat cache with binary-search
rank and subtree splices, and a preorder interval index. The latter adds a blocker to all strict
descendants when a branch closes or becomes disabled, plus a blocker to a
disabled row itself. A lazy segment tree stores minima and their multiplicity;
it can rank/seek only the rows with zero blockers. A toggle or rank needs
logarithmic work regardless of subtree size; requesting a window visits only
index paths needed for that window. Topology changes require rebuilding the
index. The cache should win on clean scroll and may win on small edits; the index
aims to keep mutation latency bounded at the cost of extra cold work and storage.

Run from the repository root with Python 3.10+ and no dependencies:

    python3 experiments/PORT-4285/tree_window.py selftest
    python3 experiments/PORT-4285/tree_window.py demo
    python3 experiments/PORT-4285/tree_window.py bench

The fixture projection folds recognized child containers into ordered row
edges. The mask oracle is independently expressed; these commands do not run
the Rust or Blood fixture or read protected or game assets. The viewport output
is a contract for a renderer, not a claim of frame rate, DOM/ECS recycling, or
accessibility interoperability. Scroll-to-keyboard-destination is behavior
provided by this harness. Filtering, expansion events, variable heights,
selection writes, pointer hit testing, wrapper validation and streaming
insertions need integration work. No toolkit, engine or verifier is replaced.

Gate for a Blood integration pilot: exact pinned tree traces and held-out
topology/focus traces; on the same 100,000-row scene, real edit-to-paint p95
at most 16.7 ms and at least 2x faster than the subtree-spliced flat cache, cold open
p95 under 500 ms, and clean scroll p95 no worse than 1 ms over the cache.
Include topology changes in the replay and verify that offscreen focus remains
operable in the native accessibility tree. Until those pass, do not switch.

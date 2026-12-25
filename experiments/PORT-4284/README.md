# Reverse watchpoint for Blood stepping (offline design trial)

A Blood developer can drive the existing step cursor but cannot ask a completed
run which system first made an entity's energy invalid. A frame watcher also
misses an invalid write corrected before frame end. The experiment answers that
question for an original deterministic FixedUpdate/Update workload without
preselecting the entity or predicate during recording. It reports zero-based
frame and fixed-pass index, writer, entity lane, and old/new values. Each
watchpoint finds the first crossing from at-or-above to below its threshold.
The frame range is half-open. This is not rewind of an arbitrary live app.

Run from this directory (Python 3 standard library; no repo/toolchain build):

    python3 -B test_hunt.py
    python3 -B hunt.py demo
    python3 -B hunt.py bench

All paths execute the same workload. The optimistic live-step model samples a
preselected watch at each relevant system boundary, without UI or pause time.
It is not a benchmark of the Blood implementation. Plain execution has no
observer. A compact per-write journal captures dense rows in bulk and sparse
writes by lane; an offline query scans only the requested values and does not
re-run systems. Replay logs frame stimuli and snapshots at fixed intervals
plus the end; a hunt loads the nearest checkpoint, re-executes systems, and
checks exact checkpoint state before returning a witness. Timing excludes
fixture generation; retained bytes are encoded payload, not RSS, program
metadata, serialization to disk, or traffic.

The trial assumes deterministic serial dispatch, fixed world layout, complete
input capture, and a single scalar component per lane. Checkpoint equality
does not detect transient drift that cancels before the next checkpoint; the
negative control demonstrates this. Real integration would need stable
entity generations, plan versions, deterministic clock/RNG and message
inputs, verification for resource/deferred writes, and explicit handling of
parallel systems and external effects. Neither arbitrary Blood worlds nor
Rust/Blood parity are exercised here. A real Blood pilot must be opt-in and
reject unsupported traces instead of presenting replay guesses as facts.

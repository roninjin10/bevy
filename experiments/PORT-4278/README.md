# PORT-4278 · Replay an interrupted camera transition

A Blood port developer should be able to turn a minute of editor input into a
small regression fixture for the exact frame where panning stops working.
The controller parity package currently compares predetermined snapshots against
a pinned Rust reference. Its transition driver runs one trigger per case at a
fixed 40 ms; the dolly subset cannot exercise an overlapping request and a
frame stall. This experiment is outside the Blood workspace and changes no
engine or verifier source.

Run with Python 3.10+ and no dependencies:

```sh
cd experiments/PORT-4278
python3 -m unittest -v
python3 replay.py demo
python3 replay.py bench --repeat 9
python3 replay.py capture dense > capture.json
python3 replay.py replay capture.json --cap 2048
```

Capture rows are `[original_frame_id, delta_ms, last_phase_target, pan_drag]`.
Targets are `""`, `"O"` (ortho) and `"P"` (a distinct perspective target).
The model starts perspective with all motion enabled. It advances the timer,
handles drag, then receives a request in Last. One lane preserves the original
motion mask across retargeting; a deliberately mutated lane saves the already
disabled mask. The first differing observable, including its frame ID and both
values, must survive every accepted deletion. Original frame intervals of
retained rows are not edited; rows removed with their intervals shorten the
timeline. One-minimal means no single remaining frame can be deleted, not
globally shortest. Budget exit makes no minimality claim.

- **One-shot:** current-style ordered comparison, no capture reduction.
- **Prefix:** same replay task with normal delta debugging and previous-trial
  prefix checkpoints; a path to extend the existing verifier.
- **Memo:** an event ledger with a bounded semantic cache keyed by both complete
  model states and current frame inputs. Reuses suffix work after earlier edits
  converge; record IDs stay outside the key and are assigned at observation.
  It never treats a cache miss or full cache as an oracle answer.

This is a schedule and input model, not Rust or Blood execution. It omits
transforms, easing, lens values, ECS state, and hardware; the mutation is not
a claim of a current Blood bug. A real adapter must record schedule order,
projection inputs, and every piece of replay state (including deferred
messages, clock, and smoothing queues), or disable replay reuse. Keep pinned
bit-exact parity as the gate and cold-verify every reduced result.

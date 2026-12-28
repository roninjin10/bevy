# PORT-4279 — frame diagnostics flight recorder

**Decision: EXPERIMENT.** Let a Blood game developer arm a capture, play a long session,
then ask which historical frames missed an arbitrary budget and what the live entity
count was at the worst one. Keep the live inspector and parity suite unchanged. Entity
count is context, not a causal attribution.

## What exists at the pinned base

The public `roninjin10/bevy` fork owns an in-progress Blood port, not the upstream
Bevy package. `blood/verify/diagnostic/Cargo.toml` declares a non-published Rust reference
fixture. `blood/verify/parity.sh` feeds that fixture to `blood/verify/diagnostics.blood`,
which validates history and frame/entity diagnostics after the deferred apply; the
fixture is not an end-user program. The consuming developer sees short histories via
`blood/engine/diagnostic/history.blood` (default 120 samples), interval summaries via
`.../diagnostic/log.blood`, and up to 24 mean buckets via
`blood/engine/inspector/diagnostic_list.blood`. A hitch can age out before inspection.
Debug logging or increasing the history can retain more data; neither supplies this
indexed arbitrary-range drill-down.

| Option | User-visible tradeoff |
|---|---|
| Today's history/log/inspector | Useful now; no complete hour-old joined history by default. The benchmark gives its retention model an exact scan of the retained frame rows, which the shipped UI does not expose. |
| Keep stack, extend capture, scan | Exact with more retention; a fixed-budget alarm is even cheaper if the budget is known before recording. Arbitrary historical thresholds/ranges require scanning unless extra information is indexed. |
| Indexed flight recorder | Append one exact row per frame and summarize immutable 256-frame blocks. Skip below-budget blocks, use counts and peak for all-hot blocks, and scan mixed blocks and edges. Queries remain exact; dense mixed blocks remove most of the advantage. |

Capture one aligned row using real delta and entity count from the same Update
boundary as the diagnostic systems. Use a capture-local ordinal, not the wrapping
engine frame counter or a timestamp join; a zero delta is missing and never counts
as a hitch. The prototype does not read engine state: stdin accepts two unsigned
integers per line (delta ns, entity count), in frame order. Run coverage is fixed,
append-only and fail-closed at capacity. There is no disk recorder, clock-time query,
or concurrent schedule integration. Its CPU baseline and index share the same input
and exact query contract: half-open range, inclusive threshold, earliest tie wins.
The extended scan and index query at most 864,000 frames (one hour's worth at 240 FPS).

## Build, test and use

From this directory, with an existing C++20 compiler:

```sh
c++ -std=c++20 -O3 -Wall -Wextra -Werror -pedantic flight.cpp -o flight
./flight test
./flight demo
./flight bench
printf '4000000 11\n0 12\n63000000 17\n63000000 18\n' | ./flight replay 0 4 16000000
c++ -std=c++20 -O1 -g -fsanitize=undefined -fno-sanitize-recover=undefined flight.cpp -o flight_ubsan
./flight_ubsan test
```

One run of the prototype's `demo` is quoted below. The negative control removes
only the hitch injection. Tests check known results (including ties, missing data,
expired coverage, partial blocks and capacity), then compare exact query answers
on identical randomized rows and live prefixes. The benchmark also checks all
matched answers; unavailable is not a zero-hit result.

```text
Frames [256,768), budget >= 16000000 ns
120-frame history: range not retained
extended history / scan: 1 hitch(es); first frame 511; peak frame 511 (63000000 ns, 8192 entities)
indexed capture: 1 hitch(es); first frame 511; peak frame 511 (63000000 ns, 8192 entities)
control (hitch removed): 0 hitches
```

## Measured sandbox run

x86_64, c++ (Debian 12.2.0-14+deb12u1) 12.2.0; synthetic input, no engine call. 864,000 frames per workload; sparse near-240 FPS frames with isolated hitches and short bursts, dense noisy frames on both sides of every budget. Both have missing samples. Long queries cover 15–60 minutes worth of frames at 240 FPS; short queries cover 96–120 final frames. Each row shows median of seven append passes (after reserve) and percentiles across 201 queries at each length. Reserved payload excludes vector headers, benchmark data and process RSS.

| Workload | Path | Payload B | Append median ns/frame | Recent p95 µs | Long p50 µs | Long p95 µs |
|---|---|---:|---:|---:|---:|---:|
| sparse | recent | 1920 | 0.92 | 0.48 | unavailable | unavailable |
| sparse | scan | 13824000 | 1.26 | 0.29 | 253.45 | 447.11 |
| sparse | indexed | 13959040 | 2.10 | 0.29 | 24.90 | 59.34 |
| dense | recent | 1920 | 0.87 | 1.57 | unavailable | unavailable |
| dense | scan | 13824000 | 1.23 | 1.25 | 2410.05 | 3890.03 |
| dense | indexed | 13959040 | 1.77 | 1.38 | 2359.07 | 3778.00 |

**Switch gate:** Add a Blood capture adapter in an opt-in pilot only after its tests pass. Replace no production diagnostics unless a real one-hour 240 FPS playtest produces zero answer differences against raw replay, ≤16 MiB retained capture payload, ≤0.1 ms of added frame p99, ≤1 ms indexed long-query p95 on representative traces and ≤1.10× flat-scan p95 on dense traces. Measure on the target machine with the port, not with this prototype. No Blood suite, app runtime, UI, or application scheduling performance was measured here.

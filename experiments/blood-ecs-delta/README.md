# Ordered ECS position deltas

An offline, standalone C++20 model for the Blood Bevy port, not a patch to its engine.
It publishes ordered (entity slot, generation, position) updates for a consumer
such as a simulation monitor. The subscription is the mixed sparse/dense
query `Changed<Position> + With<Velocity> + Without<Frozen>` with disabled rows
excluded. A consumer with an independent read cursor can skip frames. This is a
stream of position updates, not a complete replication protocol; tombstones,
visibility-only changes and structural notifications are separate.

```sh
cd experiments/blood-ecs-delta
c++ -std=c++20 -O3 -DNDEBUG -Wall -Wextra -Werror bench.cpp -o /tmp/blood-ecs-delta
/tmp/blood-ecs-delta --test
/tmp/blood-ecs-delta --demo
/tmp/blood-ecs-delta --bench
```

- **Scan:** based on the port's current archetype selection and row tick
  checks. It already skips structurally incompatible groups. This model uses
  slot-indexed position cells, not the port's real column lookup or compiler.
  See `blood/engine/ecs/query.blood` and `blood/verify/ecs/queries.rs`.
- **Blocks:** retain group/row order and position storage; add conservative
  max tick per 64 rows. Sparse changes skip entire blocks. Mark the destination
  on append or swap-remove, even if the incoming entity's tick didn't change.
- **Journal:** an ordered stream of position writes feeds queries without
  visiting clean rows. Binary search by reader tick, deduplicate generation-valid
  hits, verify current membership/tick, and order by current group and row.
  Fall back to the scan if the window is too dense or has overwritten entries.
  No query side effects or eager subscription registration are needed.

The differential test compares exact values, generations, membership and order
with a slot-first oracle over four read windows, including forced ring overruns,
and has fixed tests for swap-remove and a reused slot. The benchmark uses the
same prebuilt operations in each arm, excludes initialization, input generation
and result checksumming, and includes materializing the output vector. Frame
time includes mutation and index maintenance. It reports nearest-rank
percentiles over 240 samples (16 warmups and 120 measured frames twice, variant
order reversed on the second pass) and maximum allocated index payload bytes
(excludes allocator metadata, shared storage and the shared output vector).
The benchmark checksum is order-sensitive but not a substitute for the exact
tests. The small fixed demo prints each backend's same three ordered deltas.

Boundary: single-threaded, one fixed query, monotonic synthetic ticks without
wrap or clamping, integer positions, modeled archetype order. Actual Blood
storage/ownership, typed scheduling, Bevy parity fixtures and targets other
than the host used for the benchmark still need native evaluation.

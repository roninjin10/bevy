# Bevy in Blood

This is an in-progress port of [Bevy at 640b4445](https://github.com/bevyengine/bevy/tree/640b444543059a94fe39fc14692c9cdb5bff29ff). All ported engine code and its tests use [Blood 0.0.19](https://github.com/anomalyco/blood/releases/tag/v0.0.19), pinned in `workspace.blood`. The upstream Rust tree provides reference behavior.

From this directory run

```sh
blood test
blood test --release
blood check
blood lint
./verify/parity.sh
```

The last command requires Rust 1.100 with Cargo. It runs the Rust reference programs against the original Bevy sources, then checks their traces in Blood. There is no Rust dependency in the engine implementation.

## Verified behavior

- [Time](engine/time.blood) covers saturating stopwatches and once and repeating timers, including pause, mode changes, reset, zero periods and multi-period ticks. The reference compares elapsed and remaining time, count, exact fraction bits and flags after 8,192 operations. Run `blood test --engine vm --seeds 512 -k "repeating periods"` to exercise the remainder property.

- [Clocks](engine/clocks.blood) covers real, virtual and fixed steps, typed moments, wrapping, speed and pause, maximum delta, checked arithmetic and nanosecond rounding. Real time uses Blood’s `std.sys.Clock` service.

- [ECS](engine/ecs) supports generational IDs, batched reuse, change ticks, typed component bundles and mutable row queries with default disabled filtering. The reference checks entity identity, liveness and component values over 4,096 operations. Dynamic component registration, archetype tables and parallel systems remain open.

- [App](engine/app.blood) dispatches typed system identifiers through startup, per-frame and fixed schedules in registration order. The time plugin supports the host clock and deterministic steps. The reference checks 3,293 schedule records across 128 frames, including pause, speed changes and a changed fixed timestep.

The full engine is not yet available.

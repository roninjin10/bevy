# Bevy in Zig

The public module is `bevy`, rooted at [root.zig](root.zig). Build from the repository root with Zig 0.17.1.

- `zig build test` runs the native Zig suite without Cargo or Rust.
- `zig build parity` also needs Cargo and Rust 1.100 or newer. It builds the reference from the checked-in Bevy sources and compares the Zig results. Rust is only used for verification.

## Coverage

| Upstream | Zig | Evidence |
| --- | --- | --- |
| bevy_time stopwatch and timer | [time.zig](time.zig) | Saturation, pause, reset, boundaries and 8,192 operations compared against Rust, including exact f32 fraction bits |
| bevy_time clocks and moments | [clocks.zig](time/clocks.zig) | Monotonic samples, scale and clamp order, fixed step accumulation, wrapping and typed timestamps |

Durations use integer nanoseconds. Fields ending in `_ns` accept values from zero through `time.max_ns`. Set elapsed time, duration and pause state directly. Use `setMode` for timer transitions.

The port is incomplete. A row describes only the behavior under test. Each port starts with a failing behavior test, then an implementation, then refactoring under the same tests.

## Entity component system

`ecs.World` supports single-writer entity allocation and batched index reuse, sparse component stores, resource entities, typed queries, disabled entities and change ticks. The [world trace](verify/ecs/world.rs) exercises 4,096 operations against the Rust ECS, including entity bits and selected component values after each operation. This covers a subset of Bevy's ECS. Archetype tables, parallel execution, observers and remote allocation remain open.

```zig
var world = try bevy.ecs.World.init(allocator);
defer world.deinit();
const Position = struct { x: f32 };
const Velocity = struct { x: f32 };
_ = try world.spawn(.{ Position{ .x = 1 }, Velocity{ .x = 2 } });
var movers = world.query(&.{ *Position, *const Velocity });
while (movers.next()) |row| row[0].x += row[1].x;
```

Pass a tuple of components to spawn. The world takes ownership only on success. A component with a public `bevyDeinit(self: *T, allocator: std.mem.Allocator) void` releases owned data on replacement, removal, despawn and world destruction.

Queries accept `Entity`, `*T`, `*const T` and optional pointers. Mutable borrows count as changes when obtained. The compiler rejects conflicting mutable fields. Finish using query iterators and borrowed pointers before structural changes to the world.

## App and time plugin

`app.App` runs startup schedules once and frame schedules on each `update()`. Systems currently execute sequentially in registration order. Plugins provide `build` and are unique by type unless they declare `pub const unique = false`. If a plugin fails to build, deinitialize the app and construct a fresh one.

Install `app.TimePlugin.init(io)` for automatic monotonic samples or supply a strategy such as `app.TimePlugin{ .strategy = .{ .fixed_timesteps = 1 } }` for deterministic stepping. During a fixed update, the generic `time.Time(void)` resource reflects fixed time. Outside that loop it reflects virtual time. The [app trace](verify/ecs/app.rs) compares schedule order, elapsed time and delta against Rust across 128 frames of pauses, speed changes, clamping and timestep changes.

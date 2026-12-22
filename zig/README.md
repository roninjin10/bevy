# Bevy in Zig

The public module is `bevy`, rooted at [root.zig](root.zig). Build from the repository root with Zig 0.17.1.

- `zig build test` runs the native Zig suite without Cargo or Rust.
- `zig build parity` also needs rustc with edition 2024 support. It builds the reference from the checked-in Bevy sources and compares the Zig results. Rust is only used for verification.

## Coverage

| Upstream | Zig | Evidence |
| --- | --- | --- |
| bevy_time stopwatch and timer | [time.zig](time.zig) | Saturation, pause, reset, boundaries and 8,192 operations compared against Rust, including exact f32 fraction bits |
| bevy_time clocks and moments | [clocks.zig](time/clocks.zig) | Monotonic samples, scale and clamp order, fixed step accumulation, wrapping and typed timestamps |

Durations use integer nanoseconds. Fields ending in `_ns` accept values from zero through `time.max_ns`. Set elapsed time, duration and pause state directly. Use `setMode` for timer transitions.

The rest of the engine is pending. A row describes only the behavior under test. Each port starts with a failing behavior test, then an implementation, then refactoring under the same tests.

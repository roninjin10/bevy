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

On Apple Silicon, the 4,096-level hierarchy stress test exceeds Blood 0.0.19’s 64 MiB VM limit. Run it with the default native test engine. If Apple Clang 17’s AddressSanitizer stalls during startup in the macOS loader, the suite also runs with Homebrew LLVM 23 using a command-local compiler selection.

```sh
PATH="/opt/homebrew/opt/llvm/bin:$PATH" BLOOD_TEST_CC=clang blood test --asan --timeout 25
```

## Verified behavior

- [Asset paths](engine/asset/path.blood) parse sources, paths and labels and compare keys by Unix path components. [Resolution](engine/asset/resolve.blood) supports directory and embedded references, label-only strings, parent paths, compound extensions and unapproved traversal checks. Paths use UTF-8 and Unix separators. The verifier compares 3,024 combinations against Bevy, including malformed references and paths that leave their source.

- [Assets](engine/asset/assets.blood) store indexed and UUID values. Blood checks the ownership of [handles](engine/asset/handles.blood) and collections. Use `handle.share()` to retain a reference, `handle.release()` to give it up and `assets.deinit()` to close the collection. Call `assets.track()` to process final releases, then `assets.flush_events()` to publish [messages and change ticks](engine/asset/events.blood). The reference app compares 2,048 snapshots of values, ID reuse and event order, including mutable iteration over empty reservations. UUID iteration order is unspecified.

- [Asset metadata](engine/asset/meta.blood) reads load, process and ignore actions, loader settings, format versions and processed dependency records. The [RON reader](engine/ron/value.blood) supports nested records, lists, tuples, maps, comments, raw strings and numeric literals through 64 bits. It reports syntax errors by byte offset and limits nesting to 128 levels. The verifier checks 960 inputs against Bevy’s minimal and full deserializers with unit settings. RON extensions and byte strings remain unsupported.

- [Metadata writing](engine/asset/meta_write.blood) emits version 1.0 defaults using the selected loader and preserves existing files. The verifier compares 194 files byte for byte with Bevy, including pretty-printed settings, processed dependencies, Unicode, and mixed numeric values. It also reparses and rewrites the 192 generated examples. A pending loader returns `LoaderPending` so the caller can retry after registration.

- [Loader registration](engine/asset/loaders.blood) uses stable IDs. A lookup can distinguish missing names, pending reservations and ready loaders. Recheck the same ID after registration. The verifier compares 2,400 lookups by name, extension and path across six registry states. This covers loader selection. Async execution and operating system file watchers are still outstanding.

- [Asset dependencies](engine/asset/dependencies.blood) track the asset, its direct dependencies and its recursive dependencies separately. Completion propagates iteratively through reverse edges. Failure retains the original cause even after the failing handle retires. [Readiness queries](engine/asset/wait.blood) check direct or recursive state for a set of IDs. `poll_asset` returns `None` while pending, then a result that distinguishes an unknown ID, a failed load and a failed dependency. For a task that should suspend, call `wait_for_asset(id)` on the updating thread and send the linear receiver to a worker. Consume it with `wait()` or `cancel()`. A pending receiver gets the first terminal result observed at the end of an update. A retired ID or closed server yields `NotLoaded`. Cancellation closes the receiver immediately and the server releases the sender when the load resolves or the server closes. A Rust app gates asynchronous loads across 64 scenarios and compares 4,608 state snapshots, dependency queries and wait polls against 512 persistent Blood waiters plus 576 sets of completion events. Sibling event order is unspecified. The graph currently handles one typed index space.

- The typed [asset server](engine/asset/server.blood) queues runtime additions and coalesces requests by path. A request returns a handle and a flag indicating whether the caller should load the data. Submit the result with `complete` or `fail_load`, then call `update` with the frame tick. The server publishes completion, failure and storage messages through the ECS. Callers retain dependency handles. Use `get_handle` or `get_id_handle` to retain a live asset. After the final release, lookups return no handle even while `is_managed` remains true until the next update. The load status methods distinguish the root, direct dependencies and recursive dependencies. The verifier checks 512 server updates against Bevy, including replacement and reacquisition before cleanup.

- [Asset readers](engine/asset/reader.blood) support seeking, borrowed reads and appending the remaining bytes to a buffer. The verifier compares 4,096 operations against Bevy's slice and vector readers. A seek beyond the signed position range returns `InvalidInput` without changing the cursor.

- The [memory source](engine/asset/memory.blood) stores asset files and metadata separately. `bytes` borrows a file, `open` copies a stable snapshot, and buffered writes become visible at flush or close. The reference compares 1,024 operations, including directory membership and file contents after every write, rename and removal. A source has one owner. Thread-shared directory handles are still outstanding.

- The [memory asset server](engine/asset/memory_server.blood) combines these APIs for default and named sources. A decoder receives the registered loader, path and borrowed bytes and returns a value and dependency IDs or an error. Each update processes ready requests and keeps pending loader reservations. The verifier compares 256 end-to-end loads with Bevy, including missing files, unsupported extensions, decode errors and duplicate requests. Decoding runs on the update thread. Use `update_typed` to convert RON settings into the decoder’s settings type before reading bytes. The default `update` accepts unit settings. Metadata checks support all paths, selected paths or no paths. A further 384 loads compare decoded values and [failure causes](engine/asset/load_error.blood) against Bevy with each policy.

- The [load builder](engine/asset/load_builder.blood) stores ordered settings edits on the first request. Blood closures are inline, so an application represents each edit as data and supplies a function to apply it at update time. Use `MemoryAssetServer.configured<A, L, C>` with edit type `C`, chain `LoadBuilder.new<C>().with_settings(edit).load(mut app, path)`, and call `update_configured`. The ordinary constructor `MemoryAssetServer.new<A, L>` uses `()` as its third type parameter. The verifier checks 240 snapshots covering edit order, duplicates, fresh metadata, fallback loads and ID reuse. See the [typed example](verify/settings.blood).

- Memory loads check paths before looking up handles. The default `Forbid` rejects paths outside the source even with `load_override_unapproved`. `Deny` requires that explicit override. `Allow` accepts either call. Empty paths always fail. A rejected load returns the default UUID handle without scheduling work. Use `UnapprovedPathMode.validate_path` for a typed error. The verifier checks 96 decisions against Bevy.

- `MemoryAssetServer.reload(path)` reads a live path again, including metadata. Failed reloads keep the last successful value. Decoder and label errors trigger Bevy’s fallback attempt. A watched source can reload a base file while only its labels remain live. The verifier checks 240 traces with watching enabled or disabled, including temporary parent lifetimes and reused IDs. The verifier compares 192 initial and repeated loads across root and labeled paths, including event order, repeated failures and recovery.

- [Memory source events](engine/asset/watch.blood) default to `Off`. Use `source.watch(.Manual)` to send explicit `notify` events, or `source.watch(.Automatic)` to emit notifications when writing memory files. Added assets and changes to existing assets or metadata schedule reloads for the next update. The verifier compares 288 frames against Bevy’s watcher channel, including duplicate notifications, added files and recovery from invalid metadata.

- A [load context](engine/asset/context.blood) gives a decoder its base path and a reader for auxiliary files. Use `update_with_context` for unit settings or `update_with_settings` for typed settings. Each successful `context.read_asset(path)` registers a loader dependency without creating a handle. Changes reload transitive readers once per frame, even when inputs overlap. The graph retains prior successful inputs until the asset retires, matching the pinned engine when a decoder switches inputs. The verifier checks 288 frames of values, states and events, including missing inputs and failed retries.

- [Folder loads](engine/asset/folder.blood) walk memory directories depth first. Repeated requests share a folder ID. Read its member IDs with `app.folders.get(handle.id())`. The folder retains each member until its own final release. Use `app.server.get_id_handle(id)` to retain a member independently. The verifier compares 144 recursive loads with Bevy, including empty folders, failed decodes and missing loaders. The verifier also compares 200 dependency snapshots, including the completion event when the final indirect dependency loads. Watched folders refresh on additions, removals and folder renames below their path. A failed refresh retains the previous membership. Another 288 frames check overlapping folders, event order, duplicate notifications, moves and failures. Folder and member IDs use separate stores. All files use one asset type.

- A pending direct load retains its handle while waiting for loader registration. Folder reads continue after release and discard a late result if the original generation is gone. The verifier compares 128 snapshots with Bevy, including independent member handles, failed decodes and cleanup.

- [Labeled subassets](engine/asset/labels.blood) use the base file for decoding and preserve the requested label on the handle. Add a value or a nested loaded asset with `add_labeled_asset` or `add_loaded_labeled_asset`. Each group keeps its descendants in publication order. Bevy and Blood match on 160 traces of values, error details, event order and ID reuse. Subassets currently use the same value type as their parent.

- [Time](engine/time.blood) covers saturating stopwatches and once and repeating timers, including pause, mode changes, reset, zero periods and multi-period ticks. The reference compares elapsed and remaining time, count, exact fraction bits and flags after 8,192 operations. Run `blood test --engine vm --seeds 512 -k "repeating periods"` to exercise the remainder property.

- [Clocks](engine/clocks.blood) covers real, virtual and fixed steps, typed moments, wrapping, speed and pause, maximum delta, checked arithmetic and nanosecond rounding. Real time uses Blood’s `std.sys.Clock` service.

- [ECS](engine/ecs) supports generational IDs, batched reuse, change ticks, typed component bundles, named singleton resources and mutable row queries with default disabled filtering, read-only queries including disabled rows and deferred recursive enable, disable and despawn commands. The reference checks entity identity, liveness and component values over 4,096 operations.

- [Deferred commands](engine/ecs/commands.blood) own queued component and resource values. Create `Commands.new<B>()` for a `World<B>`. A deferred spawn reserves an ID immediately and stays invisible until `apply`. Apply or explicitly `discard` queues on the original world to release all reservations. IDs are local to a world and can collide across worlds. Appending transfers commands in FIFO order. Stale entity targets are skipped by the `try_` operations. A failed write consumes that command and preserves the remaining queue. The verifier compares 3,072 snapshots of two interleaved queues, including entity reuse, resource changes and table and sparse component ticks.

- [Component storage](engine/ecs/storage.blood) registers names with table or sparse storage. The world caches transitions between archetypes, shares dense tables across sparse combinations and moves owned values without cloning. The verifier checks 16,384 structural and value changes against Bevy, including exact row locations, disabled state, component ticks and a second entity after each operation. Component IDs belong to their registering world. The value type is the world's type parameter, which can be a tagged union for heterogeneous components. Parallel system execution remains open.

- [Queries](engine/ecs/query.blood) combine nested `All` and `Or` groups with `With`, `Without`, `Added`, and `Changed`. Use `visit` for early exit, `single` for a unique match, or `join_mut` to replace one component from two borrowed values. Table scans skip sparse archetype splits unless a filter or joined column needs sparse data. [Tracking](engine/ecs/tracking.blood) supports explicit time windows, frame resets, independent removal readers, explicit change marking, conditional writes and tick age clamping. The verifier checks ten filters, exact join order, updated positions and removal lists over 512 frames.

- [Hierarchy](engine/ecs/hierarchy.blood) maintains parent links and ordered child lists. The verifier compares both directions after 2,048 edits. Despawning removes descendants iteratively, with a separate 4,096-level test. The Blood API rejects cycles before mutation and computes global transforms on demand.

- [2D math](engine/math) includes vectors, rectangle operations and rotation interpolation. For 2,048 generated cases, rectangle coordinates match exactly and rotated unit-vector components differ from Rust by less than 0.000002.

- [3D transforms](engine/transform.blood) cover quaternion orientation, local composition, affine composition with shear, aiming, pivot rotation and transforming points and vectors. Across 2,048 generated cases the Euclidean error of each checked vector is below 0.00001.

- [RGB](engine/color/rgb.blood) supports sRGB hex parsing and formatting, linear RGBA, packing, mixing, luminance and lightness adjustments. The reference checks 4,096 cases including extended-range channels. Packed bytes match exactly and floating-point outputs are compared with an absolute tolerance of 0.000002.

- [Hue](engine/color/hue.blood) covers HWB, HSV and HSL conversions, shortest-arc interpolation, hue rotation and dispersed palettes. The verifier checks 2,048 inputs against Bevy, including all 256 grays and negative angles. Run `blood test --engine vm --seeds 1024 -k "HSL conversion"` for byte round trips.

- [CIE Lab](engine/color/lab.blood) and [Oklab](engine/color/oklab.blood) include XYZ with D65 white, cylindrical coordinates, mixing and reverse conversions. [Okhsl](engine/color/okhsl.blood), [Okhsv and Okhwb](engine/color/okhsv.blood) share [gamut calculations](engine/color/gamut.blood). The 2,048-case verifier checks exact native sRGB decoding and hue directions, polar and picker components within 0.00005, Cartesian components within 0.000002 and reconstructed colors within 0.000003.

- [Color](engine/color/color.blood) retains the model in a tagged union. Conversion, blending and adjustments are checked for all 169 ordered pairs of the 13 models on eight sets of inputs. The native comparison allows 0.0001° hue error and 0.000005 absolute error on other components.

- [Curves](engine/curve) cover bounded and infinite intervals, evenly spaced points, even and irregular keyframes, and borrowed groups of samples. Remapping times rejects results with fewer than two distinct finite keys. [Color gradients](engine/color/gradient.blood) sample concrete types and tagged colors, including mixed-model segments. The verifier compares key indices, interpolation factors, values, grouped data, domain checks and HSL gradients exactly at 4,096 times.

- [Easing](engine/curve/easing.blood) covers all 39 functions, including custom elastic frequencies and step boundaries. [EasingCurve](engine/curve/ease.blood) supports scalars, 2D and 3D vectors, planar and quaternion rotations, and five Cartesian color models. The verifier compares 11,655 samples across 45 configurations, including overshoot, clamping and shortest-path rotation.

- [Cubic splines](engine/curve/splines.blood) generate linear, Bézier, Hermite, cardinal, Catmull–Rom and uniform B-spline curves from borrowed controls. Cyclic paths wrap their control windows. Direct evaluation extrapolates while checked and clamped sampling use the segment count as the end time. The verifier checks positions, velocities, accelerations and clamped values exactly at 7,182 samples. [Bézier easing](engine/curve/bezier.blood) adds five CSS presets and custom controls, checked exactly across 7,189 samples.

- [Cubic NURBS](engine/curve/nurbs.blood) support default, uniform, repeated and nonuniform knots, optional weights, and analytic [rational derivatives](engine/curve/rational.blood). Construction validates and normalizes knots before generating segments. The verifier compares 2,406 vector samples exactly, including derivatives in local segment time and extrapolation past a single span.

- [Input](engine/input) covers button states and frame edges, per-button and bulk resets, analog axis values and clamped reads. The reference checks every button after each of 4,096 operations and compares the floating-point bits of axis results.

- [Messages](engine/ecs/messages.blood) supports typed message IDs, two update buffers, independent cursors, partial reads, missed-message counts, clearing and draining. Two readers are checked against 4,096 Rust operations.

- [Message registration](engine/ecs/registry.blood) gives each world named queues for its value type. Registration is idempotent. Direct and deferred writes target the queue registered at write time. RunningApp rotates messages in First. With the time plugin, FixedPostUpdate signals that the next First can rotate them. The verifier checks both modes over 1,024 frames, including exact payloads read, buffer lengths, reader runs and update signals.

- [States](engine/state) supports typed pending requests, startup insertion, reentry, suppression and ordered exit, transition and enter hooks. Register a system in the app’s StateTransition stage and call State.apply there. Use run_scoped to apply entity rules and custom predicates after each phase. The reference checks current and previous values, schedule order, recursive visibility, despawns, change detection and scoped message clearing for 1,024 frames.

- [Dependent states](engine/state/plan.blood) support computed values, optional substates and scheduling across types. Pass source events through `derive`, then add changes to a `TransitionPlan` with parents first. Another 1,024 upstream runs compare current and previous resources and hook ordering over three levels.

- [Single-threaded schedules](engine/ecs/schedule) compile system dependencies, chains and nested sets into a cached plan. Set predicates run once per schedule run. System predicates still run on skipped members. Deferred systems signal when their queued writes must be applied, including ignored edges, exclusive successors, explicit barriers and optional final synchronization. The verifier checks 288 runs of nine schedules. Ordered traces include predicate calls and the writes visible at each step. Independent systems have no relative order guarantee, so the verifier checks membership for that case.

- [RunningApp](engine/running_app.blood) binds the configured app to an owned world with one executor per stage. `update` runs the frame and clears trackers after the last stage. `run_default_schedule` leaves them visible for extraction. `run_stage` and `apply_deferred` support explicit stage execution and delayed command buffers. A valid replacement discards pending writes and reservations for that stage. A failed replacement retains both. The verifier checks 2,775 observations across 512 frames against Bevy, including startup spawns, conditional fixed steps, writes through command buffers and separate observer windows.

- [Headless runner](engine/runner.blood) runs a world-backed app once or until an exit request. Supply a projection from the world's value type to `AppExit` for messages on `bevy.app.APP_EXIT`. The earliest error wins over successful exits. An optional loop period uses Blood's monotonic clock and sleeps only for time left after the frame. The verifier compares frame counts and exit status for 192 default, single-update and looping runs. Clock tests exercise the remaining wait and overruns.

- [SubApps](engine/sub_apps.blood) stores a primary app and labeled secondary worlds. Each child selects one update stage or stays dormant. Extraction receives both worlds before the child's update. A full frame clears the primary trackers after every child finishes. Targeted updates leave primary trackers intact. The verifier covers 512 full and targeted updates with two children and a missing label. Child worlds share the same system and value types. Use a tagged union for distinct payloads and avoid dependencies on sibling iteration order.

- [Scheduled change detection](engine/ecs/schedule/ticks.blood) gives each system and each instance of a condition its own previous tick. The executor restores the caller's change window on success or failure. Skipped systems retain their last run, with periodic age clamping. The verifier compares exact ticks, values, added flags and changed flags over 512 frames with direct and deferred writes.

- [System access](engine/ecs/schedule/access.blood) is declared explicitly with registered component IDs. Supply one `Access` per query, including its required and excluded components, and use `run_if_reading` for condition reads. Weak chains retain ordering for conflicting systems, including conflicts across independent intermediate nodes. After compilation, `ordered` inspects system pairs, `dependency_count` counts reduced edges and `ambiguities` reports unresolved pairs and the components involved. Conflicts can be exempted by system or set, or rejected at initialization. The verifier compares 320 cases against Bevy, including filtered writes, exclusive access and set exemptions. Access declarations do not enforce runtime borrowing or enable parallel execution.

- [World executor](engine/ecs/schedule/executor.blood) takes a compiled schedule and owns a command queue for each deferred system. Predicates receive a read-only world. Systems receive a mutable world and a queue. Register writers with `add_deferred_system` so barriers account for their commands. `apply_deferred` drains buffers in schedule order, including writes retained from earlier runs. `discard` releases pending reservations. A failed command identifies the system and the command error. The verifier compares the values seen by two conditional writers and an observer over 1,024 frames with eight synchronization configurations. This executor runs one system at a time.

- [App](engine/app.blood) runs the scheduler for each startup, per-frame and fixed stage. Use `add_system` for plain systems or `set_schedule` to install a validated graph. Use `update_scheduled` to dispatch predicates and deferred queues alongside system calls. The simple `update` callback handles system calls only. The time plugin supports the host clock and deterministic steps. Use [schedule order](engine/app_order.blood) to insert custom stages into the startup, main or fixed sequence. The reference checks 4,208 schedule records across 128 frames, including pause, speed changes and a changed fixed timestep.

Resource names identify singleton bundles in a typed World. Removing a value retains its entity and disabled state. The full engine is not yet available.

## Color math

Choose a Blood layer at the program or test root for conversions that need `bevy.color.ColorMath`. The [native package](native) uses the platform’s `powf`, `sinf` and `cosf` with the same precision as upstream Bevy. Add it as a dependency with `allow_ffi: true` as in [the verifier](verify/package.blood) and use `provide { bevy_native.Libm, bevy_native.NativeMath }`.

For the VM or a build without native bindings, use `provide { bevy.color.PortableMath }`. This uses Blood’s standard library. Rounding can affect hue near zero chroma and out-of-gamut picker results. Run `blood test --engine vm --seeds 2048 -k "perceptual"` for byte round trips.

## Headless example

Run `blood run fixed.main` to execute the [fixed timestep example](examples/fixed/simulation.blood). The initial frame sets the time origin. Twenty subsequent 100 ms frames at 3 units per second produce four fixed updates and a final position of 6. Each update joins a dense position with a sparse velocity. The example tests check that a stationary entity and a disabled entity keep their initial positions and that the observer counts all three initial positions once and detects four frames of movement.

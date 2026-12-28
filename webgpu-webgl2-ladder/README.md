# Bevy WebGL 2 vs WebGPU load ladder

A standalone crate (not part of the Bevy workspace) that draws one synthetic scene with two builds of
the same Bevy commit, checks that they look the same, and raises the load until each fails. No assets.

## Run

Needs `cargo` with the `wasm32-unknown-unknown` target, `wasm-bindgen` (same version as in
`Cargo.lock`), Node 22 and Playwright with Chromium. Put a Bevy checkout at `../bevy`.

```sh
export RUSTFLAGS='--cfg getrandom_backend="wasm_js"'
for api in webgl2 webgpu; do
  cargo build -j2 --release --target wasm32-unknown-unknown --features $api
  wasm-bindgen --target web --no-typescript --out-dir web/$api --out-name ladder \
    target/wasm32-unknown-unknown/release/render-ladder.wasm
done
for mode in parity cubes lights cpu; do node harness/run.cjs $mode; done   # about 55 minutes
node harness/decide.cjs results 33
```

On a machine with a GPU, set `LADDER_CHROMIUM_ARGS` to replace the default SwiftShader flags (an
empty string removes them) and check `adapters` in the results. The canvas (`SMALL`) can go up too.

Offline tests: `node --test harness/analysis.test.cjs` and
`rustc --test --edition 2024 -A dead_code src/layout.rs -o layout-test && ./layout-test`.

## Method

- **Parity.** Both builds hold the same pose and are read back in the frame that drew them. They match
  if the mean error is at most 1/255 and at most 1% of pixels differ by more than 16/255. Controls
  must reproduce themselves and must catch a moved pose and a missing eighth of the lights.
- **Load.** `cubes` scales moving PBR cubes at constant covered area; `lights` scales moving point
  lights over 400 cubes. Rungs grow by 1.25x, with three interleaved repeats in fresh browsers.
- **Failure.** Median frame interval over budget, p95 over 1.5x budget, any error, or lost parity.
  Frames are timed at GPU completion with at most two in flight.
- **`cpu`** judges only main-thread time per frame, with one frame in flight.
- **`webgpu-cpuclusters`** is WebGPU with Bevy's light clustering moved to the CPU.

## Pilot result

Bevy `299440a0059a2dc06b7a4d0e7bcc98dc0c4947b4`, wgpu 31.0.1, Chromium 159, 4 CPUs, no GPU. **Both APIs
ran on SwiftShader, a software renderer**, at 160x90. No crashes in 357 timed runs.

| Highest load held | WebGL 2 | WebGPU | WebGPU, CPU clusters |
| --- | --- | --- | --- |
| Cubes, 33 ms frame | 17,818 | none (44 ms at 500) | none (38 ms at 500) |
| Cubes, 100 ms frame | 67,975 | 3,735 (0.05x) | 4,669 (0.07x) |
| Lights, 33 ms frame | 194 | none (45 ms at 16) | none (37 ms at 16) |
| Lights, 100 ms frame | 194, then loses parity | 194 (1.0x) | 475 (2.4x) |
| Cubes, 33 ms of main-thread time | 38,149 | 47,687 (1.25x) | 47,687 (1.25x) |

The 100 ms budget was added after probes showed WebGPU missing 33 ms even with 50 cubes.

The software numbers say nothing reliable about a real GPU. What does carry over:

- Images match (at most 1/255 on any channel) up to 204 lights. Beyond that WebGL 2 drops lights,
  because Bevy keeps them in a fixed uniform buffer (`MAX_UNIFORM_BUFFER_CLUSTERABLE_OBJECTS`).
- WebGPU's main-thread cost starts higher and grows more slowly. The two meet at roughly 20,000 cubes.
- Bevy's default `WgpuSettings` panics at startup on browser WebGPU with wgpu 31.0.1, because it
  forces `TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES`. This crate passes empty `features` instead.
- Bevy's `webgpu` feature does not compile without `webgl2` in this crate's feature set.

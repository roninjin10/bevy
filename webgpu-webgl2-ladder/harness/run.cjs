'use strict';
// Usage: node run.cjs parity|cubes|lights|cpu [--out FILE]
const fs = require('node:fs');
const http = require('node:http');
const os = require('node:os');
const path = require('node:path');
const { execFileSync } = require('node:child_process');
const { chromium } = require('playwright');
const A = require('./analysis.cjs');

const ROOT = path.resolve(__dirname, '..');
const APIS = ['webgl2', 'webgpu'];
// `webgpu-cpuclusters` is a tuning variant: WebGPU with light clustering on the CPU, as on WebGL 2.
// (Turning GPU instance batching off as well leaves the scene undrawn at the measured commit.)
const VARIANTS = {
  webgl2: { api: 'webgl2' },
  webgpu: { api: 'webgpu' },
  'webgpu-cpuclusters': { api: 'webgpu', cpuclusters: 1 },
};
const FPS30 = 1000 / 30;
// The canvas is small because without a GPU every pixel is shaded on the CPU. Each ladder runs
// until `stop` ms is missed; the result is also evaluated at the tighter budgets.
const SMALL = { width: 160, height: 90 };
const LADDERS = {
  cubes: { first: 500, metric: 'frameMs', budgets: [FPS30, 100], inflight: 2, scene: (load) => ({ ...SMALL, cubes: load, lights: 0 }) },
  lights: { first: 16, metric: 'frameMs', budgets: [FPS30, 100], inflight: 2, scene: (load) => ({ ...SMALL, cubes: 400, lights: load }) },
  // Main-thread time only, one frame at a time so software shading does not compete with it.
  cpu: { first: 8000, metric: 'cpuMs', budgets: [FPS30 / 2, FPS30], inflight: 1, scene: (load) => ({ ...SMALL, cubes: load, lights: 0 }) },
};
const STEP = 1.25;
const MAX_RUNGS = 24;
const REPEATS = 3;
const WARMUP_FRAMES = 12;
const WARMUP_MS = 1000;
const WINDOW_MS = 2500;
const WINDOW_FRAMES = 12;
const WINDOW_MAX_MS = 20000;
const START_TIMEOUT_MS = 60000;

const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm' };
const serve = () => new Promise((resolve) => {
  const server = http.createServer((req, res) => {
    const name = new URL(req.url, 'http://x').pathname;
    const file = name === '/' ? path.join(__dirname, 'page.html') : path.join(ROOT, 'web', path.normalize(name));
    fs.readFile(file, (error, body) => {
      if (error) { res.writeHead(404).end(); return; }
      res.writeHead(200, { 'content-type': TYPES[path.extname(file)] || 'application/octet-stream' }).end(body);
    });
  }).listen(0, '127.0.0.1', () => resolve(server));
});

// WebGPU is off by default on Linux; without vsync the frame interval is the real cost.
// The last three put both APIs on SwiftShader's Vulkan driver. Without them a GPU-less headless
// Chromium loses the WebGPU instance as soon as anything is presented to a canvas.
// Set LADDER_CHROMIUM_ARGS to replace them on a machine with a GPU.
const DEVICE_ARGS = process.env.LADDER_CHROMIUM_ARGS?.split(' ').filter(Boolean) ??
  ['--enable-features=Vulkan', '--use-vulkan=swiftshader', '--use-angle=swiftshader'];
const launch = () => chromium.launch({
  args: ['--enable-unsafe-webgpu', '--disable-gpu-vsync', '--disable-frame-rate-limit', ...DEVICE_ARGS],
});

async function open(browser, base, scene) {
  const page = await browser.newPage({ viewport: { width: 640, height: 360 } });
  const log = [];
  const note = (text) => log.push(text.slice(0, 400));
  page.on('pageerror', (e) => { if (!String(e).includes('Using exceptions for control flow')) note('pageerror: ' + e); });
  page.on('console', (m) => { if (m.type() === 'error') note('console: ' + m.text()); });
  page.on('crash', () => note('page crashed'));
  await page.goto(`${base}/?${new URLSearchParams(scene)}`);
  return { page, log };
}

const errorsOf = async ({ page, log }) =>
  log.concat(await page.evaluate(() => window.ladder.errors).catch((e) => [String(e)]));

/** Waits until pipelines are compiled and frames complete on the GPU; throws on the first error. */
async function warm(run, frames = WARMUP_FRAMES) {
  const deadline = Date.now() + START_TIMEOUT_MS;
  for (;;) {
    const errors = await errorsOf(run);
    if (errors.length) throw new Error('startup failed: ' + errors[0]);
    if (await run.page.evaluate(() => window.ladder.done.length) >= frames) return;
    if (Date.now() > deadline) throw new Error('timed out waiting for frames');
    await run.page.waitForTimeout(100);
  }
}

async function measure(base, scene) {
  const { api } = scene;
  const browser = await launch();
  const load1 = os.loadavg()[0];
  try {
    const run = await open(browser, base, scene);
    try {
      await warm(run);
      await run.page.waitForTimeout(WARMUP_MS);
      const { times, cpu, info } = await run.page.evaluate(async ([ms, frames, max]) => {
        const L = window.ladder;
        const from = L.done.length;
        const cpuFrom = L.cpu.length;
        const start = performance.now();
        do await new Promise((r) => setTimeout(r, 50));
        while (performance.now() - start < ms || (L.done.length - from < frames && performance.now() - start < max));
        return {
          times: L.done.slice(from).map((d) => d[1]),
          cpu: L.cpu.slice(cpuFrom),
          info: { adapter: L.adapter, api: L.api },
        };
      }, [WINDOW_MS, WINDOW_FRAMES, WINDOW_MAX_MS]);
      const errors = await errorsOf(run);
      if (info.api !== api) errors.push(`expected ${api}, got ${info.api}`);
      const gaps = times.slice(1).map((t, i) => t - times[i]);
      const frameMs = gaps.length ? (times.at(-1) - times[0]) / gaps.length : Infinity;
      return { frameMs, p50: A.median(gaps), p95: gaps.length ? A.quantile(gaps, 0.95) : Infinity,
        cpuMs: A.median(cpu), frames: gaps.length, load1, crashed: errors.length > 0, errors, adapter: info.adapter };
    } catch (e) {
      return { frameMs: Infinity, p95: Infinity, cpuMs: Infinity, frames: 0, load1, crashed: true, errors: [String(e), ...await errorsOf(run)] };
    }
  } finally {
    await browser.close();
  }
}

async function capture(base, scene, save) {
  const { api } = scene;
  const browser = await launch();
  try {
    const run = await open(browser, base, { freeze: 60, stats: 1, ...scene });
    await warm(run, 10);
    const info = await run.page.evaluate(() => {
      const { api, adapter, drawsPerFrame } = window.ladder;
      return { api, adapter, draws: drawsPerFrame };
    });
    const image = await Promise.race([
      run.page.evaluate(() => window.__ladderCapture()),
      new Promise((_, reject) => setTimeout(reject, START_TIMEOUT_MS, new Error('capture timed out')).unref()),
    ]);
    const errors = await errorsOf(run);
    if (info.api !== api) errors.push(`expected ${api}, got ${info.api}`);
    if (save) fs.writeFileSync(save, Buffer.from(image.png, 'base64'));
    return { ...info, errors, data: new Uint8Array(Buffer.from(image.rgba, 'base64')) };
  } finally {
    await browser.close();
  }
}

async function parity(base, scenes, outDir) {
  const rows = [];
  for (const scene of scenes) {
    const shots = {};
    for (const api of APIS) {
      shots[api] = await capture(base, { api, ...scene }, path.join(outDir, `c${scene.cubes}-l${scene.lights}-${api}.png`));
    }
    const diff = A.comparePixels(shots.webgl2.data, shots.webgpu.data);
    const errors = APIS.flatMap((api) => shots[api].errors);
    const drawn = APIS.every((api) => !A.isBlank(shots[api].data));
    const row = { ...scene, ...diff, drawn, parity: drawn && !errors.length && A.isParity(diff),
      draws: { webgl2: shots.webgl2.draws, webgpu: shots.webgpu.draws }, errors };
    rows.push(row);
    console.log(JSON.stringify(row));
  }
  // Controls, per backend: it must reproduce itself, and a moved pose or a missing eighth of the
  // lights must be caught.
  const controls = { ok: true };
  const scene = { cubes: 400, lights: 64 };
  for (const api of APIS) {
    const shot = async (change) => (await capture(base, { api, ...scene, ...change })).data;
    const reference = await shot({});
    const c = {
      repeat: A.comparePixels(reference, await shot({})),
      moved: A.comparePixels(reference, await shot({ freeze: 90 })),
      fewerLights: A.comparePixels(reference, await shot({ lights: 56 })),
    };
    controls[api] = c;
    controls.ok &&= A.isParity(c.repeat) && !A.isParity(c.moved) && !A.isParity(c.fewerLights);
  }
  console.log(JSON.stringify({ controls }));
  return { rows, controls };
}

/** Whether each variant draws what full WebGPU draws; that path has no light cap. */
async function rungParity(base, scene, names) {
  const reference = await capture(base, { ...scene, ...VARIANTS.webgpu });
  const result = { webgpu: !A.isBlank(reference.data) && !reference.errors.length };
  for (const name of names) {
    if (name === 'webgpu') continue;
    const shot = await capture(base, { ...scene, ...VARIANTS[name] });
    result[name] = !shot.errors.length && A.isParity(A.comparePixels(shot.data, reference.data));
  }
  return result;
}

async function ladder(base, { first, metric, budgets, inflight, scene }) {
  const names = Object.keys(VARIANTS);
  const rungs = Object.fromEntries(names.map((name) => [name, []]));
  const live = new Set(names);
  const stop = Math.max(...budgets);
  let load = first;
  for (let r = 0; r < MAX_RUNGS && live.size; r++, load = Math.ceil(load * STEP)) {
    const parityOf = await rungParity(base, scene(load), [...live]);
    const repeats = Object.fromEntries(names.map((name) => [name, []]));
    for (let k = 0; k < REPEATS; k++) {
      // Interleave, rotating who goes first, so that drift hits all variants alike.
      const order = names.map((_, i) => names[(i + r + k) % names.length]);
      for (const name of order) {
        if (live.has(name)) repeats[name].push(await measure(base, { ...scene(load), inflight, ...VARIANTS[name] }));
      }
    }
    for (const name of [...live]) {
      const rung = { load, parity: parityOf[name], repeats: repeats[name] };
      rungs[name].push(rung);
      const reason = A.failure(rung, stop, metric);
      if (reason) live.delete(name);
      const list = (key) => rung.repeats.map((x) => +x[key].toFixed(1));
      console.log(JSON.stringify({ load, name, failed: reason, frameMs: list('frameMs'), p95: list('p95'), cpuMs: list('cpuMs'),
        parity: rung.parity, load1: list('load1'), errors: rung.repeats.flatMap((x) => x.errors).slice(0, 2) }));
    }
  }
  const sustained = budgets.map((budget) => {
    const at = Object.fromEntries(names.map((name) => [name, A.sustained(rungs[name], budget, metric)]));
    const ratio = (name) => at[name].load / at.webgl2.load;
    return { budget, metric, ...at, ratio: { webgpu: ratio('webgpu'), 'webgpu-cpuclusters': ratio('webgpu-cpuclusters') } };
  });
  for (const row of sustained) console.log(JSON.stringify(row));
  const all = names.flatMap((name) => rungs[name].flatMap((x) => x.repeats));
  return { sustained, rungs, crashes: all.filter((x) => x.crashed).length,
    adapters: [...new Set(all.map((x) => x.adapter).filter(Boolean))] };
}

async function main() {
  const [mode, flag, value] = process.argv.slice(2);
  if (mode !== 'parity' && !Object.hasOwn(LADDERS, mode ?? '')) throw new Error('usage: run.cjs parity|cubes|lights|cpu [--out FILE]');
  const outDir = path.join(ROOT, 'results');
  fs.mkdirSync(outDir, { recursive: true });
  const server = await serve();
  const base = `http://127.0.0.1:${server.address().port}`;
  const report = { mode, bevy: execFileSync('git', ['-C', path.join(ROOT, '../bevy'), 'rev-parse', 'HEAD'], { encoding: 'utf8' }).trim(),
    node: process.version, cpus: os.cpus().length, started: new Date().toISOString() };
  try {
    Object.assign(report, mode === 'parity'
      ? await parity(base, [
        { cubes: 400, lights: 0 }, { cubes: 4000, lights: 0 },
        ...[32, 128, 204, 205, 256].map((lights) => ({ cubes: 400, lights })),
      ], outDir)
      : await ladder(base, LADDERS[mode]));
  } finally {
    server.close();
  }
  fs.writeFileSync(flag === '--out' ? value : path.join(outDir, `${mode}.json`), JSON.stringify(report, null, 1));
}

main().catch((e) => { console.error(e); process.exitCode = 1; });

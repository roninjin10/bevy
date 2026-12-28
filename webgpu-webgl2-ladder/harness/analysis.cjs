'use strict';
// Pure decision logic, kept apart from the browser driver so it can be tested offline.

/** p95 may exceed the median budget by this factor. */
const P95_FACTOR = 1.5;

const quantile = (values, q) => {
  if (!values.length) return NaN;
  const s = [...values].sort((a, b) => a - b);
  const p = (s.length - 1) * q;
  const lo = Math.floor(p);
  return s[lo] + (s[Math.min(lo + 1, s.length - 1)] - s[lo]) * (p - lo);
};
const median = (values) => quantile(values, 0.5);

/** Pixel comparison of two same-sized RGBA buffers. */
function comparePixels(a, b) {
  if (a.length !== b.length || !a.length) throw new Error('image sizes differ');
  let sum = 0, off = 0, max = 0;
  const pixels = a.length / 4;
  for (let i = 0; i < a.length; i += 4) {
    let worst = 0;
    for (let c = 0; c < 3; c++) {
      const d = Math.abs(a[i + c] - b[i + c]);
      sum += d;
      if (d > worst) worst = d;
    }
    if (worst > 16) off++;
    if (worst > max) max = worst;
  }
  return { mae: sum / (pixels * 3), offPct: (100 * off) / pixels, max };
}

/** True if every pixel has the same colour, i.e. nothing was drawn. */
const isBlank = (a) => {
  for (let i = 4; i < a.length; i++) if (a[i] !== a[i % 4]) return false;
  return true;
};

/** Parity: mean error at most 1/255 and at most 1% of pixels off by more than 16/255. */
const isParity = (d) => d.mae <= 1 && d.offPct <= 1;

/**
 * Why a rung fails at `budget` ms, or null if it holds. A rung is a set of repeats plus the visual
 * check; `metric` picks the timing judged (`frameMs` or `cpuMs`).
 */
function failure({ repeats, parity }, budget, metric = 'frameMs') {
  if (!repeats.length || repeats.some((r) => r.crashed)) return 'crash';
  if (parity === false) return 'parity';
  if (!(median(repeats.map((r) => r[metric])) <= budget)) return 'budget';
  if (metric === 'frameMs' && !(median(repeats.map((r) => r.p95)) <= budget * P95_FACTOR)) return 'p95';
  return null;
}

/**
 * Highest sustained load before the first failing rung. `exhausted` means the ladder ended
 * without a failure, so `load` is only a lower bound.
 */
function sustained(rungs, budget, metric) {
  let load = 0;
  for (const rung of [...rungs].sort((a, b) => a.load - b.load)) {
    const reason = failure(rung, budget, metric);
    if (reason) return { load, failedAt: rung.load, reason, exhausted: false };
    load = rung.load;
  }
  return { load, failedAt: null, reason: null, exhausted: true };
}

/** `ratios`: WebGPU / WebGL 2 sustained load per axis. */
function decide({ ratios, crashes, parity }) {
  if (!parity) return 'DEFER';
  const values = Object.values(ratios);
  if (!values.length || values.some((r) => !Number.isFinite(r))) return 'DEFER';
  if (values.every((r) => r < 1.2)) return 'KILL';
  if (!crashes && values.some((r) => r >= 1.5) && values.every((r) => r >= 1)) return 'GO';
  return 'DEFER';
}

module.exports = { P95_FACTOR, quantile, median, comparePixels, isBlank, isParity, failure, sustained, decide };

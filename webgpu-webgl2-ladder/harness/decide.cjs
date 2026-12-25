'use strict';
// Usage: node decide.cjs RESULTS_DIR [BUDGET_MS]   Applies the go/kill rule to saved ladder results.
const fs = require('node:fs');
const path = require('node:path');
const A = require('./analysis.cjs');

const [dir, budget = '100'] = process.argv.slice(2);
const read = (name) => JSON.parse(fs.readFileSync(path.join(dir, `${name}.json`), 'utf8'));
const parity = read('parity');
const axes = { cubes: read('cubes'), lights: read('lights') };
const at = (report) => report.sustained.reduce((best, row) =>
  Math.abs(row.budget - budget) < Math.abs(best.budget - budget) ? row : best);
const comparable = parity.controls.ok && parity.rows.filter((r) => r.lights <= 204).every((r) => r.parity);

for (const variant of ['webgpu', 'webgpu-cpuclusters']) {
  const ratios = Object.fromEntries(Object.entries(axes).map(([axis, report]) => [axis, at(report).ratio[variant]]));
  const crashes = Object.values(axes).flatMap((r) => r.rungs[variant].flatMap((x) => x.repeats)).filter((x) => x.crashed).length;
  console.log(JSON.stringify({ variant, budgetMs: at(axes.cubes).budget, ratios, crashes, comparable,
    decision: A.decide({ ratios, crashes, parity: comparable }) }));
}

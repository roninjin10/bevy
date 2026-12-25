'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const a = require('./analysis.cjs');

const ok = { frameMs: 20, p95: 30, cpuMs: 5, crashed: false };
const slow = { frameMs: 40, p95: 45, cpuMs: 5, crashed: false };
const rung = (load, ...repeats) => ({ load, repeats, parity: true });
const BUDGET = 1000 / 30;

test('quantile interpolates', () => {
  assert.equal(a.median([4, 1, 3, 2]), 2.5);
  assert.equal(a.quantile([0, 10], 0.95), 9.5);
  assert.ok(Number.isNaN(a.median([])));
});

test('parity accepts rounding noise and rejects missing content', () => {
  const base = new Uint8Array(400).fill(100);
  assert.ok(a.isParity(a.comparePixels(base, base.map((v) => v + 1))));
  const hole = base.slice();
  hole.fill(0, 0, 8); // 2 of 100 pixels
  assert.ok(!a.isParity(a.comparePixels(base, hole)));
  assert.throws(() => a.comparePixels(base, base.slice(4)));
});

test('blank captures are recognised', () => {
  const blank = new Uint8Array(64).map((_, i) => (i % 4 === 3 ? 255 : 7));
  assert.ok(a.isBlank(blank));
  blank[40] = 9;
  assert.ok(!a.isBlank(blank));
});

test('a rung uses the median repeat but any crash fails it', () => {
  const why = (...repeats) => a.failure(rung(1, ...repeats), BUDGET);
  assert.equal(why(ok, ok, slow), null);
  assert.equal(why(ok, slow, slow), 'budget');
  assert.equal(why(ok, ok, { ...ok, crashed: true }), 'crash');
  assert.equal(why({ ...ok, p95: 80 }), 'p95');
  assert.equal(why({ ...ok, frameMs: NaN }), 'budget');
  assert.equal(why(), 'crash');
});

test('a fast rung that looks wrong does not count', () => {
  assert.equal(a.failure({ ...rung(256, ok), parity: false }, BUDGET), 'parity');
});

test('the main-thread metric ignores GPU time', () => {
  assert.equal(a.failure(rung(1, slow), BUDGET, 'cpuMs'), null);
  assert.equal(a.failure(rung(1, slow), 4, 'cpuMs'), 'budget');
});

test('sustained stops at the first failure and flags an exhausted ladder', () => {
  assert.deepEqual(a.sustained([rung(3, ok), rung(1, ok), rung(2, slow)], BUDGET),
    { load: 1, failedAt: 2, reason: 'budget', exhausted: false });
  assert.deepEqual(a.sustained([rung(1, ok)], BUDGET),
    { load: 1, failedAt: null, reason: null, exhausted: true });
});

test('decision thresholds match the assignment', () => {
  const d = (x, y, extra) => a.decide({ ratios: { x, y }, crashes: 0, parity: true, ...extra });
  assert.equal(d(1.5, 1), 'GO');
  assert.equal(d(1.5, 0.99), 'DEFER');
  assert.equal(d(1.5, 1, { crashes: 1 }), 'DEFER');
  assert.equal(d(1.19, 0.5), 'KILL');
  assert.equal(d(1.2, 0.5), 'DEFER');
  assert.equal(d(2, 2, { parity: false }), 'DEFER');
  assert.equal(d(NaN, 1), 'DEFER');
});

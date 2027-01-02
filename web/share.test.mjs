// node web/share.test.mjs: what's remembered of the picture's size, without a browser.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { pacer } from './pacer.js';
import { keepShare, lastShare } from './share.js';

const there = new Map();
globalThis.localStorage = { getItem: key => there.get(key) ?? null, setItem: (key, value) => there.set(key, value) };
const HOUR = 3600 * 1000;

test('it is remembered for a day, for one setting and window only', () => {
  assert.equal(lastShare('normal 100 50', '', 0), 1);
  keepShare('normal 100 50', 0.8, '', 0);
  assert.equal(lastShare('normal 100 50', '', 23 * HOUR), 0.8);
  assert.equal(lastShare('normal 100 50', '', 25 * HOUR), 1);
  assert.equal(lastShare('high 100 50', '', HOUR), 1);
  assert.equal(lastShare('normal 100 50', '?smooth=60', HOUR), 1);
});

test('nonsense counts as nothing', () => {
  for (const text of ['{', 'null', '{"at":0,"where":"a","share":7}', '{"at":0,"where":"a","share":"x"}']) {
    there.set('long-detour share', text);
    assert.equal(lastShare('a', '', 1), 1);
  }
});

test('beginning small, it stays so on a computer that keeps up with it, also standing still', () => {
  const next = pacer({ begin: 0.8 });
  for (let i = 0; i < 3000; i++) assert.equal(next(16.7, true), 0.8);
  for (let i = 0; i < 300; i++) next(25);
  assert.ok(next(25) < 0.8);
});

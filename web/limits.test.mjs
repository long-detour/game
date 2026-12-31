// The storm as it was on the evening of 31 December 2026, counted by speed.mjs, against what it
// became: 35 to 42 frames a second on a real card, then 53 to 60. node web/limits.test.mjs
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { MEASURES, tooMuch } from './limits.mjs';

const limits = JSON.parse(await readFile(new URL('speed.json', import.meta.url), 'utf8'));
const good = { draws: 239, triangles: 372_013, bytes: 229_620, buffers: 5.78, solid: 5.1, blended: 2.55 };
const spray = { ...good, blended: 9.65 };
const splashes = { ...good, bytes: 277_000, buffers: 6.78 };
const judge = (counted, more = {}) =>
  tooMuch({ place: 'storm', counted, main: good, limits, mainLimits: limits, ...more });

assert.deepEqual(Object.keys(limits), Object.keys(MEASURES));
assert.deepEqual(judge(good), []);
assert.equal(judge(spray).length, 1);
assert.match(judge(spray)[0], /blended/);
assert.equal(judge(splashes).length, 2);
// Without main, the limits still hold.
assert.equal(judge(spray, { main: undefined }).length, 1);
// A little more is fine; a lot more isn't, even under the limit, unless the limit was raised for it.
assert.deepEqual(judge({ ...good, triangles: 400_000 }), []);
const many = { ...good, triangles: 450_000 };
assert.equal(judge(many).length, 1);
assert.deepEqual(judge(many, { limits: { ...limits, triangles: 510_000 } }), []);
console.log('limits: all good');

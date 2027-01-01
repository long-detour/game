// The storm as speed.mjs counts it, and with the spray and the splashes it once had: 35 to 42 frames
// a second on a real card with them, 53 to 60 without. What the two added was counted before the game
// moved to WebGPU. node web/limits.test.mjs
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { MEASURES, tooMuch } from './limits.mjs';
import { scenes } from './scenes.js';

// Those of that day: today's can be tightened without this being wrong.
const limits = { draws: 350, triangles: 500_000, bytes: 750_000, buffers: 10, anew: 16, solid: 8.5, blended: 3.5, download: 15 };
const todays = JSON.parse(await readFile(new URL('speed.json', import.meta.url), 'utf8'));
const good = { draws: 232, triangles: 364_426, bytes: 595_681, buffers: 7.08, solid: 5.06, blended: 2.35 };
const spray = { ...good, blended: 2.35 + 7.1 };
const crumbs = { ...good, anew: 17 };
const splashes = { ...good, bytes: 595_681 + 47_000, buffers: 7.08 + 1 };
const judge = (counted, more = {}) =>
  tooMuch({ place: 'storm', counted, main: good, limits, mainLimits: limits, ...more });

const { at = {}, ...everywhere } = todays;
assert.deepEqual(Object.keys(everywhere), Object.keys(MEASURES));
// A limit for one place has to be for a place there is, or it holds nothing.
for (const place of Object.keys(at)) assert.ok(scenes(1).some(({ name }) => name === place), place);
assert.deepEqual(judge(good), []);
assert.equal(judge(spray).length, 1);
assert.match(judge(spray)[0], /blended/);
assert.equal(judge(splashes).length, 1);
assert.match(judge(crumbs)[0], /any size/);
// Without main, the limits still hold.
assert.equal(judge(spray, { main: undefined }).length, 1);
// A little more is fine; a lot more isn't, even under the limit, unless the limit was raised for it.
assert.deepEqual(judge({ ...good, triangles: 400_000 }), []);
const many = { ...good, triangles: 480_000 };
assert.equal(judge(many).length, 1);
assert.deepEqual(judge(many, { limits: { ...limits, triangles: 520_000 } }), []);
// One place may have a limit of its own, and the others keep theirs.
const crash = { ...good, triangles: 530_000 };
const own = { limits: { ...limits, at: { crash: { triangles: 550_000 } } } };
assert.equal(judge(crash, own).length, 1);
assert.deepEqual(judge(crash, { ...own, place: 'crash' }), []);
assert.equal(judge({ ...crash, triangles: 560_000 }, { ...own, place: 'crash' }).length, 1);
console.log('limits: all good');

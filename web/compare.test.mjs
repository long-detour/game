// node web/compare.test.mjs
import assert from 'node:assert/strict';
import { compare } from './compare.js';

const bench = storm => ({ scenes: { storm: { card: 9, own: 5, longest: 33, late: 4, memory: 300, ...storm } } });
assert.deepEqual(compare(bench(), bench({ card: 10, late: 12, longest: 40 })).worse, []);
// Still 60 frames a second, and yet much slower.
assert.deepEqual(compare(bench(), bench({ card: 14 })).worse, ['storm: graphics card, ms went from 9 to 14.']);
assert.equal(compare(bench(), bench({ own: 12, late: 90 })).worse.length, 2);
// Some cards don't tell their time.
assert.deepEqual(compare(bench({ card: undefined }), bench()).worse, []);
console.log('compare: all good');

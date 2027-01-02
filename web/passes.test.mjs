import assert from 'node:assert/strict';
import { table } from './passes.mjs';

const round = (name, whole, steps) => ({ name, whole, steps });
const text = table([
  round('now', 9, { picture: 1, woods: 4 }), round('less', 7, { woods: 3 }),
  round('now', 30, { picture: 9, woods: 5 }), round('now', 10, { picture: 2, woods: 4.5 }),
]);
const rows = text.split('\n').map(line => line.split(/\s{2,}/));
assert.deepEqual(rows[0], ['ms, the middle', 'now', 'less']);
// One slow round of a busy computer doesn't count.
assert.deepEqual(rows[1], ['a whole frame, without a limit', '10.00', '7.00']);
// The dearest step is first, and one that isn't there says so.
assert.deepEqual(rows[3], ['woods', '4.50', '3.00']);
assert.deepEqual(rows[4], ['picture', '2.00', '-']);

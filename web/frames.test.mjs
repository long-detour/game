// node web/frames.test.mjs
import assert from 'node:assert/strict';
import { parts, report, sum, uneven, worst } from './frames.js';

const drive = (count, change = () => ({})) => {
  let at = 0;
  return Array.from({ length: count }, (_, i) => {
    const frame = { gap: 1000 / 60, own: 5, where: i / 3, shaders: 0, buffers: 0, textures: 0, memory: 100, ...change(i) };
    at += frame.gap / 1000;
    return { at, ...frame };
  });
};

const smooth = sum(drive(3600));
assert.ok(Math.abs(smooth.average - 60) < 0.01 && Math.abs(smooth.slowest - 60) < 0.01);
assert.deepEqual([smooth.late, smooth.stutters], [0, 0]);

// One long stutter hardly moves the average; it must show everywhere else.
const hitch = drive(3600, i => (i === 2000 ? { gap: 200, own: 150, shaders: 2 } : {}));
assert.ok(sum(hitch).average > 59);
assert.ok(sum(hitch).slowest < 50);
assert.equal(sum(hitch).stutters, 1);
assert.equal(worst(hitch).length, 1);
assert.match(report(hitch, ''), /\| 200 \| 33\.\d \| 667 \| 150\.0 ms our own code, so mostly our own code; 2 shaders made \|/);

// On time, and still not even: every other step is 4 ms too long.
const [even] = uneven(drive(600));
const [trembling] = uneven(drive(600, i => ({ where: i / 3 + (i % 2) * 0.08 })));
assert.ok(even < 0.01 && Math.abs(trembling - 16) < 0.01);
// Without the screen's limit no frame is on time, and then it says so.
assert.match(report(drive(600, () => ({ gap: 7 })), ''), /this can't say/);

// A drive that slowly gets worse.
const tired = parts(drive(18000, i => ({ gap: 16 + i / 1500, memory: 100 + i / 100 })));
assert.equal(tired.length, 10);
assert.ok(tired[0].average > tired[9].average + 15 && tired[9].memory > 250);
assert.equal(tired.reduce((all, part) => all + part.frames, 0), 18000);
assert.match(report([], ''), /hidden/);
console.log('frames: all good');

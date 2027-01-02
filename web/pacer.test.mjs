// Tries the pacer on made-up laptops: `node web/pacer.test.mjs`. A frame takes a fixed part and a
// part that grows with the pixels, and is shown at the screen's next beat.
import { pacer, LEAST } from './pacer.js';
import assert from 'node:assert';

let seed = 1;
const random = () => (seed = seed * 16807 % 2147483647) / 2147483647;

function play({ fixed, pixels, beat = 16.7, seconds = 120, busy = () => 0, still = () => false, lower = false }) {
  const next = pacer({ lower });
  let share = 1;
  let changes = 0;
  let settled = 0;
  const late = [];
  let given;
  for (let time = 0; time < seconds * 1000;) {
    const work = (fixed + pixels * share * share) * (0.85 + 0.3 * random()) + busy(time / 1000);
    const gap = Math.max(1, Math.ceil(work / beat)) * beat;
    time += gap;
    const now = next(gap, still(time / 1000));
    if (next.tooMuch && given === undefined) given = time / 1000;
    if (now !== share) {
      changes++;
      settled = time / 1000;
    }
    share = now;
    if (time > (seconds - 20) * 1000) late.push(gap);
  }
  const fps = 1000 / (late.reduce((a, b) => a + b) / late.length);
  return { share, changes, settled, fps, given };
}

const laptops = {
  'M5, as measured': [{ fixed: 5.5, pixels: 7.3 }, r => r.share === 1 && r.changes === 0],
  'a little too slow': [{ fixed: 9, pixels: 10 }, r => r.share >= 0.7 && r.fps > 54],
  'half as fast': [{ fixed: 9, pixels: 17 }, r => r.fps > 54 && r.changes <= 3],
  'far too slow': [{ fixed: 14, pixels: 30 }, r => r.share === LEAST && r.fps > 28],
  'the processor is slow': [{ fixed: 24, pixels: 2 }, r => r.share === 1],
  'a 50 Hz screen': [{ fixed: 5, pixels: 6, beat: 20 }, r => r.share === 1],
  'a battery saver at 30': [{ fixed: 5, pixels: 6, beat: 33.3 }, r => r.share === 1],
  'a 144 Hz screen': [{ fixed: 5, pixels: 6, beat: 6.94 }, r => r.share === 1 && r.changes === 0],
  'busy for ten seconds': [
    { fixed: 5, pixels: 7, busy: t => t > 20 && t < 30 ? 12 : 0, still: t => t > 60 && t < 70 },
    r => r.share === 1 && r.changes === 2],
  'busy for ten seconds, and never stopping': [
    { fixed: 5, pixels: 7, busy: t => t > 20 && t < 30 ? 12 : 0 }, r => r.share >= 0.7 && r.changes === 1],
  'busy for three seconds': [
    { fixed: 5, pixels: 7, busy: t => t > 20 && t < 23 ? 12 : 0 }, r => r.changes === 0],
  // Those who can be given the lower setting get it soon, and nobody else does.
  'hopeless, and may go lower': [{ fixed: 30, pixels: 60, lower: true }, r => r.given < 6],
  'very hopeless, and may go lower': [{ fixed: 130, pixels: 200, lower: true }, r => r.given < 8],
  'a battery saver at 30, and may go lower': [
    { fixed: 5, pixels: 6, beat: 33.3, lower: true }, r => r.given === undefined && r.share === 1],
  'stuck for three seconds, and may go lower': [
    { fixed: 5, pixels: 7, lower: true, busy: t => t > 20 && t < 23 ? 80 : 0 }, r => r.given === undefined],
  'too slow, with a stop': [
    { fixed: 9, pixels: 10, still: t => t > 60 && t < 70 }, r => r.fps > 54 && r.changes <= 4],
};
let failed = 0;
for (const [name, [laptop, right]] of Object.entries(laptops)) {
  const r = play(laptop);
  const ok = right(r);
  failed += !ok;
  console.log(`${ok ? 'ok  ' : 'BAD '} ${name}: draws ${(r.share * 100).toFixed(0)}% of the width, `
    + `${r.fps.toFixed(0)} frames a second, ${r.changes} changes, the last after ${r.settled.toFixed(0)} s`);
}
assert.equal(failed, 0);

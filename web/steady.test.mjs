// node web/steady.test.mjs: when the loading page may go, with a clock of its own.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { steady } from './steady.js';

/** Frames after the given pauses, then one every 16 ms. The card takes `card(now)` ms for what it has. */
async function takes(pauses, card = () => 5, hold = () => {}) {
  let now = 0;
  const turns = [];
  let over = null;
  const waiting = [];
  const finished = () => new Promise(done => waiting.push({ at: now + card(now), done }));
  steady(finished, call => { turns.push(call); }, () => now, hold).then(took => { over = took; });
  for (let i = 0; over === null && i < 2000; i++) {
    const end = now + (pauses[i] ?? 16);
    for (const one of waiting.splice(0)) {
      if (one.at > end) waiting.push(one);
      else { now = Math.max(now, one.at); one.done(); await null; await null; await null; }
    }
    now = end;
    for (const call of turns.splice(0)) call();
    await new Promise(done => setImmediate(done));
  }
  return over;
}

test('half a second is enough where nothing stops', async () => {
  const took = await takes([]);
  assert.ok(took >= 500 && took < 550, `${took}`);
});

test('two stops in a row are waited for', async () => {
  const took = await takes([16, 16, 1800, 16, 16, 500]);
  assert.ok(took >= 1800 + 500 + 500 && took < 2950, `${took}`);
});

test('a card that is still busy counts, though the frames come on time', async () => {
  const took = await takes([], now => (now < 100 ? 1500 : 5));
  assert.ok(took >= 2000 && took < 2100, `${took}`);
});

test('a slow computer with even frames needs hardly longer, and nobody waits for ever', async () => {
  assert.ok(await takes(Array(200).fill(100), () => 300) < 1000);
  const never = await takes(Array(200).fill(400));
  assert.ok(never >= 8000 && never < 8500, `${never}`);
});

test('the game gives the card nothing more until that is done with its first picture', async () => {
  const held = [];
  const took = await takes([], now => (now < 100 ? 3000 : 5), on => held.push(on));
  assert.deepEqual(held, [true, false]);
  assert.ok(took >= 3500 && took < 3600, `${took}`);
});

test('a card that never answers holds the game for eight seconds and no longer', async () => {
  const held = [];
  const took = await takes([], () => Infinity, on => held.push(on));
  assert.deepEqual(held, [true, false]);
  assert.ok(took >= 8000 && took < 8100, `${took}`);
});

// node web/steady.test.mjs: when the loading page may go, with a clock of its own.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { steady } from './steady.js';

/** Frames after the given pauses, then one every 16 ms. The card takes `card(now)` ms for what it has. */
async function takes(pauses, card = () => 5) {
  let now = 0;
  let turn = null;
  let over = null;
  const waiting = [];
  const finished = () => new Promise(done => waiting.push({ at: now + card(now), done }));
  steady(finished, call => { turn = call; }, () => now).then(took => { over = took; });
  for (let i = 0; over === null && i < 2000; i++) {
    const end = now + (pauses[i] ?? 16);
    for (const one of waiting.splice(0)) {
      if (one.at > end) waiting.push(one);
      else { now = Math.max(now, one.at); one.done(); await null; await null; await null; }
    }
    now = end;
    const call = turn;
    turn = null;
    call?.();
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

test('a slow computer with even frames needs no longer, and nobody waits for ever', async () => {
  assert.ok(await takes(Array(200).fill(100), () => 300) < 650);
  const never = await takes(Array(200).fill(400));
  assert.ok(never >= 5000 && never < 5500, `${never}`);
});

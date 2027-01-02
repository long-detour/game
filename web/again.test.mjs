// A connection that breaks off, played by a stand-in. node web/again.test.mjs
import assert from 'node:assert/strict';
import { Lost, gaveUp, whole } from './again.js';

const FILE = Uint8Array.from({ length: 1000 }, (_, i) => i % 251);
// Long enough that a busy computer doesn't pass for a silent line.
const quick = { waits: [1, 1, 1], patience: 400 };

/** Each try gives so many bytes in pieces of `piece`, then breaks off; `null` is no answer at all. */
function network(tries, piece = 70) {
  const asked = [];
  const get = async signal => {
    const bytes = tries[asked.length];
    asked.push(signal);
    if (bytes === null) throw new TypeError('Failed to fetch');
    if (bytes === 'silent') return new Promise(() => {});
    if (bytes === 'gone') return new Response('', { status: 404 });
    if (bytes === 'busy') return new Response('', { status: 503 });
    let at = 0;
    return new Response(new ReadableStream({
      pull(controller) {
        // Some connections say that they broke off, and some just end.
        if (at >= bytes) return bytes >= FILE.length || bytes % 100 > 0 ? controller.close() : controller.error(new TypeError('network error'));
        controller.enqueue(FILE.slice(at, at = Math.min(at + piece, bytes)));
      },
    }));
  };
  return { asked, get };
}

async function load(tries, piece) {
  const { asked, get } = network(tries, piece);
  let heard = 0;
  const got = new Uint8Array(await new Response(whole('a file', FILE.length, get, n => { heard += n; }, quick)).arrayBuffer());
  return { got, heard, asked: asked.length };
}

// Broken off before the answer, in the middle, twice in the middle, by silence, by a busy server:
// every byte comes once, in its place, and is counted once.
for (const [tries, asked] of [
  [[1000], 1], [[null, 1000], 2], [[420, 1000], 2], [[300, 710, 1000], 3], [[500, 200, 1000], 3], [[555, 1000], 2],
  [['silent', 1000], 2], [['busy', null, 1000], 3],
]) {
  for (const piece of [70, 333]) {
    const all = await load(tries, piece);
    assert.deepEqual(all.got, FILE);
    assert.equal(all.heard, 1000);
    assert.equal(all.asked, asked);
  }
}

// As long as something new comes it goes on, however often that is.
assert.equal((await load([100, 200, 300, 400, 500, 600, 1000])).asked, 7);
// But not for ever without.
assert.equal(gaveUp(), false);
await assert.rejects(load([400, null, null, null, 1000]), Lost);
await assert.rejects(load([null, null, null, null, 1000]), /a file: Failed to fetch/);
// A slow line that never breaks: forty files wait for their turn, longer than anyone's patience.
let line = Promise.resolve();
const slow = async () => new Response(new ReadableStream({
  async pull(controller) {
    const mine = line.then(() => new Promise(done => setTimeout(done, 15)));
    line = mine;
    await mine;
    controller.enqueue(FILE);
    controller.close();
  },
}));
const many = Array.from({ length: 40 }, () => whole('a file', FILE.length, slow, () => {}, { waits: [], patience: 400 }));
for (const one of await Promise.all(many.map(stream => new Response(stream).arrayBuffer()))) assert.equal(one.byteLength, 1000);

// Only the first try may take what's in the store.
const tries = [];
await new Response(whole('a file', FILE.length, async (_, again) => {
  tries.push(again);
  return new Response(FILE.slice(0, tries.length > 1 ? 1000 : 555));
}, () => {}, quick)).arrayBuffer();
assert.deepEqual(tries, [false, true]);

// A file that's gone isn't asked for twice.
await assert.rejects(load(['gone', 1000]), /a file: 404/);
assert.equal(gaveUp(), true);
console.log('again: all good');

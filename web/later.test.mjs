// node web/later.test.mjs: pictures that are unpacked only when the game asks, without a browser.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { later } from './later.js';

const soon = () => new Promise(done => setImmediate(done));
/** Helpers that answer when told to, and how often some were made. */
function team() {
  const made = [];
  const make = () => {
    const one = { waiting: [], ended: false, end() { this.ended = true; }, unpack: () => new Promise(done => one.waiting.push(done)) };
    made.push(one);
    return one;
  };
  return { made, make };
}

test('nothing is unpacked before it is asked for, and then once', async () => {
  const { made, make } = team();
  const { ready, take } = later(name => `file of ${name}`, make);
  assert.equal(made.length, 0);
  assert.equal(take('a'), undefined);
  assert.equal(ready('a'), false);
  assert.equal(ready('a'), false);
  assert.equal(take('a'), undefined);
  assert.equal(made[0].waiting.length, 1);
  made[0].waiting[0]('a unpacked');
  await soon();
  assert.ok(ready('a'));
  assert.equal(take('a'), 'a unpacked');
  assert.equal(take('a'), undefined);
});

test('they rest when all is done, and new ones come for the next', async () => {
  const { made, make } = team();
  const { ready } = later(name => name, make);
  ready('a');
  ready('b');
  assert.equal(made.length, 1);
  made[0].waiting[0]('A');
  await soon();
  assert.ok(!made[0].ended);
  made[0].waiting[1]('B');
  await soon();
  assert.ok(made[0].ended);
  ready('c');
  assert.equal(made.length, 2);
});

test('what could not be unpacked comes as its file', async () => {
  const { made, make } = team();
  const { ready, take } = later(name => `file of ${name}`, make);
  ready('a');
  made[0].waiting[0](null);
  await soon();
  assert.ok(ready('a'));
  assert.equal(take('a'), 'file of a');
});

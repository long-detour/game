// node web/pipelines.test.mjs: which shaders compile, when, and how many at once, without a browser.
import assert from 'node:assert/strict';
import { test } from 'node:test';

/** What the graphics card was given to compile, in order. */
const given = [];
let painted = 0;
const nothing = class { setPipeline() {} draw() { painted += 1; } drawIndexed() {} drawIndirect() {} drawIndexedIndirect() {} dispatchWorkgroups() {} dispatchWorkgroupsIndirect() {} };
globalThis.GPURenderPassEncoder = class extends nothing {};
globalThis.GPUComputePassEncoder = class extends nothing {};
for (const pass of [GPURenderPassEncoder, GPUComputePassEncoder]) {
  for (const name of Object.getOwnPropertyNames(nothing.prototype)) if (name !== 'constructor') pass.prototype[name] = nothing.prototype[name];
}
const compile = function (what) { return new Promise(done => given.push({ name: what.label, done: () => done(what) })); };
globalThis.GPUDevice = class {};
GPUDevice.prototype.createRenderPipelineAsync = compile;
GPUDevice.prototype.createComputePipelineAsync = compile;
GPUDevice.prototype.createComputePipeline = what => ({ whole: what.label });
globalThis.window = globalThis;
const heard = new EventTarget();
globalThis.addEventListener = heard.addEventListener.bind(heard);
globalThis.requestAnimationFrame = turn => setTimeout(() => turn(performance.now()), 0);
globalThis.cancelAnimationFrame = clearTimeout;
const { settled } = await import('./pipelines.js');
const soon = () => new Promise(done => setTimeout(done, 5));
const device = new GPUDevice();
const pass = new GPURenderPassEncoder();
const ask = (...names) => names.map(label => device.createRenderPipeline({ label }));
const names = () => given.map(one => one.name);

test('all at once behind the loading page, then one at a time, the needed ones first', async () => {
  const first = ask('a', 'b', 'c', 'd');
  assert.deepEqual(names(), []);
  for (const one of first) pass.setPipeline(one);
  assert.deepEqual(names(), ['a', 'b', 'c', 'd']);
  for (const one of given.splice(0)) one.done();
  await settled();

  ask('later 1', 'later 2');
  assert.deepEqual(names(), ['later 1']);
  for (const one of ask('mirror 1', 'mirror 2')) pass.setPipeline(one);
  assert.equal(given.length, 1);
  for (let i = 0; i < 3; i++) {
    given[i].done();
    await soon();
  }
  assert.deepEqual(names(), ['later 1', 'mirror 1', 'mirror 2', 'later 2']);
});

test('another graphics setting has all its shaders begin at once, and then it is one at a time again', async () => {
  for (const one of given.splice(0)) one.done();
  await soon();
  for (const one of ask('waits 1', 'waits 2')) pass.setPipeline(one);
  assert.deepEqual(names(), ['waits 1']);
  heard.dispatchEvent(new Event('long-detour-quality'));
  assert.deepEqual(names(), ['waits 1', 'waits 2']);
  for (const one of ask('road', 'car', 'trees')) pass.setPipeline(one);
  assert.deepEqual(names().slice(2), ['road', 'car', 'trees']);
  // That's over after so many frames, however long they take on a busy computer.
  const end = performance.now() + 20_000;
  do {
    for (const one of given.splice(0)) one.done();
    await soon();
    for (const one of ask('mirror 1', 'mirror 2')) pass.setPipeline(one);
  } while (given.length > 1 && performance.now() < end);
  assert.deepEqual(names(), ['mirror 1']);
});

test('compute shaders wait until something uses them, and the others are made ready', async () => {
  while (given.length) {
    for (const one of given.splice(0)) one.done();
    await soon();
  }
  const [unused, used] = ['unused', 'used'].map(label => device.createComputePipeline({ label }));
  ask('rain');
  assert.deepEqual(names(), ['rain']);
  given[0].done();
  await soon();
  assert.deepEqual(names(), ['rain']);
  new GPUComputePassEncoder().setPipeline(used);
  assert.deepEqual(names(), ['rain', 'used']);
  given[1].done();
  await soon();
  assert.ok(used.ready && !unused.ready);
});

test('what sends each change only once is there at once, so none is lost', () => {
  const sparse = device.createComputePipeline({ label: 'sparse buffer update pipeline' });
  assert.deepEqual(sparse, { whole: 'sparse buffer update pipeline' });
});

test('while you drive, the graphics card meets one new shader, and the next when it is done with that', async () => {
  const work = [];
  device.queue = { onSubmittedWorkDone: () => new Promise(done => work.push(done)) };
  const three = ask('mirror 3', 'mirror 4', 'mirror 5');
  for (const one of three) pass.setPipeline(one);
  while (three.some(one => !one.ready)) {
    for (const one of given.splice(0)) one.done();
    await soon();
  }
  const frame = () => {
    painted = 0;
    for (const one of three) {
      pass.setPipeline(one);
      pass.draw(3);
    }
    return painted;
  };
  assert.equal(frame(), 1);
  await soon();
  assert.equal(frame(), 1);
  work.shift()();
  await soon();
  assert.equal(frame(), 2);
  await soon();
  work.shift()();
  await soon();
  assert.equal(frame(), 3);
});

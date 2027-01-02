// node web/pipelines.test.mjs: how many shaders compile at once, without a browser.
import assert from 'node:assert/strict';
import { test } from 'node:test';

/** What the graphics card was given to compile, in order. */
const given = [];
const nothing = class { setPipeline() {} draw() {} drawIndexed() {} drawIndirect() {} drawIndexedIndirect() {} dispatchWorkgroups() {} dispatchWorkgroupsIndirect() {} };
globalThis.GPURenderPassEncoder = class extends nothing {};
globalThis.GPUComputePassEncoder = class extends nothing {};
for (const pass of [GPURenderPassEncoder, GPUComputePassEncoder]) {
  for (const name of Object.getOwnPropertyNames(nothing.prototype)) if (name !== 'constructor') pass.prototype[name] = nothing.prototype[name];
}
const compile = function (what) { return new Promise(done => given.push({ name: what.label, done: () => done(what) })); };
globalThis.GPUDevice = class {};
GPUDevice.prototype.createRenderPipelineAsync = compile;
GPUDevice.prototype.createComputePipelineAsync = compile;
globalThis.window = globalThis;
globalThis.requestAnimationFrame = turn => setTimeout(() => turn(performance.now()), 0);
globalThis.cancelAnimationFrame = clearTimeout;
const { settled } = await import('./pipelines.js');
const soon = () => new Promise(done => setTimeout(done, 5));
const device = new GPUDevice();
const pass = new GPURenderPassEncoder();
const ask = (...names) => names.map(label => device.createRenderPipeline({ label }));
const names = () => given.map(one => one.name);

test('all at once behind the loading page, then a few at a time, the needed ones first', async () => {
  const first = ask('a', 'b', 'c', 'd');
  assert.deepEqual(names(), []);
  for (const one of first) pass.setPipeline(one);
  assert.deepEqual(names(), ['a', 'b', 'c', 'd']);
  for (const one of given.splice(0)) one.done();
  await settled();

  ask('later 1', 'later 2', 'later 3');
  assert.deepEqual(names(), ['later 1', 'later 2']);
  for (const one of ask('mirror 1', 'mirror 2', 'mirror 3')) pass.setPipeline(one);
  assert.equal(given.length, 2);
  given[0].done();
  given[1].done();
  await soon();
  assert.deepEqual(names().slice(2), ['mirror 1', 'mirror 2']);
  given[2].done();
  await soon();
  given[3].done();
  await soon();
  assert.deepEqual(names().slice(4), ['mirror 3', 'later 3']);
});

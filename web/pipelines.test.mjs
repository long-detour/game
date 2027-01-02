// node web/pipelines.test.mjs: which shaders compile, and when, without a browser.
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

test('compute shaders wait until something uses them, and the others are made ready', async () => {
  await settled();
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

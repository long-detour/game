// node web/meter.test.mjs     the arithmetic only; the rest needs a page
import assert from 'node:assert/strict';

const nothing = class { requestDevice() {} beginRenderPass() {} beginComputePass() {} };
Object.assign(globalThis, {
  GPUAdapter: nothing, GPUCommandEncoder: nothing, location: { search: '' }, window: globalThis, addEventListener() {},
});
const { colour, sum } = await import('./meter.js');

assert.deepEqual(sum([20, 20, 10], [4, undefined, 6]), { fps: 60, longest: 20, card: 5 });
// Just switched on, on a card that doesn't tell.
assert.deepEqual(sum([], [undefined]), { fps: 0, longest: 0, card: undefined });
assert.notEqual(colour(17), colour(30));
assert.notEqual(colour(30), colour(98));
console.log('meter: all good');

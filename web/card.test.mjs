// node web/card.test.mjs     the arithmetic only; the rest needs a graphics card
import assert from 'node:assert/strict';

const nothing = class { requestDevice() {} beginRenderPass() {} beginComputePass() {} };
Object.assign(globalThis, { GPUAdapter: nothing, GPUCommandEncoder: nothing });
const { span } = await import('./card.js');
const times = (...all) => BigUint64Array.from(all, ms => BigInt(ms * 1e6));

assert.equal(span(times(100, 103, 102, 109), times(0, 0, 0, 0)), 9);
// The second pass was empty and still has its time from long ago.
assert.equal(span(times(60_100, 60_104, 20, 21), times(60_083, 60_087, 20, 21)), 4);
assert.equal(span(times(20, 21), times(20, 21)), undefined);
console.log('card: all good');

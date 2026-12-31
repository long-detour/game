// What keeper.js gives back, with a stand-in for the graphics card. node web/keeper.test.mjs
import assert from 'node:assert/strict';
import { keep } from './keeper.js';

class Texture { createView(what) { return { of: this, what }; } }
class Device { made = 0; createBindGroup(what) { this.made += 1; return { what }; } }
const next = keep(Texture, Device);
const [one, two, device, layout, buffer] = [new Texture(), new Texture(), new Device(), {}, {}];

// The same view of the same picture, whatever it's called; another part of it is another view.
assert.equal(one.createView({ label: 'a', baseMipLevel: 0 }), one.createView({ label: 'b', baseMipLevel: 0 }));
assert.equal(one.createView(), one.createView());
assert.notEqual(one.createView({ baseMipLevel: 0 }), one.createView({ baseMipLevel: 1 }));
assert.notEqual(one.createView(), two.createView());

const group = (resource, more = {}) => device.createBindGroup({ layout, entries: [{ binding: 0, resource }], ...more });
const first = group({ buffer, size: 16 });
assert.equal(group({ buffer, size: 16 }), first);
// Anything else about it, and it's another one.
for (const other of [
  group({ buffer, size: 32 }), group({ buffer, size: 16, offset: 256 }), group({ buffer: {}, size: 16 }),
  group(one.createView()), group(two.createView()), group({ buffer, size: 16 }, { layout: {} }),
  device.createBindGroup({ layout, entries: [{ binding: 1, resource: { buffer, size: 16 } }] }),
]) assert.notEqual(other, first);
assert.equal(device.made, 8);

// One in use stays; one that nobody asks for any more goes.
for (let i = 0; i < 1000; i += 1) {
  next();
  assert.equal(group({ buffer, size: 16 }), first);
}
assert.equal(device.made, 8);
group({ buffer, size: 32 });
assert.equal(device.made, 9);
console.log('keeper: all good');

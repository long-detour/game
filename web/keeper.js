// Hands out again what the game has already made. Every frame it asks for some 20 views of its
// pictures and 30 bind groups (which buffers and pictures a shader gets), and most of them are the
// same as in the frame before. Left to the browser, the old ones pile up until it clears its memory,
// every 20 seconds or so, and that frame came late. `?try=nokeeper` goes without, for comparing.

/** A bind group nobody has asked for in so many frames is let go, and with it what it holds. */
const FRAMES = 120;

const NUMBER = Symbol('number');
let last = 0;
/** The same thing has the same number, and no two share one. */
const numberOf = thing => (thing[NUMBER] ??= ++last);

const VIEW = ['format', 'dimension', 'usage', 'aspect', 'baseMipLevel', 'mipLevelCount', 'baseArrayLayer', 'arrayLayerCount', 'swizzle'];
const viewKey = (what = {}) => VIEW.map(name => what[name] ?? '').join();

const partKey = ({ binding, resource }) => (resource.buffer
  ? `${binding}:${numberOf(resource.buffer)},${resource.offset ?? 0},${resource.size ?? ''}`
  : `${binding}:${numberOf(resource)}`);
const groupKey = ({ layout, entries }) => `${numberOf(layout)};${Array.from(entries, partKey).join(';')}`;

/** Puts itself before `createView` and `createBindGroup`. Call what it returns once a frame. */
export function keep(Texture, Device) {
  const { createView } = Texture.prototype;
  // With the picture itself, so that they go when it goes.
  const views = Symbol('views');
  Texture.prototype.createView = function (what) {
    const mine = (this[views] ??= new Map());
    const key = viewKey(what);
    let view = mine.get(key);
    if (!view) mine.set(key, view = createView.call(this, what));
    return view;
  };

  const { createBindGroup } = Device.prototype;
  const groups = new Map();
  let frame = 0;
  Device.prototype.createBindGroup = function (what) {
    const key = groupKey(what);
    let kept = groups.get(key);
    if (!kept) groups.set(key, kept = { group: createBindGroup.call(this, what) });
    kept.frame = frame;
    return kept.group;
  };
  return () => {
    frame += 1;
    if (frame % FRAMES) return;
    for (const [key, kept] of groups) if (frame - kept.frame >= FRAMES) groups.delete(key);
  };
}

if (globalThis.GPUDevice && !new URLSearchParams(location.search).getAll('try').join().includes('nokeeper')) {
  const next = keep(GPUTexture, GPUDevice);
  requestAnimationFrame(function turn() {
    next();
    requestAnimationFrame(turn);
  });
}

// How long the graphics card itself works on each frame. A screen shows 60 frames a second whether
// one takes 3 ms or 15, so without this a build can get five times slower and nobody sees it.
// Not every browser and card tells; then there are no numbers.

const PASSES = 128;
const pool = [];
let device, set, resolved;
let used = 0;

const askDevice = GPUAdapter.prototype.requestDevice;
GPUAdapter.prototype.requestDevice = async function (what = {}) {
  const can = this.features.has('timestamp-query');
  const features = new Set([...what.requiredFeatures ?? [], ...can ? ['timestamp-query'] : []]);
  const made = await askDevice.call(this, { ...what, requiredFeatures: [...features] });
  if (can) {
    device = made;
    set = device.createQuerySet({ type: 'timestamp', count: PASSES * 2 });
    resolved = device.createBuffer({ size: PASSES * 16, usage: GPUBufferUsage.QUERY_RESOLVE | GPUBufferUsage.COPY_SRC });
    for (let i = 0; i < 4; i += 1) {
      pool.push(device.createBuffer({ size: PASSES * 16, usage: GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST }));
    }
  }
  return made;
};

// Every pass writes down when it starts and ends.
for (const name of ['beginRenderPass', 'beginComputePass']) {
  const begin = GPUCommandEncoder.prototype[name];
  GPUCommandEncoder.prototype[name] = function (what = {}) {
    if (!set || used === PASSES || what.timestampWrites) return begin.call(this, what);
    const first = used * 2;
    used += 1;
    const timestampWrites = { querySet: set, beginningOfPassWriteIndex: first, endOfPassWriteIndex: first + 1 };
    return begin.call(this, { ...what, timestampWrites });
  };
}

/** Call when the game has sent a frame off; `frame.card` gets its milliseconds a little later. */
export function time(frame) {
  const count = used;
  used = 0;
  const buffer = count && pool.pop();
  if (!buffer) return;
  const encoder = device.createCommandEncoder();
  encoder.resolveQuerySet(set, 0, count * 2, resolved, 0);
  encoder.copyBufferToBuffer(resolved, 0, buffer, 0, count * 16);
  device.queue.submit([encoder.finish()]);
  buffer.mapAsync(GPUMapMode.READ).then(() => {
    const stamps = new BigUint64Array(buffer.getMappedRange(0, count * 16));
    // Passes overlap on many cards, so from the first start to the last end.
    let [first, last] = [stamps[0], stamps[1]];
    for (let i = 0; i < count * 2; i += 2) {
      if (stamps[i] < first) first = stamps[i];
      if (stamps[i + 1] > last) last = stamps[i + 1];
    }
    frame.card = Number(last - first) / 1e6;
    buffer.unmap();
    pool.push(buffer);
  }, () => {});
}

// How long the graphics card itself works on each frame. A screen shows 60 frames a second whether
// one takes 3 ms or 15, so without this a build can get five times slower and nobody sees it.
// Not every browser and card tells; then there are no numbers.

const PASSES = 128;
const pool = [];
let device, set, resolved;
let used = 0;
let on = false;
// What was last read. An empty pass may write nothing, and then its place still has an old time.
const before = new BigUint64Array(PASSES * 2);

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
    if (!on || !set || used === PASSES || what.timestampWrites) return begin.call(this, what);
    const first = used * 2;
    used += 1;
    const timestampWrites = { querySet: set, beginningOfPassWriteIndex: first, endOfPassWriteIndex: first + 1 };
    return begin.call(this, { ...what, timestampWrites });
  };
}

/** Nothing is timed until somebody wants to know. */
export function measure(yes) {
  on = yes;
  used = 0;
}

/** Ms from the first start to the last end, as passes overlap on many cards; `undefined` if none is new. */
export function span(stamps, old) {
  let first, last;
  for (let i = 0; i < stamps.length; i += 2) {
    const [start, end] = [stamps[i], stamps[i + 1]];
    if (start === old[i] || end === old[i + 1] || end < start) continue;
    if (first === undefined || start < first) first = start;
    if (last === undefined || end > last) last = end;
  }
  return first === undefined ? undefined : Number(last - first) / 1e6;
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
    frame.card = span(stamps, before);
    before.set(stamps);
    buffer.unmap();
    pool.push(buffer);
  }, () => {});
}

// Has the graphics driver compile the game's shaders in the background. The game asks for each
// pipeline in the moment it needs it, and the first time on a computer the picture would stand still
// until it's compiled: some ten seconds in all. Here every request goes to WebGPU's own way of
// compiling in the background, and what isn't ready yet is left out of the picture until it is.
// `?plain` in the address goes without, for comparing and for counting (`speed.mjs`).

/** Stands for a pipeline that may still be compiling; the game only ever hands it back to us. */
class Later {
  ready = null;
}
let waiting = 0;
let loading = true;

for (const kind of ['Render', 'Compute']) {
  const make = GPUDevice.prototype[`create${kind}PipelineAsync`];
  GPUDevice.prototype[`create${kind}Pipeline`] = function (what) {
    const later = new Later();
    waiting += 1;
    make.call(this, what)
      .then(pipeline => { later.ready = pipeline; }, error => console.error(what.label, error.message))
      .finally(() => { waiting -= 1; });
    return later;
  };
}

// Passes whose pipeline isn't ready: what they draw is left out.
const idle = new WeakSet();
for (const [pass, draws] of [
  [GPURenderPassEncoder, ['draw', 'drawIndexed', 'drawIndirect', 'drawIndexedIndirect']],
  [GPUComputePassEncoder, ['dispatchWorkgroups', 'dispatchWorkgroupsIndirect']],
]) {
  const { setPipeline } = pass.prototype;
  pass.prototype.setPipeline = function (later) {
    const pipeline = later instanceof Later ? later.ready : later;
    if (!pipeline) return void idle.add(this);
    idle.delete(this);
    setPipeline.call(this, pipeline);
  };
  for (const name of draws) {
    const draw = pass.prototype[name];
    pass.prototype[name] = function (...a) {
      if (!idle.has(this)) draw.apply(this, a);
    };
  }
}

// While it loads, the game waits for them: its first frames would be half empty. A few it may have at
// once, behind the loading page: it asks for a third of its pipelines only in the second frame, and
// those can then compile beside the first ones instead of after them.
let early = 3;
const next = window.requestAnimationFrame.bind(window);
const cancel = window.cancelAnimationFrame.bind(window);
// A frame that waits is asked for again and gets a new number; the game may cancel it by the first.
const numbers = new Map();
window.requestAnimationFrame = callback => {
  const first = next(function turn(time) {
    if (loading && waiting && early-- <= 0) return void numbers.set(first, next(turn));
    numbers.delete(first);
    callback(time);
  });
  return first;
};
window.cancelAnimationFrame = number => {
  cancel(numbers.get(number) ?? number);
  numbers.delete(number);
};

/** When nothing new has been asked for in some frames, or after so long that something is wrong. */
export function settled() {
  const end = performance.now() + 60_000;
  let calm = 0;
  return new Promise(done => {
    next(function look() {
      calm = waiting ? 0 : calm + 1;
      if (calm < 12 && performance.now() < end) return void next(look);
      loading = false;
      done();
    });
  });
}

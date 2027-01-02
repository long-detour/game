// Has the graphics driver compile the game's shaders in the background. The game asks for each
// pipeline in the moment it needs it, and the first time on a computer the picture would stand still
// until it's compiled: some ten seconds in all. Here every request goes to WebGPU's own way of
// compiling in the background, and what isn't ready yet is left out of the picture until it is.
// `?plain` in the address goes without, for comparing and for counting (`speed.mjs`).

//
// Those a picture is waiting for go first, and the road shows as soon as it has them: some 50 of 84.
// The others follow a few at a time while you drive, or at once when a picture needs one.

/** Stands for a pipeline that may still be compiling; the game only ever hands it back to us. */
class Later {
  ready = null;
  /** Starts compiling it; null once it has. */
  start = null;
  needed = false;
}
/** So many compile behind the game's back at once. More would be sooner done, but get in its way. */
const BESIDE = 2;
const queue = new Set();
let beside = 0;
/** How many a picture is waiting for. */
let missing = 0;
let loading = true;

const go = later => {
  const { start } = later;
  later.start = null;
  queue.delete(later);
  return start();
};
/** The next ones nobody waits for, while nothing more urgent is compiling. */
const fill = () => {
  for (const later of queue) {
    if (loading || missing || beside >= BESIDE) return;
    beside += 1;
    go(later).finally(() => { beside -= 1; fill(); });
  }
};
const need = later => {
  if (later.needed) return;
  later.needed = true;
  missing += 1;
  later.done.finally(() => { missing -= 1; fill(); });
  if (later.start) go(later);
};

// It sends each change to the graphics card only once. Left out for lack of its shader, that change would
// be lost for good. It's small, and asked for behind the loading page, so the game waits for it.
const NEVER_LEFT_OUT = new Set(['sparse buffer update pipeline']);

for (const kind of ['Render', 'Compute']) {
  const make = GPUDevice.prototype[`create${kind}PipelineAsync`];
  const atOnce = GPUDevice.prototype[`create${kind}Pipeline`];
  GPUDevice.prototype[`create${kind}Pipeline`] = function (what) {
    if (NEVER_LEFT_OUT.has(what.label)) return atOnce.call(this, what);
    const later = new Later();
    later.done = new Promise(done => {
      later.start = () => make.call(this, what)
        .then(pipeline => { later.ready = pipeline; }, error => console.error(what.label, error.message))
        .finally(done);
    });
    // The engine asks for a dozen compute shaders that it only might need, and the game never uses them.
    // One took the browser some seconds just as the road showed, and everything stood still. So these
    // wait until something does use them: `need`.
    if (kind === 'Render') {
      queue.add(later);
      fill();
    }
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
    if (!pipeline) {
      need(later);
      return void idle.add(this);
    }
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
    if (loading && missing && early-- <= 0) return void numbers.set(first, next(turn));
    numbers.delete(first);
    callback(time);
  });
  return first;
};
window.cancelAnimationFrame = number => {
  cancel(numbers.get(number) ?? number);
  numbers.delete(number);
};

/** When some pictures in a row lacked nothing, or after so long that something is wrong. */
export function settled() {
  const end = performance.now() + 60_000;
  let calm = 0;
  return new Promise(done => {
    next(function look() {
      calm = missing ? 0 : calm + 1;
      if (calm < 12 && performance.now() < end) return void next(look);
      loading = false;
      fill();
      done();
    });
  });
}

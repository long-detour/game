// `?smooth` in the address: watches every frame for a minute (`?smooth=600` for ten) and then shows
// what the drive was like, to copy. Goes with `auto`, `at` and `crash`, and is only loaded when
// asked for. What it counts is in `frames.js`.
import { report } from './frames.js';

const address = new URLSearchParams(location.search);
const seconds = Number(address.get('smooth')) || (address.has('crash') ? 15 : 60);
// Shaders still compile in the first moments, but a crash comes after three seconds.
const SKIP = address.has('crash') ? 1 : 4;

const fresh = () => ({ own: 0, shaders: 0, buffers: 0, textures: 0 });
let now = fresh();
let where = NaN;
window.longRoadHere = s => { where = s; };

// Listens to what the game asks of the browser, without changing it.
for (const [name, what] of [
  ['createRenderPipeline', 'shaders'], ['createRenderPipelineAsync', 'shaders'],
  ['createComputePipeline', 'shaders'], ['createComputePipelineAsync', 'shaders'],
  ['createBuffer', 'buffers'], ['createTexture', 'textures'],
]) {
  const theirs = GPUDevice.prototype[name];
  GPUDevice.prototype[name] = function (...a) {
    now[what] += 1;
    return theirs.apply(this, a);
  };
}
const next = window.requestAnimationFrame.bind(window);
window.requestAnimationFrame = callback => next(time => {
  const before = performance.now();
  try {
    callback(time);
  } finally {
    now.own += performance.now() - before;
  }
});
// The game's, and the sound's.
const memories = [];
const start = WebAssembly.instantiateStreaming;
WebAssembly.instantiateStreaming = async (...a) => {
  const made = await start.apply(WebAssembly, a);
  if (made.instance.exports.memory) memories.push(made.instance.exports.memory);
  return made;
};
const megabytes = () =>
  memories.reduce((sum, memory) => sum + memory.buffer.byteLength, performance.memory?.usedJSHeapSize ?? 0) / 2 ** 20;

function show(text) {
  const box = document.createElement('div');
  box.style.cssText = 'position:fixed;inset:5% auto auto 5%;max-width:90%;max-height:85%;overflow:auto;'
    + 'padding:16px;background:#111d;color:#eee;font:13px/1.5 monospace;white-space:pre-wrap;z-index:9';
  const button = document.createElement('button');
  button.textContent = 'Copy';
  button.onclick = async () => {
    await navigator.clipboard.writeText(text);
    button.textContent = 'Copied';
  };
  box.append(button, `\n\n${text}`);
  document.body.append(box);
}

/** Called once the game is up. For scripts, `window.longRoadSmooth` is the report when it's done. */
export function watch() {
  const frames = [];
  const began = performance.now();
  let last = 0;
  window.longRoadSmooth = new Promise(done => {
    next(function tick(time) {
      next(tick);
      const at = (time - began) / 1000;
      // A hidden page gets no frames; that's no stutter.
      if (last && at > SKIP && at < SKIP + seconds) {
        frames.push({ at, gap: time - last, where, memory: megabytes(), ...now });
      }
      last = document.hidden ? 0 : time;
      now = fresh();
      if (at >= SKIP + seconds && done) {
        const { scale } = window.longRoadPace();
        const canvas = document.getElementById('game');
        const about = `${location.search}, drawn at ${canvas.width}x${canvas.height} (scale ${scale.toFixed(2)}), ${navigator.userAgent}`;
        const text = report(frames, about);
        show(text);
        done(text);
        done = null;
      }
    });
  });
}

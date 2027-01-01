// `?smooth` in the address: watches every frame for a minute (`?smooth=600` for ten) and then shows
// what the drive was like, to copy. Goes with `auto`, `at` and `crash`, and is only loaded when
// asked for. What it counts is in `frames.js`.
import { measure, time as timeCard } from './card.js';
import { report } from './frames.js';

const address = new URLSearchParams(location.search);
const seconds = Number(address.get('smooth')) || (address.has('crash') ? 15 : 60);
// Shaders still compile in the first moments, but a crash comes after three seconds.
const SKIP = address.has('crash') ? 1 : 4;

measure(true);
const fresh = () => ({ own: 0, shaders: 0, buffers: 0, textures: 0, names: [] });
let now = fresh();
let where = NaN;
const told = window.longDetourHere;
window.longDetourHere = s => { where = s; told(s); };

const named = ({ label, vertex }) =>
  `${label ?? 'no name'}, corners ${(vertex?.buffers ?? []).flatMap(one => one?.attributes ?? []).map(one => one.shaderLocation).join(' ')}`;

// Listens to what the game asks of the browser, without changing it.
for (const [name, what] of [
  ['createRenderPipeline', 'shaders'], ['createRenderPipelineAsync', 'shaders'],
  ['createComputePipeline', 'shaders'], ['createComputePipelineAsync', 'shaders'],
  ['createBuffer', 'buffers'], ['createTexture', 'textures'],
]) {
  const theirs = GPUDevice.prototype[name];
  GPUDevice.prototype[name] = function (...a) {
    now[what] += 1;
    // Which shader, and what its corners have: enough to find out what it was for.
    if (what === 'shaders') now.names.push(named(a[0]));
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
    timeCard(now);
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

/** Over the picture, with a button. */
export function show(text) {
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

/** Every frame from now on, until the time is up. */
export function record() {
  const frames = [];
  const began = performance.now();
  let last = 0;
  return new Promise(done => {
    next(function tick(time) {
      const at = (time - began) / 1000;
      // A hidden page gets no frames; that's no stutter.
      if (last && at > SKIP && at < SKIP + seconds) {
        // The card's time comes later, into the same frame.
        frames.push(Object.assign(now, { at, gap: time - last, where, memory: megabytes() }));
      }
      last = document.hidden ? 0 : time;
      now = fresh();
      if (at < SKIP + seconds) next(tick);
      else setTimeout(() => done(frames), 200);
    });
  });
}

export function about() {
  const canvas = document.getElementById('game');
  return `drawn at ${canvas.width}x${canvas.height}, scale ${window.longDetourPace().scale.toFixed(2)}, ${navigator.userAgent}`;
}

/** Called once the game is up. For scripts, `window.longDetourSmooth` is the report when it's done. */
export function watch() {
  window.longDetourSmooth = record().then(frames => {
    const text = report(frames, `${location.search}, ${about()}`);
    show(text);
    return text;
  });
}

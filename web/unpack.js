// The pictures are unpacked while the rest still loads, by several helpers at once: the game would do it
// one after the other, and nothing could show meanwhile. They're small programs of their own, from
// crates/unpack, so each picture comes out just as the game would make it.

/** More wouldn't be quicker: the largest picture takes as long as all others together do on four. */
const MOST = 4;
/**
 * Milliseconds without a word from any of them while there's work: then something is wrong, and the game
 * does the rest. On a slow computer the largest picture alone may take some seconds.
 */
const PATIENCE = 8000;

// What each helper does. It gets the program first, and then one picture after the other. Told to rest,
// it lets go of the program and its memory.
function help() {
  let program;
  onmessage = async ({ data }) => {
    if (data === 'rest') {
      program = null;
      return;
    }
    if (data instanceof WebAssembly.Module) {
      program = WebAssembly.instantiate(data).then(({ exports }) => { exports._initialize?.(); return exports; });
      return;
    }
    try {
      const { unpack_room: room, unpack_it: open, unpack_size: size, memory } = await program;
      const at = room(data.length);
      new Uint8Array(memory.buffer, at, data.length).set(data);
      const from = open();
      const picture = new Uint8Array(memory.buffer, from, size()).slice();
      postMessage(picture, [picture.buffer]);
    } catch {
      postMessage(null);
    }
  };
}

/**
 * Helpers for `program`, the promise of a WebAssembly.Module. `unpack(webp)` promises the picture, with
 * its width and height behind it, or null where that isn't possible: then the game does it.
 */
export function helpers(program, many = Math.min(MOST, Math.max(1, (navigator.hardwareConcurrency ?? 2) - 1)), patience = PATIENCE) {
  const waiting = [];
  const free = [];
  // Who unpacks what now.
  const busy = new Map();
  let ended = false;
  let silence;
  /** Something was heard, or there's work again after none. */
  const heard = () => {
    clearTimeout(silence);
    silence = !ended && (busy.size || waiting.length) ? setTimeout(end, patience) : undefined;
  };
  const code = URL.createObjectURL(new Blob([`(${help})()`], { type: 'text/javascript' }));
  const all = Array.from({ length: many }, () => new Worker(code));
  // The largest first, or it would be the last one, and everybody waits for it.
  function next() {
    waiting.sort((a, b) => b.webp.length - a.webp.length);
    while (free.length && waiting.length) {
      const [worker, one] = [free.pop(), waiting.shift()];
      busy.set(worker, one);
      worker.postMessage(one.webp);
    }
  }
  /**
   * They rest. What isn't done by then is the game's to do. They aren't ended: in two of fifteen starts
   * the page then stood still for good. Perhaps the browser clears away compiled code and a thread that used
   * it at once (tidy-puffin-45 found it, on an M5).
   */
  function end() {
    if (ended) return;
    ended = true;
    clearTimeout(silence);
    for (const worker of all) worker.postMessage('rest');
    for (const { done } of [...busy.values(), ...waiting.splice(0)]) done(null);
    URL.revokeObjectURL(code);
  }
  for (const worker of all) {
    worker.onmessage = ({ data }) => {
      busy.get(worker)?.done(data);
      busy.delete(worker);
      free.push(worker);
      next();
      heard();
    };
    worker.onerror = event => { event.preventDefault(); end(); };
  }
  program.then(module => {
    if (ended) return;
    for (const worker of all) worker.postMessage(module);
    free.push(...all);
    next();
  }).catch(end);
  return {
    unpack: webp => new Promise(done => {
      if (ended) return done(null);
      waiting.push({ webp, done });
      next();
      if (!silence) heard();
    }),
    end,
  };
}

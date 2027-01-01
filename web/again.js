// A file from the network that isn't given up when the connection breaks off, which it can do before
// the answer or in the middle of it. Without the browser: node web/again.test.mjs

/** Milliseconds before each new try. After new bytes it begins with the first again. */
const WAITS = [300, 1000, 2500, 5000, 10000];
/** With nothing heard for so long, of any file, the connection counts as broken. */
const PATIENCE = 20000;

/** All tries were in vain. */
export class Lost extends Error {}

let given = false;
/** Whether any file was given up. Browsers put their own words round the error, each another. */
export const gaveUp = () => given;

/** When something last came, of any file: on a slow line many only wait for their turn. */
let heardAt = 0;
const inTime = async (promise, patience, stop) => {
  const from = Date.now();
  let timer;
  const silence = new Promise((_, failed) => {
    const look = () => {
      const left = Math.max(from, heardAt) + patience - Date.now();
      if (left > 0) { timer = setTimeout(look, left); return; }
      failed(new Error('nothing heard for too long'));
      stop.abort();
    };
    look();
  });
  try {
    const came = await Promise.race([promise, silence]);
    heardAt = Date.now();
    return came;
  } finally {
    clearTimeout(timer);
  }
};

/**
 * The file as a stream. `get(signal, again)` asks for it, and is called again when that fails: what's
 * already here is then passed over, so whoever reads the stream sees every byte once. `heard` is told
 * how many new ones came. `size` is how many bytes it has: one that ends early didn't come whole.
 */
export function whole(name, size, get, heard = () => {}, { waits = WAITS, patience = PATIENCE } = {}) {
  let [got, tries, over] = [0, 0, 0];
  let reader, stop, again = false;
  const open = async () => {
    stop = new AbortController();
    const response = await inTime(get(stop.signal, again), patience, stop);
    // A newer build is online, and this one's files are gone. Only the whole page anew helps.
    if (response.status === 404) throw new Lost('404');
    if (!response.ok) throw new Error(`${response.status}`);
    reader = response.body.getReader();
    over = got;
  };
  /** The next new bytes; none at the end. */
  const next = async () => {
    if (!reader) await open();
    for (;;) {
      const { done, value } = await inTime(reader.read(), patience, stop);
      if (done && (over > 0 || got < size)) throw new Error('it ended too early');
      if (done) return undefined;
      const fresh = value.subarray(Math.min(over, value.length));
      over -= value.length - fresh.length;
      if (fresh.length > 0) return fresh;
    }
  };
  return new ReadableStream({
    async pull(controller) {
      for (;;) {
        try {
          const fresh = await next();
          if (!fresh) return controller.close();
          [got, tries] = [got + fresh.length, 0];
          heard(fresh.length);
          return controller.enqueue(fresh);
        } catch (error) {
          stop.abort();
          [reader, again] = [undefined, true];
          if (error instanceof Lost || tries >= waits.length) {
            given = true;
            throw new Lost(`${name}: ${error.message}`);
          }
          await new Promise(done => setTimeout(done, waits[tries]));
          tries += 1;
        }
      }
    },
    cancel() { stop?.abort(); },
  // Loads on even while nobody reads it yet.
  }, { highWaterMark: Infinity });
}

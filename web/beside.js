// Fetches the game and what lies beside it: the pictures and models of `game/assets`, which build.sh
// puts there, each named after what's in it. They stay in the browser's own store, so whoever comes
// back loads only what changed since. A server may tell the browser to ask again for every file after
// some minutes, and a new build online makes all of them look new: so that isn't left to it.
import { FILES, WHERE } from './beside-list.js';
import { car } from './quality.js';

const STORE = 'long-detour';
// None in a private window, perhaps, or when the disk is full: then it's loaded every time.
const store = await globalThis.caches?.open(STORE).catch(() => null);
const place = ([file]) => new URL(file === 'game_bg.wasm' ? file : WHERE + file, import.meta.url);
// The store's name for it: the game's own file is called the same in every build.
const key = ([file, , hash]) => new URL(`/${STORE}/${hash}/${file}`, location.href).href;

async function load(what) {
  const kept = await store?.match(key(what)).catch(() => null);
  if (kept) return kept;
  const response = await fetch(place(what));
  if (!response.ok) throw new Error(`${what[0]}: ${response.status}`);
  store?.put(key(what), response.clone()).catch(() => {});
  return response;
}

// Of the cars only the one you drive. Another one starts the page anew: see cars.js.
const needed = name => !name.startsWith('car/') || name.startsWith(`car/${car}.`) || name.startsWith(`car/${car}_`);
const NEEDED = Object.fromEntries(Object.entries(FILES).filter(([name]) => needed(name)));
const TOTAL = Object.values(NEEDED).reduce((sum, [, size]) => sum + size, 0);

/** Loads everything that's needed. `progress` hears how much of it is there, from 0 to 1. Returns the game's file. */
export async function fetchGame(progress) {
  let got = 0;
  const count = () => new TransformStream({
    transform(chunk, controller) {
      got += chunk.length;
      progress(got / TOTAL);
      controller.enqueue(chunk);
    },
  });
  const { 'game_bg.wasm': game, ...others } = NEEDED;
  // They stay: the game asks for them only once it has the graphics card, and may ask again.
  const there = new Map();
  window.longDetourAsset = name => {
    if (!there.has(name)) throw new Error(`game/assets/${name} isn't beside the game`);
    return there.get(name);
  };
  const response = load(game);
  await Promise.all(Object.entries(others).map(async ([name, what]) => {
    let body = (await load(what)).body.pipeThrough(count());
    if (what[0].endsWith('.gz')) body = body.pipeThrough(new DecompressionStream('gzip'));
    there.set(name, new Uint8Array(await new Response(body).arrayBuffer()));
  }));
  const { body } = await response;
  return {
    wasm: new Response(body.pipeThrough(count()), { headers: { 'Content-Type': 'application/wasm' } }),
    /** Once the game has started: forgets what older builds had. */
    async tidy() {
      const now = new Set(Object.values(FILES).map(key));
      for (const old of await store?.keys() ?? []) if (!now.has(old.url)) await store.delete(old);
    },
  };
}

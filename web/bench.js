// `?bench` in the address: goes through every place in `scenes.js` by itself, some ten seconds each,
// and leaves the result as `window.bench` and on the page, to copy. For a real graphics card.
// `node web/compare.mjs before.json after.json` says what got worse.
import { sum, worst, reason } from './frames.js';
import { MILES, address, scenes } from './scenes.js';

const PLACES = scenes(MILES);

const KEPT = 'long-detour-bench';
const asked = new URLSearchParams(location.search);
// `?bench=3` for three seconds each.
const seconds = Number(asked.get('bench')) || 10;
const step = asked.get('step');
// With the path, as online the page's <base> is the folder with its files: see site.sh.
const go = next => location.replace(`${location.pathname}?bench=${seconds}&step=${next}&smooth=${seconds}&${address(PLACES[next])}`);
// Each scene in a page of its own, so that none is slowed down by what the last one left behind.
const waits = step === null && new Promise(() => {
  sessionStorage.setItem(KEPT, '{}');
  go(0);
});
if (waits) await waits;
const { about, record, show } = await import('./smooth.js');

const round = value => (typeof value === 'number' ? Math.round(value * 100) / 100 : value);

export async function watch() {
  const frames = await record();
  const { name } = PLACES[step];
  const mine = Object.fromEntries(Object.entries(sum(frames)).map(([key, value]) => [key, round(value)]));
  const kept = JSON.parse(sessionStorage.getItem(KEPT) ?? '{}');
  kept[name] = {
    ...mine,
    worst: worst(frames).slice(0, 3).map(frame => `${round(frame.gap)} ms at ${round(frame.where)} m: ${reason(frame)}`),
  };
  sessionStorage.setItem(KEPT, JSON.stringify(kept));
  if (Number(step) + 1 < PLACES.length) return go(Number(step) + 1);
  window.bench = { about: about(), date: new Date().toISOString(), scenes: kept };
  show(JSON.stringify(window.bench, null, 1));
}

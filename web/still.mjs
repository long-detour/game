// The same places at the same moment from two builds, for tools/same.py to compare: the first as they
// were, the second with your change. Draws in software, so it says nothing about speed.
// node web/still.mjs DIST OUT [--quality high] [--try nomirror] [--size 960x540] [--only meadow,lake]
import { mkdir, writeFile } from 'node:fs/promises';
import { join, resolve } from 'node:path';
import { parseArgs } from 'node:util';
import { open, serve, wait } from './browser.mjs';

// Where each thing that grows, shines or moves is seen well. Without `cam`, from behind the car.
const PLACES = {
  start: 'at=6',
  meadow: 'at=45&cam=12,0.35,-66,38,-3',
  verge: 'at=45&cam=4.2,1.0,-60,-50,-16',
  drive: 'at=60&auto',
  lake: 'at=850&auto',
  storm: 'at=3860&auto',
  yardstick: 'yardstick=83',
};
// Seconds the game has run by then. The car that drives itself is quick by now.
const MOMENT = 5;

const { values, positionals: [dist, out] } = parseArgs({
  allowPositionals: true,
  options: {
    quality: { type: 'string', default: 'high' }, try: { type: 'string', default: '' },
    size: { type: 'string', default: '960x540' }, only: { type: 'string' },
  },
});
if (!dist || !out) throw new Error('node web/still.mjs DIST OUT');
const names = values.only?.split(',') ?? Object.keys(PLACES);
const strange = names.find(name => !PLACES[name]);
if (strange) throw new Error(`No such place: ${strange}. There are ${Object.keys(PLACES).join(', ')}.`);
const [width, height] = values.size.split('x').map(Number);
await mkdir(out, { recursive: true });
const site = await serve(resolve(dist));

async function take(name) {
  const browser = await open(width, height);
  try {
    await browser.call('Page.addScriptToEvaluateOnNewDocument', { source: `
      window.frames_ = 0;
      window.draw_(false);
      (function tick() { window.frames_++; requestAnimationFrame(tick); })();` });
    const asks = `plain&scale=1&still=${MOMENT}&quality=${values.quality}&try=${values.try}&${PLACES[name]}`;
    await browser.call('Page.navigate', { url: `${site.address}?${asks}` });
    await wait(0.5);
    if (!await browser.started()) throw new Error(`${name}: the game did not start`);
    await browser.evaluate('window.frames_ = 0');
    // Once it stands still it goes on for a while: whatever is still loading arrives.
    const enough = MOMENT * 60 + 120;
    const said = Date.now();
    for (let n = 0, told = 0; n < enough; await wait(0.5)) {
      n = await browser.evaluate('window.frames_');
      if (Date.now() - said > (told + 1) * 20_000) console.log(`${name}: frame ${n} of ${enough}, ${20 * ++told} s`);
    }
    await writeFile(join(out, `${name}.png`), await browser.picture());
    console.log(`${name}, after ${Math.round(performance.now() / 1000)} s`);
  } finally {
    await browser.close();
  }
}

try {
  for (const name of names) await take(name);
} finally {
  site.stop();
}

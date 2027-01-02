// Takes the pictures a list asks for, with a real graphics card: see "Without a graphics card of your
// own" in docs/speed.md. .github/workflows/look.yml runs it on a Mac at GitHub.
// node web/look.mjs DIST LIST OUT
// A line of the list is a name and what stands behind the ? in the address. `before` on a line of its
// own takes each a second time with the shaders as built, and `build NAME` is for the workflow.
// `time NAME ADDRESS` takes no picture: it says how long each step takes on the card, in times.txt. All
// of them in turns, three times. These Macs are shared and older than most, so only compare within one.
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { join, resolve } from 'node:path';
import { open, serve, wait } from './browser.mjs';
import { passes, source as watch, table } from './passes.mjs';
import { FLAGS, source } from './virtual-mac.mjs';

const [dist, list, out] = process.argv.slice(2);
if (!out) throw new Error('node web/look.mjs DIST LIST OUT');
const lines = (await readFile(list, 'utf8')).split('\n').map(line => line.trim());
const split = line => {
  const [, name, query] = line.match(/^([\w-]+)\s+\??(\S+)$/) ?? [];
  if (!name) throw new Error(`Not a name and an address: ${line}`);
  return { name, query };
};
const asked = lines.filter(line => line && !/^(#|build |time |before$)/.test(line)).map(split);
const timed = lines.filter(line => line.startsWith('time ')).map(line => split(line.slice(5)));
const views = asked.flatMap(({ name, query }) => [
  { name, query: `looks=looks/&${query}` },
  ...lines.includes('before') ? [{ name: `${name}-before`, query }] : [],
]);

await mkdir(out, { recursive: true });
const site = await serve(resolve(dist));
const browser = await open(1280, 720, { card: true, more: FLAGS });
await browser.call('Page.addScriptToEvaluateOnNewDocument', { source });
if (timed.length) await browser.call('Page.addScriptToEvaluateOnNewDocument', { source: watch });
// A shader that doesn't compile, for one, is only heard of here.
await browser.call('Page.addScriptToEvaluateOnNewDocument', { source: `
  const ask = GPUAdapter.prototype.requestDevice;
  GPUAdapter.prototype.requestDevice = async function (...a) {
    const device = await ask.apply(this, a);
    device.addEventListener('uncapturederror', ({ error }) => console.error(error.message.slice(0, 600)));
    return device;
  };` });
let missing = 0;
/** Goes there and waits until the game stands still: what moves is at the same place each time. */
async function go(name, query) {
  await browser.call('Page.navigate', { url: `${site.address}?still=5&${query}` });
  await wait(1);
  const late = wait(90).then(() => false);
  if (!await Promise.race([browser.started(), late])) {
    console.error(`${name}: the game did not start`);
    missing++;
    return false;
  }
  await wait(8);
  return true;
}
for (const { name, query } of views) {
  const began = Date.now();
  if (!await go(name, `scale=1&quality=high&${query}`)) continue;
  await writeFile(join(out, `${name}.png`), await browser.page());
  console.log(`${name}, after ${((Date.now() - began) / 1000).toFixed(0)} s`);
}
const rounds = [];
for (let round = 0; round < 3; round++) {
  for (const { name, query } of timed) {
    if (!await go(name, `looks=looks/&scale=1&quality=normal&${query}`)) continue;
    const found = await passes(browser, wait, 5);
    console.log(`${name}: ${found.frames} frames, ${found.whole?.toFixed(2)} ms each${found.can ? '' : ', and this card tells no times'}`);
    rounds.push({ name, ...found });
  }
  // After each, as GitHub stops a run that takes too long.
  if (rounds.length) await writeFile(join(out, 'times.txt'), `${table(rounds)}\n`);
}
if (rounds.length) console.log(table(rounds));
await browser.close();
site.stop();
process.exit(missing ? 1 : 0);

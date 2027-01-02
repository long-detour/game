// On my own branch only: long stops after the start, in this build and in the one that's online, in turns on one Mac.
import { cp, mkdir, readFile, writeFile } from 'node:fs/promises';
import { join, resolve } from 'node:path';
import { open, serve, wait } from './browser.mjs';
import { FLAGS, source } from './virtual-mac.mjs';
const [dist, , out] = process.argv.slice(2);
await mkdir(out, { recursive: true });
const few = await readFile('few.js', 'utf8');
if (!few.includes('const BESIDE = 2;')) throw new Error('few.js');
const ours = {}; const sites = [];
for (const [who, text] of [['before', null], ['two', few], ['one', few.replace('const BESIDE = 2;', 'const BESIDE = 1;')]]) {
  const dir = resolve(`dist-${who}`);
  await cp(resolve(dist), dir, { recursive: true });
  await readFile(join(dir, 'pipelines.js'));
  if (text) await writeFile(join(dir, 'pipelines.js'), text);
  const site = await serve(dir); sites.push(site); ours[who] = site.address;
}
const rec = `(() => { const frames = window.frames_ = []; const raf = window.requestAnimationFrame.bind(window);
  window.requestAnimationFrame = f => raf(t => { const a = performance.now(); f(t); frames.push([a, performance.now() - a]); }); })();`;
const all = []; const began0 = Date.now();
// The first two only warm the Mac's own store of shaders.
const turns = ['before', 'two', 'one'].map(who => [who, 'track', 0]);
const orders = [['before', 'two', 'one'], ['one', 'before', 'two'], ['two', 'one', 'before']];
for (let r = 1; r <= 3; r++) for (const place of ['track', 'road']) for (const who of orders[r - 1]) turns.push([who, place, r]);
for (const [who, place, round] of turns) {
  if (Date.now() - began0 > 10 * 60e3) break;
  const browser = await open(1280, 720, { card: true, more: FLAGS });
  for (const text of [rec, source]) await browser.call('Page.addScriptToEvaluateOnNewDocument', { source: text });
  await browser.call('Page.navigate', { url: `${ours[who]}?scale=1&quality=normal&auto${place === 'track' ? '&place=track&car=racer' : ''}` });
  await wait(1);
  await Promise.race([browser.started(), wait(70)]);
  const began = await browser.evaluate('performance.now()');
  await wait(11);
  if (round === 1) await writeFile(join(out, `${who}-${place}.png`), await browser.page());
  const frames = JSON.parse(await browser.evaluate('JSON.stringify(frames_)'));
  const f = frames.filter(f => f[0] > began);
  const stops = f.slice(1).map((x, i) => [+((f[i][0] - began) / 1000).toFixed(1), Math.round(x[0] - f[i][0])]).filter(g => g[1] > 200);
  all.push({ who, place, round, began: Math.round(began), frames: f.length, stops });
  console.log(JSON.stringify(all.at(-1)));
  await writeFile(join(out, 'stops.json'), JSON.stringify(all));
  await browser.close();
}
for (const site of sites) site.stop(); process.exit(0);

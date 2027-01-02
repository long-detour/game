// On my own branch only: long stops after the start, in this build and in the one that's online, in turns on one Mac.
import { mkdir, writeFile } from 'node:fs/promises';
import { join, resolve } from 'node:path';
import { open, serve, wait } from './browser.mjs';
import { FLAGS, source } from './virtual-mac.mjs';
const [dist, , out] = process.argv.slice(2);
await mkdir(out, { recursive: true });
const site = await serve(resolve(dist));
const ours = { lap86: site.address, online: 'https://long-detour.github.io/game/' };
const rec = `(() => { const frames = window.frames_ = []; const raf = window.requestAnimationFrame.bind(window);
  window.requestAnimationFrame = f => raf(t => { const a = performance.now(); f(t); frames.push([a, performance.now() - a]); }); })();`;
const all = []; const began0 = Date.now();
// The first two only warm the Mac's own store of shaders.
const turns = [['lap86', 'track', 0], ['online', 'track', 0], ['lap86', 'road', 0], ['online', 'road', 0]];
for (let r = 1; r <= 4; r++) for (const place of ['track', 'road']) for (const who of r % 2 ? ['lap86', 'online'] : ['online', 'lap86']) turns.push([who, place, r]);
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
site.stop(); process.exit(0);

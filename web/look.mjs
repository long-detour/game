// On my own branch only: does the first long stop move when the early turns do? And what the graphics process does in it.
import { execFileSync } from 'node:child_process';
import { mkdir, writeFile } from 'node:fs/promises';
import { join, resolve } from 'node:path';
import { open, serve, wait } from './browser.mjs';
import { FLAGS, source } from './virtual-mac.mjs';
const [dist, , out] = process.argv.slice(2);
await mkdir(out, { recursive: true });
execFileSync('gh', ['run', 'download', '53275068504', '-R', 'long-detour/game', '-n', 'dist-lap87', '-D', 'dist87'], { stdio: 'inherit' });
const sites = { late1: await serve(resolve(dist)), lap87: await serve(resolve('dist87')) };
const rec = `(() => { const frames = window.frames_ = []; const raf = window.requestAnimationFrame.bind(window);
  window.requestAnimationFrame = f => raf(t => { const a = performance.now(); f(t); const took = performance.now() - a; frames.push([a, took]); if (took > 300) performance.measure('STOP', { start: a, duration: took }); }); })();`;
const TRACK = '&place=track&car=racer';
const all = []; const from = Date.now();
async function drive(who, place, round, traced) {
  const browser = await open(1280, 720, { card: true, more: FLAGS });
  for (const text of [rec, source]) await browser.call('Page.addScriptToEvaluateOnNewDocument', { source: text });
  await browser.call('Page.navigate', { url: `${sites[who].address}?scale=1&quality=normal&auto${place === 'track' ? TRACK : ''}` });
  await wait(1);
  if (traced) await browser.trace(['gpu', 'viz', 'toplevel', 'ipc', 'blink.user_timing', 'disabled-by-default-gpu.dawn', 'disabled-by-default-gpu.service', 'base', 'mojom']);
  await Promise.race([browser.started(), wait(70)]);
  const began = await browser.evaluate('performance.now()');
  await browser.evaluate("performance.mark('BEGAN')");
  await wait(traced ? 7 : 14);
  const f = JSON.parse(await browser.evaluate('JSON.stringify(frames_)')).filter(f => f[0] > began);
  if (traced) await writeFile(join(out, `${who}-${place}.trace.gz`), await browser.traced());
  const stops = f.slice(1).map((x, i) => [+((f[i][0] - began) / 1000).toFixed(1), Math.round(x[0] - f[i][0])]).filter(g => g[1] > 200);
  // Frame 400 isn't a time: when it came is worth knowing.
  all.push({ who, place, round, began: Math.round(began), frames: f.length, at380: f[380] && +((f[380][0] - began) / 1000).toFixed(1), stops });
  await writeFile(join(out, 'stops.json'), JSON.stringify(all));
  await browser.close();
}
await drive('lap87', 'track', 0);
await drive('late1', 'track', 0);
for (let r = 1; r <= 3; r++) for (const place of ['track', 'road']) for (const who of r % 2 ? ['lap87', 'late1'] : ['late1', 'lap87']) if (Date.now() - from < 9 * 60e3) await drive(who, place, r);
await drive('lap87', 'track', 9, true);
for (const site of Object.values(sites)) site.stop(); process.exit(0);

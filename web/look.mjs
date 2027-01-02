// On my own branch only: when is the picture black on low?
import { execFileSync } from 'node:child_process';
import { mkdir, writeFile } from 'node:fs/promises';
import { join, resolve } from 'node:path';
import { open, serve, wait } from './browser.mjs';
import { FLAGS, source } from './virtual-mac.mjs';
const [dist, , out] = process.argv.slice(2);
await mkdir(out, { recursive: true });
const sites = { low1: await serve(resolve(dist)) };
execFileSync('gh', ['run', 'download', '53275068504', '-R', 'long-detour/game', '-n', 'dist-lap87', '-D', 'dist87'], { stdio: 'inherit' });
sites.lap87 = await serve(resolve('dist87'));
const errors = `(() => { const log = window.errors_ = []; const ask = GPUAdapter.prototype.requestDevice; GPUAdapter.prototype.requestDevice = async function (...a) { const d = await ask.apply(this, a); d.addEventListener('uncapturederror', e => { if (log.length < 12) log.push([performance.now() | 0, e.error.message.slice(0, 900)]); }); d.lost.then(l => log.push(['lost', l.message])); return d; };
  for (const n of ['error', 'warn']) { const r = console[n]; console[n] = (...a) => { if (log.length < 24) log.push([n, a.map(String).join(' ').slice(0, 600)]); r.apply(console, a); }; } })();`;
const TRACK = '&place=track&car=racer';
const all = [];
for (const [name, who, from, tos, also] of [
  ['track', 'low1', 'normal', ['low', 'normal', 'low'], TRACK], ['road', 'low1', 'normal', ['low', 'normal', 'low'], ''],
  ['track-starts-low', 'low1', 'low', [], TRACK], ['road-starts-low', 'low1', 'low', [], ''], ['road-high', 'low1', 'high', ['low', 'high'], ''],
  ['track-before-mend', 'lap87', 'normal', ['low'], TRACK], ['road-before-mend', 'lap87', 'normal', ['low'], '']]) {
  if (!sites[who]) continue;
  const browser = await open(1280, 720, { card: true, more: FLAGS });
  for (const text of [errors, source]) await browser.call('Page.addScriptToEvaluateOnNewDocument', { source: text });
  await browser.call('Page.navigate', { url: `${sites[who].address}?scale=1&quality=${from}&auto${also}` });
  await wait(1);
  await Promise.race([browser.started(), wait(70)]);
  await wait(9);
  await writeFile(join(out, `${name}-0-${from}.png`), await browser.page());
  const errors = { start: JSON.parse(await browser.evaluate('JSON.stringify(errors_.splice(0))')) };
  for (const [i, to] of tos.entries()) {
    await browser.evaluate(`import('./quality.js').then(q => { q.choose('${to}'); })`);
    for (const secs of [0.4, 3]) { await wait(secs); await writeFile(join(out, `${name}-${i + 1}-${to}-${secs}s.png`), await browser.page()); }
    errors[`${i + 1} ${to}`] = JSON.parse(await browser.evaluate('JSON.stringify(errors_.splice(0))'));
  }
  all.push({ name, errors });
  await writeFile(join(out, 'errors.json'), JSON.stringify(all, null, 1));
  await browser.close();
}
for (const site of Object.values(sites)) site.stop(); process.exit(0);

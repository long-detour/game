// On my own branch only: when is the picture black on low?
import { execFileSync } from 'node:child_process';
import { mkdir, writeFile } from 'node:fs/promises';
import { join, resolve } from 'node:path';
import { open, serve, wait } from './browser.mjs';
import { FLAGS, source } from './virtual-mac.mjs';
const OLD = '53233361312';
const [dist, , out] = process.argv.slice(2);
await mkdir(out, { recursive: true });
const sites = { lap87: await serve(resolve(dist)) };
try { execFileSync('gh', ['run', 'download', OLD, '-R', 'long-detour/game', '-n', 'dist-lap76', '-D', 'dist76'], { stdio: 'inherit' }); sites.lap76 = await serve(resolve('dist76')); } catch { console.log('no lap76'); }
const errors = `(() => { const log = window.errors_ = []; const ask = GPUAdapter.prototype.requestDevice; GPUAdapter.prototype.requestDevice = async function (...a) { const d = await ask.apply(this, a); d.addEventListener('uncapturederror', e => { if (log.length < 12) log.push([performance.now() | 0, e.error.message.slice(0, 900)]); }); d.lost.then(l => log.push(['lost', l.message])); return d; };
  for (const n of ['error', 'warn']) { const r = console[n]; console[n] = (...a) => { if (log.length < 24) log.push([n, a.map(String).join(' ').slice(0, 600)]); r.apply(console, a); }; } })();`;
const TRACK = '&place=track&car=racer';
const all = [];
for (const [name, who, from, to, also] of [
  ['track-switch', 'lap87', 'normal', 'low', TRACK], ['track-starts-low', 'lap87', 'low', null, TRACK], ['road-switch', 'lap87', 'normal', 'low', ''],
  ['road-high-low', 'lap87', 'high', 'low', ''], ['track-nomirror', 'lap87', 'normal', 'low', TRACK + '&try=nomirror'], ['track-nobloom', 'lap87', 'normal', 'low', TRACK + '&try=nobloom'],
  ['track-high-normal', 'lap87', 'high', 'normal', TRACK], ['old-track-switch', 'lap76', 'normal', 'low', TRACK]]) {
  if (!sites[who]) continue;
  const browser = await open(1280, 720, { card: true, more: FLAGS });
  for (const text of [errors, source]) await browser.call('Page.addScriptToEvaluateOnNewDocument', { source: text });
  await browser.call('Page.navigate', { url: `${sites[who].address}?scale=1&quality=${from}&auto${also}` });
  await wait(1);
  await Promise.race([browser.started(), wait(70)]);
  await wait(9);
  await writeFile(join(out, `${name}-before.png`), await browser.page());
  const before = JSON.parse(await browser.evaluate('JSON.stringify(errors_.splice(0))'));
  if (to) await browser.evaluate(`import('./quality.js').then(q => { q.choose('${to}'); })`);
  await wait(3);
  await writeFile(join(out, `${name}-after.png`), await browser.page());
  all.push({ name, before, after: JSON.parse(await browser.evaluate('JSON.stringify(errors_)')) });
  await writeFile(join(out, 'errors.json'), JSON.stringify(all, null, 1));
  await browser.close();
}
for (const site of Object.values(sites)) site.stop(); process.exit(0);

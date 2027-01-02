// On my own branch only: what's missing from the picture after another graphics setting.
import { cp, mkdir, readFile, writeFile } from 'node:fs/promises';
import { join, resolve } from 'node:path';
import { open, serve, wait } from './browser.mjs';
import { FLAGS, source } from './virtual-mac.mjs';
const [dist, , out] = process.argv.slice(2);
await mkdir(out, { recursive: true });
// How many draws each frame leaves out, as their shader isn't ready: counted around pipelines.js.
const count = `(() => { const log = window.left_ = []; let now = 0, all = 0; const P = GPURenderPassEncoder.prototype; const set = P.setPipeline;
  const real = new WeakMap();
  addEventListener('long-detour-quality', () => log.push([performance.now(), 'switch', 0]), true);
  window.countLeft_ = () => { const outer = P.setPipeline; P.setPipeline = function (x) { all++; if (x && !(x instanceof GPURenderPipeline) && !x.ready) now++; return outer.call(this, x); }; };
  const raf = window.requestAnimationFrame.bind(window); window.requestAnimationFrame = f => raf(t => { now = all = 0; f(t); if (all) log.push([performance.now(), now, all]); }); })();`;
const sites = {};
for (const [who, file] of [['lap87', null], ['old355', 'few-old.js'], ['new355', 'few.js']]) {
  const dir = resolve(`dist-${who}`); await cp(resolve(dist), dir, { recursive: true });
  if (file) await writeFile(join(dir, 'pipelines.js'), await readFile(file, 'utf8'));
  sites[who] = await serve(dir);
}
for (const round of [1, 2]) for (const who of round === 1 ? ['lap87', 'old355', 'new355'] : ['new355', 'old355', 'lap87']) {
  const browser = await open(1280, 720, { card: true, more: FLAGS });
  for (const text of [count, source]) await browser.call('Page.addScriptToEvaluateOnNewDocument', { source: text });
  await browser.call('Page.navigate', { url: `${sites[who].address}?scale=1&quality=normal&auto&place=track&car=racer` });
  await wait(1);
  await Promise.race([browser.started(), wait(70)]);
  await wait(13);
  await browser.evaluate('countLeft_()');
  for (const to of ['low', 'normal']) {
    await browser.evaluate(`import('./quality.js').then(q => { q.choose('${to}'); })`);
    for (let i = 0; i < 10; i++) { const page = await browser.page(); if (round === 1) await writeFile(join(out, `${who}-${to}-${i}.png`), page); await wait(0.15); }
    await wait(5);
  }
  await writeFile(join(out, `${who}-${round}.json`), await browser.evaluate('JSON.stringify(left_)'));
  await browser.close();
}
for (const site of Object.values(sites)) site.stop(); process.exit(0);

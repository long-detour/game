// On my own branch only: what Chrome's graphics process does while everything stands still.
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { join, resolve } from 'node:path';
import { gzipSync } from 'node:zlib';
import { open, serve, wait } from './browser.mjs';
import { FLAGS, source } from './virtual-mac.mjs';
const [dist, , out] = process.argv.slice(2);
await mkdir(out, { recursive: true });
await writeFile(join(resolve(dist), 'pipelines.js'), await readFile('both.js', 'utf8'));
const site = await serve(resolve(dist));
const rec = `(() => { const frames = window.frames_ = []; const raf = window.requestAnimationFrame.bind(window);
  window.requestAnimationFrame = f => raf(t => { const a = performance.now(); f(t); const took = performance.now() - a; frames.push([a, took]); if (took > 300) performance.measure('STOP', { start: a, duration: took }); }); })();`;
for (const [name, query] of [['track', '&place=track&car=racer'], ['road', ''], ['track2', '&place=track&car=racer']]) {
  const browser = await open(1280, 720, { card: true, more: [...FLAGS, '--trace-startup=gpu,viz,toplevel,toplevel.flow,ipc,blink.user_timing,disabled-by-default-gpu.dawn,disabled-by-default-gpu.service,disabled-by-default-cpu_profiler.debug,__metadata', '--trace-startup-duration=45', `--trace-startup-file=${resolve(out)}/${name}.trace`, '--trace-startup-record-mode=record-as-much-as-possible', '--trace-startup-format=json'] });
  for (const text of [rec, source]) await browser.call('Page.addScriptToEvaluateOnNewDocument', { source: text });
  await browser.call('Page.navigate', { url: `${site.address}?scale=1&quality=normal&auto${query}` });
  await wait(1);
  const from = Date.now();
  await Promise.race([browser.started(), wait(70)]);
  const began = await browser.evaluate('performance.now()');
  await browser.evaluate("performance.mark('BEGAN')");
  await wait(8);
  await writeFile(join(out, `${name}.json`), JSON.stringify({ began, frames: JSON.parse(await browser.evaluate('JSON.stringify(frames_)')) }));
  // The trace is written once its time is over.
  await wait(Math.max(0, 50 - (Date.now() - from) / 1000));
  await browser.close();
  try { const file = join(out, `${name}.trace`); const data = await readFile(file); await writeFile(file + '.gz', gzipSync(data)); await writeFile(file, ''); console.log(name, data.length); } catch (e) { console.log(name, 'no trace', e.message); }
}
site.stop(); process.exit(0);

// On my own branch only: long stops after the start, in this build and in the one that's online, in turns on one Mac.
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { join, resolve } from 'node:path';
import { open, serve, wait } from './browser.mjs';
import { FLAGS, source } from './virtual-mac.mjs';
const [dist, , out] = process.argv.slice(2);
await mkdir(out, { recursive: true });
await writeFile(join(resolve(dist), 'pipelines.js'), await readFile('few.js', 'utf8'));
const site = await serve(resolve(dist));
const rec = `(() => { const frames = window.frames_ = []; const raf = window.requestAnimationFrame.bind(window);
  window.requestAnimationFrame = f => raf(t => { const a = performance.now(); f(t); frames.push([a, performance.now() - a]); }); })();`;
const shaders = `(() => { const log = window.shaders_ = []; const size = new WeakMap();
  const mod = GPUDevice.prototype.createShaderModule; GPUDevice.prototype.createShaderModule = function (d) { const m = mod.call(this, d); size.set(m, d.code.length); return m; };
  for (const kind of ['Render', 'Compute']) { const make = GPUDevice.prototype['create' + kind + 'PipelineAsync'];
    GPUDevice.prototype['create' + kind + 'PipelineAsync'] = function (d) { const one = { at: performance.now(), label: d.label, many: d.multisample?.count, v: size.get(d.vertex?.module), f: size.get(d.fragment?.module ?? d.compute?.module) }; log.push(one); return make.call(this, d).then(p => { one.end = performance.now(); return p; }); }; }
  for (const C of [GPUDevice, GPUQueue, GPUBuffer, GPUTexture, GPUCommandEncoder, GPURenderPassEncoder, GPUCanvasContext]) for (const n of Object.getOwnPropertyNames(C.prototype)) { const d = Object.getOwnPropertyDescriptor(C.prototype, n); if (typeof d.value !== 'function' || n === 'constructor' || /Async|ShaderModule/.test(n)) continue;
    C.prototype[n] = function (...a) { const t = performance.now(); const r = d.value.apply(this, a); const took = performance.now() - t; if (took > 100) log.push({ at: t, end: t + took, label: 'STUCK in ' + C.name + '.' + n }); return r; }; }
})();`;
for (const [name, query] of [['warm', '&place=track&car=racer'], ['track1', '&place=track&car=racer'], ['road1', ''], ['track2', '&place=track&car=racer'], ['road2', '']]) {
  const browser = await open(1280, 720, { card: true, more: FLAGS });
  for (const text of [rec, shaders, source]) await browser.call('Page.addScriptToEvaluateOnNewDocument', { source: text });
  await browser.call('Page.navigate', { url: `${site.address}?scale=1&quality=normal&auto${query}` });
  await wait(1);
  await Promise.race([browser.started(), wait(70)]);
  const began = await browser.evaluate('performance.now()');
  await wait(11);
  const got = JSON.parse(await browser.evaluate('JSON.stringify({ frames: frames_, shaders: shaders_ })'));
  await writeFile(join(out, `${name}.json`), JSON.stringify({ began, ...got }));
  await browser.close();
}
site.stop(); process.exit(0);

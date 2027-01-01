// Which WebGPU commands a frame sends, by kind, and how many of them set what's already set.
// Chrome checks each one on a single thread of its own. Nothing is drawn meanwhile.
// node web/commands.mjs DIST [--quality high] [--try nomirror] [--at 60] [--frames 200]
import { parseArgs } from 'node:util';
import { open, serve, wait } from './browser.mjs';

const { values, positionals: [dist] } = parseArgs({
  allowPositionals: true,
  options: {
    quality: { type: 'string', default: 'high' }, try: { type: 'string', default: '' },
    at: { type: 'string', default: '60' }, frames: { type: 'string', default: '200' },
  },
});
if (!dist) throw new Error('node web/commands.mjs DIST');

// Runs in the page.
const watch = () => {
  const sent = window.sent_ = {};
  const count = (name, by = 1) => { sent[name] = (sent[name] ?? 0) + by; };
  const kinds = [GPUQueue, GPUDevice, GPUTexture, GPUCommandEncoder, GPURenderPassEncoder, GPUComputePassEncoder];
  const labels = new WeakMap();
  for (const kind of kinds) {
    for (const [name, { value }] of Object.entries(Object.getOwnPropertyDescriptors(kind.prototype))) {
      if (typeof value !== 'function' || name === 'constructor') continue;
      kind.prototype[name] = function (...a) {
        const what = `${kind.name.slice(3)}.${name}`;
        count(what);
        if (name === 'writeBuffer') count('bytes written', a[4] ?? a[2].byteLength);
        if (/^begin/.test(name)) count(`  pass: ${a[0]?.label || '(no name)'}`);
        if (/^set(BindGroup|Pipeline|VertexBuffer|IndexBuffer)$/.test(name)) {
          const was = labels.get(this) ?? labels.set(this, {}).get(this);
          const slot = name + (/BindGroup|Vertex/.test(name) ? a[0] : '');
          const same = was[slot] && a.length === was[slot].length
            && a.every((x, i) => x === was[slot][i] || (ArrayBuffer.isView(x) && `${x}` === was[`${slot}text${i}`]));
          if (same) count(`  the same again: ${what}`);
          was[slot] = a;
          a.forEach((x, i) => { if (ArrayBuffer.isView(x)) was[`${slot}text${i}`] = `${x}`; });
        }
        return value.apply(this, a);
      };
    }
  }
};

const site = await serve(dist);
const browser = await open(960, 540);
try {
  await browser.call('Page.addScriptToEvaluateOnNewDocument', { source: `
    window.frames_ = 0;
    window.draw_(false);
    (${watch})();
    (function tick() { window.frames_++; requestAnimationFrame(tick); })();` });
  const asks = `plain&scale=1&quality=${values.quality}&try=${values.try}&at=${values.at}&auto`;
  await browser.call('Page.navigate', { url: `${site.address}?${asks}` });
  await wait(0.5);
  if (!await browser.started()) throw new Error('The game did not start');
  const frame = () => browser.evaluate('window.frames_');
  const until = async n => { while (await frame() < n) await wait(0.3); };
  await until(await frame() + 200);
  const before = JSON.parse(await browser.evaluate('JSON.stringify([window.frames_, window.sent_])'));
  await until(before[0] + Number(values.frames));
  const after = JSON.parse(await browser.evaluate('JSON.stringify([window.frames_, window.sent_])'));
  const frames = after[0] - before[0];
  const each = Object.entries(after[1]).map(([name, n]) => [name, (n - (before[1][name] ?? 0)) / frames]);
  console.log(`${frames} frames, commands a frame:`);
  for (const [name, n] of each.sort((a, b) => b[1] - a[1])) {
    if (n >= 0.05) console.log(`${n.toFixed(1).padStart(10)}  ${name}`);
  }
} finally {
  await browser.close();
  site.stop();
}

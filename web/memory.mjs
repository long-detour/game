// node memory.mjs TREE DIST QUERY...: what the game holds on the card, added up by kind.
const [tree, dist, ...queries] = process.argv.slice(2);
const { open, serve, wait } = await import(`${tree}/web/browser.mjs`);
const spy = () => {
  const held = window.held_ = new Map(); let n = 0;
  const per = { rgba16float: 8, rg11b10ufloat: 4, depth32float: 4, r8unorm: 1, rg8unorm: 2, r16float: 2, rg16float: 4, rgba32float: 16, depth16unorm: 2 };
  const note = (kind, size) => {
    const make = GPUDevice.prototype[kind];
    GPUDevice.prototype[kind] = function (d) {
      const r = make.call(this, d), id = ++n; held.set(id, size(d));
      const gone = r.destroy; r.destroy = function () { held.delete(id); return gone.call(this); };
      return r;
    };
  };
  note('createBuffer', d => ({ name: `buffer ${d.label ?? '?'}`, size: d.size }));
  note('createTexture', d => {
    const s = d.size, [w, h, l] = [s.width ?? s[0], s.height ?? s[1] ?? 1, s.depthOrArrayLayers ?? s[2] ?? 1];
    let all = 0; for (let m = 0; m < (d.mipLevelCount ?? 1); m++) all += Math.max(1, w >> m) * Math.max(1, h >> m);
    return { name: `picture ${w}x${h}x${l} ${d.format} ${d.label ?? ''}`, size: all * l * (per[d.format] ?? 4) * (d.sampleCount ?? 1) };
  });
};
const { address } = await serve(dist);
for (const query of queries) {
  const browser = await open(1920, 1080);
  await browser.call('Page.addScriptToEvaluateOnNewDocument', { source: `(${spy})()` });
  await browser.call('Page.navigate', { url: `${address}?plain&quality=normal&${query}` });
  await wait(25);
  const all = JSON.parse(await browser.evaluate(`JSON.stringify({ all: [...window.held_.values()], js: performance.memory?.usedJSHeapSize })`));
  const sums = new Map(); let total = 0;
  for (const { name, size } of all.all) { const s = sums.get(name) ?? [0, 0]; s[0]++; s[1] += size; sums.set(name, s); total += size; }
  console.log(`MEM ${query}: ${(total / 1e6).toFixed(1)} MB in all, js ${(all.js / 1e6).toFixed(0)}`);
  for (const [name, [many, size]] of [...sums].sort((a, b) => b[1][1] - a[1][1]).slice(0, 28)) console.log(`MEM ${(size / 1e6).toFixed(1)} MB ${many}x ${name}`);
  await browser.close();
}
process.exit(0);

// node order.mjs TREE DIST QUERY: in which order the largest solid pass draws, by what its shader says it is.
const [tree, dist, query] = process.argv.slice(2);
const { open, serve, wait } = await import(`${tree}/web/browser.mjs`);
const spy = () => {
  const code = new WeakMap(), what = new WeakMap(), pass = new WeakMap(), ids = new WeakMap();
  let next = 0, frame = 0; window.passes_ = []; window.pipes_ = {};
  const wrap = (kind, name, f) => { const o = kind.prototype[name]; kind.prototype[name] = function (...a) { const r = o.apply(this, a); try { f(this, a, r); } catch (e) { window.spyError_ = String(e); } return r; }; };
  wrap(GPUDevice, 'createShaderModule', (_, [d], r) => code.set(r, d.code));
  const pipe = ([d], r) => {
    const text = code.get(d.fragment?.module) ?? ''; const id = ++next; what.set(r, id);
    const words = [...new Set([...text.matchAll(/fn\s+(\w+)/g)].map(m => m[1]))];
    window.pipes_[id] = { label: d.label, size: text.length, blend: !!d.fragment?.targets?.some(t => t?.blend), write: d.depthStencil?.depthWriteEnabled, compare: d.depthStencil?.depthCompare, words: [...new Set([...text.matchAll(/long_detour_(?:look_|)(\w+?)_/g)].map(m => m[1]))], discard: /\bdiscard\b/.test(text), track: /kerb|rubber|TRACK|lap/i.test(text) };
  };
  wrap(GPUDevice, 'createRenderPipeline', (_, a, r) => pipe(a, r));
  const later = GPUDevice.prototype.createRenderPipelineAsync;
  GPUDevice.prototype.createRenderPipelineAsync = async function (...a) { const r = await later.apply(this, a); pipe(a, r); return r; };
  wrap(GPUCommandEncoder, 'beginRenderPass', (_, [d], r) => { const p = { label: d.label, runs: [], group: '' }; pass.set(r, p); if (window.keep_) window.passes_.push(p); });
  const idOf = g => { if (!ids.has(g)) ids.set(g, ids.size_ = (ids.size_ ?? 0) + 1); return ids.get(g); };
  wrap(GPURenderPassEncoder, 'setPipeline', (p, [x]) => { pass.get(p).now = what.get(x); });
  wrap(GPURenderPassEncoder, 'setBindGroup', (p, [i, g]) => { if (i === 3 && g) pass.get(p).group = idOf(g); });
  for (const name of ['draw', 'drawIndexed', 'drawIndirect', 'drawIndexedIndirect']) wrap(GPURenderPassEncoder, name, (p, a) => {
    const q = pass.get(p), last = q.runs.at(-1), corners = name.endsWith('Indirect') ? 0 : a[0] * (a[1] ?? 1);
    if (last && last[0] === q.now && last[1] === q.group) { last[2]++; last[3] += corners; } else q.runs.push([q.now, q.group, 1, corners]);
  });
};
const { address } = await serve(dist);
const browser = await open(1920, 1080);
await browser.call('Page.addScriptToEvaluateOnNewDocument', { source: `(${spy})()` });
await browser.call('Page.navigate', { url: `${address}?plain&quality=normal&${query}` });
await wait(0.5);
if (!await browser.started()) console.log('did not start');
await wait(25);
await browser.evaluate('window.keep_ = true');
await wait(4);
const all = JSON.parse(await browser.evaluate(`(() => { window.keep_ = false; const big = window.passes_.filter(p => /opaque/.test(p.label ?? '')); const most = Math.max(...big.map(p => p.runs.length)); const one = big.find(p => p.runs.length === most); return JSON.stringify({ error: window.spyError_, labels: [...new Set(window.passes_.map(p => p.label))], one, pipes: window.pipes_ }); })()`));
console.log('passes', all.labels.join(' | '), all.error ?? '');
for (const [id, group, draws, corners] of all.one.runs) { const p = all.pipes[id] ?? {}; console.log(`draws ${draws} tri ${Math.round(corners / 3)} group ${group} pipe ${id} ${p.label} ${p.size} ${p.discard ? 'DISCARD' : ''} ${(p.words ?? []).join(',')}`); }
await browser.close(); process.exit(0);

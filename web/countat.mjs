// node countat.mjs TREE DIST FROM QUERY...: what a frame asks of the card at any address, as web/speed.mjs counts it. One at a time.
import { readFile } from 'node:fs/promises';
const [tree, dist, from, ...queries] = process.argv.slice(2);
const { open, serve, wait } = await import(`${tree}/web/browser.mjs`);
const counter = await readFile(`${tree}/web/count.js`, 'utf8');
const served = dist.startsWith('http') ? dist : await serve(dist);
const address = typeof served === 'string' ? served : served.address ?? served.url;
for (const query of queries) {
  const browser = await open(960, 540);
  try {
    await browser.call('Page.addScriptToEvaluateOnNewDocument', { source: `${counter}(${JSON.stringify({ from: +from, every: 20 })})` });
    await browser.call('Page.navigate', { url: `${address}?plain&quality=normal&${query}` });
    await wait(0.5);
    if (!await browser.started()) throw new Error('did not start');
    const { log, wrong } = JSON.parse(await browser.evaluate(`countUntil(${+from + 21})`));
    if (wrong) throw new Error(wrong);
    const mean = key => { const v = log.map(f => f[key]).filter(x => x !== undefined); return Math.round(v.reduce((a, b) => a + b, 0) / v.length * 100) / 100; };
    console.log(query.padEnd(44), ['draws', 'triangles', 'solid', 'blended', 'groups', 'bytes'].map(k => `${k} ${mean(k)}`).join('  '));
  } catch (error) { console.log(query, 'failed:', error.message); } finally { await browser.close(); }
}
process.exit(0);

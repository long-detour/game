// Where the processor's time goes, by function: for a build with names (`NAMES=1 web/build.sh`).
// Nothing is drawn, so it's only the game's own work, and this computer's: compare shares, not times.
// node web/profile.mjs DIST [--quality high] [--try nomirror] [--at 60] [--seconds 20] [--lines 45]
import { parseArgs } from 'node:util';
import { open, serve, wait } from './browser.mjs';

const { values, positionals: [dist] } = parseArgs({
  allowPositionals: true,
  options: {
    quality: { type: 'string', default: 'high' }, try: { type: 'string', default: '' },
    at: { type: 'string', default: '60' }, seconds: { type: 'string', default: '20' },
    lines: { type: 'string', default: '45' },
  },
});
if (!dist) throw new Error('node web/profile.mjs DIST');

/** Milliseconds of each function: alone, and with all it calls. */
function sums({ nodes, samples, timeDeltas }) {
  const byId = new Map(nodes.map(node => [node.id, node]));
  for (const node of nodes) for (const child of node.children ?? []) byId.get(child).parent = node;
  const alone = new Map();
  const withAll = new Map();
  const add = (sum, name, ms) => sum.set(name, (sum.get(name) ?? 0) + ms);
  samples.forEach((id, i) => {
    const ms = timeDeltas[i] / 1000;
    let node = byId.get(id);
    add(alone, node.callFrame.functionName || '(no name)', ms);
    // A function that calls itself counts once.
    const seen = new Set();
    for (; node; node = node.parent) seen.add(node.callFrame.functionName || '(no name)');
    for (const name of seen) add(withAll, name, ms);
  });
  return { alone, withAll };
}

function print(title, sum, frames) {
  console.log(`\n${title}, ms a frame`);
  const most = [...sum].sort((a, b) => b[1] - a[1]).slice(0, Number(values.lines));
  for (const [name, ms] of most) console.log(`${(ms / frames).toFixed(3).padStart(8)}  ${name.slice(0, 170)}`);
}

const site = await serve(dist);
const browser = await open(960, 540);
try {
  await browser.call('Page.addScriptToEvaluateOnNewDocument', { source: `
    window.frames_ = 0;
    window.draw_(false);
    (function tick() { window.frames_++; requestAnimationFrame(tick); })();` });
  const asks = `plain&scale=1&quality=${values.quality}&try=${values.try}&at=${values.at}&auto`;
  await browser.call('Page.navigate', { url: `${site.address}?${asks}` });
  await wait(0.5);
  if (!await browser.started()) throw new Error('The game did not start');
  await wait(5);
  await browser.call('Profiler.enable');
  await browser.call('Profiler.setSamplingInterval', { interval: 500 });
  const before = await browser.evaluate('window.frames_');
  await browser.call('Profiler.start');
  await wait(Number(values.seconds));
  const { profile } = await browser.call('Profiler.stop');
  const frames = await browser.evaluate('window.frames_') - before;
  const { alone, withAll } = sums(profile);
  console.log(`${frames} frames in ${values.seconds} s`);
  print('Alone', alone, frames);
  print('With all they call', withAll, frames);
} finally {
  await browser.close();
  site.stop();
}

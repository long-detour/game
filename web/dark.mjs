// node web/dark.mjs OUT DIST...: normal to low while driving at the track, for each build.
import { mkdir, writeFile } from 'node:fs/promises';
import { join, resolve } from 'node:path';
import { open, serve, wait } from './browser.mjs';
import { FLAGS, source } from './virtual-mac.mjs';
const [out, ...dists] = process.argv.slice(2);
await mkdir(out, { recursive: true });
for (const dist of dists) {
  const site = await serve(resolve(dist));
  const browser = await open(1280, 720, { card: true, more: FLAGS });
  try {
    await browser.call('Page.addScriptToEvaluateOnNewDocument', { source });
    await browser.call('Page.navigate', { url: `${site.address}?scale=1&quality=normal&auto&place=track&car=racer` });
    await wait(1);
    await Promise.race([browser.started(), wait(70)]);
    await wait(9);
    const sizes = [];
    const shot = async name => { const png = await browser.page(); sizes.push(`${name} ${(png.length / 1000) | 0} kB`); await writeFile(join(out, `${dist}-${name}.png`), png); };
    await shot('normal');
    await browser.evaluate(`import('./quality.js').then(q => { q.choose('low'); })`);
    await wait(3);
    await shot('low');
    await browser.evaluate(`import('./quality.js').then(q => { q.choose('normal'); })`);
    await wait(3);
    await shot('again');
    console.log(`DARK ${dist}: ${sizes.join(', ')}`);
  } catch (error) { console.log(`DARK ${dist}: failed ${error.message}`); }
  await browser.close();
  site.stop();
}
process.exit(0);

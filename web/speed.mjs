// Counts what a frame of the game asks of the graphics card, in a few places along the road, and
// compares it with main and with the limits in speed.json. The same build gives the same numbers
// every time, to about one percent, on any computer: see count.js. How dear each pixel is it can't
// see; that takes a real graphics card.
// node web/speed.mjs [dist] [main's dist]     needs Node 22+ and chromium (or CHROMIUM=path)
// node web/speed.mjs [dist] --quality high    what another graphics setting asks for, beside normal
import { createHash } from 'node:crypto';
import { existsSync } from 'node:fs';
import { appendFile, readFile, readdir, stat, writeFile } from 'node:fs/promises';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { parseArgs } from 'node:util';
import { gzipSync } from 'node:zlib';
import { open, serve, wait } from './browser.mjs';
import { NAMES } from './names.js';
import { MEASURES, limitsAt, show, tooMuch } from './limits.mjs';
import { MILE, address as asks, scenes } from './scenes.js';

const { values: { quality }, positionals } = parseArgs({ allowPositionals: true, options: { quality: { type: 'string' } } });
const [dist = 'dist', mainDist = 'target/main-dist'] = positionals;
if (quality && !NAMES.includes(quality)) throw new Error(`No such setting: ${quality}. There are ${NAMES.join(', ')}.`);
const FRAMES = 60;
const EVERY = 20;
const KEPT = 'counts.json';
/** The first frame that counts. A crash comes after some 200. */
const first = ({ crash }) => (crash ? 170 : 60);

const files = await readdir(new URL('../crates/road/src/miles/', import.meta.url));
const miles = files.filter(name => /^mile_\d+\.rs$/.test(name)).length;

const mean = (log, key) => {
  const values = log.map(frame => frame[key]).filter(value => value !== undefined);
  return values.reduce((sum, value) => sum + value, 0) / values.length;
};

const readJson = async file => JSON.parse(await readFile(file, 'utf8'));
const counter = await readFile(new URL('count.js', import.meta.url), 'utf8');

async function look(address, place) {
  const { name } = place;
  const from = first(place);
  const browser = await open(960, 540);
  try {
    const source = `${counter}(${JSON.stringify({ from, every: EVERY })})`;
    await browser.call('Page.addScriptToEvaluateOnNewDocument', { source });
    await browser.call('Page.navigate', { url: `${address}?plain&${asks(place)}` });
    await wait(0.5);
    if (!await browser.started()) throw new Error('The game did not start');
    const { log, wrong } = JSON.parse(await browser.evaluate(`countUntil(${from + FRAMES})`));
    if (wrong) throw new Error(`${name}: the counting itself went wrong: ${wrong}`);
    // Nothing at all is below every limit, and would pass.
    if (log.some(frame => !frame.draws)) throw new Error(`${name}: the game stopped drawing`);
    const keys = Object.keys(MEASURES).filter(key => key !== 'download');
    // Too different from one computer to the next to hold anybody to it, but good to know.
    const slow = log.map(frame => frame.ms).sort((a, b) => a - b);
    const [usual, slowest] = [slow[slow.length >> 1], slow.at(-1)].map(ms => ms.toFixed(1));
    console.log(`${name}, after ${Math.round(performance.now() / 1000)} s: the processor took ${usual} ms a frame, ${slowest} ms for the slowest`);
    return Object.fromEntries(keys.map(key => [key, mean(log, key)]));
  } finally {
    await browser.close();
  }
}

/** On a busy computer a browser without a graphics card gets stuck now and then: once more, then. */
async function count(address, place) {
  for (let tries = 2; ; tries -= 1) {
    const late = wait(90).then(() => { throw new Error(`${place.name}: no answer in 90 seconds`); });
    try {
      return await Promise.race([look(address, place), late]);
    } catch (error) {
      if (tries === 1) throw error;
      console.log(`${error.message}; once more`);
    }
  }
}

// Two at a time: more, and they wait for each other's processors.
let free = 2;
const waiting = [];
async function inTurn(job) {
  if (free > 0) free -= 1;
  else await new Promise(done => waiting.push(done));
  try {
    return await job();
  } finally {
    if (waiting.length) waiting.shift()();
    else free += 1;
  }
}

/** Says what was counted, and how: a count is only as good as before if none of that has changed. */
const print = place => createHash('sha256').update([counter, asks(place), first(place), FRAMES, EVERY].join()).digest('hex');

/** What a build loads before it starts, by what's in it, and the bytes of each as they're sent. */
async function filesOf(folder) {
  const wasm = await readFile(join(folder, 'game_bg.wasm'));
  // A player gets one of the cars, and the race track's own only there: see beside.js. Counted is what everybody starts with.
  const { FILES = {} } = await import(pathToFileURL(resolve(folder, 'beside-list.js'))).catch(() => ({}));
  const others = Object.entries(FILES).filter(([name]) => name.startsWith('track/') || name.startsWith('car/') && !name.startsWith('car/ironvale'));
  const left = new Set(others.map(([, [file]]) => file));
  const names = (await readdir(join(folder, 'beside')).catch(() => [])).filter(name => !left.has(name));
  const beside = names.map(async name => [name, (await stat(join(folder, 'beside', name))).size]);
  return new Map([[createHash('sha256').update(wasm).digest('hex'), gzipSync(wasm).length], ...await Promise.all(beside)]);
}

/**
 * Everything about one build: a place's name and its counts, and the size of the download. The
 * counts stay in its folder, so main's are there already when a pull request compares with them.
 */
async function measure(folder, places) {
  const wasm = await readFile(join(folder, 'game_bg.wasm'));
  const sizes = [...(await filesOf(folder)).values()];
  const build = createHash('sha256').update(wasm).digest('hex');
  const kept = await readJson(join(folder, KEPT)).catch(() => ({}));
  const known = kept.build === build ? kept.counts : {};
  const { address, stop } = await serve(folder);
  const counts = await Promise.all(places.map(async place =>
    [place.name, known[print(place)] ??= await inTurn(() => count(address, place))]));
  stop();
  await writeFile(join(folder, KEPT), JSON.stringify({ build, counts: known }));
  return new Map([...counts, ['download', { download: sizes.reduce((sum, size) => sum + size, 0) / 2 ** 20 }]]);
}

/** How many miles the road of a build has: build.sh writes it into scenes.js. */
async function milesOf(folder) {
  const text = await readFile(join(folder, 'scenes.js'), 'utf8').catch(() => '');
  return Number(/MILES = (\d+);/.exec(text)?.[1]);
}

function table(mine, main, limits, names = ['main', 'here', 'limit']) {
  const lines = [`| place | what | ${names.join(' | ')} |`, '|---|---|---:|---:|---:|'];
  for (const [place, counts] of mine) {
    for (const [key, value] of Object.entries(counts)) {
      const before = main?.get(place)?.[key];
      const cells = [place, MEASURES[key].name, before === undefined ? '' : show(before), show(value), show(limitsAt(place, limits)[key])];
      lines.push(`| ${cells.join(' | ')} |`);
    }
  }
  return lines.join('\n');
}

// The places of `?bench`; one crash is enough here, as they differ little in what is drawn. Each
// takes about half a minute, most of it for the shaders.
const places = scenes(miles).filter(({ crash, clock }) => !clock && (!crash || crash === 'car'));
const limits = await readJson(new URL('speed.json', import.meta.url));
if (quality) {
  // No crash: what's drawn in one differs little. Nothing here is too much, it's only good to know.
  const some = places.filter(({ crash }) => !crash);
  const other = some.map(place => ({ ...place, name: `${place.name}, ${quality}`, quality }));
  const counted = await measure(dist, [...some, ...other]);
  const of = these => new Map(these.map(({ name }, i) => [some[i].name, counted.get(name)]));
  console.log(table(of(other), of(some), limits, ['normal', quality, 'limit of normal']));
  process.exit();
}
const hasMain = existsSync(join(mainDist, 'game_bg.wasm'));
if (!hasMain) console.log(`No build of main in ${mainDist}, so only the limits in web/speed.json hold.`);
// On a longer road dusk and night come later, so only the first mile still looks the same. The rest
// has its limits, and no main to be compared with.
const same = hasMain && await milesOf(mainDist) === miles;
const common = same ? places : places.filter(({ at }) => at < MILE);
if (hasMain && !same) console.log('The road of main has another length: only the first mile is compared with it.');
const [mine, main] = await Promise.all([measure(dist, places), hasMain && measure(mainDist, common)]);
const mainLimits = existsSync(join(mainDist, 'speed.json')) && await readJson(join(mainDist, 'speed.json'));

const report = table(mine, main || undefined, limits);
if (hasMain) {
  const [here, before] = await Promise.all([filesOf(dist), filesOf(mainDist)]);
  const anew = [...here].filter(([file]) => !before.has(file)).reduce((sum, [, size]) => sum + size, 0);
  console.log(`Whoever played main's build loads ${show(anew / 2 ** 20)} MB again after this, of ${show(mine.get('download').download)}.`);
}
console.log(report);
if (process.env.GITHUB_STEP_SUMMARY) {
  await appendFile(process.env.GITHUB_STEP_SUMMARY, `### What a frame asks for\n\n${report}\n`);
}
const problems = [...mine].flatMap(([place, counted]) =>
  tooMuch({ place, counted, main: main ? main.get(place) : undefined, limits, mainLimits }));
for (const problem of problems) console.error(problem);
process.exit(problems.length ? 1 : 0);

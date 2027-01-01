// Opens dist/ in headless Chromium with WebGPU in software, drives off with the keyboard, takes
// pictures, and fails if the car doesn't move, the sound doesn't start or an error shows up. Then it
// opens it in a browser without WebGPU, which must be told so kindly. `quick` leaves out the slide,
// the radio and photo mode: on GitHub's machines a frame takes seconds.
// node web/shot.mjs [out-prefix] [WxH] [frames] [quick]   needs Node 22+ and chromium (or CHROMIUM=path)
import { writeFile } from 'node:fs/promises';
import { open, serve, wait } from './browser.mjs';

const [prefix = 'web', size = '640x360', count = '60', quick] = process.argv.slice(2);
const [width, height] = size.split('x').map(Number);
const site = await serve(new URL('../dist/', import.meta.url).pathname);
const problems = [];

const without = await open(width, height, { webgpu: false });
await without.call('Page.navigate', { url: site.address });
// On a busy computer it takes a while to say so.
let told = '';
for (let i = 0; i < 60 && !/WebGPU/.test(told); i++) {
  await wait(0.5);
  told = await without.evaluate("document.getElementById('loading')?.innerText ?? ''");
}
await writeFile(`${prefix}-no-webgpu.png`, await without.page());
if (!/WebGPU/.test(told) || !/Chrome/.test(told)) problems.push(`Without WebGPU the page says: ${told}`);
await without.close();

const browser = await open(width, height);
const { call, evaluate, key, used } = browser;
const finish = async code => {
  await browser.close();
  site.stop();
  process.exit(code);
};
const report = async () => {
  const errors = JSON.parse(await evaluate('JSON.stringify(window.errors_)'));
  // winit leaves its loop by throwing; that isn't an error.
  problems.push(...errors.filter(text => !text.includes('control flow')).slice(0, 3));
  for (const problem of problems) console.error(problem);
  return problems.length ? 1 : 0;
};
const deadline = setTimeout(() => { console.error('Gave up after 8 minutes'); finish(1); }, 480_000);
const picture = async name => {
  const data = await browser.picture();
  await writeFile(`${prefix}-${name}.png`, data);
  return data.toString('base64');
};
// The mean brightness, 0 to 255, of a part of a picture; its edges as fractions of the whole.
const brightness = async (data, [left, right, top, bottom]) => {
  const expression = `(async () => {
    const picture = await createImageBitmap(await (await fetch('data:image/png;base64,${data}')).blob());
    const { width, height } = picture;
    const paint = new OffscreenCanvas(width, height).getContext('2d');
    paint.drawImage(picture, 0, 0);
    const from = [width * ${left}, height * ${top}].map(Math.round);
    const size = [width * ${right - left}, height * ${bottom - top}].map(Math.round);
    const { data } = paint.getImageData(...from, ...size);
    return data.reduce((sum, value, i) => i % 4 === 3 ? sum : sum + value, 0) / (data.length / 4 * 3);
  })()`;
  return (await call('Runtime.evaluate', { expression, awaitPromise: true })).result?.value;
};
// Counts drawn frames: on a slow computer, seconds say little.
const frames = async count => {
  const from = await evaluate('window.frames_');
  let [seen, since] = [from, Date.now()];
  while (seen < from + count) {
    await wait(0.2);
    const now = await evaluate('window.frames_');
    if (now !== seen) [seen, since] = [now, Date.now()];
    if (Date.now() - since > 120_000) {
      console.error('No frame for two minutes');
      await finish(1);
    }
  }
};

// Esc opens the menu, and Esc again drives on.
const menu = async () => {
  for (const [state, name] of [[2, 'open'], [0, 'close']]) {
    await key('keyDown', 'Escape', 27);
    await key('keyUp', 'Escape', 27);
    if (await evaluate('window.longDetourFront()') !== state) problems.push(`Esc does not ${name} the menu`);
  }
};

const began = Date.now();
// Counts frames, and listens in on what the game tells the sound: speed comes first.
await call('Page.addScriptToEvaluateOnNewDocument', { source: `
  window.frames_ = 0;
  (function tick() { window.frames_++; requestAnimationFrame(tick); })();
  let tell;
  Object.defineProperty(window, 'longDetourSound', {
    get: () => (...drive) => {
      window.speed_ = drive[0];
      // The most since it was last set to 0: once somebody asks, the car may stand again.
      window.slip_ = Math.max(window.slip_ ?? 0, drive[4], drive[5]);
      tell(...drive);
    },
    set: real => { tell = real; },
  });
  // A picture saved in photo mode is a blob first.
  const link = URL.createObjectURL;
  URL.createObjectURL = blob => {
    window.saved_ = blob;
    return link.call(URL, blob);
  };
  window.errors_ = [];
  window.addEventListener('error', event => window.errors_.push(event.message));
  // A shader that doesn't compile, for one, is only heard of here.
  const ask = GPUAdapter.prototype.requestDevice;
  GPUAdapter.prototype.requestDevice = async function (...a) {
    const device = await ask.apply(this, a);
    device.addEventListener('uncapturederror', ({ error }) => window.errors_.push(error.message.slice(0, 600)));
    return device;
  };` });
// The start of the road, without the title before it.
await call('Page.navigate', { url: `${site.address}?scale=1&at=6` });
await wait(1);
if (!await browser.started()) await finish(1);
console.log(`ready after ${((Date.now() - began) / 1000).toFixed(1)} s`);
const loaded = await used();
console.log(`starting took ${loaded.game.toFixed(1)} s of the game's own work`);
// Only the pictures are drawn; everything else goes on as it does for a player. A drawn frame takes
// half a minute on GitHub's machines.
await browser.draw(false);
await frames(4);
const first = await picture('start');
// The gravel right of the car, wet from the rain. It's 47 to 50 with the ground's photographs and 6
// without them: see `layers` in game/src/look/photo.rs.
const gravel = await brightness(first, [0.83, 0.92, 0.77, 0.84]);
console.log(`the gravel's brightness: ${gravel?.toFixed(0)} of 255`);
if (!(gravel > 25)) problems.push('The ground is black: its photographs are missing');

await key('keyDown', 'ArrowUp', 38);
const start = Date.now();
const before = await used();
await frames(Number(count));
const after = await used();
console.log(`the game's own work: ${((after.game - before.game) * 1000 / Number(count)).toFixed(1)} ms a frame`);
console.log(`${(Number(count) * 1000 / (Date.now() - start)).toFixed(1)} frames a second, without drawing them`);
await picture('driving');
const speed = await evaluate('window.speed_');
console.log(`speed ${(speed * 3.6).toFixed(0)} km/h`);
if (!(speed > 1)) problems.push('The car does not move');
const sound = await evaluate('window.longDetourSoundState()');
if (sound !== 'running') problems.push(`The sound is ${sound}`);
if (quick) {
  await menu();
  await finish(await report());
}
// Several keys at once: gas, right and handbrake must turn the car, and must not scroll the page.
await evaluate('window.slip_ = 0');
await key('keyDown', 'ArrowRight', 39);
await key('keyDown', 'Space', 32);
await frames(20);
await picture('sliding');
for (const [name, code] of [['ArrowUp', 38], ['ArrowRight', 39], ['Space', 32]]) await key('keyUp', name, code);
const slip = await evaluate('window.slip_');
if (!(slip > 0.1)) problems.push(`Gas, right and handbrake together don't slide (${slip})`);
await key('keyDown', 'KeyE', 69);
await key('keyUp', 'KeyE', 69);
await frames(4);
await picture('radio');
if (await evaluate('window.longDetourStation()') !== 1) problems.push('E does not turn the radio on');
// Photo mode: time stops, later in the evening, and the picture is saved.
const press = async (name, code) => { await key('keyDown', name, code); await frames(2); await key('keyUp', name, code); };
await press('KeyP', 80);
await key('keyDown', 'Digit2', 50);
await frames(12);
await key('keyUp', 'Digit2', 50);
await picture('photo-mode');
await evaluate('window.saved_ = null, 0');
// The game takes this one itself, so it has to be drawn.
await browser.draw(true);
await press('Enter', 13);
for (const since = Date.now(); !await evaluate('!!window.saved_') && Date.now() - since < 90_000;) await wait(0.5);
await browser.draw(false);
const saved = await evaluate('window.saved_ ? window.saved_.size : 0');
console.log(`photo mode saved ${(saved / 1000).toFixed(0)} kB`);
if (!(saved > 10_000)) problems.push('Photo mode does not save a picture');
await press('KeyP', 80);
await menu();
if (await evaluate('scrollX + scrollY')) problems.push('The keys scroll the page');
clearTimeout(deadline);
await finish(await report());

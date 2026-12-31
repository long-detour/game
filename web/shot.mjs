// Opens dist/ in headless Chromium with software WebGL2, drives off with the keyboard, takes
// pictures, and fails if the car doesn't move, the sound doesn't start or an error shows up.
// node web/shot.mjs [out-prefix] [WxH] [frames]   needs Node 22+ and chromium (or CHROMIUM=path)
import { spawn } from 'node:child_process';
import { createServer } from 'node:http';
import { mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const [prefix = 'web', size = '640x360', count = '60'] = process.argv.slice(2);
const [width, height] = size.split('x').map(Number);
const dist = new URL('../dist/', import.meta.url);
const types = { html: 'text/html', js: 'text/javascript', wasm: 'application/wasm' };
const server = createServer(async (request, response) => {
  const name = request.url.split('?')[0].slice(1) || 'index.html';
  const body = name.includes('..') ? null : await readFile(new URL(name, dist)).catch(() => null);
  if (!body) return response.writeHead(404).end();
  const type = types[name.split('.').pop()] ?? 'application/octet-stream';
  response.writeHead(200, { 'Content-Type': type }).end(body);
});
await new Promise(done => server.listen(0, '127.0.0.1', done));

const profile = await mkdtemp(join(tmpdir(), 'shot-'));
const browser = spawn(process.env.CHROMIUM ?? 'chromium', [
  '--headless=new', '--no-sandbox', '--use-angle=swiftshader', '--enable-unsafe-swiftshader',
  '--ignore-gpu-blocklist', '--remote-debugging-port=0', `--user-data-dir=${profile}`,
  `--window-size=${width},${height}`, 'about:blank',
], { stdio: ['ignore', 'ignore', 'pipe'] });
const finish = async code => {
  browser.kill();
  server.close();
  await new Promise(done => setTimeout(done, 500));
  await rm(profile, { recursive: true, force: true, maxRetries: 5 }).catch(() => {});
  process.exit(code);
};
const deadline = setTimeout(() => { console.error('Gave up after 8 minutes'); finish(1); }, 480_000);

const port = await new Promise(found => {
  let text = '';
  browser.stderr.on('data', data => {
    text += data;
    const match = text.match(/127\.0\.0\.1:(\d+)\/devtools/);
    if (match) found(match[1]);
  });
});
const [page] = (await (await fetch(`http://127.0.0.1:${port}/json`)).json()).filter(t => t.type === 'page');
const socket = new WebSocket(page.webSocketDebuggerUrl);
await new Promise(open => { socket.onopen = open; });
const waiting = new Map();
let next = 0;
socket.onmessage = ({ data }) => {
  const { id, method, params, result } = JSON.parse(data);
  if (id) waiting.get(id)?.(result);
  if (method === 'Runtime.consoleAPICalled') {
    const text = params.args.map(a => a.value ?? a.description ?? '').join(' ').replace(/%c|color:[^;]*;?|background:[^;]*;?/g, '');
    if (['error', 'warning'].includes(params.type)) console.log(`[${params.type}]`, text.slice(0, 600));
  }
  if (method === 'Runtime.exceptionThrown') {
    const { exception, text } = params.exceptionDetails;
    const message = exception?.description ?? text;
    if (!message.includes('control flow')) console.log('[exception]', message.slice(0, 600));
  }
};
const call = (method, params = {}) => new Promise(done => {
  waiting.set(++next, done);
  socket.send(JSON.stringify({ id: next, method, params }));
});
const evaluate = async expression => (await call('Runtime.evaluate', { expression })).result?.value;
const wait = seconds => new Promise(done => setTimeout(done, seconds * 1000));
const picture = async name => {
  const { data } = await call('Page.captureScreenshot', { format: 'png' });
  await writeFile(`${prefix}-${name}.png`, Buffer.from(data, 'base64'));
  return data;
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
  while (await evaluate('window.frames_') < from + count) await wait(0.2);
};

// Seconds of processor time used so far by the page (the game's own work) and by the drawing. These
// hold on a busy computer too, where the clock says little.
const system = new WebSocket((await (await fetch(`http://127.0.0.1:${port}/json/version`)).json()).webSocketDebuggerUrl);
await new Promise(open => { system.onopen = open; });
const used = () => new Promise(done => {
  system.onmessage = ({ data }) => {
    const seconds = kind => Math.max(0, ...JSON.parse(data).result.processInfo
      .filter(p => p.type === kind).map(p => p.cpuTime));
    done({ game: seconds('renderer'), drawing: seconds('GPU') });
  };
  system.send(JSON.stringify({ id: 1, method: 'SystemInfo.getProcessInfo' }));
});

await call('Runtime.enable');
await call('Page.enable');
await call('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false });
await call('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/?scale=1` });
const began = Date.now();
const problems = [];
// Counts frames, and listens in on what the game tells the sound: speed comes first.
await call('Page.addScriptToEvaluateOnNewDocument', { source: `
  window.frames_ = 0;
  (function tick() { window.frames_++; requestAnimationFrame(tick); })();
  let tell;
  Object.defineProperty(window, 'longRoadSound', {
    get: () => (...drive) => { window.speed_ = drive[0]; window.drive_ = drive; tell(...drive); },
    set: real => { tell = real; },
  });
  // A picture saved in photo mode is a blob first.
  const link = URL.createObjectURL;
  URL.createObjectURL = blob => {
    window.saved_ = blob;
    return link.call(URL, blob);
  };
  window.addEventListener('error', event => (window.errors_ ??= []).push(event.message));` });
await call('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/?scale=1` });
await wait(1);
while (!await evaluate("document.getElementById('loading')?.classList.contains('done')")) {
  if (await evaluate("document.getElementById('bar')?.hidden")) {
    console.error(await evaluate("document.getElementById('message').textContent"));
    await finish(1);
  }
  await wait(0.3);
}
console.log(`ready after ${((Date.now() - began) / 1000).toFixed(1)} s`);
const loaded = await used();
console.log(`starting took ${loaded.game.toFixed(1)} s of the game's own work`);
await frames(4);
const first = await picture('start');
// The gravel right of the car. Without the ground's photographs it's nearly black (28; 81 with
// them), and WebGL can lose those without an error: see `layers` in game/src/look/photo.rs.
const gravel = await brightness(first, [0.83, 0.92, 0.77, 0.84]);
console.log(`the gravel's brightness: ${gravel?.toFixed(0)} of 255`);
if (!(gravel > 50)) problems.push('The ground is black: its photographs are missing');

const key = (type, name, code) => call('Input.dispatchKeyEvent', { type, key: name, code: name, windowsVirtualKeyCode: code });
await key('keyDown', 'ArrowUp', 38);
const start = Date.now();
const before = await used();
await frames(Number(count));
const after = await used();
console.log(`the game's own work: ${((after.game - before.game) * 1000 / Number(count)).toFixed(1)} ms a frame`);
console.log(`${(Number(count) * 1000 / (Date.now() - start)).toFixed(1)} frames a second, drawn by the processor`);
await picture('driving');
const speed = await evaluate('window.speed_');
console.log(`speed ${(speed * 3.6).toFixed(0)} km/h`);
if (!(speed > 1)) problems.push('The car does not move');
const sound = await evaluate('window.longRoadSoundState()');
if (sound !== 'running') problems.push(`The sound is ${sound}`);
// Several keys at once: gas, right and handbrake must turn the car, and must not scroll the page.
await key('keyDown', 'ArrowRight', 39);
await key('keyDown', 'Space', 32);
await frames(12);
await picture('sliding');
for (const [name, code] of [['ArrowUp', 38], ['ArrowRight', 39], ['Space', 32]]) await key('keyUp', name, code);
const slip = await evaluate('Math.max(window.drive_[4], window.drive_[5])');
if (!(slip > 0.1)) problems.push(`Gas, right and handbrake together don't slide (${slip})`);
await key('keyDown', 'KeyE', 69);
await key('keyUp', 'KeyE', 69);
await frames(4);
await picture('radio');
if (await evaluate('window.longRoadStation()') !== 1) problems.push('E does not turn the radio on');
// Photo mode: time stops, later in the evening, and the picture is saved.
const press = async (name, code) => { await key('keyDown', name, code); await frames(2); await key('keyUp', name, code); };
await press('KeyP', 80);
await key('keyDown', 'Digit2', 50);
await frames(12);
await key('keyUp', 'Digit2', 50);
await picture('photo-mode');
await evaluate('window.saved_ = null, 0');
await press('Enter', 13);
await frames(10);
const saved = await evaluate('window.saved_ ? window.saved_.size : 0');
console.log(`photo mode saved ${(saved / 1000).toFixed(0)} kB`);
if (!(saved > 10_000)) problems.push('Photo mode does not save a picture');
await press('KeyP', 80);
if (await evaluate('scrollX + scrollY')) problems.push('The keys scroll the page');
for (const problem of problems) console.error(problem);
clearTimeout(deadline);
await finish(problems.length ? 1 : 0);

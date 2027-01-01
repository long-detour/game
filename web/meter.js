// How it runs, over the picture while one drives: I switches it on and off, or Settings. Frames a second and
// a line for each frame, so that a late one is seen; what the graphics card takes; what's drawn; and how long
// a key takes to show. Nothing is measured while it's off.
import { measure, time as timeCard } from './card.js';
import { make } from './parts.js';
import { quality } from './quality.js';

const KEPT = 'long-detour meter';
// Ms from the bottom to the top of the lines, and from which on a frame is late, and a jolt.
const [HIGH, LATE, JOLT] = [50, 25, 40];
const COLOURS = { good: '#8fd694', late: '#f5c451', jolt: '#ff6b5e' };
const [WIDE, TALL] = [240, 44];
const DRIVES = ['KeyW', 'KeyA', 'KeyS', 'KeyD', 'ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight', 'Space'];

let on = false;
let box, text, lines, pen;
let column = 0;
let last = 0;
// Since the words were last written.
let gaps = [];
let cards = [];
let since = 0;
// The key that's waited for: when it was pressed, and how many frames have begun since.
let pressed;
let answer;

export const shown = () => on;

/** What the words say of some frames: how long each came after the one before, and the card's time for each. */
export function sum(all, card) {
  const long = all.reduce((a, b) => a + b, 0);
  const known = card.filter(one => one !== undefined);
  return {
    fps: long ? Math.round(all.length * 1000 / long) : 0,
    longest: Math.round(Math.max(0, ...all)),
    card: known.length ? known.reduce((a, b) => a + b, 0) / known.length : undefined,
  };
}

export const colour = gap => COLOURS[gap > JOLT ? 'jolt' : gap > LATE ? 'late' : 'good'];

function build() {
  box = make(document.body, 'div', { id: 'meter' });
  box.setAttribute('aria-hidden', 'true');
  box.style.cssText = `position:fixed;left:12px;top:12px;width:${WIDE}px;padding:8px 10px;border-radius:8px;z-index:8;`
    + 'background:#0b0d10c0;color:#f2ede4;font:12px/1.5 ui-monospace,Menlo,Consolas,monospace;white-space:pre;pointer-events:none';
  text = make(box, 'div');
  const fine = Math.min(devicePixelRatio || 1, 2);
  lines = make(box, 'canvas', { width: WIDE * fine, height: TALL * fine });
  lines.style.cssText = `display:block;width:${WIDE}px;height:${TALL}px;margin-top:4px`;
  pen = lines.getContext('2d');
}

/** One line for this frame, over the oldest; the gap after it shows where now is. */
function draw(gap) {
  const step = lines.width / WIDE;
  const high = Math.min(gap / HIGH, 1) * lines.height;
  pen.clearRect(column * step, 0, step * 6, lines.height);
  pen.fillStyle = colour(gap);
  pen.fillRect(column * step, lines.height - high, step, high);
  column = (column + 1) % WIDE;
}

function write() {
  const { fps, longest, card } = sum(gaps, cards.map(frame => frame.card));
  const canvas = document.getElementById('game');
  text.textContent = [
    `${fps} frames a second, longest ${longest} ms`,
    `graphics card ${card === undefined ? 'not known here' : `${card.toFixed(1)} ms`}`,
    `${canvas.width} x ${canvas.height}, ${quality()}`,
    `key to picture ${answer === undefined ? 'press one' : `about ${Math.round(answer)} ms`}`,
  ].join('\n');
}

function tick(now) {
  if (!on) return;
  requestAnimationFrame(tick);
  // The frame that answers begins after the key, and is on the screen when the one after that begins.
  if (pressed && now >= pressed.at && ++pressed.frames === 2) {
    answer = now - pressed.at;
    pressed = undefined;
  }
  // A hidden page gets no frames; that's no jolt.
  if (last && !document.hidden) {
    const frame = {};
    timeCard(frame);
    cards.push(frame);
    gaps.push(now - last);
    draw(now - last);
  }
  last = document.hidden ? 0 : now;
  if (now - since > 1000) {
    write();
    [since, gaps, cards] = [now, [], []];
  }
}

const press = event => {
  if (!event.repeat && !pressed && DRIVES.includes(event.code)) pressed = { at: event.timeStamp, frames: 0 };
};

export function show(yes) {
  if (yes === on) return;
  on = yes;
  try { localStorage.setItem(KEPT, yes ? '1' : ''); } catch { /* Then it's off the next time. */ }
  if (!box) build();
  box.hidden = !yes;
  measure(yes);
  [last, since, gaps, cards, pressed, answer] = [0, 0, [], [], undefined, undefined];
  if (yes) {
    text.textContent = 'Counting frames';
    addEventListener('keydown', press, true);
    requestAnimationFrame(tick);
  } else {
    removeEventListener('keydown', press, true);
  }
  dispatchEvent(new Event('long-detour-meter'));
}

/** Once the game is up. */
export function watch() {
  addEventListener('keydown', event => {
    if (event.code === 'KeyI' && !event.repeat && !event.ctrlKey && !event.metaKey && !event.altKey) show(!on);
  });
  let kept = '';
  try { kept = localStorage.getItem(KEPT); } catch { /* Off. */ }
  if (kept) show(true);
}

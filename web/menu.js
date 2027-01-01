// The settings: O, Start on a gamepad, More and then Settings with thumbs, or the button that shows
// while the mouse moves. The game stands still meanwhile (game/src/quality.rs), and what's chosen
// shows at once behind it. It's the browser's own dialog, with its own keys: arrows, and Esc to close.
import { NAMES, quality, choose, byItself } from './quality.js';

const WORDS = {
  low: 'for phones and older laptops',
  normal: 'for an ordinary laptop',
  high: 'for a strong graphics card',
  ultra: 'everything there is, whatever it costs',
};

const STYLE = `
  #menu { color: #fff6e6; background: #1d1420d9; border: 1px solid #fff6e640; border-radius: 14px;
    padding: 18px 22px; font: 16px/1.4 system-ui, sans-serif; max-height: 92vh; overflow: auto; margin: auto auto auto 5vw; }
  #menu::backdrop { background: none; }
  #menu h2 { font-size: 20px; margin: 0 0 8px; }
  #menu fieldset { border: 0; margin: 0; padding: 0; }
  #menu label { display: grid; grid-template-columns: 26px 76px auto; align-items: center; min-height: 44px;
    padding: 0 12px 0 8px; border-radius: 8px; cursor: pointer; text-transform: none; }
  #menu label b { text-transform: capitalize; }
  #menu label:has(:checked) { background: #fff6e626; }
  #menu label:has(:focus-visible) { outline: 2px solid #ffd9a0; }
  #menu input { accent-color: #ffd9a0; width: 18px; height: 18px; margin: 0; }
  #menu p { margin: 10px 8px; font-size: 14px; opacity: .8; }
  #menu button { font: inherit; color: #1a1210; background: #ffd9a0; border: 0; border-radius: 8px; height: 44px; width: 100%; }
  #settings { position: fixed; top: 12px; right: 12px; font: 14px system-ui, sans-serif; color: #fff6e6; background: #0d0a0a70;
    border: 1px solid #fff6e640; border-radius: 8px; padding: 8px 12px; cursor: pointer; opacity: 0; pointer-events: none; transition: opacity .3s; }
  #settings.near { opacity: 1; pointer-events: auto; }`;

const canvas = document.getElementById('game');
const make = (parent, kind, props = {}) => parent.appendChild(Object.assign(document.createElement(kind), props));
make(document.head, 'style', { textContent: STYLE });

const menu = make(document.body, 'dialog', { id: 'menu' });
menu.setAttribute('aria-labelledby', 'menu-title');
make(menu, 'h2', { id: 'menu-title', textContent: 'Graphics' });
const choices = make(menu, 'fieldset');
choices.setAttribute('aria-labelledby', 'menu-title');
const radios = NAMES.map(name => {
  const label = make(choices, 'label');
  const radio = make(label, 'input', { type: 'radio', name: 'quality', value: name });
  make(label, 'b', { textContent: name });
  make(label, 'span', { textContent: WORDS[name] });
  radio.addEventListener('change', () => pick(name));
  return radio;
});
const speed = make(menu, 'p');
make(menu, 'button', { textContent: 'Drive on' }).addEventListener('click', () => menu.close());

/** The chosen one is marked, and has the keys. */
const mark = () => {
  const radio = radios[NAMES.indexOf(quality())];
  radio.checked = true;
  if (menu.open) radio.focus();
};
let since = 0;
let frames = 0;
const recount = () => { [since, frames] = [performance.now(), 0]; speed.textContent = 'Counting frames…'; };
function pick(name) {
  choose(name);
  mark();
  recount();
}

/** How it runs with what's chosen, counted anew every second. */
function count(now) {
  if (!menu.open) return;
  frames++;
  if (now - since >= 1000) {
    const pixels = Math.round(window.longDetourPace().wanted * 100);
    speed.textContent = `${Math.round(frames * 1000 / (now - since))} frames a second`
      + (pixels < 100 ? `, in ${pixels}% of the sharpness to keep up` : '')
      + (byItself() ? '. The game chose low, as normal was too slow here.' : '');
    [since, frames] = [now, 0];
  }
  requestAnimationFrame(count);
}

function open() {
  if (menu.open || !document.getElementById('loading').classList.contains('done')) return;
  document.exitPointerLock?.();
  menu.showModal();
  mark();
  recount();
  requestAnimationFrame(count);
}
menu.addEventListener('close', () => canvas.focus());
// Beside it is out of it. Only once it's a whole click: the press alone would take the keys from the
// game again.
menu.addEventListener('click', event => {
  if (event.target !== menu) return;
  const { left, right, top, bottom } = menu.getBoundingClientRect();
  const { clientX: x, clientY: y } = event;
  if (x < left || x > right || y < top || y > bottom) menu.close();
});
/** The game asks in every frame, and stands still while it's open. */
window.longDetourMenu = () => menu.open;

addEventListener('keydown', event => {
  if (event.code !== 'KeyO' || event.repeat || event.ctrlKey || event.metaKey || event.altKey) return;
  if (menu.open) menu.close();
  else open();
}, { capture: true });

const settings = make(document.body, 'button', { id: 'settings', textContent: 'Settings (O)', tabIndex: -1 });
settings.addEventListener('click', open);
let hide = 0;
addEventListener('pointermove', event => {
  if (event.pointerType !== 'mouse' || document.pointerLockElement) return;
  settings.classList.add('near');
  clearTimeout(hide);
  hide = setTimeout(() => settings.classList.remove('near'), 2500);
});

// On a gamepad: Start opens and closes, the D-pad chooses, the bottom and right buttons close. They
// count when let go, or the game would still see the one that closed the menu.
const [BOTTOM, RIGHT, START, UP, DOWN] = [0, 1, 9, 12, 13];
const held = new Map();
function pads() {
  const all = navigator.getGamepads().filter(pad => pad?.mapping === 'standard');
  for (const pad of all) {
    const before = held.get(pad.index) ?? [];
    const now = pad.buttons.map(button => button.pressed);
    held.set(pad.index, now);
    const released = which => before[which] && !now[which];
    if (released(START)) menu.open ? menu.close() : open();
    else if (menu.open) {
      const step = released(DOWN) - released(UP);
      const next = NAMES[NAMES.indexOf(quality()) + step];
      if (step && next) pick(next);
      if (released(BOTTOM) || released(RIGHT)) menu.close();
    }
  }
  if (all.length) requestAnimationFrame(pads);
  else polling = false;
}
let polling = false;
addEventListener('gamepadconnected', () => {
  if (!polling) requestAnimationFrame(pads);
  polling = true;
});

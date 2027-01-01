// Driving with your thumbs, on phones and tablets: the left one steers, the right one has the pedals.
// The steering goes to the game as a number (game/src/touch.rs). Everything else presses the key it
// would be on a keyboard, so something new that has a key needs one line in BUTTONS.

/** What the small buttons say, and the key each one is. */
const BUTTONS = [
  ['View', 'KeyC'], ['Horn', 'KeyH'], ['Radio', 'KeyE'], ['Road', 'KeyR'], ['Again', 'KeyT'],
];
/** Only there after a tap on MORE, as they'd be in the way. */
const RARE = [['Night', 'KeyN'], ['Ghost', 'KeyG'], ['Photo', 'KeyP']];
const MORE = 'More';
/** In the corner of its own, also on a phone held upright. */
const MENU = ['Menu', 'Escape'];
/** In photo mode, where a thumb anywhere else moves round the car. */
const SHOOT = [
  ['Nearer', 'KeyZ'], ['Earlier', 'Digit1'], ['Fair', 'Digit3'], ['Save', 'Enter'],
  ['Farther', 'KeyX'], ['Later', 'Digit2'], ['Stormy', 'Digit4'], ['Drive on', 'KeyP'],
];
/** Only there while there's a crash to watch again. */
const WATCH = ['Watch', 'KeyV'];
/** Over the pedals, for the same thumb. */
const HAND = ['Handbrake', 'Space'];
const PEDALS = [['Brake', 'KeyS'], ['Go', 'KeyW']];
/** Out of the car, or back in: only there while that's possible. */
const DOOR = ['Get out', 'KeyF'];
/** On foot, where the pedals were. */
const JUMP = ['Jump', 'Space'];
/** So many pixels to the side are all the way. */
const FULL = 75;
/** Radians the head turns for each pixel. */
const LOOK = 0.006;

const STYLE = `
  #thumbs { position: fixed; inset: 0; pointer-events: none; font: 600 14px system-ui, sans-serif;
    color: #fff6e6; user-select: none; -webkit-user-select: none; -webkit-touch-callout: none; }
  #thumbs[hidden] { display: none; }
  #thumbs * { touch-action: none; }
  #thumbs div { position: absolute; pointer-events: auto; }
  #thumbs .steer { left: 0; bottom: 0; width: 48%; height: 75%; }
  #thumbs .wheel { left: 24px; bottom: 60px; width: 190px; height: 64px; border-radius: 32px; pointer-events: none; }
  #thumbs .knob { left: 67px; top: 4px; width: 56px; height: 56px; border-radius: 50%; background: #fff6e688; pointer-events: none; }
  #thumbs .small { top: 10px; left: 10px; display: grid; grid-template-columns: repeat(3, 1fr); gap: 8px; pointer-events: none; }
  #thumbs .menu { top: 10px; right: 14px; z-index: 1; }
  #thumbs .pedals { right: 20px; bottom: 74px; display: flex; gap: 14px; }
  #thumbs .hand { right: 20px; bottom: 188px; }
  #thumbs .hand button { width: 182px; }
  #thumbs .foot-only, #thumbs.foot .car-only, #thumbs.foot .small button:not(.door) { display: none; }
  #thumbs.foot .foot-only { display: block; }
  #thumbs .look { right: 0; top: 0; width: 52%; height: 100%; }
  #thumbs .shoot { display: none; right: 20px; bottom: 20px; grid-template-columns: repeat(4, 76px); gap: 8px; pointer-events: none; }
  #thumbs.photo > div:not(.look, .shoot, .turn) { display: none; }
  #thumbs.photo .look { display: block; width: 100%; }
  #thumbs.photo .shoot { display: grid; }
  #thumbs .jump { right: 20px; bottom: 74px; }
  #thumbs .jump button { width: 84px; height: 84px; border-radius: 42px; }
  #thumbs.foot .wheel { left: 40px; bottom: 40px; width: 130px; height: 130px; border-radius: 65px; }
  #thumbs.foot .knob { left: 36px; top: 36px; }
  #thumbs .wheel, #thumbs button { background: #0d0a0a70; border: 1px solid #fff6e640; }
  #thumbs button { pointer-events: auto; color: inherit; font: inherit; padding: 0 6px; border-radius: 10px; min-width: 50px; height: 44px; }
  #thumbs .pedals button { width: 84px; height: 104px; border-radius: 18px; font-size: 17px; }
  #thumbs .turn { display: none; inset: auto 0 30% 0; text-align: center; font-size: 18px; text-shadow: 0 1px 4px #000; }
  @media (orientation: portrait) and (max-width: 600px) {
    #thumbs > div:not(.turn, .menu) { display: none !important; }
    #thumbs > .turn { display: block; }
  }
  #thumbs button.down { background: #fff6e6b0; color: #1a1210; }`;

const canvas = document.getElementById('game');
const thumbs = document.createElement('div');
thumbs.id = 'thumbs';
thumbs.hidden = true;
const add = (parent, kind, name, text = '') => {
  const element = parent.appendChild(document.createElement(kind));
  element.className = name;
  element.textContent = text;
  return element;
};
add(document.head, 'style', '', STYLE);

let steer = 0;
let ahead = 0;
const looked = { left: 0, up: 0 };
let shown = matchMedia('(pointer: coarse)').matches;
/** From -1, left, to 1. */
window.longDetourSteer = () => steer;
/** On foot: 1 is straight ahead, -1 back, more is running. */
window.longDetourAhead = () => ahead;
const taken = way => {
  const turned = looked[way];
  looked[way] = 0;
  return turned;
};
window.longDetourLookLeft = () => taken('left');
window.longDetourLookUp = () => taken('up');
/** Whether it's driven with thumbs, for what the game says about keys. */
window.longDetourThumbs = () => shown;

/** Calls `down` and `move` with the event of the finger that's on it, and `up` when it's gone. */
const finger = (element, down, move, up) => {
  let which = null;
  element.addEventListener('pointerdown', event => {
    // Or the game's canvas would lose its keys.
    event.preventDefault();
    if (which !== null) return;
    which = event.pointerId;
    element.setPointerCapture(which);
    down(event);
  });
  element.addEventListener('pointermove', event => { if (event.pointerId === which) move(event); });
  for (const type of ['pointerup', 'pointercancel', 'lostpointercapture']) {
    element.addEventListener(type, event => {
      if (event.pointerId !== which) return;
      which = null;
      up();
    });
  }
  element.addEventListener('contextmenu', event => event.preventDefault());
};

const zone = add(thumbs, 'div', 'steer');
const knob = add(add(thumbs, 'div', 'wheel'), 'div', 'knob');
let from = [0, 0];
const turn = (to, up = 0) => {
  const afoot = thumbs.classList.contains('foot');
  const share = Math.max(-1, Math.min(1, to));
  // A little farther than all the way is running.
  ahead = afoot ? Math.max(-1, Math.min(1.5, up)) : 0;
  if (ahead > 1 && ahead < 1.3) ahead = 1;
  // Finer near the middle.
  steer = Math.sign(share) * Math.abs(share) ** 1.4;
  knob.style.transform = afoot ? `translate(${share * 40}px, ${-ahead * 40}px)` : `translateX(${share * 63}px)`;
};
// Wherever the thumb comes down is the middle.
finger(zone, event => { from = [event.clientX, event.clientY]; },
  event => turn((event.clientX - from[0]) / FULL, (from[1] - event.clientY) / FULL), () => turn(0));

const view = add(thumbs, 'div', 'look foot-only');
let eye = [0, 0];
finger(view, event => { eye = [event.clientX, event.clientY]; }, event => {
  looked.left += (event.clientX - eye[0]) * -LOOK;
  looked.up += (event.clientY - eye[1]) * -LOOK;
  eye = [event.clientX, event.clientY];
}, () => {});

/** Presses a key of the game (`keydown`) or lets it go (`keyup`), by its code. */
export const key = (type, code) =>
  canvas.dispatchEvent(new KeyboardEvent(type, { code, key: code.at(-1).toLowerCase(), bubbles: true, cancelable: true }));

/** A button, and what does that with its key. */
const button = (parent, [text, code]) => {
  const element = add(parent, 'button', '', text);
  element.tabIndex = -1;
  const press = type => {
    element.classList.toggle('down', type === 'keydown');
    key(type, code);
  };
  return { element, press };
};
const single = (each, parent = small) => {
  const { element, press } = button(parent, each);
  finger(element, () => press('keydown'), () => {}, () => press('keyup'));
  return element;
};
const small = add(thumbs, 'div', 'small');
BUTTONS.forEach(each => single(each));
const more = add(small, 'button', '', MORE);
more.tabIndex = -1;
const rare = RARE.map(each => single(each));
const open = on => {
  more.classList.toggle('down', on);
  for (const each of rare) each.hidden = !on;
};
open(false);
finger(more, () => open(rare[0].hidden), () => {}, () => {});
single(MENU, add(thumbs, 'div', 'menu'));
const watch = single(WATCH);
watch.hidden = true;
window.longDetourOffer = replay => { watch.hidden = !replay; };
const door = single(DOOR);
door.classList.add('door');
door.hidden = true;
window.longDetourAfoot = (place, which) => {
  const out = place > 0;
  jump.hidden = place === 2;
  door.hidden = !which;
  door.textContent = which === 1 ? 'Get in' : 'Get out';
  // The door also comes and goes while you walk: the thumb stays where it is then.
  if (thumbs.classList.contains('foot') === out) return;
  thumbs.classList.toggle('foot', out);
  turn(0);
};
const pedals = add(thumbs, 'div', 'pedals car-only');
const pair = PEDALS.map(each => button(pedals, each));
// A thumb may roll from one pedal to the other, and two may be on both.
const feet = new Map();
const step = () => {
  for (const [i, { element, press }] of pair.entries()) {
    const down = [...feet.values()].includes(i);
    if (down !== element.classList.contains('down')) press(down ? 'keydown' : 'keyup');
  }
};
const under = event => {
  const { left, width } = pedals.getBoundingClientRect();
  return event.clientX < left + width / 2 ? 0 : 1;
};
pedals.addEventListener('pointerdown', event => {
  event.preventDefault();
  pedals.setPointerCapture(event.pointerId);
  feet.set(event.pointerId, under(event));
  step();
});
pedals.addEventListener('pointermove', event => {
  if (!feet.has(event.pointerId)) return;
  feet.set(event.pointerId, under(event));
  step();
});
for (const type of ['pointerup', 'pointercancel', 'lostpointercapture']) {
  pedals.addEventListener(type, event => { if (feet.delete(event.pointerId)) step(); });
}
pedals.addEventListener('contextmenu', event => event.preventDefault());
single(HAND, add(thumbs, 'div', 'hand car-only'));
const jump = single(JUMP, add(thumbs, 'div', 'jump foot-only'));
const shoot = add(thumbs, 'div', 'shoot');
SHOOT.forEach(each => single(each, shoot));
window.longDetourPhoto = on => {
  thumbs.classList.toggle('photo', on);
  open(false);
};
add(thumbs, 'div', 'turn', 'Turn your phone sideways to drive');
canvas.parentElement.after(thumbs);

/** Out of the car, and in photo mode: the game says so, above. */
export const afoot = () => thumbs.classList.contains('foot');
export const photographs = () => thumbs.classList.contains('photo');

const show = on => {
  shown = on;
  thumbs.hidden = !on;
};
show(shown);
// A laptop may have both: whichever is used last.
addEventListener('pointerdown', event => { if (event.pointerType === 'touch' && !shown) show(true); }, { capture: true });
addEventListener('keydown', event => { if (event.isTrusted && shown) show(false); }, { capture: true });

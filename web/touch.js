// Driving with your thumbs, on phones and tablets: the left one steers, the right one has the pedals.
// The steering goes to the game as a number (game/src/touch.rs). Everything else presses the key it
// would be on a keyboard, so something new that has a key needs one line in BUTTONS.

/** What the small buttons say, and the key each one is. */
const BUTTONS = [
  ['View', 'KeyC'], ['Horn', 'KeyH'], ['Radio', 'KeyE'], ['Road', 'KeyR'], ['Again', 'KeyT'],
];
/** Only there while there's a crash to watch again. */
const WATCH = ['Watch', 'KeyV'];
/** Over the pedals, for the same thumb. */
const HAND = ['Handbrake', 'Space'];
const PEDALS = [['Brake', 'KeyS'], ['Go', 'KeyW']];
/** So many pixels to the side are all the way. */
const FULL = 75;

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
  #thumbs .pedals { right: 20px; bottom: 74px; display: flex; gap: 14px; }
  #thumbs .hand { right: 20px; bottom: 188px; }
  #thumbs .hand button { width: 182px; }
  #thumbs .wheel, #thumbs button { background: #0d0a0a70; border: 1px solid #fff6e640; }
  #thumbs button { pointer-events: auto; color: inherit; font: inherit; padding: 0; border-radius: 10px; min-width: 50px; height: 44px; }
  #thumbs .pedals button { width: 84px; height: 104px; border-radius: 18px; font-size: 17px; }
  #thumbs .turn { display: none; inset: auto 0 30% 0; text-align: center; font-size: 18px; text-shadow: 0 1px 4px #000; }
  @media (orientation: portrait) and (max-width: 600px) {
    #thumbs > div:not(.turn) { display: none; }
    #thumbs > .turn { display: block; }
  }
  #thumbs button.down { background: #fff6e666; }`;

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
let shown = matchMedia('(pointer: coarse)').matches;
/** From -1, left, to 1. */
window.longDetourSteer = () => steer;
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
let from = 0;
const turn = to => {
  const share = Math.max(-1, Math.min(1, to));
  // Finer near the middle.
  steer = Math.sign(share) * Math.abs(share) ** 1.4;
  knob.style.transform = `translateX(${share * 63}px)`;
};
// Wherever the thumb comes down is the middle.
finger(zone, event => { from = event.clientX; }, event => turn((event.clientX - from) / FULL), () => turn(0));

/** A button, and what presses its key (`keydown`) or lets it go (`keyup`). */
const button = (parent, [text, code]) => {
  const element = add(parent, 'button', '', text);
  element.tabIndex = -1;
  const press = type => {
    element.classList.toggle('down', type === 'keydown');
    canvas.dispatchEvent(new KeyboardEvent(type, { code, key: code.at(-1).toLowerCase(), bubbles: true, cancelable: true }));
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
const watch = single(WATCH);
watch.hidden = true;
window.longDetourOffer = replay => { watch.hidden = !replay; };
const pedals = add(thumbs, 'div', 'pedals');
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
single(HAND, add(thumbs, 'div', 'hand'));
add(thumbs, 'div', 'turn', 'Turn your phone sideways to drive');
canvas.parentElement.after(thumbs);

const show = on => {
  shown = on;
  thumbs.hidden = !on;
};
show(shown);
// A laptop may have both: whichever is used last.
addEventListener('pointerdown', event => { if (event.pointerType === 'touch' && !shown) show(true); }, { capture: true });
addEventListener('keydown', event => { if (event.isTrusted && shown) show(false); }, { capture: true });

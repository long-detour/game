// From the map to another place. The picture goes dark, the game puts the car there, and when it has
// drawn the new place the picture comes back.

import { WAYS } from './been.js';

/** As in game/src/jump.rs: the road and the metres along it, in one number. */
const APART = 1e6;
/** Seconds in which it goes dark, and frames the new place has before it shows. */
const [FADES, FRAMES] = [0.2, 3];

let [wanted, left, dark] = [-1, 0, null];

export function jump(way, along) {
  if (!dark) {
    dark = document.body.appendChild(document.createElement('div'));
    dark.id = 'dark';
    dark.style.transition = `opacity ${FADES}s`;
    // Or it would be dark at once.
    dark.getBoundingClientRect();
  }
  dark.classList.add('there');
  setTimeout(() => { wanted = way * APART + along; }, FADES * 1000);
}

// `?jump=lap,2300` goes there by itself once the game runs, for pictures and measuring.
const [to, metres] = (new URLSearchParams(globalThis.location?.search).get('jump') ?? '').split(',');
let waits = WAYS.includes(to) ? 60 : 0;

/** The game asks in every frame. Below nothing is nowhere. */
window.longDetourJump = () => {
  if (waits > 0 && --waits === 0) jump(WAYS.indexOf(to), Number(metres) || 0);
  if (left > 0 && --left === 0) dark.classList.remove('there');
  const now = wanted;
  if (now >= 0) [wanted, left] = [-1, FRAMES];
  return now;
};

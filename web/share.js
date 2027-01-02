// How much of the full resolution this computer could draw the last time. `pacer.js` finds it out while
// one drives, and going there is a hitch.

const KEPT = 'long-detour share';
// It may have been a busy moment, so the next day it's found out anew.
const DAY = 24 * 3600 * 1000;
// A measurement begins as if nobody had been here.
const measured = search => ['auto', 'bench', 'smooth'].some(word => new URLSearchParams(search).has(word));

/** For this graphics setting and size of window, as `here` names them. 1, all of it, if nothing is known. */
export function lastShare(here, search = location.search, now = Date.now()) {
  if (measured(search)) return 1;
  try {
    const { at, where, share } = JSON.parse(localStorage.getItem(KEPT)) ?? {};
    return where === here && now - at < DAY && share >= 0.5 && share < 1 ? share : 1;
  } catch {
    return 1;
  }
}

export function keepShare(here, share, search = location.search, now = Date.now()) {
  if (measured(search)) return;
  try { localStorage.setItem(KEPT, JSON.stringify({ at: now, where: here, share })); } catch { /* Not the next time, then. */ }
}

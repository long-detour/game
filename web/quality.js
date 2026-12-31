// Which graphics setting the game has: `?quality=high` in the address, or else what was chosen here
// the last time, or else normal. What each has is in game/src/quality.rs.

/** In the game's order. */
export const NAMES = ['low', 'normal', 'high', 'ultra'];
const KEPT = 'long-detour quality';

const kept = () => { try { return localStorage.getItem(KEPT); } catch { return null; } };
const known = name => (NAMES.includes(name) ? name : null);
let now = known(new URLSearchParams(location.search).get('quality')) ?? known(kept()) ?? 'normal';

// The game asks in every frame, so a change shows at once.
window.longDetourQuality = () => NAMES.indexOf(now);

export const quality = () => now;

/** Changes it, and keeps it for the next time. */
export function choose(name) {
  if (!known(name)) throw new Error(`No such setting: ${name}`);
  now = name;
  dispatchEvent(new Event('long-detour-quality'));
  try { localStorage.setItem(KEPT, name); } catch { /* Then it's normal again the next time. */ }
}

// When the picture really moves. That all shaders are built doesn't say so: the first full pictures may still
// stand in line at the graphics card, and then the road shows and stands still for two seconds.

/** A frame this late is a stop. ms. */
const STOP = 150;
/** So long the card may take for what it was given: on a slow computer it's always some frames behind. */
const BEHIND = 400;
/** So long there has to be none, where the card was busy. A second stop often follows the first. */
const CALM = 500;
/** Nobody waits longer than this for it: a slow computer may never get there. */
const MOST = 8000;

/**
 * Resolves once frames come without a stop and the card keeps up with them, to how long that took.
 * `finished` asks the card, and resolves when it's done with all it has been given. Until it is for the first
 * time, `hold` keeps the game from giving it more: the card would have seconds of that to catch up on after.
 */
export async function steady(finished, next = requestAnimationFrame, clock = () => performance.now(), hold = () => {}) {
  const began = clock();
  hold(true);
  await new Promise(done => {
    finished().catch(() => {}).then(done);
    next(function look() {
      if (clock() - began >= MOST) done();
      else next(look);
    });
  });
  hold(false);
  // A quick card has drawn it by now: there's nothing to wait for.
  if (clock() - began < BEHIND) return clock() - began;
  let last = clock();
  let since = last;
  /** Since when the card has been asked, or null. */
  let asked = null;
  const ask = () => {
    const mine = asked = clock();
    finished().catch(() => {}).then(() => {
      if (clock() - mine > BEHIND) since = clock();
      asked = null;
    });
  };
  return new Promise(done => {
    next(function look() {
      const now = clock();
      if (now - last > STOP || asked !== null && now - asked > BEHIND) since = now;
      last = now;
      if (now - since >= CALM || now - began >= MOST) return void done(now - began);
      if (asked === null) ask();
      next(look);
    });
  });
}

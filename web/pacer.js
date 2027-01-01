// Decides how much of the full resolution to draw, from the time between frames. No page and no
// clock in here, so that `web/pacer.test.mjs` can try it on laptops we don't have.

// At 1920x1080 that's 960x540, stretched: softer, and still a good picture (looked at, at 850 m).
// Less would save little: part of each frame's work, such as the shadows, doesn't shrink with it.
export const LEAST = 0.5;
// Below this it's too soft to be worth it: a lower graphics setting, drawn sharp, looks better.
const SOFT = 0.7;
const WINDOW = 60;
// 60 frames a second is 16.7 ms; this is about 54.
const SLOW = 18.5;

export function pacer() {
  let share = 1;
  let gaps = [];
  let slow = 0;
  let good = 0;
  // The pace before the first step down, to see whether going down helped at all.
  let before = 0;
  let stay = false;
  // Twice it tries the full picture again, in case it was only a busy moment.
  let from = 0;
  let trying = 0;
  let wait = 20;
  let tries = 2;

  const step = mean => {
    slow = 0;
    good = 0;
    if (trying) {
      // It was no busy moment. Back to what worked, and ask less often.
      share = from;
      trying = 0;
      wait *= 2;
      next.tooMuch = share < SOFT;
      return;
    }
    if (share <= LEAST) {
      // As low as it goes. If that didn't help, the limit is somewhere else, such as a 50 Hz
      // screen or a battery saver, and a blurred picture would be for nothing.
      if (mean > before * 0.9) share = 1;
      else next.tooMuch = true;
      stay = true;
      return;
    }
    before ||= mean;
    share = Math.max(LEAST, share * Math.max(0.7, Math.min(0.9, Math.sqrt(16.7 / mean))));
  };

  // Takes the milliseconds since the last frame, gives the share of the width and height to draw.
  // `next.tooMuch` says that it's lastingly too much for this computer, and no busy moment.
  const next = gap => {
    if (stay) return share;
    // A quarter of a second is another tab or a hiccup, not the graphics card.
    if (gap < 250) gaps.push(gap);
    if (gaps.length < WINDOW) return share;
    // The mean, not the middle: a screen shows a late frame one whole beat later, so 40 frames a
    // second can be mostly 16.7 ms with many 33 between, and the middle one looks fine.
    const mean = gaps.reduce((a, b) => a + b) / gaps.length;
    gaps = [];
    if (mean > SLOW) {
      good = 0;
      // Twice in a row, so that one busy second doesn't blur the game.
      if (++slow === 2) step(mean);
    } else {
      slow = 0;
      good++;
      if (trying && good >= 5) trying = 0;
      if (share < 1 && tries > 0 && good >= wait) {
        tries--;
        good = 0;
        from = share;
        trying = 1;
        share = 1;
      }
    }
    return share;
  };
  next.tooMuch = false;
  return next;
}

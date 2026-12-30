// Keeps the game at 60 frames a second by drawing fewer pixels when the graphics card can't keep
// up. The canvas is laid out smaller and stretched back over the page, so the game only sees a
// smaller window. `?scale=0.7` sets it by hand and leaves it there.
const stage = document.getElementById('stage');
const fixed = Number(new URLSearchParams(location.search).get('scale'));
// A screen with very fine pixels has four times as many as the game needs.
const MOST_PIXELS = 1920 * 1200;
const LEAST = 0.5;
let wanted = 1;
let scale = 1;

function fit() {
  const density = window.devicePixelRatio || 1;
  const all = innerWidth * innerHeight * density * density;
  scale = fixed || Math.max(Math.min(1, Math.sqrt(MOST_PIXELS / all)) * wanted, LEAST / density);
  stage.style.width = `${innerWidth * scale}px`;
  stage.style.height = `${innerHeight * scale}px`;
  stage.style.transform = `scale(${1 / scale})`;
}
fit();
addEventListener('resize', fit);

// Called once the first pictures are up: shaders still compile in the first seconds.
export function watch() {
  if (fixed) return;
  let last = 0;
  let gaps = [];
  let slow = 0;
  const settled = performance.now() + 4000;
  requestAnimationFrame(function tick(now) {
    const gap = now - last;
    last = now;
    // A gap of a quarter of a second is another tab or a hiccup, not the graphics card.
    if (now > settled && gap < 250 && !document.hidden) gaps.push(gap);
    if (gaps.length >= 60) {
      const middle = gaps.sort((a, b) => a - b)[30];
      gaps = [];
      // 60 a second is 16.7 ms. Twice in a row, so that one busy second doesn't blur the game.
      slow = middle > 19 ? slow + 1 : 0;
      if (slow === 2 && wanted > LEAST) {
        slow = 0;
        wanted = Math.max(LEAST, wanted * Math.max(0.7, Math.min(0.9, Math.sqrt(17 / middle))));
        fit();
      }
    }
    requestAnimationFrame(tick);
  });
}

// Where to begin, for looking at one place: `?at=790`. NaN is the start.
window.longRoadStart = () => parseFloat(new URLSearchParams(location.search).get('at'));
// `?auto`: the car drives itself, so that a measurement goes the same way every time.
window.longRoadAuto = () => new URLSearchParams(location.search).has('auto');

// `?try=nobloom,near50`: leaves things out of the picture, to measure what each one costs. The words
// are in `leaves_out` in game/src/look/mod.rs.
window.longRoadTry = (word) =>
  (new URLSearchParams(location.search).get('try') ?? '').split(',').includes(word);

window.longRoadPace = () => ({ scale, wanted });

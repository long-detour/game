// Keeps the game at 60 frames a second by drawing fewer pixels when the graphics card can't keep
// up. The canvas is laid out smaller and stretched back over the page, so the game only sees a
// smaller window; `pacer.js` decides how much. `?scale=0.7` sets it by hand and leaves it there.
import { pacer, LEAST } from './pacer.js';
import { lower } from './quality.js';

const stage = document.getElementById('stage');
const fixed = Number(new URLSearchParams(location.search).get('scale'));
// 85% of the width and height of 1920x1080, stretched: a quarter less to draw, and hardly softer, as
// the last step of the picture sharpens it. A screen with very fine pixels has far more than that.
const track = new URLSearchParams(location.search).get('place') === 'track';
// The race track is held beside Project Endurance and is as fine as that, on a MacBook's screen: this
// picture, and the scene in it at 85% of its width and height (`longDetourScene`).
const MOST_PIXELS = track ? 2205 * 1219 : 1632 * 918;
// When the browser began the frame that's being made. Frames are shown this far apart, however long
// each took to make, so the game moves by it: `game/src/clock.rs`. In this file, as every page has it.
let began = performance.now();
window.longDetourFrame = () => began;
const ask = window.requestAnimationFrame.bind(window);
window.requestAnimationFrame = callback => ask(time => {
  began = time;
  callback(time);
});
let wanted = 1;
let scale = 1;
// Where on the road the car is, and since when.
let where = 0;
let since = 0;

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
  let next = pacer();
  let settled = performance.now() + 4000;
  // Another graphics setting: all of the picture again, and see how that goes.
  addEventListener('long-detour-quality', () => {
    next = pacer();
    settled = performance.now() + 2000;
    wanted = 1;
    fit();
  });
  let last = 0;
  requestAnimationFrame(function tick(now) {
    if (now > settled && !document.hidden) {
      const share = next(now - last, now - since > 1000);
      if (share !== wanted) {
        wanted = share;
        fit();
      }
      // Starts anew in the lower setting, by the event above.
      if (next.tooMuch) lower();
    }
    last = now;
    requestAnimationFrame(tick);
  });
}

// Where to begin, for looking at one place: `?at=790`. NaN is the start.
window.longDetourStart = () => parseFloat(new URLSearchParams(location.search).get('at'));
// `?cam=12,0.35,-66,38,-3`: the camera stands there, see game/src/stand.rs.
window.longDetourCam = () => new Float32Array((new URLSearchParams(location.search).get('cam') ?? '').split(',').filter(Boolean).map(Number));
// `?scene=0.85`: the scene is drawn at so much of the picture's width and height: game/src/look/picture.rs.
window.longDetourScene = () => parseFloat(new URLSearchParams(location.search).get('scene') ?? (track ? 0.85 : 1));
// `?film=0,1.4,0.95,0.18`: how much the shade is lifted, contrast, middle grey, sharpness: the same file.
window.longDetourFilm = () => new Float32Array((new URLSearchParams(location.search).get('film') ?? '').split(',').filter(Boolean).map(Number));
// `?still=8`: even steps, and after eight seconds none, for pictures that are to be compared.
window.longDetourStill = () => parseFloat(new URLSearchParams(location.search).get('still'));
// `?yardstick=83`: a bare straight in the rain, driven at so many km/h: game/src/yardstick.rs.
window.longDetourYardstick = () => parseFloat(new URLSearchParams(location.search).get('yardstick'));
// `?place=track`: the race track instead of the long road, see game/src/track.rs. `at` is metres from its start line.
window.longDetourPlace = () => new URLSearchParams(location.search).get('place') ?? '';
// `?auto`: the car drives itself, so that a measurement goes the same way every time.
// Fireworks over the fjord from 30 December to 6 January, by the player's own clock.
window.longDetourNewYear = () => { const now = new Date(); return now.getMonth() === 11 ? now.getDate() >= 30 : now.getMonth() === 0 && now.getDate() <= 6; };
window.longDetourAuto = () => new URLSearchParams(location.search).has('auto');

// `?crash=tree`, `rail`, `car`, `cones`, `bush` or `lake`: starts a few seconds before that crash, always the same one, in the
// first place for it after `at`.
window.longDetourCrash = () => new URLSearchParams(location.search).get('crash') ?? '';

// The game says every frame how many metres along the road the car is; `smooth.js` listens too.
window.longDetourHere = s => {
  if (Math.abs(s - where) > 0.02) since = performance.now();
  where = s;
};

// `?try=nobloom,near35`: leaves things out of the picture, to measure what each one costs. The words
// are in `leaves_out` in game/src/look/mod.rs.
// A game that's to stand still keeps its own clock (`?still`), and not the browser's.
window.longDetourTry = (word) =>
  (word === 'owntime' && window.longDetourStill() >= 0) ||
  (new URLSearchParams(location.search).get('try') ?? '').split(',').includes(word);

window.longDetourPace = () => ({ scale, wanted });

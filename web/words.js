// The game's own words, written by the page: game/src/page_words.rs says what and where. The picture is
// drawn with fewer pixels than the screen has and stretched; these have them all.

const over = document.createElement('div');
over.id = 'words';
// Who can't see the picture has no use for the speed sixty times a second.
over.setAttribute('aria-hidden', 'true');
over.style.cssText = 'position:fixed;inset:0;overflow:hidden;pointer-events:none;user-select:none;-webkit-user-select:none;font-family:"Long Detour",monospace;line-height:1.2';
document.getElementById('stage').after(over);

// Every length is in heights of the window, so they follow it by themselves.
const fit = () => over.style.setProperty('--high', `${innerHeight}px`);
fit();
addEventListener('resize', fit);
const of = share => `calc(${share.toFixed(5)} * var(--high))`;
const colour = ([r, g, b, a]) => `rgba(${[r, g, b].map(c => Math.round(c * 255)).join()},${a.toFixed(3)})`;

const there = new Map();

// Only what's new: the speed changes in nearly every frame, and the browser reads each of these anew.
const were = new WeakMap();
function put(element, styles) {
  let was = were.get(element);
  if (!was) were.set(element, was = {});
  for (const [name, value] of Object.entries(styles)) if (was[name] !== value) element.style[name] = was[name] = value;
}

window.longDetourLetters = font => {
  // A copy: the game's own memory may move.
  const face = new FontFace('Long Detour', font.slice().buffer);
  face.load().then(() => document.fonts.add(face), error => console.warn('The letters:', error));
};

window.longDetourWrite = (which, words, place) => {
  let box = there.get(which);
  if (!box) {
    box = over.appendChild(document.createElement('div'));
    box.appendChild(document.createElement('span'));
    // The words may be a hair wider than their box, and must not break for that.
    box.style.cssText = 'position:absolute;display:flex;align-items:center;box-sizing:border-box';
    box.firstChild.style.cssText = 'flex:none;white-space:pre-wrap';
    there.set(which, box);
  }
  const [left, top, wide, high, round, size, shadow, above, centred] = place;
  const aside = place[21];
  const text = box.firstChild;
  put(box, {
    left: of(left), top: of(top), width: of(wide), height: of(high), borderRadius: of(round), zIndex: above,
    padding: `0 ${of(aside)}`, justifyContent: centred ? 'center' : 'flex-start',
    background: colour(place.slice(17, 21)),
  });
  if (text.textContent !== words) text.textContent = words;
  if (!size) return;
  put(text, {
    fontSize: of(size), textAlign: centred ? 'center' : 'left', color: colour(place.slice(9, 13)),
    // As wide as the box at most, but for that hair.
    maxWidth: of(wide - 2 * aside + size * 0.3), textShadow: shadow ? `${of(shadow)} ${of(shadow)} 0 ${colour(place.slice(13, 17))}` : 'none',
  });
};

window.longDetourWipe = which => {
  there.get(which)?.remove();
  there.delete(which);
};

// The settings, a page of the menu: how good the picture is, the sound, the whole screen. What's chosen
// shows at once behind it.
import { NAMES, quality, choose, byItself } from './quality.js';
import { show, shown } from './meter.js';
import { make, row } from './parts.js';

const WORDS = {
  low: 'For phones and older laptops',
  normal: 'For an ordinary laptop',
  high: 'For a strong graphics card',
  ultra: 'Everything there is, whatever it costs',
};
const OFF_ON = ['Off', 'On'];

/** In the whole screen the browser keeps Esc to itself, unless it's asked for it. */
const whole = async on => {
  if (!on) return document.exitFullscreen();
  await document.documentElement.requestFullscreen();
  await navigator.keyboard?.lock?.(['Escape']).catch(() => {});
};

export function settings(page) {
  const lines = [
    row({
      name: 'Picture', options: NAMES.map(name => name[0].toUpperCase() + name.slice(1)),
      now: () => NAMES.indexOf(quality()), pick: i => { choose(NAMES[i]); recount(); }, words: i => WORDS[NAMES[i]],
    }),
    row({
      name: 'Sound', options: OFF_ON, now: () => Number(!window.longDetourMuted()), pick: i => window.longDetourMute(!i),
    }),
    row({ name: 'Frame rate', options: OFF_ON, now: () => Number(shown()), pick: i => show(i === 1) }),
  ];
  // A phone's browser may not have it.
  if (document.fullscreenEnabled) {
    lines.push(row({
      name: 'Full screen', options: OFF_ON, now: () => Number(!!document.fullscreenElement),
      pick: i => whole(i === 1).catch(() => {}),
    }));
  }
  page.append(...lines.map(line => line.element));
  const mark = () => lines.forEach(line => line.mark());
  for (const event of ['long-detour-sound', 'long-detour-quality', 'long-detour-meter']) addEventListener(event, mark);
  document.addEventListener('fullscreenchange', mark);

  // How it runs with what's chosen, counted anew every second.
  const speed = make(page, 'p', { className: 'tip' });
  let [since, frames] = [0, 0];
  const recount = () => { [since, frames] = [performance.now(), 0]; speed.textContent = 'Counting frames'; };
  const count = now => {
    if (page.hidden || page.closest('[inert]')) return;
    frames++;
    if (now - since >= 1000) {
      const pixels = Math.round(window.longDetourPace().wanted * 100);
      speed.textContent = `${Math.round(frames * 1000 / (now - since))} frames a second`
        + (pixels < 100 ? `, in ${pixels}% of the sharpness to keep up` : '')
        + (byItself() ? '. The game chose low, as normal was too slow here.' : '');
      [since, frames] = [now, 0];
    }
    requestAnimationFrame(count);
  };
  return { opened: () => { mark(); recount(); requestAnimationFrame(count); } };
}

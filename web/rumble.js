// Turns the motors of a gamepad: see game/src/rumble.rs. Where a browser or a pad can't, nothing happens.
const MS = 130;

// A phone's motor only knows on and off, and buzzing all along the gravel would be a nuisance: once
// when the car leaves the road, and longer for a hard knock. On the road nothing is told at all.
const QUIET = 500;
const KNOCK = 0.55;
let told = -QUIET;
const buzz = strong => {
  const now = performance.now();
  const leaves = now - told > QUIET && strong > 0.05;
  told = now;
  if (strong > KNOCK) navigator.vibrate?.(Math.round(120 * Math.min(1, strong)));
  else if (leaves) navigator.vibrate?.(25);
};

window.longDetourRumble = (strong, weak) => {
  if (window.longDetourThumbs?.()) buzz(strong);
  for (const pad of navigator.getGamepads?.() ?? []) {
    pad?.vibrationActuator?.playEffect?.('dual-rumble', {
      duration: MS,
      strongMagnitude: Math.min(1, strong),
      weakMagnitude: Math.min(1, weak),
    })?.catch(() => { /* It has no such motors, or the page is hidden. */ });
  }
};

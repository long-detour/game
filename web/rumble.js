// Turns the motors of a gamepad: see game/src/rumble.rs. Where a browser or a pad can't, nothing happens.
const MS = 130;

window.longDetourRumble = (strong, weak) => {
  for (const pad of navigator.getGamepads?.() ?? []) {
    pad?.vibrationActuator?.playEffect?.('dual-rumble', {
      duration: MS,
      strongMagnitude: Math.min(1, strong),
      weakMagnitude: Math.min(1, weak),
    })?.catch(() => { /* It has no such motors, or the page is hidden. */ });
  }
};

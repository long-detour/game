// Keeps a player's best miles in their own browser: see game/src/ghost.rs. Nothing leaves it.
const key = name => `long-detour best ${name}`;

// A browser may refuse, in a private window or when it's full. Then they last until the page closes.
window.longDetourKept = name => {
  try { return localStorage.getItem(key(name)) ?? ''; } catch { return ''; }
};
window.longDetourKeep = (name, text) => {
  try { localStorage.setItem(key(name), text); } catch { /* It isn't worth a word. */ }
};

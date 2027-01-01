// What `speed.mjs` counts, how much of it is allowed, and what to do about too much.

export const MEASURES = {
  draws: {
    name: 'things drawn (draw calls)',
    advice: 'Put meshes that share a material into one, and leave out what is far away.',
  },
  triangles: {
    name: 'triangles',
    advice: 'Use simpler shapes far away, and only as many corners as one sees up close.',
  },
  bytes: {
    name: 'bytes sent to the graphics card',
    advice: "Don't rewrite a mesh or a picture every frame: let a shader move it, as the rain in game/src/storm.rs does.",
  },
  buffers: {
    name: 'buffers of 4 kB and more made anew',
    advice: 'A mesh rewritten every frame makes one each time, and each cost up to 7 ms on a real card. Let a shader move it, as the rain in game/src/storm.rs does.',
    // It grows by whole meshes from a small number, so a share of it says little.
    step: 0.9,
  },
  anew: {
    name: 'buffers of any size made anew',
    // What a tiny one costs, nobody has measured. So they have room, but not without end.
    advice: 'Keep a buffer and write into it again, instead of making one every frame.',
  },
  solid: {
    name: 'whole pictures painted solid',
    advice: 'Large things hide behind each other: draw fewer of them, or smaller.',
  },
  blended: {
    name: 'whole pictures blended over it',
    advice: 'Smoke, spray, glass and light that let you see through: fewer and smaller ones, and none too faint to see.',
  },
  download: {
    name: 'MB to download',
    advice: 'Smaller or fewer photographs in game/assets, and no large new dependency.',
  },
};

/** How much more than main a pull request may ask for in one go: this is for the terrible ones. */
const SHARE = 0.25;

/** The limits of one place: those of all, and its own in their stead, if speed.json has any `at` it. */
export function limitsAt(place, limits) {
  return limits && { ...limits, ...limits.at?.[place] };
}

/**
 * What's too much in one place. `main` and `mainLimits` may be missing: then only the limits hold.
 * Raising a limit in speed.json is how to say that something is worth its cost: then main no longer
 * holds that measure back, only the new limit does.
 */
export function tooMuch({ place, counted, main, limits: all, mainLimits: mainAll }) {
  const [limits, mainLimits] = [all, mainAll].map(one => limitsAt(place, one));
  const found = [];
  for (const [key, { name, advice, step }] of Object.entries(MEASURES)) {
    const value = counted[key];
    if (value === undefined) continue;
    const before = main?.[key];
    const raised = mainLimits && limits[key] > mainLimits[key];
    if (value > limits[key]) {
      found.push(`${place}: ${show(value)} ${name}, the limit is ${show(limits[key])}. ${advice}`);
    } else if (before !== undefined && !raised && value > before + (step ?? before * SHARE)) {
      found.push(`${place}: ${show(value)} ${name}, main has ${show(before)}. ${advice}`);
    }
  }
  return found;
}

export function show(value) {
  return value >= 1000 ? Math.round(value).toLocaleString('en') : String(Number(value.toFixed(2)));
}

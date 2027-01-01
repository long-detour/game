// The places the game is measured in: `speed.mjs` counts there what a frame asks for, and `?bench`
// takes the time on a real graphics card. Metres along the road; the car drives itself, or crashes.
// Those with `clock` are only for `?bench`: counting says nothing about them.
// Dusk and night come at the end of the lap, however long that is: `left` is metres before it.
const SCENES = [
  // The stretch the game is judged by: woods, flowers and grass close by on both sides.
  { name: 'the first metres', at: 60 },
  { name: 'lake', at: 790 },
  { name: 'dusk, headlights', left: 1878 },
  { name: 'storm', at: 3860 },
  { name: 'northern lights', left: 228 },
  { name: 'crash into a tree', at: 300, crash: 'tree' },
  { name: 'crash along a rail', at: 300, crash: 'rail' },
  { name: 'crash into a car, in the storm', at: 3700, crash: 'car' },
  // Whatever a mile needs is made when it begins, which could be a late frame.
  { name: 'a new mile, with a campsite', at: 4760, clock: true },
  { name: 'into the lake', at: 300, crash: 'lake' },
];

/** How many miles the road has; build.sh writes it here. */
export const MILES = 3;

export const MILE = 1609.344;

/** All places on a road of so many miles. New miles are measured in their middle: nobody lists them. */
export const scenes = miles => [
  ...SCENES.map(({ left, ...scene }) => (left ? { ...scene, at: Math.round(miles * MILE - left) } : scene)),
  ...Array.from({ length: Math.max(0, miles - 3) }, (_, i) => ({
    name: `mile ${i + 4}`, at: Math.round((i + 3.5) * MILE),
  })),
];

/** What to put in the game's address. At the full size, so that nothing is made easier. */
export const address = ({ at, crash, quality }) =>
  `scale=1&at=${at}&${crash ? `crash=${crash}` : 'auto'}${quality ? `&quality=${quality}` : ''}`;

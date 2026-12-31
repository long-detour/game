// The places the game is measured in: `speed.mjs` counts there what a frame asks for, and `?bench`
// takes the time on a real graphics card. Metres along the road; the car drives itself, or crashes.
export const SCENES = [
  { name: 'lake', at: 790 },
  { name: 'dusk, headlights', at: 2950 },
  { name: 'storm', at: 3860 },
  { name: 'northern lights', at: 4600 },
  { name: 'crash into a tree', at: 300, crash: 'tree' },
  { name: 'crash along a rail', at: 300, crash: 'rail' },
  { name: 'crash into a car, in the storm', at: 3700, crash: 'car' },
];

/** How many miles the road has; build.sh writes it here. */
export const MILES = 3;

/** The middle of every mile that has been added since: nobody has to list those. */
export const newMiles = miles => Array.from({ length: Math.max(0, miles - 3) }, (_, i) => ({
  name: `mile ${i + 4}`, at: Math.round((i + 3.5) * 1609.344),
}));

/** What to put in the game's address. At the full size, so that nothing is made easier. */
export const address = ({ at, crash }) => `scale=1&at=${at}&${crash ? `crash=${crash}` : 'auto'}`;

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

/** What to put in the game's address. At the full size, so that nothing is made easier. */
export const address = ({ at, crash }) => `scale=1&at=${at}&${crash ? `crash=${crash}` : 'auto'}`;

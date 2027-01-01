// The cars the menu shows, and who made them. To add one, add it here, by the name it has in the address
// (`?car=`, see quality.js). The first is the one you get if you don't choose.
export const CARS = [
  {
    id: 'concept', name: 'Concept 004', by: 'Modelled by Eric Chadwick, after a free concept car by Unity Fan',
    figures: [['136 kW', 'power'], ['1150 kg', 'weight'], ['6.7 s', '0 to 100 km/h'], ['230 km/h', 'top speed']],
  },
];

const asked = new URLSearchParams(location.search).get('car');
/** The one on the road; none if the address asks for one that isn't listed. */
export const car = asked ? CARS.find(({ id }) => id === asked) : CARS[0];

/** The game begins anew with another one, and with the menu where it was. */
export function take(id) {
  const address = new URL(location.href);
  address.searchParams.set('car', id);
  address.searchParams.set('menu', 'car');
  location.replace(address);
}

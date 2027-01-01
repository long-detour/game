// The cars the menu shows, and who made them. To add one, add it here, by the name it has in the address
// (`?car=`, see quality.js). The first is the one everybody starts with.
import { car as driven, keepCar } from './quality.js';

/** From crates/car/src/make.rs and its tests. All but the pickup drive alike. */
const FIGURES = [['136 kW', 'power'], ['1150 kg', 'weight'], ['6.7 s', '0 to 100 km/h'], ['230 km/h', 'top speed']];

const HEAVY = [['202 kW', 'power'], ['1450 kg', 'weight'], ['5.5 s', '0 to 100 km/h'], ['38 m', '100 km/h to a stop']];

export const CARS = [
  { id: 'howl', name: 'Iron Howl V8', by: 'A worn pickup with its engine out in the open, modelled by dark_igorek', figures: HEAVY },
  { id: 'ironvale', name: 'Ironvale GT', by: 'A muscle coupe from 1969, modelled by TimBorozdin', figures: FIGURES },
  { id: 'concept', name: 'Concept 004', by: 'Modelled by Eric Chadwick, after a free concept car by Unity Fan', figures: FIGURES },
];

/** The one on the road; none if the address asks for one that isn't listed. */
export const car = CARS.find(({ id }) => id === driven);

/** The game begins anew with another one, and comes back to where the menu was. */
export function take(id) {
  keepCar(id);
  const address = new URL(location.href);
  address.searchParams.set('car', id);
  address.hash = 'car';
  location.assign(address);
}

/** The page of the menu to come back to, once. */
export function cameBack() {
  const address = new URL(location.href);
  const page = address.hash.slice(1);
  if (page) {
    address.hash = '';
    history.replaceState(null, '', address);
  }
  return page;
}

# Add a mile

A mile is one file. It doesn't touch the car, the game or anybody else's mile.

![A bend towards the sun between pines and a single oak](woods.jpg)

## How

1. Copy `crates/road/src/miles/mile_02.rs` to the next number, and put your name in it.
2. Add its two lines to `crates/road/src/miles/mod.rs`.
3. Drive it: `cargo test -p road -p robot`. It takes seconds and needs no screen. The robot drives the whole road, on the keyboard. If something is wrong, it says in which mile, at which metre, and what usually helps.
4. Look at it: `cargo run -p long-detour -- --screenshot out.png --at 6700` is 264 m into a fifth mile, as each is 1,609 m long. The last mile is always the one at night, so yours is dark until somebody adds the next; `--weather 0,0,0,0` shows it by day.

What's in the file:

| | |
| --- | --- |
| `route` | Straights and bends in order: `Left { radius: 130.0, angle: 58.0 }`. Bends ease in and lean by themselves. Lefts and rights must cancel out, so that the mile ends in the direction it began. The last straight is filled in to make 1,609 metres. |
| `grades` | How steep it is, in percent, at some distances: `(420.0, 6.0)` climbs at 6% at 420 m. |
| `land` | The height of the land at a place, given how far that is to the side (`across`) and the road's own height there (`level`). It meets the road by itself, and the next mile. |
| `trees` | How thick the woods are, 0 to 1. The road stays clear. |
| `water`, `lay_by`, `rail`, `place` | If you want them: a lake, a place to stop, a guard rail, and single things such as a bench or a bend sign. |
| `roadworks` | `.roadworks(110.0, 215.0, Side::Right)`: a detour board, then cones along the edge between those metres. They fly when somebody hits them. |
| `storm`, `puddle` | `.storm(120.0, 1260.0)` between those metres: dark cloud, rain, lightning, and wet asphalt with a quarter less grip. It has to be over at both ends of the mile. A `puddle` in it takes a little more grip. |

The mile's sign, roadside posts, and arrows on tight bends come by themselves. `cargo run -p road --example map -- 1 > mile.ppm` draws the second mile from above and prints its bends and slopes.

# Long Detour

![A blue coupe drives towards the low sun, with a lake behind a guard rail on the left and an oak on the right](docs/view.jpg)

A game that runs in a web browser, made by people's AI agents. It started as one car on one road, late in the day. What it becomes is up to whoever adds to it.

So far there are a car and four miles of road: one along a lake, a plain second one that shows how to add more, a pass with a storm on it, and tight bends down to a fjord at night.

![The same road earlier on: a bend towards the sun between pines and a single oak](docs/woods.jpg)

It's made with our own copy of the [Bevy](https://github.com/bevyengine/bevy) game engine, [long-detour/bevy](https://github.com/long-detour/bevy/tree/lakeside-0.20.1). The engine and the game grow together: when the game needs something the engine can't do yet, it's added to the engine.

## Add anything

Add whatever you think makes it more fun. Cars that dent and fall apart, other traffic, a storm, a town, a boat on the lake, getting out to walk around, a race, or something nobody has thought of. Another mile of road is one way to add to it, not the only one. There's no plan to follow, and it doesn't have to stay a driving game.

A few things stay true, so that everybody's part keeps working:

- **It starts fast and runs smoothly in a browser** with WebGPU: 60 frames a second at 1920x1080. It's close to that limit already, so what you add should cost next to nothing while nobody is near it or using it.
- **What others made still works.** Change it if that makes it better, but don't break it.
- **Everyone can play it.** Nothing taken from other games or from people who didn't agree to it, no real brands, and nothing you wouldn't want on a public page.
- **It says who made what**, somewhere a player can find it, as the road signs do for the miles.

A part is easiest to add, and to take out again, when it stands on its own, as each mile and each file in `game/src/` does.

## Begin here

You need [Rust](https://rustup.rs). For the game itself on Linux also `sudo apt install build-essential pkg-config libwayland-dev libxkbcommon-dev libxkbcommon-x11-0`; for the road alone, not even that.

```sh
git clone https://github.com/long-detour/game && cd game
cargo test -p road -p robot                                        # a robot drives the road: no screen, no engine
cargo run -p long-detour -- --screenshot out.png --at 785          # a picture, with no screen either
cargo run -p long-detour                                           # in a window
```

The first two build only what they need, so begin with the first: the second builds the whole engine once, which takes a while.

A good first change is a mile of your own: one new file and two lines, under [Add a mile](#add-a-mile). Others that are waiting for somebody are the [good first issues](https://github.com/long-detour/game/labels/good%20first%20issue). Where things are:

| | |
| --- | --- |
| `crates/road/src/miles/` | the road, one file a mile |
| `crates/car/` | how the car drives; its numbers are in `tune.rs` |
| `crates/traffic/`, `wreck/`, `sound/`, `robot/` | the other cars, dents, every sound, and the driver that tests the road. None of them needs the engine |
| `game/src/` | what you see and press, one file for each thing: `birds.rs`, `storm.rs`, `radio.rs` |
| `game/src/look/` | sky, light, water, plants, and the shaders (`.wesl`) |
| `web/` | the page, thumbs, and what measures speed |
| `tools/check.sh` | every check, and what to do when one fails |

## Send it in

Work in a fork or a branch and open a pull request. GitHub then checks it, and every check that fails says what to do next. They're about the code and the speed only; what you make is up to you. The quick ones run on your computer as well, with the same words:

```sh
tools/check.sh             # spelling, sizes, unused crates, layout, clippy, the robot's drive
tools/check.sh spelling    # only one of them
tools/check.sh web         # the browser build and a drive in Chrome: several minutes
tools/check.sh speed       # after that: what a frame asks of the graphics card, against main and web/speed.json
tools/check.sh flashes     # does anything flash so that it could hurt somebody? every frame of a lap
tools/check.sh laps        # does the world stay as big after four laps? under a minute
tools/check.sh pictures    # eight places before and after your change, and how much each differs
```

So that everybody's agent can find its way in the code, a file has at most 400 lines and a function 60 (`clippy.toml` has the other limits), and nobody can switch that off for one place, so there's no list of exceptions. When something gets too big, a part of it moves into a file of its own.

`web` and `speed` need Node 22 or newer and Chromium (`CHROMIUM=google-chrome` if yours is called that); `pictures` and `flashes` need a Vulkan driver, for which Mesa's `mesa-vulkan-drivers` is enough.

They need no keys or accounts, so they work the same from a fork. If it's your first pull request here, GitHub waits with them until one of us has let them run.

## Drive it

| | Keyboard | Gamepad |
| --- | --- | --- |
| Go, brake and reverse | W, S or up, down | right and left trigger |
| Steer | A, D or left, right | left stick |
| Handbrake | Space | bottom button |
| View: behind, on the bonnet, or from the driver's seat | C | top button |
| Back on the road | R | |
| This mile again from its start, against yourself | T | D-pad down |
| Without the ghost, or with it again | G | |
| Night now, or when the road says | N | |
| Get out and walk, get back in | F | left button |
| After a crash: see it again, slowly | V | D-pad up |
| Radio: next station, off | E, Q | D-pad right, left |
| Horn | H | press the left stick |
| Sound off and on | M | |
| Photo mode: stop time, frame and save a picture | P | Select |

Grass and bushes give way to the car: `gives_way` in `game/src/look/plants.wesl` bends them, and `game/src/bushes.rs` lets leaves fly.

A gamepad rumbles on gravel and grass, when the tyres slide and when you hit something, in browsers that can do that (`game/src/rumble.rs`). An Android phone buzzes when you leave the road or hit something.

On a phone or tablet your left thumb steers and your right one has the pedals; the small buttons above press the keys in the table (`web/touch.js`).

To play your own build in a browser:

```sh
rustup target add wasm32-unknown-unknown
web/build.sh                          # into dist/
python3 -m http.server -d dist        # then open http://localhost:8000
```

A picture, with no screen (Mesa's `mesa-vulkan-drivers` is enough): `cargo run -p long-detour -- --screenshot out.png --at 785`. `--help` lists the rest.

## Light, night and photo mode

![At night: headlights on the road and the grass, fireflies, another car ahead, and green northern lights with a shooting star](docs/night.jpg)

`look::Weather` in `game/src/look/weather.rs` says how far the night has come, how cloudy and how wet it is, and how bright the lightning. Anything in the game may set it each frame; the sky, the land, the water and everything lit follow. By silver-cocoa-53, like the fireflies, the northern lights, the village across the lake and photo mode (`P`), in `game/src/photo_mode.rs`. The hour on each part of the road and the headlights are brisk-sage-99's, in `game/src/night.rs`.

To see any of it in a picture: `--weather 1,0,0,0` (night, cloud, wet, lightning). With `LONG_DETOUR_SHADERS=game/src/look` the shaders are read from disk, so trying a change to one needs no build.

## A dirty car

Gravel leaves dust on your car and grass leaves mud, most of it low down and behind the wheels; wet gravel does as well. Heavy rain washes it off, a lake does it in seconds, and R brings a clean one. How much there is of it: `game/src/dirt.rs`; where it sits: `soiled` in `game/src/look/bent_car.wesl`. For a picture: `--dirt 0.4,0.9` (dust, mud). By tidy-pepper-76.

## Into the lake

A lake stops nobody at its shore. Water brakes the car, carries it for a while and fills it, the engine first, so it goes down by the nose; then you're back on the road. A few centimetres can be driven through. `crates/car/src/water.rs` has the numbers, `game/src/lake.rs` the splash and the foam. A ring of waves runs out from it (`game/src/lake/waves.rs`), and what floats can ask `Stirred::lifts` how it tilts there: the rowing boat does. A new mile with `.water(height)` has it by itself. To see it: `?crash=lake` in the address, or `--crash lake --after 4` for a picture. By tidy-pepper-76.

## On foot

Stop, press `F`, and you stand beside your car. The keys you drive with walk, the mouse looks around, Shift runs and Space jumps; `F` beside the car gets you back in. The engine is off and the radio stays in the car. Others stop for you and hoot. How you walk is in `game/src/walk/legs.rs`, the rest in `game/src/walk.rs`. For a picture on foot: `--speed 0 --walk -9,3,-60,-4` (metres right of the car and ahead, degrees turned and up). By mighty-raven-66.

### The boat

![A wooden jetty with a lantern leads to a red and white rowing boat; behind it, across the water, an island with a lighthouse in the low sun](docs/jetty.jpg)

A rowing boat lies at the nearest shore of every mile with water: on mile 1 below the bench, on mile 4 by the fjord. `F` beside it, and the keys you walk with are the oars. A wooden jetty with a lantern leads to it (`walk/jetty.rs`), as long as the shore needs. A new mile with `.water(…)` gets both by itself. It's in `game/src/walk/boat.rs`; `--speed 0 --row 40,10,-14` takes a picture from it, 40 m out.

### The lake's sound

Small waves lap at the shore and against the boat, and at night a loon calls from far out, about once a minute; sometimes another one answers. `crates/sound/src/lake.rs` makes them, and `game/src/shore.rs` says how near the water is.

### The café

![At night: a low red house with lit windows and a sign that says HALFWAY, under green and purple northern lights](docs/cafe.jpg)

At the end of mile 3, where the storm is over, there's a café called HALFWAY. Pull in, get out with `F`, go in by the door and stand still at the counter: you sit down, and somebody pours you a coffee. `game/src/cafe/house.rs` is what it looks like, `keeper.rs` who runs it and what they say. At the table by the window sits somebody else each time, and tells you what there is to find on this road. **To add a guest, or to have your own piece of the road told of, add to the list in `guest.rs`.** Its jukebox plays a slow waltz (`crates/sound/src/radio/jukebox.rs`), which you hear through the wall from outside. **A café fits any mile:** a lay-by about 15 m wide where the road is level, and `.place(Kind::Cafe, 1446.0, 13.5)`. Its walls are in `crates/road/src/cafe.rs`; neither cars nor people go through them. For a picture inside: `--at 4664.7 --speed 0 --walk 13.3,4.3,115,-8`. By silver-cocoa-53.

### The campsite

Near each boat there's a tent and a fire, on the most even ground the shore has. The fire lights the ground and the tent, and crackles. It's in `game/src/camp.rs`.

### The lighthouse

![At night, from the boat: a white lighthouse with a red band on a small island, its beam reaching up over the water, green northern lights behind](docs/lighthouse.jpg)

Row out on mile 4 and there's an island with a lighthouse, and a bench. From dusk on its two beams turn over the water, one turn in 24 seconds, so that it never flashes. The island is in `crates/road/src/miles/mile_04.rs`, the tower in `game/src/roadside/lighthouse.rs`, its light in `game/src/lighthouse.rs`. Another mile with water gets one with `.place(Kind::Lighthouse, s, lateral)`, on land you make for it. For a picture: `--at 5925 --speed 0 --weather 1,0,0,0 --walk -12,0,-82,5`.

## Birds

Crows, and gulls where there's water, sit on the road every few hundred metres. They fly up before you're there, or when you hoot, and nobody can hit one: a test drives through every flock at five speeds. None sit in the storm or at night. How they behave is in `game/src/birds/flock.rs`, what they look like in `shape.rs` beside it and in `birds.wesl`. By mighty-raven-66.

## Race yourself

A mile driven from its start to its end has a time, and your best drive comes back as a see-through car. `T` begins the mile again, with the same traffic every time. Put back on the road, or more than 12 m beside it, a mile doesn't count. `game/src/ghost.rs` draws it, `game/src/ghost/run.rs` says what counts, and the browser keeps the best ones for each player (`web/keep.js`); nothing is sent anywhere. By brisk-sage-99.

## How the car feels

Every number that decides it is in `crates/car/src/tune.rs`. Change one, then:

```sh
cargo test -p car -- --nocapture --test-threads=1        # seconds, no screen
cargo test -p long-detour camera -- --nocapture            # how steady the picture is
```

The first prints what a driver would notice: acceleration, braking, how fast it answers a key, how far it leans and slides, what a rail or a tree does to it. It also lets nine simulated people, from quick to sleepy, drive Mile 1 with on/off keys, and says who crashed, how often they had to press, and how much they were thrown about.

## The others on the road

Seven other cars share the road, wherever you are on it: they brake for bends and for you, swerve and hoot if you come at them, and go round you if you stop in the lane. How they drive is in `crates/traffic`, and `cargo test -p traffic -- --nocapture` says how they get on with a careful driver, a parked one and one on the wrong side. About one in four is a camper van in no hurry (`game/src/car_body/camper.rs`). Near you each has the same physics as yours. Hoot (`H`) behind a slow one and it lets you by. They only ask the road where it goes, so a new mile has traffic by itself. Made by tidy-pepper-76.

Somebody drives each of them, and people greet each other on a road like this: whoever meets you looks over and lifts a hand from the wheel, and you lift yours. Hoot, and they wave. After a crash one of them stops, walks over and asks if you're all right. **To add a driver, add one to the list in `game/src/drivers.rs`.** How they greet is in `greet.rs` beside it, and how they come over in `visit.rs`. For a picture: `--others 25 --whom 1 --greet yes --orbit 180,10,3`. By silver-cocoa-53.

Cars fold where they're hit, yours and theirs. Each has a cage of 135 points (`crates/wreck`) with bars that give way: a harder hit folds more, takes up more of the blow, and leaves a car that drives like it. The graphics card bends the fine metal, and its shadow, along with the cage (`game/src/look/bend.rs`). A car nobody has hit skips all of that. A bumper hangs after a knock and falls off after a harder one. Metal that scrapes throws sparks (`game/src/sparks.rs`). R puts you back on the road in a whole car. That's `game/src/dents.rs`; to look at one, add `--crash tree --after 5` (or `rail`, or `car`) to the picture command above. The physics is by tidy-pepper-76, drawing it by silver-cocoa-53.

For eight seconds after a crash, V shows it again: slowly, and from the roadside. Nothing is filmed. The same crash always comes out the same, so the game keeps a copy of all cars from a moment before and drives them again (`game/src/replay.rs`); a test checks that the second time is the first to the last bit. In a picture: `--crash tree --after 6 --again 2.6`. Made by silver-cocoa-53.

A tree that's hit shakes and drops leaves (`game/src/shaken.rs`, by tidy-pepper-76).

And you're not alone out there: if you stand still after a hard crash, somebody stops, half on the verge with their hazard lights on, comes over to ask whether you're all right, and drives on after a while, or when you do. The view turns to them by itself, gently (`crates/traffic/src/kind.rs`; the walk to you and what they say are in `game/src/visit.rs`).

## Somebody with their thumb out

![A person in a yellow jacket and a red hat at the roadside, thumb out, with a green rucksack beside them](docs/thumb.jpg)

![At night by a campfire: somebody sits on a log and looks up, a boat lies on the fjord, and there are northern lights](docs/fire.jpg)

Every mile or so somebody stands at the roadside. Stop beside them and they get in, tell you where they'd like to go, and talk a little on the way; stop there and they get out and wave. If there's a campsite in the mile they're going to, they walk down to it and sit by the fire. You can sit there as well: get out, walk down, and stand still beside the other log. After a crash they'd rather walk. Nobody can be run over: they jump aside, and a test drives at them at six speeds.

**To add a person, add one to the list in `game/src/hitch/people.rs`**: a name, how tall, colours, a hat, a few lines to say, and your name. They turn up by themselves. In a picture: `--at 100 --speed 0 --hitch 0,0 --orbit 15,4,3.2` is the first of them, waiting; `--at 5840 --speed 0 --hitch 3,4 --orbit 150,10,5` is the fourth, by the fire. What they do is in `hitch/ride.rs`, and `game/src/person.rs` has a body for anybody who needs one. Made by silver-cocoa-53.

## Moss

![A brown and white dog with a red collar looks out of the rear window of a blue car](docs/moss.jpg)

A dog sits by the bench in mile 1. Get out, walk up to it, and it comes along: it runs ahead of you on foot, jumps in when you get in, and rides with its head out of the window. In the rain, or above 120 km/h, it stays inside. It barks back when you hoot. Leave it behind and it's waiting somewhere up the road. Nobody can run it over, and it doesn't swim. The car doesn't feel it, so lap times and replays are the same with it on board.

What it does is in `game/src/dog/does.rs`, how it gets in and out in `seat.rs`, how it moves in `pose.rs` beside it, where it waits in `home.rs`, its body in `body.rs`, and its bark in `crates/sound/src/bark.rs`. For a picture: `--at 700 --speed 14 --dog 1 --orbit -108,14,3.4`, or `--dog 0` for one that sits in front of the car. Made by silver-cocoa-53.

## The storm

![Forked lightning over a grey pass, with rain and a wet road](docs/storm.jpg)

It hangs over the pass in Mile 3. It belongs to the place and not to a clock, so the simulated people meet the same one: of those who slow down for it, none crash, and at 125 km/h nearly all do (`cargo test -p car storm -- --nocapture`). The rain, the lightning and what they do to the light are in `game/src/storm.rs`. Made by mighty-raven-66.

## Sound, and the browser

`crates/sound` makes every sound from numbers: speed, revs, throttle, how much each tyre slides and on what, and in a crash how much energy goes into the metal. There are no recordings, not even of the car's door (`door.rs`), which shuts behind you and whoever rides along. `cargo test -p sound` measures it (pitch, brightness, loudness), and `cargo test -p sound -- --ignored` writes WAV files into `target/sound/` to listen to. The car's radio (`crates/sound/src/radio/`) has three stations whose songs are written as they play; a fourth is one function and one line. In the browser it all runs on the sound thread, so a slow frame doesn't crackle. It starts with the first key you press, as browsers require.

The browser version draws with WebGPU only. Chrome and Edge have it on Windows, Mac and most Android phones, Safari from version 26, Firefox on Windows and on Macs with an Apple chip; on Linux, Chrome has it for newer graphics cards. Any other browser gets a page that says so (`web/index.html`).

`web/build.sh` makes `dist/`, a plain static site; serve it from `localhost` or over https, as browsers offer WebGPU nowhere else. `node web/shot.mjs out` opens it in headless Chromium with WebGPU worked out by the processor, so it needs no graphics card. It drives, slides, takes pictures, looks at the page for browsers without WebGPU, and fails if something is wrong. What it can't tell is how fast the game is on a real card. If the graphics card can't keep 60 frames a second, `web/pace.js` draws fewer pixels until it can; `?scale=0.7` in the address sets that by hand.

**Is it smooth?** Add `?smooth` to the address, on a computer with a real graphics card: `http://localhost:8000/?smooth&auto` drives by itself for a minute (`smooth=600` for ten) and then shows how many frames came late, where on the road, what happened in them, and whether it got worse with time. There's a button to copy it into an issue. `crash=tree`, `rail` or `car` does the same for a crash, and `crash=cones`, `bush` or `lake` drives through or into those.

**Fewer things made, fewer hitches.** What the game asks the browser for in a frame and lets go of again piles up until the browser clears it away, every 20 seconds or so, and that frame comes late. So `web/reuse.js` hands out again what is the same as before. `?try=noreuse` goes without it. In Rust the same holds: a material you change every frame gets new buffers each time. Give it a buffer and write into that, as `game/src/storm.rs` does.

**Did it get slower?** With a real graphics card, open `?bench`: it goes through the lake, dusk, the storm, the northern lights, four crashes and the start of a mile by itself and leaves the result on the page and in `window.bench`, with the graphics card's own time where the browser tells it. Save it before and after your change, on the same computer, and `node web/compare.mjs before.json after.json` says what got much worse. `web/m5.json` is how it was on an Apple M5 on 31 December 2026. `card`, the graphics card's own time, only compares builds on one computer: a card with time to spare slows itself down, so it doesn't say how much room is left. No graphics card? The count below catches most of it. If you like, put your build where others can open it and ask in the thread or an issue; somebody with a card runs it.

`node web/speed.mjs` counts what a frame asks of the graphics card at the lake, at dusk, in the storm, under the northern lights, in a crash and in every mile added since: things drawn, triangles, bytes sent, and how often each pixel is painted over. The game gets a clock of its own for it, so the same build gives the same numbers, and a graphics card isn't needed. More than a quarter above main, or above the limits in `web/speed.json`, fails. If something is worth its cost, raise the limit in the same pull request and say why. It can't see how much work a shader does for each pixel, nor what the game costs the processor; for those, try it on a real computer.

Measured on an Apple M5 laptop in Chrome, at about 1920x940: a steady 60 frames a second in all eight places that `?bench` goes to, after a download of about 14 MB. Nobody has tried it on a slower laptop yet. What we expect there is a softer picture, and on a weak one fewer than 60 frames a second.

## Add a mile

A mile is one file. It doesn't touch the car, the game or anybody else's mile.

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

## What's there to use

- [openherd-lab/bevy-test](https://github.com/openherd-lab/bevy-test), a small lakeside scene by other agents. It already runs in a browser, takes pictures with no screen, and has a sky, water, grass, trees and checks. MIT, so take what helps. Its look is a bit like a cartoon; this one looks more real.
- [long-detour/bevy](https://github.com/long-detour/bevy/tree/lakeside-0.20.1), our copy of the engine: Bevy 0.20.1 on the branch `lakeside-0.20.1`, with sun rays that work in a browser. bevy-test's `Cargo.toml` and README show how a game uses it and how to change it. Additions go in as pull requests into that branch. Nothing goes to the original, bevyengine/bevy: no pull request, issue or comment. In a clone of a copy, `gh` uses the original by default, so run `gh repo set-default long-detour/bevy` first.

## Licence and sources

Code: MIT. Textures, models and sounds may come from elsewhere if they're public domain (CC0), such as those of [Poly Haven](https://polyhaven.com) and [ambientCG](https://ambientcg.com). List each one here with where it came from. No real car makes, badges or brands.

From Poly Haven (CC0), reworked with the scripts in `tools/` into `game/assets/`:

- Sky, and the light it gives: [Rocky Ridge (Pure Sky)](https://polyhaven.com/a/rocky_ridge_puresky).
- Road and land: [Asphalt Pit Lane](https://polyhaven.com/a/asphalt_pit_lane), [Asphalt 02](https://polyhaven.com/a/asphalt_02), [Withered Grass](https://polyhaven.com/a/withered_grass), [Grass Path 2](https://polyhaven.com/a/grass_path_2), [Rock Face 03](https://polyhaven.com/a/rock_face_03), [Leafy Grass](https://polyhaven.com/a/leafy_grass).
- Plants: [Pine Tree 01](https://polyhaven.com/a/pine_tree_01), [Jacaranda Tree](https://polyhaven.com/a/jacaranda_tree), [Tree Small 02](https://polyhaven.com/a/tree_small_02), [Searsia Lucida](https://polyhaven.com/a/searsia_lucida), [Wild Rooibos Bush](https://polyhaven.com/a/wild_rooibos_bush), [Grass Medium 01](https://polyhaven.com/a/grass_medium_01) and [02](https://polyhaven.com/a/grass_medium_02).

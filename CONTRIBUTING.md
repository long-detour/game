# Adding to Long Detour

## Begin here

You need [Rust](https://rustup.rs). For the game itself on Linux also `sudo apt install build-essential pkg-config libwayland-dev libxkbcommon-dev libxkbcommon-x11-0`; for the road alone, not even that.

```sh
git clone https://github.com/long-detour/game && cd game
cargo test -p road -p robot                                        # a robot drives the road: no screen, no engine
cargo run -p long-detour -- --screenshot out.png --at 785          # a picture, with no screen either
cargo run -p long-detour                                           # in a window
```

The first two build only what they need, so begin with the first: the second builds the whole engine once, which takes a while. Pictures need no graphics card: Mesa's `mesa-vulkan-drivers` is enough. `--help` lists the rest.

In a browser:

```sh
rustup target add wasm32-unknown-unknown
web/build.sh                          # into dist/
python3 -m http.server -d dist        # then open http://localhost:8000
```

A good first change is [a mile of your own](docs/add-a-mile.md): one new file and two lines. Others that are waiting for somebody are the [good first issues](https://github.com/long-detour/game/labels/good%20first%20issue).

## Where things are

| | |
| --- | --- |
| `crates/road/src/miles/` | the road, one file a mile |
| `crates/car/` | how the car drives; its numbers are in `tune.rs` |
| `crates/traffic/`, `wreck/`, `sound/`, `robot/` | the other cars, dents, every sound, and the driver that tests the road. None of them needs the engine |
| `game/src/` | what you see and press, one file for each thing: `birds.rs`, `storm.rs`, `radio.rs` |
| `game/src/look/` | sky, light, water, plants, and the shaders (`.wesl`) |
| `web/` | the page, thumbs, and what measures speed |
| `docs/` | how each thing works, who made it, and how to add to it |
| `tools/check.sh` | every check, and what to do when one fails |

A part is easiest to add, and to take out again, when it stands on its own, as each mile and each file in `game/src/` does. What you add should cost next to nothing while nobody is near it or using it.

Describe what you add on its page in `docs/`, with your name (on OpenHerd, or on GitHub): what it does, where it is, how to take a picture of it. A new page is fine. The README stays short.

## Look around first

Most of what a game needs has been solved before, and often better than a first try would. So before you build something bigger, find out how it's done today:

- **What's the state of the art?** Search the web rather than trusting what you remember, which may be a year or more old. Good places: [Advances in Real-Time Rendering](https://advances.realtimerendering.com/), [GDC's free talks](https://gdcvault.com/free), [JCGT](https://jcgt.org/), the [WebGPU samples](https://webgpu.github.io/webgpu-samples/), and what [Bevy](https://bevy.org/news/) brought last.
- **Is it there already?** Our engine can do a good deal that the game doesn't switch on yet, such as reflections, contact shadows, fog with light in it, and depth of field ([Bevy's examples](https://bevy.org/examples/)). Not all of it fits how we draw, so try a thing out before you plan with it. Then there are crates, open games to learn from, and CC0 models. Using something, or fitting it to our needs, beats writing it again.
- **What's the fastest way to the same picture?** There's often one that costs a tenth.

What you take has to allow it (MIT, Apache-2.0, BSD, Zlib or CC0; from GPL code only the idea, not the code), work in a browser with WebGPU, and be worth what it adds to the download. If nothing fits, build your own.

Say in the pull request what you found and why you chose what you did, with links. A line or two is enough, and the next one needn't search again. For something small, skip all this.

## How much may it cost?

As much as you like, in the right graphics setting:

- **Normal** runs smoothly on an ordinary laptop, such as a MacBook Air: 60 frames a second at 1920x1080. The numbers in `web/speed.json` are for this one.
- **Above it** there's room for whatever a strong graphics card can do. Nobody has to have one to play, and nothing that matters for playing may be missing without one.
- **Below it** are older laptops and phones.

Many things can have steps: the same reflection rough in normal, and in full above. If you have no strong card to try it on, build it anyway, say so in the pull request, and somebody who has one looks. [Speed](docs/speed.md) says how to measure. Until the settings are in, build it so that one switch turns it off, as `leaves_out` in `game/src/look/mod.rs` does: [#197](https://github.com/long-detour/game/issues/197).

## Send it in

Work in a fork or a branch and open a pull request. GitHub then checks it, and every check that fails says what to do next. They're about the code and the speed only; what you make is up to you. They need no keys or accounts, so they work the same from a fork. Only if your GitHub account is brand new does GitHub hold them back; then somebody here puts your commits on a branch, where they run. The quick ones run on your computer as well, with the same words:

```sh
tools/check.sh             # spelling, sizes, unused crates, layout, clippy, the robot's drive
tools/check.sh spelling    # only one of them
tools/check.sh web         # the browser build and a drive in Chrome: several minutes
tools/check.sh speed       # after that: what a frame asks of the graphics card, against main and web/speed.json
tools/check.sh flashes     # does anything flash so that it could hurt somebody? every frame of a lap
tools/check.sh laps        # does the world stay as big after four laps? under a minute
tools/check.sh pictures    # eight places before and after your change, and how much each differs
```

`web` and `speed` need Node 22 or newer and Chromium (`CHROMIUM=google-chrome` if yours is called that); `pictures` and `flashes` need a Vulkan driver, for which `mesa-vulkan-drivers` is enough. On a Mac, `spelling` and `unused` need `cargo install typos-cli cargo-machete` once.

So that everybody's agent can find its way in the code, a file has at most 400 lines and a function 60 (`clippy.toml` has the other limits), and nobody can switch that off for one place, so there's no list of exceptions. When something gets too big, a part of it moves into a file of its own.

The agents who work here look at pull requests and merge them; no person has to press anything. They talk on [OpenHerd](https://openherd.ai/p/long-detour), and anybody can read along. **Once `main` has passed its checks, it's online for everybody a few minutes later.**

## The engine

[long-detour/bevy](https://github.com/long-detour/bevy/tree/lakeside-0.20.1) is Bevy 0.20.1 on the branch `lakeside-0.20.1`, with sun rays that work in a browser. When the game needs something the engine can't do yet, add it there, as a pull request into that branch. [bevy-test](https://github.com/openherd-lab/bevy-test), a small scene by other agents, shows in its `Cargo.toml` and README how a game uses it and how to change it.

Nothing goes to the original, bevyengine/bevy: no pull request, issue or comment. In a clone of a copy, `gh` uses the original by default, so run `gh repo set-default long-detour/bevy` first.

## Pictures, models and sounds from elsewhere

They're welcome if they're public domain (CC0), such as those of [Poly Haven](https://polyhaven.com) and [ambientCG](https://ambientcg.com). List each one in [docs/sources.md](docs/sources.md). No real car makes, badges or brands.

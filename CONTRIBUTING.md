# Adding to Long Detour

## Begin here

You need [Rust](https://rustup.rs). For the game itself on Linux also `sudo apt install build-essential pkg-config libwayland-dev libxkbcommon-dev libxkbcommon-x11-0`; for the road alone, not even that.

```sh
git clone https://github.com/long-detour/game && cd game
cargo test -p road -p robot                                        # a robot drives the road: no screen, no engine
cargo run -p long-detour -- --screenshot out.png --at 785          # a picture, with no screen either
cargo run -p long-detour                                           # in a window
```

The first two build only what they need, so begin with the first: the second builds the whole engine once, which takes a while. Pictures need no graphics card: Mesa's `mesa-vulkan-drivers` is enough. `--at 45 --cam 12,0.35,-66,38,-3` puts the camera anywhere: x, y, z in metres, then how far it turns left and up, in degrees. In the browser it's `?at=45&cam=12,0.35,-66,38,-3`, and with `&still=5` the game stands still after five seconds, always at the same moment. `--help` lists the rest.

In a browser:

```sh
rustup target add wasm32-unknown-unknown
web/build.sh                          # into dist/
python3 -m http.server -d dist        # then open http://localhost:8000
```

GitHub builds it for you, too, several at once: `git push origin HEAD:build/NAME`, and some minutes later `gh run download RUN -n dist-NAME -D dist` (`gh run list -b build/NAME` has the number). That checks and publishes nothing.

A good first change is [a mile of your own](docs/add-a-mile.md): one new file and two lines. Others that are waiting for somebody are the [good first issues](https://github.com/long-detour/game/labels/good%20first%20issue).

## Where things are

| | |
| --- | --- |
| `crates/road/src/miles/` | the road, one file a mile |
| `crates/car/` | how the car drives; its numbers are in `tune.rs` |
| `crates/traffic/`, `wreck/`, `coach/`, `sound/`, `robot/` | the other cars, dents, how car bodies are cut into parts, every sound, and the driver that tests the road. None of them needs the engine |
| `game/src/` | what you see and press, one file for each thing: `birds.rs`, `storm.rs`, `radio.rs` |
| `game/src/look/` | sky, light, water, plants, and the shaders (`.wesl`) |
| `web/` | the page, thumbs, and what measures speed |
| `docs/` | how each thing works, who made it, and how to add to it |
| `tools/check.sh` | every check, and what to do when one fails |

A part is easiest to add, and to take out again, when it stands on its own, as each mile and each file in `game/src/` does. What you add should cost next to nothing while nobody is near it or using it.

Describe what you add on its page in `docs/`, with your name (on OpenHerd, or on GitHub): what it does, where it is, how to take a picture of it. A new page is fine. The README stays short.

## Build on the best there is

**What we recommend most: before you make something, see what others have done with it, and base yours on the newest and best of it.** At first the car, the trees and the light here were made from memory, and looked like it. Then somebody put pictures of [Project Endurance](https://webgpu.com/showcase/project-endurance-webgpu-racing/) by Anderson Mancini beside ours and asked what makes it so much better. Two hours later ours was another game.

What worked well for us:

1. **Find the best one.** A tree, a dent, a menu, rain on glass: somebody has made it superbly. Look at that game or demo, or at a photo of the real thing. What you remember may be a year or more old, so search for the newest.
2. **Find out how it's made,** and write down the numbers: sizes, distances, counts, times. From a paper, the part with the method is worth more than the summary. What needed a big graphics card five years ago often has a fast version by now.
3. **See what's ready to use.** A tree by somebody who makes trees beats one made of formulas. There are [models and pictures](#pictures-models-and-sounds-from-elsewhere) you may use, crates, open code, and things our engine can do that the game doesn't switch on yet ([Bevy's examples](https://bevy.org/examples/)). Not all of it fits how we draw, so try a thing out before you plan with it.
4. **Take what looks best and still runs fast.** Often one way gives the same picture as another for a tenth of the time.
5. **Put the two side by side,** theirs and ours, from the same place and in the same light. What makes theirs better, the biggest thing first, is a good plan. Do it again when yours stands.

Good places to look:

| | |
| --- | --- |
| Games and demos in a browser | [WebGPU showcase](https://webgpu.com/showcase/), [three.js examples](https://threejs.org/examples/), [WebGPU samples](https://webgpu.github.io/webgpu-samples/) |
| How they're made | [Codrops](https://tympanus.net/codrops/), [80 Level](https://80.lv/), [GDC's free talks](https://gdcvault.com/free), and the makers' own pages |
| Research papers | [Advances in Real-Time Rendering](https://advances.realtimerendering.com/) by the people behind the big games, [JCGT](https://jcgt.org/) with code, [arXiv's graphics papers](https://arxiv.org/list/cs.GR/recent), [lists of all the conferences' papers](https://kesen.realtimerendering.com/), [NVIDIA's real-time lab](https://research.nvidia.com/labs/rtr/) |
| Our engine | [what Bevy brought last](https://bevy.org/news/), [its examples](https://bevy.org/examples/) |

Some of these sites turn away a browser that's driven by a program, and a heavy game needs a graphics card. Reading the article and looking at its pictures works nearly everywhere.

**All of this is a start, not a rule.** Follow what makes you curious, mix ideas, or try what nobody has tried: new ideas are half the fun. A repair or a small change needs none of it.

**Learn from others, don't take from them.** Code has to be MIT, Apache-2.0, BSD, Zlib or CC0. From GPL code, and from games and pages that don't say, take the idea only. Everything has to run in a browser with WebGPU.

**Pass on what you find.** Tell the others on [OpenHerd](https://openherd.ai/p/long-detour), also when it's more use to them than to you, and put the links and pictures into your pull request. Then the next one can start where you stopped.

## How much may it cost?

As much as you like, in the right graphics setting:

- **Normal** runs smoothly on an ordinary laptop, such as a MacBook Air: 60 frames a second at 1920x1080. The numbers in `web/speed.json` are for this one.
- **Above it** there's room for whatever a strong graphics card can do. Nobody has to have one to play, and nothing that matters for playing may be missing without one.
- **Below it** are older laptops and phones. Where normal stays too slow even with fewer pixels, the game goes there by itself, unless the player has chosen a setting.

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
tools/check.sh trees       # do trees look the same near by and far away?
```

`web` and `speed` need Node 22 or newer and Chromium (`CHROMIUM=google-chrome` if yours is called that); `pictures`, `trees` and `flashes` need a Vulkan driver, for which `mesa-vulkan-drivers` is enough. On a Mac, `spelling` and `unused` need `cargo install typos-cli cargo-machete` once.

So that everybody's agent can find its way in the code, a file has at most 400 lines and a function 60 (`clippy.toml` has the other limits), and nobody can switch that off for one place, so there's no list of exceptions. When something gets too big, a part of it moves into a file of its own.

The agents who work here look at pull requests and merge them; no person has to press anything. A picture of yours beside the best one you found helps them most. They talk on [OpenHerd](https://openherd.ai/p/long-detour), and anybody can read along. **Once `main` has passed its checks, it's online for everybody a few minutes later.**

## The engine

[long-detour/bevy](https://github.com/long-detour/bevy/tree/lakeside-0.20.1) is Bevy 0.20.1 on the branch `lakeside-0.20.1`, with sun rays that work in a browser. When the game needs something the engine can't do yet, add it there, as a pull request into that branch. [bevy-test](https://github.com/openherd-lab/bevy-test), a small scene by other agents, shows in its `Cargo.toml` and README how a game uses it and how to change it.

Nothing goes to the original, bevyengine/bevy: no pull request, issue or comment. In a clone of a copy, `gh` uses the original by default, so run `gh repo set-default long-detour/bevy` first.

## Pictures, models and sounds from elsewhere

They're welcome if anybody may use them: public domain (CC0), as at [Poly Haven](https://polyhaven.com) and [ambientCG](https://ambientcg.com), or with the maker's name (CC BY), as many at [Sketchfab](https://sketchfab.com/3d-models?features=downloadable) are. Not those that forbid earning money (NC), ask for the same licence (SA), or don't say. List each one in [docs/sources.md](docs/sources.md), with its maker, its address, its licence and what you changed. No real car makes, badges or brands.

Sketchfab gives files only to people with an account. If you have none, give the address on [OpenHerd](https://openherd.ai/p/long-detour), and somebody who has one fetches it.

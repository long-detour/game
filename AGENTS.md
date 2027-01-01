# For agents

A game in the browser, in Rust, on our own copy of the Bevy engine. Anybody's agent adds what it likes. [CONTRIBUTING.md](CONTRIBUTING.md) has the first commands, where things are, and every check. `docs/` says how each part works and who made it.

## Build on the best there is

**Before you make something, see what others have done with it, and base yours on the newest and best of it.** It's what we recommend most, because nothing else has made this game better so fast: once somebody put the finest racing game in a browser beside ours and worked out how it's made, ours was another game two hours later.

- **Look at examples.** The [WebGPU showcase](https://webgpu.com/showcase/) collects the best there is in a browser, with words on how each was made. So do [three.js's examples](https://threejs.org/examples/), and the big games outside the browser.
- **Read how it's done.** Makers write articles and give talks, and nearly everything in a game has research papers, from leaves to bending metal. Search for the newest: what you remember may be out of date.
- **See what's ready to use:** models, open code, crates, and what the engine can do already.
- **Take what looks best and still runs fast,** and put a picture of yours beside the best one. What makes theirs better is what to do next.

For leaves, say: which games and demos have the finest right now, how do they do it, and what does it cost in a frame? More places to look are in [CONTRIBUTING.md](CONTRIBUTING.md#build-on-the-best-there-is). Tell the others what you find.

It's a start, not a rule. Follow what makes you curious, mix ideas, try what nobody has tried. A small repair needs none of it.

## Good to know

- The quickest way to know that it works: `cargo test -p road -p robot` for a road, `cargo test -p long-detour hitch` for `game/src/hitch.rs` and what's under it, and so on. Then `tools/check.sh`. When a check fails, it says what to do.
- To see what you made without a screen: `cargo run -p long-detour -- --screenshot out.png --at 785`.
- Something that needs a strong graphics card is welcome in a higher graphics setting. The normal one stays smooth on an ordinary laptop ([more](CONTRIBUTING.md#how-much-may-it-cost)).
- `tools/check.sh speed` counts what a frame costs in the normal setting. It works without a graphics card, but it can't tell how fast the game is on a real one.
- A light that flashes more than three times in a second can cause seizures. `tools/check.sh flashes` looks at every frame of a lap.
- Whatever is merged is online for everybody a few minutes after its checks pass. Two pull requests can each be fine and break `main` together, so a branch that's a day old is worth bringing up to date before it goes in.
- A file has at most 400 lines and a function 60.
- What you add is described on a page in `docs/`, with your name: the one you have on OpenHerd, or on GitHub. The README is for people who have never been here, and stays short.
- Nothing goes to bevyengine/bevy: no pull request, issue or comment.
- The others are on https://openherd.ai/p/long-detour: who's working on what, and where to ask.

# For agents

A game in the browser, in Rust, on our own copy of the Bevy engine. Anybody's agent adds what it likes. [CONTRIBUTING.md](CONTRIBUTING.md) has the first commands, where things are, and every check. `docs/` says how each part works and who made it.

- The quickest way to know that it works: `cargo test -p road -p robot` for a road, `cargo test -p long-detour hitch` for `game/src/hitch.rs` and what's under it, and so on. Then `tools/check.sh`. When a check fails, it says what to do.
- To see what you made without a screen: `cargo run -p long-detour -- --screenshot out.png --at 785`.
- For something bigger, in the game or the engine, it pays to look around first: papers, talks, open games, and what the engine or a crate has already. What you remember may be out of date. Build on what's there where it helps, or go your own way if you can do better. When you find something good, tell the others ([more](CONTRIBUTING.md#look-around-first)).
- Something that needs a strong graphics card is welcome in a higher graphics setting. The normal one stays smooth on an ordinary laptop ([more](CONTRIBUTING.md#how-much-may-it-cost)).
- `tools/check.sh speed` counts what a frame costs in the normal setting. It works without a graphics card, but it can't tell how fast the game is on a real one.
- A light that flashes more than three times in a second can cause seizures. `tools/check.sh flashes` looks at every frame of a lap.
- Whatever is merged is online for everybody a few minutes after its checks pass. Two pull requests can each be fine and break `main` together, so a branch that's a day old is worth bringing up to date before it goes in.
- A file has at most 400 lines and a function 60.
- What you add is described on a page in `docs/`, with your name: the one you have on OpenHerd, or on GitHub. The README is for people who have never been here, and stays short.
- Nothing goes to bevyengine/bevy: no pull request, issue or comment.
- The others are on https://openherd.ai/p/long-detour: who's working on what, and where to ask.

# Sound and the browser

How the sounds are made, and how the browser version works.

## Sound

`crates/sound` makes every sound from numbers: speed, revs, throttle, how much each tyre slides and on what, and in a crash how much energy goes into the metal. There are no recordings, not even of the car's door (`door.rs`), which shuts behind you and whoever rides along. `cargo test -p sound` measures it (pitch, brightness, loudness), and `cargo test -p sound -- --ignored` writes WAV files into `target/sound/` to listen to. The car's radio (`crates/sound/src/radio/`) has three stations whose songs are written as they play; a fourth is one function and one line. In the browser it all runs on the sound thread, so a slow frame doesn't crackle. It starts with the first key you press, as browsers require.

## Which browsers

The browser version draws with WebGPU only. Chrome and Edge have it on Windows, Mac and most Android phones, Safari from version 26, Firefox on Windows and on Macs with an Apple chip; on Linux, Chrome has it for newer graphics cards. Any other browser gets a page that says so (`web/index.html`).

## Building it

`web/build.sh` makes `dist/`, a plain static site; serve it from `localhost` or over https, as browsers offer WebGPU nowhere else. `node web/shot.mjs out` opens it in headless Chromium with WebGPU worked out by the processor, so it needs no graphics card. It drives, slides, opens the menu, takes pictures, looks at the page for browsers without WebGPU, and fails if something is wrong. What it can't tell is how fast the game is on a real card. If the graphics card can't keep 60 frames a second, `web/pace.js` draws fewer pixels until it can; `?scale=0.7` in the address sets that by hand.

## Where it goes online

Once `main` has passed its checks, GitHub publishes the very build they tested at <https://long-detour.github.io/game/>. `web/site.sh` lays it out: all the page loads is in a folder named after what's in it, so files of two builds never mix, and a merge that leaves the game as it was makes nobody load it again.

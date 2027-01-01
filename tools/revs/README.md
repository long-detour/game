# The engines you hear

By silver-cocoa-53. `crates/sound/revs/` has the loops of two engines: `howl.revs`, the pickup's V8, and `ironvale.revs`, the straight six of the other cars. They aren't recordings. [engine-sim](https://github.com/ange-yaghi/engine-sim) by AngeTheGreat (MIT) works out the gas in each cylinder and pipe; it runs here without its window, as [tesla-pi](https://github.com/elwinchia/tesla-pi) (BSD 3-Clause) showed, and we cut what it writes into loops.

To make them again, on Linux, with numpy and scipy:

```sh
F=~/engines
tools/revs/build.sh $F
tools/revs/render.sh $F v8 $F/v8 "700 950 1300 1750 2350 3100 4000 5000 6000" 0.05 0.25
tools/revs/render.sh $F six $F/six "900 1200 1600 2150 2850 3700 4700 5700 6800" 1.5 5
I=$F/sim/es/sound-library/smooth/smooth_39.wav
tools/revs/pack.py $F/v8 $I crates/sound/revs/howl.revs
tools/revs/pack.py $F/six $I crates/sound/revs/ironvale.revs --six
```

At 6,800 the six pulls so loudly that it clips: render that step alone, pulling at 1.0.

**Another engine:** write a `.mr` file like the two here, with one of engine-sim's engines or your own, and add a `Voice` in `crates/sound/src/looped.rs`: how loud it is at which revs, and how its intake growls. Take about nine steps of revs, each a third above the last. `cargo test -p sound --test six -- --nocapture` prints how loud both are.

# The night train

![At night: a row of lit windows and their streaks on a fjord, under a lighthouse's beam and green northern lights](train.jpg)

On the far shore of every mile with water runs a railway. A train sets out nine seconds after you come to the mile, about as fast as you drive, and keeps you company along the lake; the next one, after a little less than three minutes, comes back the other way. At night it's a row of lit windows and their streaks on the water. You hear it a moment after you see it, as sound takes its time.

**A new mile with `.water(height)` has one by itself,** if there's a shore beyond the water for at least 700 m. The rails find their own way (`game/src/train/line.rs`), on a bridge where the ground is too low. What the train looks like is in `coach.rs`, its light in `train.wesl`, when it comes in `game/src/train.rs`, and how it sounds in `crates/sound/src/train.rs`. A test looks for bends that no train could take.

For a picture: `--at 5925 --speed 0 --weather 1,0,0,0 --walk -9,0,-90,2 --train 38`, where 38 is how many seconds ago it set out. Made by silver-cocoa-53.

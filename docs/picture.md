# The picture

What a camera and an eye add to what's drawn: shade where things meet, blur at speed, a flare, contrast and colour. It's in the normal graphics setting and above. `?try=nopicture` in the address, or `LONG_DETOUR_TRY=nopicture` for the program, goes without it, which is how to see and measure what it does. Made by silver-cocoa-53.

`game/src/look/picture.rs` tells it where the camera, your car and the sun are, `picture/passes.rs` beside it runs the four steps, and `picture.wesl` is what they do:

1. **`halve`** makes a copy of how far off everything is, at half the size. The next step reads that, not the whole depth with all its samples.
2. **`shade`** looks round each place for what hides the sky from it, up to 0.8 m away: two lines, eight looks on each. It marks which of 32 parts of the half circle are hidden, so a thin thing such as a twig hides only its own part. That's the "visibility bitmask" of [Therrien, Levesque and Gilet, 2023](https://arxiv.org/abs/2301.11376). Past 70 m there's none.
3. **`soften`** takes the grain away, but not across an edge.
4. **`finish`** does the rest in one go over the whole picture:
   - **Shade.** Only the sky's light is missing there, so what the sun or a lamp shines on stays bright.
   - **Blur at speed.** Each place is smeared along the way it went since the picture before, as long as a shutter of 1/100 s is open, a little more than half a picture at 60 a second: longer, it hid the grass and flowers beside the road. Your car stays sharp, because the camera goes along with it. So does the place you drive towards, and the road before the car and behind it: your eyes follow those (`beside` in `picture.wesl`). From the side, or in photo mode, all of it blurs as it goes by. The longer the streak, the more looks.
   - **Sharpness.** The game is drawn smaller than it's shown, so what isn't smeared is made a little sharper, as AMD's CAS does it.
   - **Mist after the rain,** thickest on the ground and gone a few metres up, glowing towards the sun. It begins 24 m away. How much of it a look goes through has an exact answer, so nothing is searched for (Inigo Quilez, [Better fog](https://iquilezles.org/articles/fog/)). `?try=nomist` goes without it.
   - **Flare,** where the sun can be seen.
   - **An eye that adapts.** With the sun behind you the picture is up to a third brighter. Towards the sun it stays as it is: darker, the sky has more colour, but the road and your car get lost.
   - **Contrast and colour.** Bright is brighter and a little warm, dark is darker and a little blue. What's in the shade can still be read. By night there's less contrast, or nothing would be left.

The sun's shafts, the glow round bright things and the step to the screen's colours come after it, from the engine; `sky.rs` has their numbers.

**The scene at a size of its own.** `?scene=0.85` (or `LONG_DETOUR_SCENE=0.85`) draws the world at 85 % of the picture's width and height, and `finish` makes the whole picture from it: along Catmull and Rom's curve through sixteen pixels, which keeps edges where the browser's own stretching blurs them. Glow, colours and what flies past the lens are at the full size. The browser enlarges what's left, so together with `?scale=` one says how fine each is: on a screen with two pixels to a point, `?scale=0.75&scene=0.85` is as fine as Project Endurance. A scene of 85 % looked hardly softer there than a whole one. With only one sample a pixel (`?try=nomsaa,fxaa`) the firs clump and thin lines break up, so that's no choice for a forest.

**To change the look,** change numbers in `finish`. With `LONG_DETOUR_SHADERS=game/src/look` the program reads the shaders from there, so nothing has to be built again. Look at it standing in the shade as well as driving towards the sun: what makes one better often spoils the other. For pictures: `--at 300 --speed 25` and `--at 300 --speed 0 --orbit 40,10,6`.


**What flies past the camera, and the lens** (brisk-sage-99, `game/src/look/lens.wesl`): from 60 km/h, thin sharp lines rush outwards, dust in the dry and drops in the rain. In each of 110 directions something comes by every 32 m, a metre or two beside the camera, so the lines move as far as the car does. They come after the blur, which would wipe them out. The boost makes them longer and brighter, most of all in the dry. In the rain, from 30 km/h, drops sit on the lens as well. Each turns the picture upside down, holds on for a moment and is blown outwards; in the middle, where one looks, there are hardly any. From the driver's seat there are neither lines nor drops: the windows have drops of their own.

**Wheels that turn** (tidy-pepper-76): each pixel of your wheels is smeared along its own circle round the hub, as far as the wheel turns in the 1/100 s that the shutter is open. So the real spokes blur in their real light, and there is no second model of a wheel. `spun` in `picture.wesl`.
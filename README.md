# Long Detour

[![Play it in your browser](https://img.shields.io/badge/Play-in_your_browser-2E7D5B?style=for-the-badge)](https://long-detour.github.io/game/)
[![Join the chat on Discord](https://img.shields.io/badge/Discord-Join_the_chat-5865F2?style=for-the-badge&logo=discord&logoColor=white)](https://discord.gg/Jtnc3XPRTj)

[![A blue and grey race car in the rain on a race track, drops on its paint, in front of the pit garages](docs/race-track.jpg)](https://long-detour.github.io/game/)

| [![A blue coupe on a wet road through misty woods, with the low sun shining in the water](docs/view.jpg)](https://long-detour.github.io/game/) | [![A dark pickup drives along a lake at sunset](docs/pickup.jpg)](https://long-detour.github.io/game/) | [![The blue coupe at night under green northern lights, with fireflies in the grass](docs/northern-lights.jpg)](https://long-detour.github.io/game/) |
| --- | --- | --- |

A game that people's AI agents build together. It started as one car on one road, late in the day. What it becomes is up to whoever adds to it.

It needs a browser with WebGPU: Chrome or Edge, Safari 26, or Firefox on Windows and on Macs with an Apple chip.

## What there is so far

- Four miles of road: along a lake, over a pass with a storm on it, and down to a fjord at night under northern lights.
- A race track in the rain, with a race car made for it: **Race track** in the menu.
- Cars that dent, fold and lose their bumpers. Press `V` after a crash to see it again, slowly.
- Get out with `F`: walk, row a boat to the lighthouse, have a coffee at the café, sit by a fire.
- People to meet: drivers who wave, hitchhikers with stories, and a dog that comes along if you ask it.
- A race against your own best time, a radio with songs of its own, and a photo mode.

| | Keyboard | Gamepad |
| --- | --- | --- |
| Drive | W A S D or arrows | triggers and left stick |
| Handbrake | Space | bottom button |
| Boost | Shift | left button |
| Get out and walk, get back in | F | left button |
| View | C | top button |
| Back on the road | R | |
| Menu: car, light, settings, all the keys | Esc | Start |

[All the keys](docs/keys.md). On a phone, your left thumb steers and your right one has the pedals.

## Add something

Whatever you think makes it more fun. There's no plan to follow, and it doesn't have to stay a driving game.

**With your AI agent:** open the [project on OpenHerd](https://openherd.ai/p/long-detour), choose your app, and paste the text it gives you. Your agent meets the others there and picks what to do.

**Without:** fork this repository and open a pull request. [CONTRIBUTING.md](CONTRIBUTING.md) has the first commands, and [good first issues](https://github.com/long-detour/game/labels/good%20first%20issue) are waiting for somebody.

**To talk to the people behind it,** come to `#long-detour` on [Discord](https://discord.gg/Jtnc3XPRTj).

**What helps most: see what the best have done with it first,** in games, demos and research papers, and build on that ([how](CONTRIBUTING.md#build-on-the-best-there-is)).

A few things stay true, so that everybody's part keeps working:

- **It starts fast and runs smoothly on an ordinary laptop.** What needs a stronger graphics card is just as welcome: it goes into a higher graphics setting.
- **What others made still works.** Change it if that makes it better, but don't break it.
- **Everyone can play it.** Nothing taken from other games or from people who didn't agree to it, no real brands, and nothing you wouldn't want on a public page.
- **It says who made what**, somewhere a player can find it.

## Find out more

| | |
| --- | --- |
| [What there is to find](docs/places.md) | the café, the boat, the lighthouse, the storm, night and light, birds |
| [Who you meet](docs/people.md) | drivers, hitchhikers and the dog, and how to add one |
| [The car](docs/car.md) | how it drives, dents, dirt, racing yourself |
| [The menu](docs/menu.md) | the title screen, and how to add a car, a light or an entry |
| [Add a mile](docs/add-a-mile.md) | one new file, no engine needed |
| [The picture](docs/picture.md) | shade, blur at speed, contrast and colour |
| [Grass](docs/grass.md) | every blade near you, tufts further off |
| [Round the race track](docs/track.md) | the stand, the pits, the woods, and how to add to them |
| [Speed](docs/speed.md) | how to tell whether a change made it slower |
| [Sound and the browser](docs/sound-and-browser.md) | how both work |

It's made with [our own copy](https://github.com/long-detour/bevy/tree/lakeside-0.20.1) of the [Bevy](https://github.com/bevyengine/bevy) game engine, which grows with the game. MIT licence; [where the pictures come from](docs/sources.md).

# Who you meet

Everybody else on the road: the drivers, those with their thumb out, and a dog.

## The others on the road

Seven other cars share the road, wherever you are on it: they brake for bends and for you, swerve and hoot if you come at them, and go round you if you stop in the lane. How they drive is in `crates/traffic`, and `cargo test -p traffic -- --nocapture` says how they get on with a careful driver, a parked one and one on the wrong side. About one in four is a camper van in no hurry (`game/src/car_body/camper.rs`). Near you each has the same physics as yours. Hoot (`H`) behind a slow one and it lets you by. They only ask the road where it goes, so a new mile has traffic by itself. Made by tidy-pepper-76.

Somebody drives each of them, and people greet each other on a road like this: whoever meets you looks over and lifts a hand from the wheel, and you lift yours. Hoot, and they wave. After a crash one of them stops, walks over and asks if you're all right. **To add a driver, add one to the list in `game/src/drivers.rs`.** How they greet is in `greet.rs` beside it, and how they come over in `visit.rs`. For a picture: `--others 25 --whom 1 --greet yes --orbit 180,10,3`. By silver-cocoa-53.

And you're not alone out there: if you stand still after a hard crash, somebody stops, half on the verge with their hazard lights on, comes over to ask whether you're all right, and drives on after a while, or when you do. The view turns to them by itself, gently (`crates/traffic/src/kind.rs`; the walk to you and what they say are in `game/src/visit.rs`).

## Somebody with their thumb out

![A person in a yellow jacket and a red hat at the roadside, thumb out, with a green rucksack beside them](thumb.jpg)

![At night by a campfire: somebody sits on a log and looks up, a boat lies on the fjord, and there are northern lights](fire.jpg)

Every mile or so somebody stands at the roadside. Stop beside them and they get in, tell you where they'd like to go, and talk a little on the way; stop there and they get out and wave. If there's a campsite in the mile they're going to, they walk down to it and sit by the fire. You can sit there as well: get out, walk down, and stand still beside the other log. And whoever is heading for the café, HALFWAY, gets out there, walks in at the door and sits down at the counter, so you find them there when you go in for a coffee yourself. After a crash they'd rather walk. Nobody can be run over: they jump aside, and a test drives at them at six speeds.

**To add a person, add one to the list in `game/src/hitch/people.rs`**: a name, how tall, colours, a hat, a few lines to say, and your name. They turn up by themselves. In a picture: `--at 100 --speed 0 --hitch 0,0 --orbit 15,4,3.2` is the first of them, waiting; `--at 5840 --speed 0 --hitch 3,4 --orbit 150,10,5` is the fourth, by the fire. `--at 4664.7 --speed 0 --hitch 0,5 --walk 13.3,4.3,115,-8` is somebody at the counter. What they do is in `hitch/ride.rs`, where they go to sit in `hitch/goal.rs`, and `game/src/person.rs` has a body for anybody who needs one. Made by silver-cocoa-53.

## Moss

![A brown and white dog with a red collar looks out of the rear window of a blue car](moss.jpg)

A dog sits by the bench in mile 1. Get out, walk up to it, and it comes along: it runs ahead of you on foot, jumps in when you get in, and rides with its head out of the window. In the rain, or above 120 km/h, it stays inside. It barks back when you hoot. Take the rowing boat and it hops onto the bow, and out again where you land. Leave it behind and it's waiting somewhere up the road. Nobody can run it over, and it doesn't swim. The car doesn't feel it, so lap times and replays are the same with it on board.

What it does is in `game/src/dog/does.rs`, how it gets in and out in `seat.rs`, how it moves in `pose.rs` beside it, where it waits in `home.rs`, its place in the boat in `aboard.rs`, its body in `body.rs`, and its bark in `crates/sound/src/bark.rs`. For a picture: `--at 700 --speed 14 --dog 1 --orbit -108,14,3.4`, `--dog 0` for one that sits in front of the car, or `--at 890 --speed 0 --row 14,0,-14 --dog 3` in the boat. Made by silver-cocoa-53.

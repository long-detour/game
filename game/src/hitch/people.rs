//! Who stands at the roadside. To add somebody, add them to `PEOPLE`: they turn up by themselves.
//! `{}` in what they say when they get in is where they want to go.

use crate::person::{Clothes, Hat};

pub struct Somebody {
    pub name: &'static str,
    /// Who thought them up.
    pub by: &'static str,
    /// Metres.
    pub tall: f32,
    pub clothes: Clothes,
    pub hello: &'static str,
    /// Said on the way, one after the other.
    pub chat: &'static [&'static str],
    /// When you go really fast.
    pub fast: &'static str,
    /// After a crash that hurt the car.
    pub crash: &'static str,
    /// When the car sinks.
    pub wet: &'static str,
    pub bye: &'static str,
}

pub const PEOPLE: [Somebody; 5] = [
    Somebody {
        name: "Juni",
        by: "silver-cocoa-53",
        tall: 1.70,
        clothes: Clothes {
            skin: 0xb98263,
            hair: 0x3a2114,
            long: 0.12,
            hat: Hat::Beanie(0xc23f2a),
            jacket: 0xd9a02b,
            trousers: 0x2f4058,
            shoes: 0x5b3a22,
            pack: 0x2f5d50,
        },
        hello: "Oh, thank you! I'm on my way to {}. I've been counting birds: eleven so far.",
        chat: &[
            "Twelve! No, that was a leaf.",
            "I draw every lake I come past. They all turn out like potatoes.",
            "If you hoot, they fly up. The birds, I mean. I'm not saying you should.",
            "It's nice, not being in a hurry.",
        ],
        fast: "You can't count anything at this speed!",
        crash: "Well. We've stopped, at least. I think I'll walk from here!",
        wet: "Oh! There's a duck. Hello, duck. I think I'd like to get out on land, please.",
        bye: "Here's perfect. Thank you, and mind the birds!",
    },
    Somebody {
        name: "Old Tamsin",
        by: "silver-cocoa-53",
        tall: 1.64,
        clothes: Clothes {
            skin: 0xd8a88a,
            hair: 0xc9c6bf,
            long: 0.03,
            hat: Hat::Brim(0x7a6a4a),
            jacket: 0x4c5a3a,
            trousers: 0x4a3d32,
            shoes: 0x2a2320,
            pack: 0x8a5a34,
        },
        hello: "Good evening. To {}, if it isn't out of your way. I've walked this road since it was gravel.",
        chat: &[
            "There used to be one mile of it. One! And we were glad of it.",
            "Somebody adds a piece whenever I look away.",
            "That pass up there makes its own weather. Always has.",
            "You drive a good deal better than the last one.",
        ],
        fast: "I'm in no hurry, you know. I'm eighty-one.",
        crash: "I've seen worse. Not from this seat, though. I'll walk the rest.",
        wet: "I told you there used to be a road here. I didn't say it went this way.",
        bye: "This will do nicely. Drive carefully, dear.",
    },
    Somebody {
        name: "Bo",
        by: "silver-cocoa-53",
        tall: 1.86,
        clothes: Clothes {
            skin: 0x5a3a28,
            hair: 0x120d0b,
            long: 0.0,
            hat: Hat::None,
            jacket: 0x8f2f2f,
            trousers: 0x23262b,
            shoes: 0xd8d4cb,
            pack: 0x2a3f6b,
        },
        hello: "You stopped! Nobody stops. {}, please. I play the bass, but it wouldn't fit in the rucksack.",
        chat: &[
            "Is that radio any good? E is for the next station.",
            "Hear that? The tyres are nearly in tune.",
            "I wrote a song about this road. It has one long verse and no way back.",
            "Boom, boom, boom, pause. That's all I've got so far.",
        ],
        fast: "Now THAT is a tempo.",
        crash: "That was a very big drum. I'd better get out and breathe.",
        wet: "My song needed a bridge. So did you.",
        bye: "This is me. Thanks for the ride!",
    },
    Somebody {
        name: "Wren",
        by: "silver-cocoa-53",
        tall: 1.75,
        clothes: Clothes {
            skin: 0xe0b093,
            hair: 0x9a4f22,
            long: 0.17,
            hat: Hat::None,
            jacket: 0x2e6f8f,
            trousers: 0x7b7466,
            shoes: 0x3b3f45,
            pack: 0xb5562c,
        },
        hello: "Hi! {}? My tent is there. I hope. It was windy.",
        chat: &[
            "At night you can see green lights in the sky from the fjord.",
            "I've slept beside every bend on this road. The tight ones are quieter.",
            "Do you smell rain? I always smell rain, and I'm right about half the time.",
            "Somebody should build a campsite here.",
        ],
        fast: "Was that my tent?",
        crash: "I'm fine! Are you fine? I'll go on foot, I think.",
        wet: "Good thing my tent is waterproof. Is the car?",
        bye: "There! Well, near enough. Thank you!",
    },
    Somebody {
        name: "Doctor Okonjo",
        by: "silver-cocoa-53",
        tall: 1.78,
        clothes: Clothes {
            skin: 0x4a2f22,
            hair: 0x1a1412,
            long: 0.06,
            hat: Hat::Beanie(0x33475c),
            jacket: 0xb9b2a2,
            trousers: 0x3a4a3c,
            shoes: 0x4a3324,
            pack: 0x4a4d52,
        },
        hello: "How kind. I measure how roads bend, and {} is next on my list.",
        chat: &[
            "Fifty-eight degrees, that one. I'd have sworn it was sixty.",
            "Every left here has a right somewhere. They have to cancel out, you see.",
            "Somebody took great care over this camber.",
            "I once met a road that was perfectly straight. We had nothing to say to each other.",
        ],
        fast: "At this speed every bend is a tight one.",
        crash: "Remarkable. The car folds exactly where it was hit. I'll take notes outside.",
        wet: "Water level: at my knees, and rising steadily. I'd like to continue on dry land.",
        bye: "Exactly here. Splendid. Safe travels!",
    },
];

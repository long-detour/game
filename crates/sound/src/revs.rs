//! An engine from loops, each a few dozen turns at one speed, pulling or lifted. `tools/revs/` makes
//! them from a simulated engine. All are in step with the crank, so two of them blend without a beat.

/// Steps of IMA ADPCM, 4 bits a sample: each is a tenth larger than the one before.
const STEPS: usize = 89;
const MOVES: [i32; 8] = [-1, -1, -1, -1, 2, 4, 6, 8];
/// How alike two neighbours are, 0 to 1: how much louder their sum is than one of them.
const ALIKE: f32 = 0.5;

/// One loop, left and right.
struct Loop {
    rpm: f32,
    /// How many times all cylinders fire in it.
    cycles: f64,
    sides: [Vec<i16>; 2],
}

impl Loop {
    /// What's heard this many cycles into it.
    fn at(&self, cycle: f64) -> [f32; 2] {
        let long = self.sides[0].len();
        let at = (cycle / self.cycles).fract() * long as f64;
        let (i, t) = (at as usize, at.fract() as f32);
        [0, 1].map(|side| {
            let s = |k: usize| f32::from(self.sides[side][(i + long - 1 + k) % long]);
            let [a, b, c, d] = [s(0), s(1), s(2), s(3)];
            // A smooth curve through four of them.
            let bend = 0.5 * (d - a) + 1.5 * (b - c);
            let y = b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * 2.0 * bend));
            y / 32_768.0
        })
    }
}

pub struct Revs {
    /// Slowest first.
    pull: Vec<Loop>,
    lift: Vec<Loop>,
    cycle: f64,
}

impl Revs {
    /// Reads a file that `tools/revs/pack.py` wrote; `None` if it isn't one.
    pub fn read(bytes: &[u8]) -> Option<Self> {
        let mut file = Reader(bytes);
        if file.take(4)? != b"revs" {
            return None;
        }
        let _rate = file.number()?;
        let heads = (0..file.number()?)
            .map(|_| {
                let rpm = f32::from_bits(file.number()?);
                Some((rpm, file.number()?, file.number()?, file.number()?))
            })
            .collect::<Option<Vec<_>>>()?;
        let (mut pull, mut lift) = (vec![], vec![]);
        for (rpm, pulls, cycles, long) in heads {
            let sides = [file.side(long as usize)?, file.side(long as usize)?];
            let one = Loop {
                rpm,
                cycles: f64::from(cycles),
                sides,
            };
            if long == 0 || cycles == 0 {
                return None;
            }
            if pulls == 1 { &mut pull } else { &mut lift }.push(one);
        }
        (pull.len() > 1 && lift.len() > 1).then_some(Self {
            pull,
            lift,
            cycle: 0.0,
        })
    }

    /// Turns on by one sample of `1 / rate` seconds. `load` is 1 at full pull, 0 with the foot lifted.
    pub fn next(&mut self, rpm: f32, load: f32, rate: f32) -> [f32; 2] {
        self.cycle += f64::from(rpm / 120.0 / rate);
        let load = load.clamp(0.0, 1.0);
        let (pull, lift) = (weight(load), weight(1.0 - load));
        let [a, b] = [(&self.pull, pull), (&self.lift, lift)].map(|(loops, much)| {
            if much < 0.01 {
                [0.0; 2]
            } else {
                blend(loops, rpm, self.cycle).map(|s| s * much)
            }
        });
        [a[0] + b[0], a[1] + b[1]]
    }
}

/// So much of something that, with the rest of its neighbour, stays equally loud.
fn weight(t: f32) -> f32 {
    let rest = 1.0 - t;
    t / (t * t + rest * rest + 2.0 * t * rest * ALIKE).sqrt()
}

/// The two loops on either side of these revs.
fn blend(loops: &[Loop], rpm: f32, cycle: f64) -> [f32; 2] {
    let above = loops.partition_point(|one| one.rpm < rpm);
    let (low, high) = match above {
        0 => return loops[0].at(cycle),
        n if n == loops.len() => return loops[n - 1].at(cycle),
        n => (&loops[n - 1], &loops[n]),
    };
    let t = (rpm / low.rpm).ln() / (high.rpm / low.rpm).ln();
    let (a, b) = (low.at(cycle), high.at(cycle));
    [0, 1].map(|i| a[i] * weight(1.0 - t) + b[i] * weight(t))
}

struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn take(&mut self, many: usize) -> Option<&[u8]> {
        let (taken, rest) = self.0.split_at_checked(many)?;
        self.0 = rest;
        Some(taken)
    }

    fn number(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }

    /// One side of a loop: where it begins, then two samples to a byte.
    fn side(&mut self, long: usize) -> Option<Vec<i16>> {
        let start = self.take(4)?;
        let mut value = i32::from(i16::from_le_bytes([start[0], start[1]]));
        let mut step = i32::from(start[2]).min(STEPS as i32 - 1);
        let bytes = self.take(long.div_ceil(2))?;
        let halves = bytes.iter().flat_map(|b| [b & 15, b >> 4]).take(long);
        let mut steps = [7; STEPS];
        for i in 1..STEPS {
            steps[i] = steps[i - 1] + (steps[i - 1] / 10).max(1);
        }
        let all = halves.map(|code| {
            let size = steps[step as usize];
            let much = i32::from(code & 7);
            let change = (size >> 3)
                + (size >> 2) * (much & 1)
                + (size >> 1) * (much >> 1 & 1)
                + size * (much >> 2);
            value += if code & 8 == 0 { change } else { -change };
            value = value.clamp(-32_768, 32_767);
            step = (step + MOVES[much as usize]).clamp(0, STEPS as i32 - 1);
            value as i16
        });
        Some(all.collect())
    }
}

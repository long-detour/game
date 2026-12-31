//! A straight six: six puffs of exhaust every two turns, through two pipes and a silencer.

use crate::{
    Drive,
    dsp::{Delay, Glide, LowPass, Noise, Svf},
};

const CYLINDERS: usize = 6;
/// No two cylinders are quite the same; that makes the slow burble under the note.
const STRENGTH: [f32; CYLINDERS] = [1.0, 0.90, 1.07, 0.94, 1.05, 0.88];

/// How long the front of a puff takes, as a part of the cycle.
const CRACK: f32 = 0.045;

pub struct Engine {
    rate: f32,
    /// Where in its four strokes the engine is, 0..1 over two turns.
    cycle: f32,
    /// How strong each cylinder's current firing is, new every time.
    firing: [f32; CYLINDERS],
    last_phase: [f32; CYLINDERS],
    rpm: Glide,
    throttle: Glide,
    pipes: [Pipe; 2],
    dc: LowPass,
    silencer: Svf,
    boom: Svf,
    bark: Svf,
    throat: Svf,
    intake: Svf,
    intake_puff: LowPass,
    whirr: Svf,
    noise: Noise,
    pop: f32,
}

struct Pipe {
    delay: Delay,
    damp: LowPass,
}

impl Pipe {
    fn new(rate: f32, metres: f32) -> Self {
        // There and back, at the speed of sound in hot gas.
        Self {
            delay: Delay::new(rate, 2.0 * metres / 480.0),
            damp: LowPass::new(rate),
        }
    }

    fn next(&mut self, x: f32) -> f32 {
        // The open end sends the wave back upside down.
        let back = self.damp.next(self.delay.read(), 1400.0);
        let y = x - 0.55 * back;
        self.delay.write(y);
        y
    }
}

impl Engine {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            cycle: 0.0,
            firing: [1.0; CYLINDERS],
            last_phase: [0.0; CYLINDERS],
            rpm: Glide::new(rate, 0.025),
            throttle: Glide::new(rate, 0.09),
            pipes: [Pipe::new(rate, 0.62), Pipe::new(rate, 0.71)],
            dc: LowPass::new(rate),
            silencer: Svf::new(rate),
            boom: Svf::new(rate),
            bark: Svf::new(rate),
            throat: Svf::new(rate),
            intake: Svf::new(rate),
            intake_puff: LowPass::new(rate),
            whirr: Svf::new(rate),
            noise: Noise::new(1),
            pop: 0.0,
        }
    }

    /// What the cylinders blow into the two pipes, and suck in, at this moment of the cycle.
    fn fire(&mut self, load: f32, revs: f32, weak: f32) -> ([f32; 2], f32) {
        // How much of the cycle a puff takes. Pulling hard makes it shorter and sharper.
        let width = 0.21 - 0.05 * load;
        let mut puffs = [0.0; 2];
        let mut suck = 0.0;
        for i in 0..CYLINDERS {
            let mut phase = self.cycle + i as f32 / CYLINDERS as f32;
            phase -= phase.floor();
            if phase < self.last_phase[i] {
                let uneven = 0.05 + 0.10 * (1.0 - load);
                self.firing[i] = STRENGTH[i] * (1.0 + uneven * self.noise.next());
                // Damaged, one cylinder hardly burns, and now and then another skips a beat.
                if weak > 0.0 {
                    let burns = if i == 2 {
                        1.0 - 2.2 * weak
                    } else if self.noise.next().abs() < 0.35 * weak {
                        0.15
                    } else {
                        1.0
                    };
                    self.firing[i] *= burns.max(0.05);
                }
                if load < 0.08 && revs > 0.45 && self.noise.next() > 0.97 {
                    self.pop = 1.0;
                }
            }
            self.last_phase[i] = phase;
            if phase < width {
                // Up fast, down slowly, with no corner at either end.
                let x = phase / width;
                let rest = 1.0 - x;
                let mut puff = 6.75 * x * rest * rest;
                // The valve cracks open on hot gas: a short knock at the front of each puff.
                let crack = phase / CRACK;
                if crack < 1.0 {
                    let rest = 1.0 - crack;
                    puff += (1.3 + 1.6 * load) * 6.75 * crack * rest * rest;
                }
                puffs[i / 3] += self.firing[i] * puff;
            }
            // The intake opens half a cycle later.
            let mut open = phase - 0.5;
            if open < 0.0 {
                open += 1.0;
            }
            if open < 0.25 {
                suck += 16.0 * open * (0.25 - open) * 4.0 * STRENGTH[CYLINDERS - 1 - i];
            }
        }
        (puffs, suck)
    }

    pub fn next(&mut self, drive: &Drive) -> [f32; 2] {
        let rpm = self.rpm.next(drive.rpm.max(0.0));
        let load = self.throttle.next(drive.throttle.clamp(0.0, 1.0));
        let revs = (rpm / 6500.0).min(1.2);
        let hiss = self.noise.next();

        self.cycle += rpm / 120.0 / self.rate;
        self.cycle -= self.cycle.floor();

        // Lifting off at speed leaves a little unburnt fuel to pop in the pipe.
        self.pop *= 1.0 - 90.0 / self.rate;

        let (puffs, suck) = self.fire(load, revs, drive.weak);
        let push = 0.50 + 0.50 * load;
        let rough = 1.0 + hiss * (0.10 + 0.22 * load);
        let mut gas = 0.0;
        for (pipe, puff) in self.pipes.iter_mut().zip(puffs) {
            gas += pipe.next(puff * push * rough + self.pop * hiss * 0.10);
        }
        // A tail pipe carries the deep part badly; without this the engine hums like an organ.
        gas -= self.dc.next(gas, 60.0 + 260.0 * revs);
        let hot = (gas * (0.8 + 0.9 * load)).tanh();

        // The silencer opens up as the engine works harder.
        let opened = 330.0 + 1700.0 * load * (0.35 + 0.65 * revs) + 250.0 * revs;
        let exhaust = self.silencer.next(hot, opened, 0.7).low;
        let boom = self.boom.next(hot, 118.0, 1.6).band;
        let bark = self.bark.next(hot, 430.0, 1.4).band;
        let throat = self.throat.next(hot, 1050.0, 1.2).band;

        // Air rushing in: a growl in step with the pistons.
        let puff = self.intake_puff.next(suck, 900.0);
        let air = (puff - 0.45) * 0.55 + hiss * puff * 0.55;
        let intake = self.intake.next(air, 260.0 + 420.0 * revs, 1.1).band * load;

        // Chain and valves: faint, higher with the revs.
        let whirr = self
            .whirr
            .next(hiss * (0.3 + puff), 1500.0 + 2200.0 * revs, 2.5)
            .band;

        let exhaust = exhaust * 0.55
            + boom * 0.42
            + bark * (0.12 + 0.38 * load)
            + throat * (0.05 + 0.30 * load * revs);
        let level = (0.52 + 0.06 * revs) * (0.62 + 0.06 * load);
        let out =
            exhaust * level + intake * 0.30 * (0.4 + 0.6 * revs) + whirr * 0.018 * (0.2 + revs);
        [out, out]
    }
}

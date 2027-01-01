#!/usr/bin/env python3
"""Loops for a car's engine, from what render.sh wrote: pack.py FOLDER IMPULSE.wav OUT.revs [--six] [--wav DIR]

Each step of revs, pulling and lifted, becomes a whole number of engine cycles (two turns each), in step
with its neighbours, with an exhaust, and equally loud: 24,000 samples a second, 4 bits each. The format
is read by crates/sound/src/revs.rs. --wav also writes the loops to listen to."""
import argparse
import glob
import os
import re
import struct

import numpy as np
from scipy.io import wavfile
from scipy.signal import fftconvolve, firwin2, minimum_phase, resample

RATE = 24000
# The spectrum an engine is led towards, dB in each third of an octave. The simulator's pipes have no
# silencer and no bonnet over them; the six is a little less deep than the V8.
HZ = [30, 50, 70, 110, 200, 400, 800, 1500, 3000, 6000, 11000]
V8 = [-22, -5, 3, 4, 1, 0, -2, -6, -14, -24, -36]
SIX = [-28, -12, -2, 3, 3, 2, 0, -4, -11, -21, -34]


def even(x):
    return x / np.sqrt((x**2).mean())


def each_side(x, by):
    return np.stack([by(side) for side in x.T], 1)


def read(path):
    rate, x = wavfile.read(path)
    x = x.astype(float) / 32768
    return rate, x if x.ndim == 1 else x[:, 0]


def rendered(folder, rpm, load):
    """Both banks' pipes, one on each side."""
    sides = []
    for bank in (0, 1):
        rate, x = read(f"{folder}/{rpm}-{load}-{bank}.wav")
        x = x - x.mean()
        sides.append(even(resample(x, int(round(len(x) * RATE / rate)))))
    long = min(map(len, sides))
    return np.stack([side[:long] for side in sides], 1)


def thirds(x):
    """How strong each third of an octave is, dB."""
    power = (np.abs(np.fft.rfft(x, axis=0)) ** 2).reshape(len(x) // 2 + 1, -1).sum(1)
    hz = np.fft.rfftfreq(len(x), 1 / RATE)
    middle = 25 * 2 ** (np.arange(0, 27) / 3)
    edge = 2 ** (1 / 6)
    return middle, np.array([10 * np.log10(power[(hz >= m / edge) & (hz < m * edge)].sum() + 1e-12) for m in middle])


def led_to(goal, steps):
    """One filter for all steps: what they lack on average. So none loses a colour of its own."""
    middle = thirds(steps[0])[0]
    levels = np.array([thirds(even(x))[1] for x in steps])
    now = np.where(middle < 150, np.percentile(levels, 85, 0), np.median(levels, 0))
    gain = np.interp(np.log(middle), np.log(HZ), goal) - now
    gain -= gain[(middle > 60) & (middle < 8000)].mean()
    gain = np.clip(gain * 0.9, -26, 26)
    gain = np.convolve(np.pad(gain, 1, "edge"), [0.25, 0.5, 0.25], "valid")
    heard = middle < RATE / 2 * 0.95
    at = np.concatenate([[0], middle[heard], [RATE / 2]])
    size = 10 ** (np.concatenate([[gain[0] - 20], gain[heard], [gain[-1]]]) / 20)
    return minimum_phase(firwin2(2047, at, size**2, fs=RATE, window="hann"), n_fft=16384)


def with_exhaust(raw, impulse, goal):
    impulse = resample(impulse, int(len(impulse) * RATE / 44100))
    impulse /= np.sqrt((impulse**2).sum())
    wet = {}
    for key, x in raw.items():
        x = even(x)
        wet[key] = 0.75 * even(each_side(x, lambda s: fftconvolve(s, impulse)[: len(s)])) + 0.5 * x
    lead = led_to(goal, list(wet.values()))
    for key, x in wet.items():
        # Hot gas in a pipe steepens: the harder it pulls, the more.
        hard = 0.55 if key[1] else 0.35
        wet[key] = np.tanh(even(each_side(x, lambda s: fftconvolve(s, lead)[: len(s)])) * hard) / hard
    return wet


def looped(x, rpm):
    """A whole number of cycles, each a whole number of samples; the end runs over into the start."""
    cycle = RATE * 120 / rpm
    x = x[int(0.25 * RATE) :]
    cycles = int(min(len(x) / cycle - 1.2, max(8, np.ceil(1.15 * rpm / 120))))
    cycles -= cycles % 2
    whole = int(round(cycle))
    long = int(round(len(x) * whole / cycle))
    x = each_side(x, lambda s: resample(s, long))[: (cycles + 1) * whole]
    fade = np.linspace(0, 1, whole)[:, None]
    loop = x[: cycles * whole].copy()
    loop[:whole] = x[:whole] * np.sqrt(fade) + x[cycles * whole :] * np.sqrt(1 - fade)
    return loop, cycles, whole


def in_step(loop, cycles, whole, before):
    """Turned so that its mean cycle lies on the neighbour's. Also that cycle, and how alike they are."""
    mean = resample(loop.reshape(cycles, whole, 2).mean(0).sum(1), 256)
    mean -= mean.mean()
    if before is None:
        return loop, mean, 1.0
    low = np.arange(129) < 40
    match = np.fft.irfft(np.conj(np.fft.rfft(before)) * np.fft.rfft(mean) * low, 256)
    shift = int(match.argmax())
    mean = np.roll(mean, -shift)
    alike = (before * mean).sum() / np.sqrt((before**2).sum() * (mean**2).sum())
    return np.roll(loop, -int(round(shift * whole / 256)), 0), mean, alike


def packed(x):
    """IMA ADPCM. It goes round once first, so that the seam is clean. revs.rs has the same steps."""
    steps = [7]
    while len(steps) < 89:
        steps.append(steps[-1] + max(1, steps[-1] // 10))
    move = [-1, -1, -1, -1, 2, 4, 6, 8]
    samples = np.clip(x * 32767, -32767, 32767).astype(int).tolist()
    value, at = 0, 40
    for _ in range(2):
        start, codes = (value, at), []
        for sample in samples:
            step, off = steps[at], sample - value
            code = min(7, abs(off) * 4 // step)
            change = (step >> 3) + (step >> 2) * (code & 1) + (step >> 1) * (code >> 1 & 1) + step * (code >> 2 & 1)
            value = max(-32768, min(32767, value - change if off < 0 else value + change))
            at = max(0, min(88, at + move[code]))
            codes.append(code | (8 if off < 0 else 0))
    if len(codes) % 2:
        codes.append(0)
    return struct.pack("<hH", *start) + bytes(a | b << 4 for a, b in zip(codes[::2], codes[1::2]))


def main():
    asks = argparse.ArgumentParser(description=__doc__)
    asks.add_argument("folder")
    asks.add_argument("impulse")
    asks.add_argument("out")
    asks.add_argument("--six", action="store_true")
    asks.add_argument("--wav")
    asked = asks.parse_args()
    steps = sorted({int(re.match(r"(\d+)-", os.path.basename(f))[1]) for f in glob.glob(asked.folder + "/*.wav")})
    raw = {(rpm, load): rendered(asked.folder, rpm, load) for rpm in steps for load in (1, 0)}
    wet = with_exhaust(raw, read(asked.impulse)[1], SIX if asked.six else V8)
    head, body = struct.pack("<4sII", b"revs", RATE, len(wet)), b""
    before = None
    for (rpm, load), x in wet.items():
        loop, cycles, whole = looped(x, rpm)
        loop, mean, alike = in_step(loop, cycles, whole, before)
        # The next step is led by this one's pull; so is its own lift.
        before = mean if load else before
        loop = even(loop) * 0.16
        print(f"{rpm:5} {'pull' if load else 'lift'} {cycles:3} cycles, like its neighbour {alike:.2f}, peak {abs(loop).max():.2f}")
        head += struct.pack("<fIII", rpm, load, cycles, len(loop))
        body += b"".join(packed(side) for side in loop.T)
        if asked.wav:
            os.makedirs(asked.wav, exist_ok=True)
            twice = (np.tile(loop, (2, 1)) * 32767).clip(-32767, 32767).astype(np.int16)
            wavfile.write(f"{asked.wav}/{rpm}-{load}.wav", RATE, twice)
    with open(asked.out, "wb") as out:
        out.write(head + body)
    print(len(head + body) // 1000, "kB")


main()

"""Looped ambience: river, wind, birdsong and a wordless market murmur. Stereo, 20 seconds each.

Each loop is built on the circle of its length. Noise comes from FFT masks, so it is exactly periodic. Events
such as bubbles and birdsong are added with wrap-around, so an event that straddles the seam is whole on both
sides. The loop seam therefore has no jump by construction, and the measurements in check.py confirm it.
"""

import math

import numpy as np

from dsp import (
    SR,
    add_circular,
    band_noise_fft,
    lowpass,
    pink,
    rng,
    seconds,
    time_axis,
)

LOOP_S = 20.0


def _periodic_lfo(t, loop_s, cycles, depth, phase):
    """A slow modulation that repeats exactly once per loop, with `cycles` periods in the loop."""
    return 1.0 + depth * np.sin(2 * math.pi * cycles * t / loop_s + phase)


def _stereo(left, right):
    out = np.stack([left, right], axis=1)
    return out / (np.max(np.abs(out)) + 1e-12) * 0.8


def river(seed):
    """Running water over stones: a pink bed, rushing bands that swell, and small bubbles."""
    r = rng(seed)
    n = seconds(LOOP_S)
    t = time_axis(n)
    chans = []
    for c in range(2):
        bed = pink(r, n) * 0.55
        rush = band_noise_fft(r, n, 700.0, 4200.0, slope=-0.25) * 0.6
        rush *= _periodic_lfo(t, LOOP_S, 3 + c, 0.35, 0.8 * c)
        mix = bed + rush
        for _ in range(70):
            at = int(r.uniform(0, n))
            dur = r.uniform(0.04, 0.11)
            m = seconds(dur)
            tt = np.arange(m) / SR
            f0 = r.uniform(380.0, 1100.0)
            glide = f0 * (1.0 + r.uniform(0.6, 1.4) * tt / dur)
            wave = np.sin(2 * math.pi * np.cumsum(glide) / SR) * np.exp(-tt * math.log(1000) / (dur * 1.6))
            mix = add_circular(mix, at, wave * r.uniform(0.02, 0.07))
        chans.append(mix)
    return _stereo(chans[0], chans[1]), 2, -27.0


def wind(seed):
    """Wind through a street: a 1/f body (low-passed, with slow gusts) and a thin whistle around 600 Hz."""
    r = rng(seed)
    n = seconds(LOOP_S)
    t = time_axis(n)
    chans = []
    for c in range(2):
        body = band_noise_fft(r, n, 25.0, 900.0, slope=-1.0) * 1.6
        gust = (_periodic_lfo(t, LOOP_S, 1, 0.45, 0.3 + c) * _periodic_lfo(t, LOOP_S, 2, 0.3, 1.3 - c))
        whistle = band_noise_fft(r, n, 520.0, 720.0) * 0.25
        whistle *= np.clip(_periodic_lfo(t, LOOP_S, 4, 0.9, c), 0, None) ** 2
        chans.append(body * gust + whistle)
    return _stereo(chans[0], chans[1]), 2, -27.5


def birds(seed):
    """Songbirds in trees: short whistled phrases, panned left and right, with a faint bed of distant calls."""
    r = rng(seed)
    n = seconds(LOOP_S)
    left = np.zeros(n)
    right = np.zeros(n)
    songs = 22  # phrases of frequency-gliding whistles, no pure tones
    for _ in range(songs):
        at = int(r.uniform(0, n))
        pan = r.uniform(0.2, 0.8)
        notes = int(r.integers(2, 6))
        base = r.uniform(2300.0, 4800.0)
        for k in range(notes):
            dur = r.uniform(0.05, 0.13)
            m = seconds(dur)
            tt = np.arange(m) / SR
            f_start = base * r.uniform(0.9, 1.15)
            f_end = f_start * r.uniform(0.75, 1.35)
            glide = f_start + (f_end - f_start) * (tt / dur) ** 1.2
            vibrato = 1.0 + 0.012 * np.sin(2 * math.pi * r.uniform(25.0, 45.0) * tt)
            wave = np.sin(2 * math.pi * np.cumsum(glide * vibrato) / SR)
            wave += 0.15 * np.sin(2 * math.pi * np.cumsum(2.0 * glide) / SR)
            env = np.minimum(1.0, tt / 0.008) * np.exp(-tt / (dur * 0.55))
            note = wave * env * r.uniform(0.04, 0.09)
            start = (at + seconds(k * (dur + r.uniform(0.02, 0.09)))) % n
            left = add_circular(left, start, note * (1.0 - pan))
            right = add_circular(right, start, note * pan)
    bed = band_noise_fft(r, n, 400.0, 2500.0) * 0.004
    return _stereo(left + bed, right + bed), 2, -27.0


def market(seed):
    """A wordless market murmur: many distant voices, with the formant bands of speech and laughter bursts.

    Each formant band is a periodic band-limited noise with its own slow syllable-rate envelope. The bands are
    summed so the result has the density of a crowd, without intelligible words.
    """
    r = rng(seed)
    n = seconds(LOOP_S)
    t = time_axis(n)
    chans = []
    formants = [(260.0, 700.0), (500.0, 1000.0), (900.0, 1900.0), (1500.0, 2800.0), (2600.0, 4200.0)]
    for c in range(2):
        mix = np.zeros(n)
        for lo, hi in formants:
            for _ in range(3):
                band = band_noise_fft(r, n, lo, hi)
                syll_cycles = int(r.integers(60, 100))  # about 3 to 5 syllables a second over 20 s
                env = np.clip(_periodic_lfo(t, LOOP_S, syll_cycles, 0.9, r.uniform(0, 6.28)), 0.0, None)
                phrase = np.clip(_periodic_lfo(t, LOOP_S, int(r.integers(1, 4)), 0.8, r.uniform(0, 6.28)), 0.0, None)
                mix += band * env * phrase * 0.6
        for _ in range(4):
            at = int(r.uniform(0, n))
            m = seconds(0.22)
            tt = np.arange(m) / SR
            burst = lowpass(r.standard_normal(m), 1800.0) * np.sin(math.pi * np.clip(tt / 0.22, 0, 1)) * 0.15
            mix = add_circular(mix, at, burst)
        chans.append(mix)
    return _stereo(chans[0], chans[1]), 2, -26.0


AMBIENCE = {
    "amb_river": (river, 101),
    "amb_wind": (wind, 102),
    "amb_birds": (birds, 103),
    "amb_market": (market, 104),
}

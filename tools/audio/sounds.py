"""One-shot effects: bell, footsteps, cloth, documents, interface, stamp and herald's horn.

Each function takes a random generator and returns (samples, channels, loudness_target_db). Loudness is the
RMS target in dBFS that build.py normalises to, so that the set sits within a narrow band.
"""

import math

import numpy as np

from dsp import (
    SR,
    bandpass,
    convolve_reverb,
    exp_decay,
    highpass,
    karplus_strong,
    lowpass,
    modal,
    note_hz,
    room_impulse,
    seconds,
    time_axis,
    white,
)


def _hann_grain(n):
    return np.hanning(max(2, n))


# ---------------------------------------------------------------- bell

def cathedral_bell(r):
    """Church bell, strike note D4 (293.66 Hz), with the hum at D2 and prime at D3.

    Partials follow a bell's hum, prime, tierce, quint, nominal series. Each partial is doubled a few
    tenths of a percent apart so that it beats as a real bell does. The strike is a short noise burst and
    the sound is set in a synthetic stone room.
    """
    prime = note_hz("D3")
    ratios = [0.5, 1.0, 1.19, 1.5, 2.0, 2.52, 3.0, 4.07, 5.4]
    amps = [0.55, 1.0, 0.45, 0.55, 0.9, 0.35, 0.42, 0.28, 0.12]
    t60s = [7.0, 6.0, 5.2, 5.0, 4.0, 3.0, 2.4, 1.8, 1.0]
    modes = []
    for ratio, amp, t60 in zip(ratios, amps, t60s):
        f = prime * ratio
        modes.append((f, t60, amp))
        modes.append((f * (1.0 - 0.0016), t60 * 0.8, amp * 0.5))  # the split pair beats around the true pitch
        modes.append((f * (1.0 + 0.0016), t60 * 0.8, amp * 0.5))
    n = seconds(9.0)
    strike = np.zeros(n)
    strike[seconds(0.001)] = 1.0
    burst = white(r, seconds(0.012)) * np.hanning(seconds(0.012))
    strike[: burst.shape[0]] += 0.6 * burst
    dry = modal(strike, modes)
    ir = room_impulse(r, t60=3.4, length_s=4.5)
    wet = convolve_reverb(dry, ir, wet=0.38)
    wet = wet[: seconds(11.5)]
    wet[-seconds(1.0):] *= np.linspace(1.0, 0.0, seconds(1.0))
    return wet, 1, -17.0


# ---------------------------------------------------------------- footsteps

def footstep(surface, variant, r):
    """A single footfall on one surface. variant changes timing, weight and tone a little, never the family."""
    jitter = 1.0 + 0.06 * (r.random() - 0.5)
    if surface == "stone":
        return _step_stone(r, jitter), 1, -21.0
    if surface == "cobble":
        return _step_cobble(r, jitter), 1, -21.0
    if surface == "timber":
        return _step_timber(r, jitter), 1, -21.0
    if surface == "earth":
        return _step_earth(r, jitter), 1, -19.0
    raise ValueError(surface)


def _step_stone(r, j):
    n = seconds(0.42)
    out = np.zeros(n)
    heel = lowpass(white(r, n), 1700.0 * j) * exp_decay(n, 0.03)
    out += 0.9 * heel
    sweep_n = seconds(0.09)
    t = time_axis(sweep_n)
    f = (95.0 - 40.0 * t / t[-1]) * j
    phase = 2 * math.pi * np.cumsum(f) / SR
    thump = np.sin(phase) * np.exp(-t / 0.035)
    out[: sweep_n] += 0.8 * thump
    toe_at = seconds(0.17 * j)
    toe = lowpass(white(r, seconds(0.06)), 2600.0) * exp_decay(seconds(0.06), 0.012)
    out[toe_at:toe_at + toe.shape[0]] += 0.35 * toe
    scrape = highpass(white(r, seconds(0.02)), 4500.0) * exp_decay(seconds(0.02), 0.006)
    out[: scrape.shape[0]] += 0.12 * scrape
    return out


def _step_cobble(r, j):
    n = seconds(0.36)
    out = np.zeros(n)
    taps = 3 + int(r.integers(0, 2))
    times = np.sort(r.uniform(0.0, 0.13, taps))
    for k in range(taps):
        at = seconds(float(times[k]) * j)
        freqs = [1150.0 * (1 + 0.08 * r.standard_normal()), 2350.0 * (1 + 0.1 * r.standard_normal()),
                 3900.0 * (1 + 0.1 * r.standard_normal())]
        click = bandpass(white(r, seconds(0.02)), 700.0, 3800.0) * np.hanning(seconds(0.02))
        pulse = np.zeros(n - at)
        pulse[: click.shape[0]] = click[: n - at]
        ring = modal(pulse, [(f, 0.03, a) for f, a in zip(freqs, [1.0, 0.5, 0.25])])
        out[at:] += 0.55 * (0.9 + 0.2 * r.random()) * ring
    rattle = bandpass(white(r, n), 1800.0, 4800.0) * exp_decay(n, 0.09) * 0.08
    return out + rattle


def _step_timber(r, j):
    n = seconds(0.6)
    impact = lowpass(white(r, n), 700.0 * j) * exp_decay(n, 0.012)
    out = 0.8 * impact
    modes = [(138.0 * j, 0.20, 1.0), (331.0 * j, 0.16, 0.6), (612.0 * j, 0.11, 0.35), (1060.0 * j, 0.06, 0.2)]
    pulse = np.zeros(n)
    pulse[seconds(0.001)] = 1.0
    out += 0.7 * modal(pulse * 0.5 + impact * 0.4, modes)
    creak_n = seconds(0.2)
    t = time_axis(creak_n)
    sweep = (260.0 + 170.0 * np.sin(2 * math.pi * 4.0 * t)) * j
    creak = np.sin(2 * math.pi * np.cumsum(sweep) / SR) * np.exp(-t / 0.05)
    at = seconds(0.07)
    out[at:at + creak_n] += 0.09 * creak[: n - at]
    return out


def _step_earth(r, j):
    n = seconds(0.38)
    thud = lowpass(white(r, n), 330.0 * j, order=2) * exp_decay(n, 0.13)
    grit = highpass(white(r, n), 2200.0) * exp_decay(n, 0.008) * 0.25
    out = 0.9 * thud + grit
    pat = np.zeros(n)
    pat[seconds(0.05 * j)] = 1.0
    out += 0.2 * lowpass(pat, 260.0) * 6.0
    return out


# ---------------------------------------------------------------- cloth

def cloth(variant, r):
    """Wool and linen moving: a cluster of soft rustles. Variant 1 is brighter and quicker."""
    n = seconds(0.8)
    out = np.zeros(n)
    if variant == 0:
        grains, band, length = 12, (1600.0, 6000.0), (0.02, 0.06)
    else:
        grains, band, length = 8, (700.0, 3200.0), (0.04, 0.09)
    for _ in range(grains):
        g_n = seconds(float(r.uniform(*length)))
        at = int(r.uniform(0.0, n - g_n - 1))
        grain = white(r, g_n) * _hann_grain(g_n)
        grain = bandpass(grain, band[0], band[1])
        out[at:at + g_n] += grain * float(r.uniform(0.3, 1.0))
    out *= np.hanning(n) ** 0.3
    return out, 1, -22.0


# ---------------------------------------------------------------- documents

def letter_take(r):
    """A folded letter lifted from a table: a dry slide, then a couple of small crinkles."""
    n = seconds(0.9)
    slide = bandpass(white(r, n), 1800.0, 6200.0) * np.minimum(1.0, time_axis(n) / 0.12) * np.exp(-time_axis(n) / 0.3)
    out = 0.8 * slide
    for at in (0.22, 0.41, 0.58):
        k = seconds(0.014)
        crinkle = highpass(white(r, k), 3500.0) * np.exp(-time_axis(k) / 0.004)
        p = seconds(at + float(r.uniform(-0.01, 0.01)))
        out[p:p + k] += 0.45 * crinkle
    return out, 1, -21.0


def seal_break(r):
    """Sealing wax cracking: a sharp broadband snap, a second smaller crack, and a dull thump under it."""
    n = seconds(0.55)
    out = np.zeros(n)
    snap = highpass(white(r, seconds(0.012)), 1200.0) * np.hanning(seconds(0.012))
    snap = np.pad(snap, (0, n - snap.shape[0]))
    crack = modal(snap, [(420.0, 0.05, 0.6), (980.0, 0.04, 0.6), (2300.0, 0.025, 0.35), (4100.0, 0.015, 0.2)])
    out += 1.0 * crack
    second = np.zeros(n)
    at = seconds(0.09)
    part = highpass(white(r, seconds(0.008)), 2000.0) * np.hanning(seconds(0.008))
    second[at:at + part.shape[0]] = part
    out += 0.45 * modal(second, [(700.0, 0.03, 0.5), (1650.0, 0.02, 0.3)])
    t = time_axis(n)
    out += 0.7 * np.sin(2 * math.pi * 120.0 * t) * np.exp(-t / 0.05)
    return out, 1, -19.0


def page_turn(r):
    """A page lifted and laid over: a band of noise that moves upward in tone, with a soft flutter."""
    n = seconds(0.95)
    t = time_axis(n)
    bands = [(900.0, 2200.0), (1500.0, 3400.0), (2400.0, 4800.0), (3600.0, 6400.0)]
    base = white(r, n)
    edges = np.linspace(0.0, 1.0, len(bands))
    out = np.zeros(n)
    for k, (lo, hi) in enumerate(bands):
        centre = (t / t[-1])
        weight = np.exp(-((centre - edges[k]) ** 2) / 0.05)
        out += bandpass(base, lo, hi) * weight
    env = np.minimum(1.0, t / 0.18) * np.exp(-np.maximum(0.0, t - 0.25) / 0.22)
    flutter = 0.7 + 0.3 * np.sin(2 * math.pi * 17.0 * t) ** 2
    return out * env * flutter, 1, -21.0


# ---------------------------------------------------------------- interface

def ui_tap(r):
    """A wooden tap: three small modes at 1.4, 2.95 and 4.3 kHz for 90 ms."""
    n = seconds(0.09)
    strike = np.zeros(n)
    at = seconds(0.001)
    strike[at] = 1.0
    click = white(r, seconds(0.001)) * 0.5
    strike[at + 1:at + 1 + click.shape[0]] += click
    out = modal(strike, [(1400.0, 0.022, 1.0), (2950.0, 0.014, 0.5), (4300.0, 0.009, 0.25)])
    return out, 1, -23.0


def ui_open(r):
    """Ascending two-note pluck, D5 then A5, for a panel opening."""
    n = seconds(0.4)
    out = np.zeros(n)
    for at, f in [(0.0, note_hz("D5")), (0.11, note_hz("A5"))]:
        s = karplus_strong(f, seconds(0.3), r, t60=0.5, pick=0.3)
        o = seconds(at)
        out[o:o + s.shape[0]] += 0.8 * s[: n - o]
    return out, 1, -23.0


def ui_close(r):
    """Descending two-note pluck, A4 then D4, for a panel closing."""
    n = seconds(0.36)
    out = np.zeros(n)
    for at, f in [(0.0, note_hz("A4")), (0.1, note_hz("D4"))]:
        s = karplus_strong(f, seconds(0.28), r, t60=0.4, pick=0.3)
        o = seconds(at)
        out[o:o + s.shape[0]] += 0.8 * s[: n - o]
    return out, 1, -23.0


def ui_refusal(r):
    """A dull, buzzing pair: E2 and F2 plucked together with a small rattle, a minor second that reads as no."""
    n = seconds(0.4)
    a = karplus_strong(note_hz("E2"), n, r, t60=0.35, pick=0.15)
    b = karplus_strong(note_hz("F2"), n, r, t60=0.35, pick=0.15)
    out = 0.6 * a + 0.6 * b
    out = lowpass(out, 900.0)
    out *= np.exp(-time_axis(n) / 0.16)
    return out, 1, -23.0


def ui_coin(r):
    """A coin set down on a table: two inharmonic ringing modes at about 2.1 kHz, and a clink."""
    n = seconds(0.9)
    out = np.zeros(n)
    click = highpass(white(r, seconds(0.003)), 3000.0)
    impulse = np.zeros(n)
    impulse[: click.shape[0]] = click
    ring = modal(impulse, [(2100.0, 0.55, 1.0), (5790.0, 0.3, 0.5), (11340.0, 0.12, 0.2), (18700.0, 0.06, 0.1)])
    out += ring
    at = seconds(0.11)
    impulse2 = np.zeros(n)
    impulse2[: click.shape[0]] = click * 0.8
    out[at:] += 0.4 * modal(impulse2, [(2550.0, 0.35, 1.0), (6600.0, 0.2, 0.4)])[: n - at]
    return out, 1, -22.0


def vote_stamp(r):
    """A rubber stamp pressed onto paper: a low thud, wood-like modes, and a short grainy press."""
    n = seconds(0.55)
    t = time_axis(n)
    thud = lowpass(white(r, n), 260.0) * exp_decay(n, 0.12)
    wood = modal(np.eye(1, n)[0], [(310.0, 0.05, 0.6), (720.0, 0.04, 0.4), (1340.0, 0.03, 0.25)])
    press = bandpass(white(r, n), 400.0, 2200.0) * np.exp(-((t - 0.06) ** 2) / 0.0008) * 0.5
    out = 0.9 * thud + 0.4 * wood + press
    return out, 1, -19.0


def horn(r):
    """Herald's horn: a brass-like G3, C4 and held E4 with light vibrato and breath, for about 2.8 s."""
    notes = [(note_hz("G3"), 0.0, 0.42), (note_hz("C4"), 0.44, 0.42), (note_hz("E4"), 0.88, 1.95)]
    n = seconds(2.9)
    out = np.zeros(n)
    partials = np.arange(1, 13)
    partial_amp = 1.0 / partials ** 0.9
    breath = bandpass(white(r, n), 900.0, 3500.0) * 0.02
    for f0, start, dur in notes:
        m = seconds(dur)
        t = time_axis(m)
        vib = 1.0 + 0.004 * np.sin(2 * math.pi * 5.2 * t) * np.clip(t / 0.3, 0.0, 1.0)
        inst = f0 * vib
        phase = 2 * math.pi * np.cumsum(inst) / SR
        wave = np.zeros(m)
        for k, a in zip(partials, partial_amp):
            if k * f0 < 6500.0:
                wave += a * np.sin(k * phase)
        env = np.minimum(1.0, t / 0.05) * np.exp(-np.maximum(0.0, t - (dur - 0.2)) / 0.07) * np.clip((dur - t) / 0.04, 0, 1)
        o = seconds(start)
        out[o:o + m] += wave * env
    out += breath
    out = lowpass(out, 3800.0, order=3)
    return out, 1, -20.0

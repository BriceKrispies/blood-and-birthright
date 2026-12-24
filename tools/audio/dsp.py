"""Shared synthesis helpers for the game's sound effects, ambience and music.

Every sound is computed here from noise, sine partials, modal resonators and plucked strings. No recording,
sample or third-party sound is read. Output is 32 kHz mono or stereo float, encoded to Ogg Vorbis by build.py.

Periodic signals: ambience and music are rendered into a circular buffer of the loop length, so each tail wraps
round to the start and the loop seam carries no jump. Helpers that take `length` work on that circular model.
"""

import math
import subprocess
from pathlib import Path

import numpy as np
from scipy import signal

SR = 32000
LN1000 = math.log(1000.0)  # amplitude falls by 60 dB (x1000) in T60 seconds at exp(-LN1000 * t / T60)


def rng(seed):
    return np.random.default_rng(seed)


def seconds(n_seconds):
    return int(round(n_seconds * SR))


def time_axis(n):
    return np.arange(n) / SR


def midi_hz(midi):
    return 440.0 * 2.0 ** ((midi - 69) / 12.0)


def note_hz(name):
    """Equal temperament from a name such as 'D4', 'F#3' or 'Bb2'."""
    names = {"C": 0, "D": 2, "E": 4, "F": 5, "G": 7, "A": 9, "B": 11}
    letter = names[name[0]]
    rest = name[1:]
    acc = 0
    while rest and rest[0] in "#b":
        acc += 1 if rest[0] == "#" else -1
        rest = rest[1:]
    octave = int(rest)
    return midi_hz((octave + 1) * 12 + letter + acc)


def exp_decay(n, t60):
    """Envelope that drops 60 dB over t60 seconds, starting at 1."""
    return np.exp(-LN1000 * time_axis(n) / t60)


def white(r, n):
    return r.standard_normal(n)


def pink(r, n):
    """1/f noise from a spectrum with 1/sqrt(f) amplitude. Periodic over n samples."""
    x = r.standard_normal(n)
    spec = np.fft.rfft(x)
    f = np.fft.rfftfreq(n, 1.0 / SR)
    f[0] = f[1]
    spec /= np.sqrt(f)
    y = np.fft.irfft(spec, n)
    return y / np.max(np.abs(y))


def band_noise_fft(r, n, f_lo, f_hi, slope=0.0, edge=0.25):
    """Noise restricted to about [f_lo, f_hi] by FFT masking, so the result is exactly periodic over n samples.

    The mask edges are smooth on a log-frequency scale (edge is the width in natural-log units), so the band
    has no brick-wall spectral edges. slope adds a power-law tilt, in dB-like exponent of frequency.
    """
    spec = np.fft.rfft(r.standard_normal(n))
    f = np.fft.rfftfreq(n, 1.0 / SR)
    lf = np.log(np.maximum(f, 1e-3))
    up = 0.5 * (1.0 + np.tanh((lf - math.log(f_lo)) / edge))
    down = 0.5 * (1.0 + np.tanh((math.log(f_hi) - lf) / edge))
    mask = up * down * (f > 0)
    if slope:
        mask *= np.maximum(f, 1.0) ** slope
    y = np.fft.irfft(spec * mask, n)
    return y / (np.max(np.abs(y)) + 1e-12)


def lowpass(x, fc, order=2):
    sos = signal.butter(order, fc, "low", fs=SR, output="sos")
    return signal.sosfilt(sos, x)


def highpass(x, fc, order=2):
    sos = signal.butter(order, fc, "high", fs=SR, output="sos")
    return signal.sosfilt(sos, x)


def bandpass(x, f_lo, f_hi, order=2):
    sos = signal.butter(order, [f_lo, f_hi], "band", fs=SR, output="sos")
    return signal.sosfilt(sos, x)


def resonator(x, freq, t60):
    """Two-pole resonator: a single modal partial that rings at freq and decays by 60 dB over t60."""
    r = math.exp(-LN1000 / (t60 * SR))
    theta = 2.0 * math.pi * freq / SR
    a = [1.0, -2.0 * r * math.cos(theta), r * r]
    b = [(1.0 - r) * math.sin(theta) * 2.0]
    return signal.lfilter(b, a, x)


def modal(excitation, modes):
    """Sum of resonators on one excitation. modes: iterable of (freq, t60, amplitude)."""
    out = np.zeros_like(excitation)
    for freq, t60, amp in modes:
        if freq < SR / 2 * 0.95:
            out += amp * resonator(excitation, freq, t60)
    return out


def karplus_strong(freq, n, r, t60=2.5, pick=0.5):
    """Plucked string by Karplus-Strong, tuned exactly to freq.

    A noise burst circulates in a delay loop with a two-tap average low-pass. The loop delay is the integer part
    of the period plus a first-order allpass for the fraction, so the pitch matches freq to a fraction of a cent.
    pick in (0, 1) shapes the burst: a soft pick is darker than a hard one. t60 is the time to fall 60 dB.
    The loop is an IIR filter, so it is evaluated by lfilter rather than a Python loop.
    """
    total = SR / freq
    p0 = int(math.floor(total - 0.5))           # the averaging filter adds half a sample of delay
    d = total - 0.5 - p0                        # the fraction, from the allpass
    c = (1.0 - d) / (1.0 + d)
    burst = r.uniform(-1.0, 1.0, p0 + 2)
    if pick < 0.99:
        burst = signal.lfilter([1.0 - pick], [1.0, -pick], burst)
    burst /= np.max(np.abs(burst)) + 1e-12
    g = math.exp(-LN1000 * total / (t60 * SR))  # per-period loop gain
    # Loop H(q) = g q^p0 (1+q)/2 (c+q)/(1+c q), with q = z^-1. Output Y = X D / (D - N) where N = g q^p0 (...).
    q1 = np.array([c / 2.0, (1.0 + c) / 2.0, 0.5])
    num_loop = g * np.concatenate([np.zeros(p0), q1])
    den_allpass = np.array([1.0, c])
    den = np.zeros(max(num_loop.shape[0], den_allpass.shape[0]))
    den[: den_allpass.shape[0]] += den_allpass
    den[: num_loop.shape[0]] -= num_loop
    x = np.zeros(n)
    m = min(n, burst.shape[0])
    x[:m] = burst[:m]
    return signal.lfilter(den_allpass, den, x)


def add_circular(buf, start, piece):
    """Add piece into buf at index start, wrapping around the end of buf."""
    n = buf.shape[0]
    m = piece.shape[0]
    start %= n
    first = min(m, n - start)
    buf[start:start + first] += piece[:first]
    rest = m - first
    if rest > 0:
        buf[:rest] += piece[first:first + rest]
    return buf


def room_impulse(r, t60, pre_delay_s=0.02, length_s=None, channels=1):
    """Synthetic room: exponentially decaying noise that is darker over time, for convolution reverb."""
    length_s = length_s or t60 * 1.4
    n = seconds(length_s)
    out = np.zeros((n, channels))
    t = time_axis(n)
    for c in range(channels):
        x = r.standard_normal(n) * np.exp(-LN1000 * t / t60)
        # Darken the tail: a slow one-pole whose cutoff falls with time.
        smooth = signal.lfilter([0.08], [1.0, -0.92], x)
        tail = np.clip(t / t60, 0.0, 1.0)
        out[:, c] = (1.0 - tail) * x + tail * smooth
    pd = seconds(pre_delay_s)
    out = np.vstack([np.zeros((pd, channels)), out])
    out[0, :] = 1.0
    return out[: n + pd] / np.sqrt(np.sum(out ** 2) / out.shape[0] + 1e-12)


def convolve_reverb(dry, ir, wet):
    """Mix dry with its convolution with ir. dry is 1-D; the result is 1-D when ir is mono."""
    wet_sig = signal.fftconvolve(dry, ir[:, 0], mode="full")[: dry.shape[0] + ir.shape[0] - 1]
    out = np.zeros(max(dry.shape[0], wet_sig.shape[0]))
    out[: dry.shape[0]] += dry * (1.0 - wet)
    out[: wet_sig.shape[0]] += wet_sig * wet
    return out


def rms(x):
    return float(np.sqrt(np.mean(np.square(x)) + 1e-30))


def to_db(x):
    return 20.0 * math.log10(max(x, 1e-12))


def normalise(x, target_rms_db, peak_db=-2.5):
    """Scale x to a target RMS in dBFS, then pull it down if its peak would be above peak_db."""
    gain = 10.0 ** (target_rms_db / 20.0) / (rms(x) + 1e-12)
    y = x * gain
    peak = float(np.max(np.abs(y)))
    limit = 10.0 ** (peak_db / 20.0)
    if peak > limit:
        y *= limit / peak
    return y


def normalise_blend(x, target_db, peak_db=-3.0):
    """Scale x so that the mean of its RMS and peak levels (in dB) hits target_db, then cap the peak.

    Short transients have a large crest factor, so plain RMS normalisation would leave them far quieter than
    sustained sounds. Averaging with the peak level gives clicks and long sounds a closer perceived loudness.
    """
    peak = float(np.max(np.abs(x)))
    level = 0.5 * (to_db(rms(x)) + to_db(peak))
    y = x * 10.0 ** ((target_db - level) / 20.0)
    limit = 10.0 ** (peak_db / 20.0)
    peak_now = float(np.max(np.abs(y)))
    if peak_now > limit:
        y = y * (limit / peak_now)
    return y


def fade_edges(x, fade_s=0.001):
    """Tiny ramps at both ends so one-shots start and end without a click. Synths that start on an impulse
    place it one millisecond in, so the ramp does not remove it."""
    n = seconds(fade_s)
    if x.shape[0] > 2 * n:
        x[:n] *= np.linspace(0.0, 1.0, n)
        x[-n:] *= np.linspace(1.0, 0.0, n)
    return x


def write_wav(path, x, channels):
    from scipy.io import wavfile

    data = x.astype(np.float32)
    if channels == 2:
        data = np.stack([x[:, 0], x[:, 1]], axis=1).astype(np.float32)
    wavfile.write(str(path), SR, data)


def encode_ogg(wav_path, ogg_path, quality=3):
    """Encode with ffmpeg's libvorbis at a fixed quality. Metadata is stripped so no encoder tags are kept."""
    cmd = [
        "ffmpeg", "-hide_banner", "-loglevel", "error", "-y",
        "-i", str(wav_path),
        "-map_metadata", "-1", "-fflags", "+bitexact", "-flags:a", "+bitexact",
        "-c:a", "libvorbis", "-q:a", str(quality),
        str(ogg_path),
    ]
    subprocess.run(cmd, check=True, timeout=120)
    return Path(ogg_path)

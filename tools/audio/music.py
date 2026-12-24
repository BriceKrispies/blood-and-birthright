"""Three short modal pieces for street, council and elegy: plucked strings, recorder and a drone.

Every piece is written as a list of beats on a grid, then rendered onto a circle the length of the loop. A note
whose tail runs past the end wraps round to the start, so the seam is continuous and the loop has no click. The
drone's frequencies are snapped so each of its partials fits a whole number of cycles in the loop.
"""

import math

import numpy as np

from dsp import SR, add_circular, bandpass, karplus_strong, note_hz, seconds, time_axis, white


class Score:
    def __init__(self, loop_s):
        self.loop_s = loop_s
        self.n = seconds(loop_s)
        self.buf = np.zeros(self.n)
        self.t = time_axis(self.n)

    def pluck(self, at_s, freq, amp, t60, pick, r):
        n = seconds(min(t60 * 1.1, 6.0))
        tone = karplus_strong(freq, n, r, t60=t60, pick=pick)
        add_circular(self.buf, seconds(at_s), amp * tone)

    def recorder(self, at_s, freq, dur_s, amp, r):
        """Recorder-like tone: nearly sine, odd partials, a little breath noise, slow vibrato."""
        n = seconds(dur_s)
        t = time_axis(n)
        vib = 1.0 + 0.007 * np.sin(2 * math.pi * 4.6 * t) * np.clip((t - 0.15) / 0.3, 0.0, 1.0)
        phase = 2 * math.pi * np.cumsum(freq * vib) / SR
        wave = (np.sin(phase)
                + 0.22 * np.sin(2 * phase)
                + 0.30 * np.sin(3 * phase)
                + 0.10 * np.sin(4 * phase)
                + 0.12 * np.sin(5 * phase))
        breath = bandpass(white(r, n), freq * 2.0, min(freq * 7.0, 9000.0)) * 0.06
        attack = np.minimum(1.0, t / 0.08)
        release = np.clip((dur_s - t) / 0.14, 0.0, 1.0)
        env = attack * release
        add_circular(self.buf, seconds(at_s), amp * env * (wave * 0.8 + breath * 4.0))

    def drone(self, freq, amp, partials=12, shimmer=0.0):
        """A bowed or reed-like drone. The frequency is snapped to a whole number of cycles in the loop."""
        cycles = round(freq * self.loop_s)
        f = cycles / self.loop_s
        out = np.zeros(self.n)
        for k in range(1, partials + 1):
            out += np.sin(2 * math.pi * f * k * self.t) / k
        if shimmer:
            # One whole cycle of slow amplitude movement over the loop keeps the seam exact.
            out *= 1.0 + shimmer * np.sin(2 * math.pi * self.t / self.loop_s)
        self.buf += amp * out / (np.max(np.abs(out)) + 1e-12)


def _chord_tones(names):
    return [note_hz(n) for n in names]


def street(r):
    """D Dorian, 120 beats a minute, 4/4, 16 bars over 32 seconds: a lively, busy market tune."""
    beat = 0.5
    score = Score(32.0)
    chords = {
        "Dm": ["D3", "F3", "A3", "D4", "F4", "A4"],
        "G": ["G3", "B3", "D4", "G4"],
        "Bb": ["Bb2", "D3", "F3", "Bb3", "D4", "F4"],
        "A": ["A2", "C#3", "E3", "A3", "C#4", "E4"],
    }
    progression = ["Dm", "Dm", "G", "G", "Bb", "Bb", "A", "A",
                   "Dm", "Dm", "G", "A", "Dm", "Dm", "Bb", "A"]
    for bar, name in enumerate(progression):
        tones = _chord_tones(chords[name])
        root = tones[0]
        for beat_i in (0, 2):
            score.pluck((bar * 4 + beat_i) * beat, root, 0.42, 2.2, 0.35, r)
        for eighth in range(8):
            f = tones[eighth % len(tones)]
            score.pluck((bar * 4 * beat) + eighth * beat / 2.0, f, 0.22, 1.6, 0.45, r)
    melody = [
        (0, [("D5", 2), ("F5", 1), ("E5", 1), ("D5", 2), ("C5", 1), ("A4", 1), ("Bb4", 2), ("C5", 1), ("D5", 1), ("G4", 4)]),
        (16, [("F5", 2), ("D5", 2), ("Bb4", 1), ("C5", 1), ("D5", 2), ("A4", 2), ("C5", 2), ("E5", 2), ("A4", 2)]),
        (32, [("A4", 1), ("D5", 1), ("F5", 2), ("E5", 2), ("D5", 1), ("C5", 1), ("D5", 2), ("F5", 1), ("E5", 1), ("D5", 1), ("C5", 1), ("A4", 2)]),
        (48, [("D5", 2), ("C5", 2), ("Bb4", 2), ("A4", 2), ("D5", 2), ("F5", 2), ("E5", 2), ("D5", 2)]),
    ]
    for start_beat, line in melody:
        at = start_beat
        for name, length in line:
            score.recorder(at * beat, note_hz(name), length * beat * 0.95, 0.30, r)
            at += length
    score.drone(note_hz("D2"), 0.10, partials=10)
    score.drone(note_hz("A2"), 0.05, partials=6)
    return score.buf


def council(r):
    """D Phrygian-leaning, 3/4 at 80 beats a minute, 16 bars over 36 seconds: sparse, weighty, deliberate."""
    beat = 0.75
    score = Score(36.0)
    chords = {
        "Dm": ["D3", "F3", "A3"],
        "Bb": ["Bb2", "D3", "F3"],
        "C": ["C3", "E3", "G3"],
    }
    progression = ["Dm", "Dm", "Dm", "Bb", "Bb", "Bb", "C", "C", "C", "Dm", "Dm", "Dm", "Bb", "C", "C", "Dm"]
    for bar, name in enumerate(progression):
        tones = _chord_tones(chords[name])
        score.pluck(bar * 3 * beat, tones[0] / 2.0, 0.38, 3.0, 0.3, r)
        score.pluck((bar * 3 + 2) * beat, tones[1] * 2.0 if tones[1] < 400 else tones[1], 0.16, 2.6, 0.4, r)
    phrases = [
        (0, [("A4", 3), ("D5", 3), ("C5", 3), ("A4", 3)]),
        (12, [("F4", 3), ("G4", 3), ("A4", 3), ("D4", 3)]),
        (24, [("D5", 6), ("C5", 3), ("Bb4", 3)]),
        (36, [("A4", 6), ("D4", 6)]),
    ]
    for start_beat, line in phrases:
        at = start_beat
        for name, length in line:
            score.recorder(at * beat, note_hz(name), length * beat * 0.97, 0.22, r)
            at += length
    score.drone(note_hz("D2"), 0.12, partials=8)
    score.drone(note_hz("A2"), 0.06, partials=5)
    return score.buf


def elegy(r):
    """A minor, 4/4 at 75 beats a minute, 12 bars over 38.4 seconds: long lines and a slow drone."""
    beat = 0.8
    score = Score(38.4)
    chords = {
        "Am": ["A2", "C3", "E3", "A3"],
        "F": ["F2", "A2", "C3", "F3"],
        "G": ["G2", "B2", "D3", "G3"],
        "Em": ["E2", "G2", "B2", "E3"],
        "E": ["E2", "G#2", "B2", "E3"],
    }
    progression = ["Am", "Am", "F", "F", "G", "G", "Em", "Em", "Am", "Am", "E", "E"]
    for bar, name in enumerate(progression):
        tones = _chord_tones(chords[name])
        for k, idx in enumerate([3, 2, 1, 0]):
            score.pluck((bar * 4 + k) * beat, tones[idx] if idx else tones[0] * 2.0, 0.26, 3.4, 0.22, r)
    phrases = [
        (0, [("E5", 4), ("D5", 4), ("C5", 6), ("B4", 4), ("A4", 6)]),
        (24, [("G4", 6), ("A4", 6), ("C5", 4), ("B4", 4), ("A4", 4)]),
    ]
    for start_beat, line in phrases:
        at = start_beat
        for name, length in line:
            score.recorder(at * beat, note_hz(name), length * beat * 0.98, 0.26, r)
            at += length
    score.drone(note_hz("A1"), 0.10, partials=10, shimmer=0.05)
    score.drone(note_hz("E2"), 0.06, partials=6)
    return score.buf


PIECES = {
    "music_street": (street, 201),
    "music_council": (council, 202),
    "music_elegy": (elegy, 203),
}

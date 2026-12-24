"""Measure the shipped audio: levels, DC offset, loop seams, pitch of the bell and strings, and spectrograms.

Usage:
    python tools/audio/check.py --pictures <folder outside the repository> [--json <file>]

Decodes each assets/audio/*.ogg with ffmpeg (so it measures what ships, after Vorbis encoding), then prints a
table. Spectrogram PNGs go to --pictures and are not kept in the repository. Needs numpy, scipy and matplotlib.
"""

import argparse
import json
import math
import subprocess
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from dsp import SR, karplus_strong, note_hz, rng  # noqa: E402

REPO = HERE.parent.parent
ASSETS = REPO / "assets" / "audio"
LOOPS = {"amb_river", "amb_wind", "amb_birds", "amb_market", "music_street", "music_council", "music_elegy"}
PICTURED = ["bell_cathedral", "step_stone_1", "step_cobble_1", "step_timber_1", "step_earth_1", "cloth_1",
            "letter_take", "seal_break", "page_turn", "ui_tap", "ui_coin", "vote_stamp", "horn_herald",
            "amb_river", "amb_birds", "music_street", "music_council", "music_elegy"]


def channels_of(path):
    out = subprocess.run(
        ["ffprobe", "-v", "error", "-select_streams", "a:0", "-show_entries", "stream=channels,sample_rate",
         "-of", "json", str(path)], check=True, capture_output=True, text=True).stdout
    stream = json.loads(out)["streams"][0]
    return int(stream["channels"]), int(stream["sample_rate"])


def decode(path):
    ch, rate = channels_of(path)
    raw = subprocess.run(
        ["ffmpeg", "-hide_banner", "-loglevel", "error", "-i", str(path), "-f", "f32le", "-acodec", "pcm_f32le", "-"],
        check=True, capture_output=True).stdout
    data = np.frombuffer(raw, dtype="<f4").astype(np.float64)
    data = data.reshape(-1, ch)
    return data, rate


def db(v):
    return 20.0 * math.log10(max(float(v), 1e-12))


def seam_report(mono):
    """Compare the jump across the loop seam with the typical sample-to-sample step of the same clip."""
    d = np.abs(np.diff(mono))
    wrap = abs(mono[0] - mono[-1])
    typical = float(np.median(d))
    p999 = float(np.percentile(d, 99.9))
    # A seamless loop has a wrap step no larger than ordinary steps: the ratio should be at most about 1.
    return {"seam_step": round(wrap, 6), "median_step": round(typical, 6), "p99.9_step": round(p999, 6),
            "seam_ratio_to_p999": round(wrap / max(p999, 1e-9), 3)}


def spectral_peak(x, rate, lo, hi):
    """Frequency of the strongest bin in [lo, hi] Hz, refined by parabolic interpolation."""
    n = 1 << int(math.ceil(math.log2(x.shape[0])))
    spec = np.abs(np.fft.rfft(x * np.hanning(x.shape[0]), n))
    f = np.fft.rfftfreq(n, 1.0 / rate)
    band = np.where((f >= lo) & (f <= hi))[0]
    k = band[np.argmax(spec[band])]
    if 0 < k < spec.shape[0] - 1:
        a, b, c = np.log(spec[k - 1] + 1e-12), np.log(spec[k] + 1e-12), np.log(spec[k + 1] + 1e-12)
        k = k + 0.5 * (a - c) / (a - 2 * b + c)
    return float(k * rate / n)


def pitch_of_synth():
    """Check the string synthesis itself: plucks at known pitches should measure within a few cents."""
    r = rng(7)
    results = {}
    for name in ["D3", "A3", "D4", "A4", "E5"]:
        target = note_hz(name)
        x = karplus_strong(target, int(0.6 * SR), r, t60=2.5, pick=0.45)
        measured = spectral_peak(x[int(0.05 * SR):int(0.45 * SR)], SR, target * 0.9, target * 1.1)
        cents = 1200.0 * math.log2(measured / target)
        results[name] = {"target_hz": round(target, 2), "measured_hz": round(measured, 2), "cents": round(cents, 1)}
    return results


def spectrogram(x, rate, title, out_path):
    import matplotlib

    matplotlib.use("Agg")
    import matplotlib.pyplot as plt

    fig, ax = plt.subplots(figsize=(9, 3.6), dpi=110)
    nfft = 1024
    hop = 256
    win = np.hanning(nfft)
    frames = [x[i:i + nfft] * win for i in range(0, x.shape[0] - nfft + 1, hop)]
    spec = np.abs(np.fft.rfft(np.array(frames), axis=1)).T
    db_spec = 20 * np.log10(spec + 1e-9)
    db_spec = np.maximum(db_spec, db_spec.max() - 90)
    t = np.arange(spec.shape[1]) * hop / rate
    f = np.fft.rfftfreq(nfft, 1.0 / rate)
    im = ax.imshow(db_spec, origin="lower", aspect="auto", cmap="magma",
                   extent=[t[0], t[-1] if len(t) > 1 else 1, f[0], min(f[-1], 12000)])
    ax.set_ylim(0, min(12000, rate / 2))
    ax.set_xlabel("seconds")
    ax.set_ylabel("Hz")
    ax.set_title(title)
    fig.colorbar(im, ax=ax, label="dB")
    fig.tight_layout()
    fig.savefig(out_path)
    plt.close(fig)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--pictures", required=True)
    parser.add_argument("--assets", default=str(ASSETS))
    parser.add_argument("--json", default="")
    args = parser.parse_args()
    pictures = Path(args.pictures)
    pictures.mkdir(parents=True, exist_ok=True)
    assets = Path(args.assets)

    report = {"files": {}, "synth_pitch": pitch_of_synth()}
    print(f"{'file':18s} {'sec':>7s} {'ch':>2s} {'peak dB':>8s} {'rms dB':>7s} {'DC':>9s}  seam")
    for path in sorted(assets.glob("*.ogg")):
        name = path.stem
        x, rate = decode(path)
        mono = x.mean(axis=1)
        peak = float(np.max(np.abs(x)))
        entry = {
            "seconds": round(x.shape[0] / rate, 3),
            "channels": x.shape[1],
            "rate": rate,
            "bytes": path.stat().st_size,
            "peak_dbfs": round(db(peak), 2),
            "rms_dbfs": round(db(np.sqrt(np.mean(x ** 2))), 2),
            "dc": round(float(np.mean(x)), 6),
        }
        if name in LOOPS:
            entry["loop"] = seam_report(mono)
        report["files"][name] = entry
        seam = ""
        if name in LOOPS:
            seam = f"ratio {entry['loop']['seam_ratio_to_p999']}"
        print(f"{name:18s} {entry['seconds']:7.3f} {entry['channels']:2d} {entry['peak_dbfs']:8.2f} "
              f"{entry['rms_dbfs']:7.2f} {entry['dc']:9.5f}  {seam}")
        if name in PICTURED:
            spectrogram(mono, rate, f"{name} ({entry['seconds']} s, decoded from Ogg)", pictures / f"{name}.png")

    # Pitch of the bell in the shipped file: strike note D4 and its prime D3 should both show.
    bell, rate = decode(assets / "bell_cathedral.ogg")
    bm = bell.mean(axis=1)
    head = bm[int(0.02 * rate):int(0.9 * rate)]
    report["bell"] = {
        "strike_note_D4_expected_hz": round(note_hz("D4"), 2),
        "measured_near_D4_hz": round(spectral_peak(head, rate, note_hz("D4") * 0.97, note_hz("D4") * 1.03), 2),
        "prime_D3_expected_hz": round(note_hz("D3"), 2),
        "measured_near_D3_hz": round(spectral_peak(head, rate, note_hz("D3") * 0.97, note_hz("D3") * 1.03), 2),
    }
    total = sum(v["bytes"] for v in report["files"].values())
    report["total_bytes"] = total
    print(json.dumps({k: report[k] for k in ("bell", "synth_pitch")}, indent=1))
    print(f"total {total / 1024 / 1024:.3f} MiB in {len(report['files'])} files")
    if args.json:
        Path(args.json).write_text(json.dumps(report, indent=1) + "\n")


if __name__ == "__main__":
    main()

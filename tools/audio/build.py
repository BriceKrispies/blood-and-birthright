"""Generate every sound, ambience and music loop for the game and encode them to Ogg Vorbis.

Usage (from the repository root, with a Python that has numpy and scipy and ffmpeg on the PATH):

    python tools/audio/build.py --work <scratch folder outside the repository>

Output: assets/audio/*.ogg. Working WAV files go to --work and are not kept. The run is deterministic: each
clip has its own seed, so rebuilding gives the same files. Loudness is normalised per category so that the set
sits in a narrow band, and every peak stays below -1 dBFS after encoding.
"""

import argparse
import json
import sys
import zlib
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import ambience  # noqa: E402
import music  # noqa: E402
import sounds  # noqa: E402
from dsp import SR, encode_ogg, fade_edges, normalise, normalise_blend, rng, write_wav  # noqa: E402

REPO = HERE.parent.parent
ASSETS = REPO / "assets" / "audio"

PEAK_DB = -3.0  # headroom so Vorbis overshoot stays below -1 dBFS


def seed_for(name):
    return zlib.crc32(name.encode("ascii")) & 0x7FFFFFFF


def one_shot_table():
    """File name -> generator(rng) returning (samples, channels, target RMS dBFS)."""
    table = {"bell_cathedral": sounds.cathedral_bell}
    for surface in ("stone", "cobble", "timber", "earth"):
        for v in range(1, 5):
            table[f"step_{surface}_{v}"] = (lambda s, k: (lambda r: sounds.footstep(s, k, r)))(surface, v - 1)
    for v in range(2):
        table[f"cloth_{v + 1}"] = (lambda k: (lambda r: sounds.cloth(k, r)))(v)
    table["letter_take"] = sounds.letter_take
    table["seal_break"] = sounds.seal_break
    table["page_turn"] = sounds.page_turn
    table["ui_tap"] = sounds.ui_tap
    table["ui_open"] = sounds.ui_open
    table["ui_close"] = sounds.ui_close
    table["ui_refusal"] = sounds.ui_refusal
    table["ui_coin"] = sounds.ui_coin
    table["vote_stamp"] = sounds.vote_stamp
    table["horn_herald"] = sounds.horn
    return table


def stats(x):
    import numpy as np

    flat = x.reshape(-1)
    peak = float(np.max(np.abs(flat)))
    rms_v = float(np.sqrt(np.mean(flat ** 2)))
    return {
        "seconds": round(x.shape[0] / SR, 3),
        "channels": 1 if x.ndim == 1 else x.shape[1],
        "peak_dbfs": round(20 * np.log10(peak + 1e-12), 2),
        "rms_dbfs": round(20 * np.log10(rms_v + 1e-12), 2),
        "dc": round(float(np.mean(flat)), 6),
    }


def emit(name, x, channels, target_db, work, out_dir, quality, report, one_shot=False):
    import numpy as np

    x = np.asarray(x, dtype=float)
    x = x - np.mean(x, axis=0)  # no DC offset; a mean removal keeps a periodic loop periodic
    if one_shot:
        # Loops keep their wrap-around seam: only one-shots get the tiny start and end ramps. The one-shot
        # targets in sounds.py are written as RMS-style levels; the blended measure sits about 6 dB higher.
        y = fade_edges(normalise_blend(x, target_db + 6.0, peak_db=PEAK_DB))
    else:
        y = normalise(x, target_db, peak_db=PEAK_DB)
    wav = Path(work) / f"{name}.wav"
    write_wav(wav, y, channels)
    ogg = Path(out_dir) / f"{name}.ogg"
    encode_ogg(wav, ogg, quality=quality)
    report[name] = {**stats(y), "bytes": ogg.stat().st_size}
    print(f"{name:18s} {report[name]['seconds']:7.3f} s  peak {report[name]['peak_dbfs']:6.2f}  "
          f"rms {report[name]['rms_dbfs']:6.2f}  {report[name]['bytes'] / 1024:7.1f} KiB", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--work", required=True, help="folder for intermediate WAV files (outside the repository)")
    parser.add_argument("--out", default=str(ASSETS), help="output folder for Ogg files")
    parser.add_argument("--only", default="", help="comma-separated file names to build (default all)")
    parser.add_argument("--report", default="", help="write a JSON report of the measured levels here")
    args = parser.parse_args()

    work = Path(args.work)
    work.mkdir(parents=True, exist_ok=True)
    out_dir = Path(args.out)
    out_dir.mkdir(parents=True, exist_ok=True)
    only = set(filter(None, args.only.split(",")))
    report = {}

    for name, gen in one_shot_table().items():
        if only and name not in only:
            continue
        r = rng(seed_for(name))
        x, channels, target = gen(r)
        emit(name, x, channels, target, work, out_dir, 3, report, one_shot=True)

    for name, (gen, seed) in ambience.AMBIENCE.items():
        if only and name not in only:
            continue
        x, channels, target = gen(seed)
        emit(name, x, channels, target, work, out_dir, 2, report)

    for name, (gen, seed) in music.PIECES.items():
        if only and name not in only:
            continue
        r = rng(seed)
        x = gen(r)
        emit(name, x, 1, -21.0, work, out_dir, 3, report)

    if args.report:
        Path(args.report).write_text(json.dumps(report, indent=1) + "\n")
    total = sum(v["bytes"] for v in report.values())
    print(f"total {total / 1024 / 1024:.3f} MiB in {len(report)} files", flush=True)


if __name__ == "__main__":
    main()

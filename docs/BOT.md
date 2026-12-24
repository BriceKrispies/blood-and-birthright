# External playtesting bot

`crates/bot/` is one Rust binary, `bb-bot`, that plays through rendered pixels and sends input the way a person does.
It never depends on `bb-sim` or `bb-game`, and never reads logs, saves, the DOM, JavaScript state or test hooks.
`crates/bot/fixtures/` holds two throwaway fixtures. They prove the harness. They are not the game.

## Status

Three states, kept apart on purpose.

**Implemented**

- Phone backend: Chromium in a clean profile, emulating a 844x390 landscape touch phone. Input is
  `Input.dispatchTouchEvent` with several touch ids at once. Every DevTools call goes through an allowlist in
  `crates/bot/src/backend/cdp.rs`; `Runtime`, `DOM`, `Debugger` and other domains are refused in code. Graphics modes:
  `--graphics webgpu` (default; Vulkan and ANGLE flags) and `--graphics webgl2`.
- Desktop backend: its own Xvfb display, openbox, the packaged executable under a clean HOME. Capture is the game's
  rectangle on that display. Input is XTEST: pointer, keys held and released, relative motion, wheel. Focus is checked
  through `_NET_ACTIVE_WINDOW`, and the run stops on focus loss. The X connection opens only the bot's own display name.
- Perception: tesseract OCR (block-wise binarisation, large-shape removal, interior passes for boxed controls),
  phrase matching with one misread letter for long words, normalised cross-correlation template matching, colour
  matching, frame-change scores.
- Human-scale timing: seeded reaction, reading and tap-hold times. Watchdogs for memory (resident size of the
  process groups it started), time budget and focus. Stuck detection is logged; no general recovery exists yet.
- Strategy runner. `opening` is a state machine: title, New Game, take the card, Journal, confirm the letter by OCR,
  back on the street. The four section 9 runs (`investigation`, `bargain`, `family`, `defeat`) are skeletons that
  report `not_implemented` and exit nonzero.
- Evidence per run folder: `trace.jsonl` (timestamped observations, decisions, stages), `decisions/*.png`, `video.mp4`
  (ffmpeg, real time), `run.json` (command, build identifier, seed, settings), `outcome.json`.
  `bb-bot grade <folder>` checks the outcome against the trace and files.
- Self-tests: `bb-bot selftest` (touch, lifecycle, keys, motion, wheel, focus, template and colour matching).

**Tested** (commands below, run on the development machine)

- `cargo fmt --check`, `clippy -D warnings`, `cargo test` (12 unit tests: TSV parsing, phrase matching, edit distance,
  PNG round trip, template and colour search, change score, CDP allowlist).
- Phone opening against the web fixture: SUCCESS, WebGPU mode and WebGL2 mode. The letter text was confirmed by OCR
  and the return to the street was confirmed by OCR.
- Phone opening against the web fixture with the card suppressed (`?nocard=1`): FAILED with a reason, nonzero exit.
- Desktop negative (native fixture with `--nocard`): FAILED with a reason, nonzero exit.
- Selftest on the phone fixture: PASS. Selftest on the desktop fixture: PASS.

**Unverified**

- Desktop opening against the native fixture: **not passing**. The title, New Game, taking the card and focus work.
  The Journal button is drawn but tesseract does not read "Journal" from it, so the run stops with a reason after 25 s.
  The harness needs a better answer for word-in-box text before this run is reported as complete.
- Scenario runs other than `opening`: not implemented.
- Recovery from stuck states, interrupted travel, background tests during gameplay, touch layouts at 16:9, 20:9, 4:3
  and notches, the real game build, and performance. None is measured.
- Video rate: the bot's loop is limited by OCR, so the video holds fewer frames per second than the screen changes
  (the run folder shows the frame count).

## Commands

All commands run from the repository root. Build output goes to `/tmp/target-bot` (`CARGO_TARGET_DIR`), with `-j2`,
and every command has a `timeout`. Runs go to `crates/bot/bot-runs/`, which is git-ignored.

| What | Command |
| --- | --- |
| Build | `scripts/bot/build.sh` |
| Format, lint, unit tests | `scripts/bot/check.sh` |
| Opening, phone, WebGPU | `scripts/bot/opening-phone.sh` |
| Opening, phone, WebGL2 | `scripts/bot/opening-phone.sh --graphics webgl2` |
| Opening, desktop (not passing yet) | `scripts/bot/opening-desktop.sh` |
| Honest-failure checks | `scripts/bot/negative.sh` |
| Harness self-tests | `scripts/bot/selftest.sh` |
| Offline grade of a run | `scripts/bot/grade.sh crates/bot/bot-runs/<run folder>` |
| Whole suite | `scripts/bot/suite.sh` |

Reproducing a run: each run folder's `run.json` holds the exact command line and seed. Re-run it with the same
arguments, for example `/tmp/target-bot/debug/bb-bot run --scenario opening --backend phone --seed 1`.

## Dependencies

Rust: `image` (PNG only), `base64`, `tungstenite` (no TLS), `serde_json`, `x11rb` (XTEST). `fontdue` is used only by
the native fixture. System programs: `chromium` at `/opt/pw-browsers/chromium`, `Xvfb`, `openbox`, `tesseract`,
`ffmpeg`, `timeout`, `kill`. `scripts/setup.sh` installs the apt packages.

## Limits

- Chromium is started with `--no-sandbox` only when the bot runs as root. Use an unprivileged user where possible.
- Memory cap: the bot sums the resident size of the process groups it started and stops the run above the cap
  (`--mem-mb`, default 3072). This is a watchdog, not a kernel limit.
- The bot's own tesseract calls run with `OMP_THREAD_LIMIT=1` and a 30 s timeout.
- `BB_OCR_KEEP=1` keeps the binarised images that tesseract reads, under `crates/bot/bot-runs/.scratch/`, for debugging.

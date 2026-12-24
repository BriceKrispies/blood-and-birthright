# External playtesting bot

To have the bot play the whole game in a window on your own screen while you watch (Linux with X11):

    scripts/setup.sh
    scripts/bot/real.sh desktop bargain --watch

It builds the bot and the game, starts a new game, and plays to the family chronicle, the credits and the title.
**It takes over your mouse and keyboard.** To stop it, click on any other window, or press Ctrl-C in the terminal.
Without `--watch` it plays on a hidden display of its own and your screen is left alone. Either way the run folder
under `crates/bot/bot-runs/` holds the video, the decision pictures and a contact sheet, `key-moments.jpg`.

`crates/bot/` is one Rust binary, `bb-bot`, that plays through rendered pixels and sends input the way a person does.
It never depends on `bb-sim` or `bb-game`, and never reads logs, saves, the DOM, JavaScript state or test hooks.
The strategies are written by hand by someone who knows the rules; at run time they see only the screen.
`crates/bot/fixtures/` holds two throwaway fixtures. They now serve only the harness self-test. They are not the game.

## Status

Three states, kept apart on purpose.

**Implemented**

- Phone backend: Chromium in a clean profile, emulating a 844x390 landscape touch phone. Input is
  `Input.dispatchTouchEvent`. Every DevTools call goes through an allowlist in `crates/bot/src/backend/cdp.rs`;
  `Runtime`, `DOM`, `Debugger` and other domains are refused in code. `--graphics webgpu` (default) or `webgl2`.
- Desktop backend: its own Xvfb display, openbox, the executable under a clean HOME. Capture is the game's window on
  that display. Input is XTEST. The run stops on focus loss. `--window WxH` sizes the game's window.
- Reading: the bot finds lines of letters itself (light or dark, inside or outside drawn boxes), drops frames, reads
  each line also without a leading icon or key, and gives tesseract one sheet of line crops at a time.
- Look, act, confirm: every step waits for words, acts, and waits for the screen to answer. A slow frame rate is
  waited out. An input is repeated only after a long stretch with no change, and at most twice.
- `opening`: title, New Game, take the letter, break the seal, confirm the letter's words, find it again in the
  Journal, back on the street.
- `defeat`: a loop that recognises each screen and does what it calls for. Vale lands read from the map (keyboard
  backends only), vote let pass, opposition matters answered, years passed, Hugh takes up the house, Piers Holt heard,
  lease renewed, chronicle and credits, back at the title.
- Clean-up: each program the bot starts (game, Xvfb, openbox, Chromium, ffmpeg) runs in its own process group under a
  watchdog that ends it when the bot exits, fails, panics or is killed, including `SIGKILL`.
- Evidence per run folder: `trace.jsonl`, `decisions/*.png`, `video.mp4`, `run.json`, `outcome.json`.
  `bb-bot grade <folder>` checks the outcome against the trace and files.
- `bargain`, the full playthrough: letter, the electors spoken with, the council sat and the vote won, the tolls
  reopened, the Warden's matters, Edric's death, Hugh taking up the house, Holt heard, the lease sealed, chronicle,
  credits, title. Keyboard and mouse. It walks some of the way on foot: it turns the view with the mouse until the
  name card shows the person, then holds W; if that fails it goes back to the menus.
- Key moments: while playing, the bot keeps a full frame, the date last read and a short caption at each turn of the
  story, and writes `key-moments.jpg` (up to 20 frames, 4 across) into the run folder, also when the run fails.
  `bb-bot sheet <run folder>` makes it again from a kept run. It needs ImageMagick (`convert`, `montage`).
- `--display :N` plays on a display that is already running, in place of a hidden one.
- Developer tools: `bb-bot explore` (drive a game by hand from a command file) and `bb-bot read <png>`.

**Tested** (run folders are under `crates/bot/bot-runs/`, which is not committed; software rendering, seed 1)

| Run | Backend | Outcome | Run folder |
| --- | --- | --- | --- |
| `bargain` (full playthrough) | desktop, 960x540, keys and mouse | SUCCESS, grade pass; vote won, 13 matters answered, Hugh, seal, chronicle, credits, title; 3 people reached on foot | `1798136326-bargain-desktop` |
| `opening` | desktop, 1280x720 | SUCCESS, grade pass; letter words read in full | `1798104804-opening-desktop` |
| `opening` | phone 844x390, touch, WebGL2 | SUCCESS, grade pass; letter words read in full | `1798107017-opening-phone` |
| `defeat` | desktop, 960x540, keys and pointer | SUCCESS, grade pass; vote lost, 5 holdings before and after, 8 matters answered, chronicle, credits, title | `1798105015-defeat-desktop` |

Each row names the game as it was on the day of that run. The `opening` and `defeat` rows are from builds before the
current screens, and have not been repeated since.

  The web build's run records no application checksum (`app-fnv1a none`): the bot sees only its address. Runs on the
  phone backend take no checksum of the served files.

- `cargo clippy -p bb-bot --all-targets -- -D warnings` clean; `cargo test -p bb-bot`: 18 passed.
- Clean-up: a desktop run and a phone run (both of the real game) were killed with `SIGKILL`; 15 s later none of the
  programs either had started was still running, including Chromium's crash handlers.

**Unverified or not done**

- `investigation` has no strategy: it reports `not_implemented` and exits nonzero. Its walk to Heron Bridge without
  fast travel is not attempted: the bot walks to people who are near, and has no steering by compass or map.
- `family` has a strategy that has never been run.
- `--watch` on a person's own desktop has not been tried there.
- Walking to a person does not always arrive: when it does not, the bot goes back to the menus and the trace says so.
- No real graphics hardware, real phone, WebGPU run of the real game, second world seed, or second desktop size for
  a whole run. No performance figure is claimed.
- From section 9's suite: save, quit, relaunch and load; journal filters; map pan and zoom; minimap navigation;
  audience and promise actions; missing vote, refused letter, failed accusation, broken promise, marriage,
  interrupted travel, saving around the inheritance, recovery after a missed interaction.
- Defeat on the phone backend has not been run.
- Recovery from being stuck is limited to repeating an unanswered input.
- The video holds fewer frames than the screen showed, because the bot captures as fast as it can read.

## Commands

Run from the repository root. Every run needs the machine largely to itself: run one game at a time.

| What | Command |
| --- | --- |
| Build the bot | `scripts/bot/build.sh` |
| Format, lint, unit tests | `scripts/bot/check.sh` |
| **Full playthrough, New Game to chronicle and title** | `scripts/bot/real.sh desktop bargain` |
| The same, watched on your own screen | `scripts/bot/real.sh desktop bargain --watch` |
| Contact sheet from a kept run | `bb-bot sheet crates/bot/bot-runs/<run folder>` |
| Opening, real desktop game | `scripts/bot/real.sh desktop opening` |
| Opening, real web build, touch | `scripts/bot/real.sh phone opening` |
| Defeat, real desktop game | `scripts/bot/real.sh desktop defeat --window 960x540` |
| Harness self-tests (fixtures) | `scripts/bot/selftest.sh` |
| Offline grade of a run | `scripts/bot/grade.sh crates/bot/bot-runs/<run folder>` |

Build output goes to `CARGO_TARGET_DIR` (default `/tmp/target-bot`, with `-game` and `-web` beside it). Each run
folder's `run.json` holds the exact command line, build identifier and seed.

## Watching a run

`--watch` needs an X11 session with `DISPLAY` set (under Wayland, XTEST reaches only XWayland windows). The game
opens on your screen and **the bot takes over your mouse and keyboard** until the run ends. To stop it, click on any
other window (the run ends when the game loses the focus) or press Ctrl-C in the terminal. Leave the machine alone
otherwise: your own input goes to the game too.

## Dependencies

Rust: `image` (PNG only), `base64`, `tungstenite` (no TLS), `serde_json`, `x11rb` (XTEST). `fontdue` is used only by
the native fixture. System programs: `chromium` at `/opt/pw-browsers/chromium`, `Xvfb`, `openbox`, `tesseract`,
`ffmpeg`, ImageMagick (contact sheet), `timeout`, `kill`, `bash`, `python3` (to serve the web build). `scripts/setup.sh` installs the apt packages.

## Limits

- Chromium is started with `--no-sandbox` only when the bot runs as root. Use an unprivileged user where possible.
- Memory cap: the bot sums the resident size of the game or browser and display processes it started and stops the run above the cap
  (`--mem-mb`, default 4096). This is a watchdog, not a kernel limit.
- The bot's own tesseract calls run with `OMP_THREAD_LIMIT=1` and a 30 s timeout.
- `BB_OCR_KEEP=1` keeps the binarised images that tesseract reads, under `crates/bot/bot-runs/.scratch/`, for debugging.

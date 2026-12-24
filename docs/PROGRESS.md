# Progress

Update this after every integrated change and before a context window ends. Statuses: `not started`,
`in progress`, `implemented` (runs, not tested), `tested` (with evidence), `unverified` (cannot be checked
here, with the reason). Record facts, never estimates of duration.

## Now

- **State:** the desktop game draws the opening with Edric, Ysabel and the letter passing between their hands, and the
  campaign can be reached on screen. The Crownmarket set is committed. The character files are not yet, because
  their next versions are still being made; without them the street is empty of people. The other places are being built to
  the format in `docs/CONTRACTS.md`; travel by menu was played to the council chamber and
  Heron Bridge in a desktop window, and to Heron Bridge by touch in emulated phone Chromium (WebGL2). Leaving through an
  exit on foot is covered by a unit test only.
- **Known failing tests:** none. `bb-game` 29 and `bb-sim` 33 pass.
- **Launch command:** desktop `cargo run -p bb-game`; phone `scripts/build-web.sh`, then serve `dist/web`.
- **Evidence:** scripted desktop key presses with screenshots, kept outside git. No playthrough of the campaign on screen yet.
- **Blockers:** the network allows no texture, sound or image library (see Environment).

## Next task

1. Finish the opening: people on the CC0 body, the rebuilt Crownmarket, and the handoff with hand contact.
2. Show the whole campaign: conversations, the council sitting, later decisions, the ending chronicle, saves.
3. Bring the interface up to the references, then play the opening by touch in the browser with the external bot.
4. Then the other four locations, audio, the four required runs and the critics.

## Environment

`scripts/setup.sh` prepares a fresh machine. Found on the cloud machine:

- Ubuntu 24.04, 4 cores, 15 GB memory, no GPU, no `/dev/kvm`, no `/dev/uinput`.
- Rust 1.97. Blender 5.3.1 as the `bpy` module from PyPI. Vulkan only through llvmpipe, a software driver, so no
  frame time measured here says anything about a real phone or desktop.
- Chromium 159 with touch emulation. WebGPU and WebGL2 both work in it through SwiftShader, also software. WebGPU
  canvases stay blank unless `--use-vulkan=swiftshader --use-angle=vulkan` accompany the WebGPU flags.
- Reachable: crates.io, PyPI, npm, Ubuntu packages, GitHub. Refused by the network policy: Poly Haven, ambientCG,
  OpenGameArt, Freesound, Wikimedia Commons, archive.org.

## Requirements

| Brief | Area | Status | Evidence or note |
| --- | --- | --- | --- |
| 2 | Visual checklist | in progress | `docs/REFERENCES.md`; no captures to compare yet |
| 3 | Opening encounter and letter handoff | in progress | handoff drawn and inspected at exact moments with `examples/stage.rs`; arm reach tested in `cast.rs`; no herald, crowd or guard yet |
| 4 | Five locations, interiors, roads, ferry | not started | |
| 4 | Toll investigation with four pieces of evidence | in progress | headless tests in `crates/sim/tests`; not on screen |
| 4 | Routes: Beran, Maud, Agnes, losing or declining | in progress | headless tests in `crates/sim/tests`; not on screen |
| 4 | Live council and vote, including absence | in progress | headless tests in `crates/sim/tests`; not on screen |
| 4 | Winter as Warden and in opposition | in progress | headless tests in `crates/sim/tests`; not on screen |
| 4 | Years between, Edric's death, play as Hugh | in progress | headless tests in `crates/sim/tests`; conversations thin; not on screen |
| 4 | Three or more endings with causes from the run | in progress | headless tests in `crates/sim/tests`; six endings; not on screen |
| 5 | Simulation, about 200 residents, economy | tested | headless tests in `crates/sim/tests`; economy balance untuned |
| 5 | Knowledge, promises, event history | tested | headless tests in `crates/sim/tests` |
| 5 | Saves, autosaves, recovery | in progress | round trip and damaged files tested; autosave files seen on desktop; browser storage not run |
| 6 | Renderer | in progress | a skinned, textured test model with shadows, sky and water was captured through llvmpipe; no game assets yet |
| 6 | Title, settings, menus, rebinding, accessibility | in progress | title, pause and settings draw; Continue, Load, Credits and rebinding do nothing yet |
| 6 | Locomotion, camera, staging | in progress | `crates/game/src/street.rs` |
| 6 | Street HUD and five interfaces | in progress | layouts for phone and desktop; ornament, map, heraldry and portraits are crude |
| 7 | Research, asset licences, Blender pipeline | in progress | `docs/ASSETS.md` |
| 7 | Principal cast, resemblance, portraits | in progress |  |
| 7 | Audio | in progress | 36 generated sounds, checked only by measurement; nobody has listened to them; not run in a browser |
| 9 | External bot and isolated session | in progress | works against its own test page only; fails to read some desktop buttons |
| 9 | Run: Investigation (touch) | not started | |
| 9 | Run: Bargain | not started | |
| 9 | Run: Family | not started | |
| 9 | Run: Defeat | not started | |
| 9 | Additional tests | not started | |
| 10 | Two or more full critique cycles | not started | |
| 11 | Packages, clean-install check, handoff | not started | |
| 12 | Mobile Chrome build (WebAssembly) | in progress | starts and draws in emulated phone Chromium on WebGPU and WebGL2; never run on a real phone |
| 12 | Touch controls and phone layouts | in progress | simultaneous move and look checked with emulated touch; interface not yet touched in the browser |
| 12 | Interruption and return | in progress | offline reopening after one load, full screen and landscape checked in emulated phone Chromium; saving on page hide not built |
| 12 | Phone performance, heat, battery | not started | needs a real phone |

## Critic findings

None yet. Keep each review in `docs/reviews/` with the fields required by section 10 of the brief, and list
unresolved findings here.

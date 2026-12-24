# Progress

Update this after every integrated change and before a context window ends. Statuses: `not started`,
`in progress`, `implemented` (runs, not tested), `tested` (with evidence), `unverified` (cannot be checked
here, with the reason). Record facts, never estimates of duration.

## Now

- **State:** the desktop game draws the opening with Edric, Ysabel and the letter passing between their hands, and the
  campaign can be reached on screen. The Crownmarket set is committed. So are Edric, Ysabel, the herald, the
  guard and four townspeople; other named people wear a townsperson's model until their own is made. The other places are being built to
  the format in `docs/CONTRACTS.md`; travel by menu was played to the council chamber and
  Heron Bridge in a desktop window, and to Heron Bridge by touch in emulated phone Chromium (WebGL2). Leaving the council
  chamber on foot into the guildhall was played in the desktop window.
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
| 3 | Opening encounter and letter handoff | in progress | drawn with herald, guards and townspeople; both hands on the letter inspected at four moments with `examples/stage.rs`; arm reach tested in `cast.rs` |
| 4 | Five locations, interiors, roads, ferry | in progress | all six scenes visited in play in a desktop window; council chamber and Heron Bridge also by touch in emulated phone Chromium; the ferry cannot be ridden |
| 4 | Toll investigation with four pieces of evidence | in progress | headless tests in `crates/sim/tests`; played through the interface by scripted test, without a window; evidence objects not yet used in the world |
| 4 | Routes: Beran, Maud, Agnes, losing or declining | in progress | headless tests in `crates/sim/tests`; played through the interface by scripted test, without a window |
| 4 | Live council and vote, including absence | in progress | headless tests in `crates/sim/tests`; staged in the chamber and played in a desktop window to the first vote, before the camera learned to follow each voter; the councillors do not sit down yet; not yet played on the phone |
| 4 | Winter as Warden and in opposition | in progress | headless tests in `crates/sim/tests`; played through the interface by scripted test, without a window; winter light and snow drawn in four places with `examples/stage.rs`, not yet seen in play |
| 4 | Years between, Edric's death, play as Hugh | in progress | headless tests in `crates/sim/tests`; played through the interface by scripted test, without a window; no model of Hugh, no changed town |
| 4 | Three or more endings with causes from the run | in progress | headless tests in `crates/sim/tests`; six endings; ending book drawn and inspected |
| 5 | Simulation, about 200 residents, economy | tested | headless tests in `crates/sim/tests`; economy balance untuned |
| 5 | Knowledge, promises, event history | tested | headless tests in `crates/sim/tests` |
| 5 | Saves, autosaves, recovery | in progress | round trip and damaged files tested; autosave files seen on desktop; browser storage not run |
| 6 | Renderer | in progress | draws the built scenes and Edric and Ysabel on desktop (llvmpipe) and in emulated phone Chromium; no speed measured on real graphics hardware |
| 6 | Title, settings, menus, rebinding, accessibility | in progress | menus, saves and credits drawn; rebinding not checked |
| 6 | Locomotion, camera, staging | in progress | `crates/game/src/street.rs` |
| 6 | Street HUD and five interfaces | in progress | inspected at phone, phone with large text and 720p; the small map shows Crownmarket everywhere |
| 7 | Research, asset licences, Blender pipeline | in progress | `docs/ASSETS.md` |
| 7 | Principal cast, resemblance, portraits | in progress | the council, Elinor, both Hughs and older Edric have their own models; portraits are rendered from them and seen in the screens of `ui_shots`; ferryman, mason, clerk, miller and Piers still borrow; collar chains and shoulders have faults |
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
| 12 | Touch controls and phone layouts | in progress | New Game, letter, Journal, Errands and Travel used by touch in emulated phone Chromium (WebGL2) |
| 12 | Interruption and return | in progress | offline reopening, full screen and landscape checked in emulated phone Chromium; saving on page hide written, not run |
| 12 | Phone performance, heat, battery | not started | needs a real phone |

## Critic findings

None yet. Keep each review in `docs/reviews/` with the fields required by section 10 of the brief, and list
unresolved findings here.

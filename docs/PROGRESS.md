# Progress

Update this after every integrated change and before a context window ends. Statuses: `not started`,
`in progress`, `implemented` (runs, not tested), `tested` (with evidence), `unverified` (cannot be checked
here, with the reason). Record facts, never estimates of duration.

## Now

- **State:** all six scenes, the whole cast, the interface and the campaign are in the game. In a desktop window the
  letter was followed to the ferryman and his book, and one succession vote was played to a defeat. On an emulated phone
  the opening, its conversation and the council chamber were played by touch. After the vote the desktop game was played to the first
  decisions of winter in opposition; the years after that only by scripted tests.
- **Known failing tests:** none at the last full run (`bb-game` 47, `bb-sim` 36).
- **Launch command:** desktop `cargo run -p bb-game`; phone `scripts/build-web.sh`, then serve `dist/web`.
- **Evidence:** scripted desktop key presses with screenshots, kept outside git. No playthrough of a whole campaign on screen yet.
- **Blockers:** the network allows no texture, sound or image library (see Environment).

## Next task

1. Answer the first critics: art director, and first player with agency and continuity.
2. Play on in a window: winter's decisions, the years between, Hugh, an ending; then the same as Warden.
3. The bot's opening on both builds, then the four required runs.
4. Distinct faces, grown Hugh, cloth and the herald's lion.
5. A second critique cycle, then packages from the final source and the clean-install check.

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
| 4 | Five locations, interiors, roads, ferry | in progress | all six scenes visited in play in a desktop window; council chamber and Heron Bridge also by touch in emulated phone Chromium; doors, mill sails and a ferry that carries the player are tested by `moving.rs` on the real scene file, not yet ridden in a window |
| 4 | Toll investigation with four pieces of evidence | in progress | headless tests in `crates/sim/tests`; played through the interface by scripted test; in a desktop window the letter was followed to the ferryman and his book obtained; the other three pieces not yet found in a window |
| 4 | Routes: Beran, Maud, Agnes, losing or declining | in progress | headless tests in `crates/sim/tests`; played through the interface by scripted test, without a window |
| 4 | Live council and vote, including absence | in progress | headless tests in `crates/sim/tests`; played by keyboard in a desktop window from the first word to a lost vote and the talk after it, with the councillors seated and the camera on each voter; not yet played on the phone |
| 4 | Winter as Warden and in opposition | in progress | headless tests in `crates/sim/tests`; as opposition reached in a desktop window after a lost vote: the talk with Ysabel, the passage to December, snow at Goldacre and the levy's three answers read but none chosen; as Warden only by scripted test |
| 4 | Years between, Edric's death, play as Hugh | in progress | headless tests in `crates/sim/tests`; played through the interface by scripted test, without a window; the later Heron Bridge and Crownmarket drawn with `examples/stage.rs`, not yet seen in play |
| 4 | Three or more endings with causes from the run | in progress | headless tests in `crates/sim/tests`; six endings; ending book drawn and inspected |
| 5 | Simulation, about 200 residents, economy | tested | headless tests in `crates/sim/tests`; economy balance untuned |
| 5 | Knowledge, promises, event history | tested | headless tests in `crates/sim/tests` |
| 5 | Saves, autosaves, recovery | in progress | round trip and damaged files tested; autosave files seen on desktop; browser storage not run |
| 6 | Renderer | in progress | draws the built scenes and Edric and Ysabel on desktop (llvmpipe) and in emulated phone Chromium; no speed measured on real graphics hardware |
| 6 | Title, settings, menus, rebinding, accessibility | in progress | menus, saves and credits drawn; rebinding not checked |
| 6 | Locomotion, camera, staging | in progress | `crates/game/src/street.rs` |
| 6 | Street HUD and five interfaces | in progress | inspected at phone, phone with large text and 720p; the small map shows Crownmarket everywhere |
| 7 | Research, asset licences, Blender pipeline | in progress | `docs/ASSETS.md` |
| 7 | Principal cast, resemblance, portraits | in progress | everyone in the story has their own model and a portrait made from it; faces of the women too alike, grown Hugh too like Edric, the herald's lion smeared |
| 7 | Audio | in progress | 36 generated sounds, checked only by measurement; nobody has listened to them; not run in a browser |
| 9 | External bot and isolated session | in progress | works against its own test page only; fails to read some desktop buttons |
| 9 | Run: Investigation (touch) | not started | |
| 9 | Run: Bargain | not started | |
| 9 | Run: Family | not started | |
| 9 | Run: Defeat | not started | |
| 9 | Additional tests | not started | |
| 10 | Two or more full critique cycles | in progress | round one received from the art director and the first player: `docs/reviews/`; fixes under way, no reassessment yet |
| 11 | Packages, clean-install check, handoff | in progress | `scripts/package.sh`; the Linux package unpacked with an empty home folder starts a new game (llvmpipe); the Windows package builds and has not been run; both must be rebuilt from the final source |
| 12 | Mobile Chrome build (WebAssembly) | in progress | starts and draws in emulated phone Chromium on WebGPU and WebGL2; never run on a real phone |
| 12 | Touch controls and phone layouts | in progress | New Game, letter, conversation, Journal, Errands, Travel and Wait used by touch in emulated phone Chromium (WebGL2) |
| 12 | Interruption and return | in progress | offline reopening, full screen and landscape checked in emulated phone Chromium; saving on page hide written, not run |
| 12 | Phone performance, heat, battery | not started | needs a real phone |

## Critic findings

Round one: `docs/reviews/round-1-art.md`; every finding in it is open until its retest is recorded. Keep each review in `docs/reviews/` with the fields required by section 10 of the brief, and list
unresolved findings here.

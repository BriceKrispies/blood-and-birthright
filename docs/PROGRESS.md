# Progress

Update this after every integrated change and before a context window ends. Statuses: `not started`,
`in progress`, `implemented` (runs, not tested), `tested` (with evidence), `unverified` (cannot be checked
here, with the reason). Record facts, never estimates of duration.

## Now

- **State:** the whole campaign is in the game and online at https://bricekrispies.github.io/blood-and-birthright/.
  A push to `main` publishes it. `main` holds builds that were tested, played in a window and opened in a browser;
  work goes on in the working branch.
- **Whole playthroughs:** the bot, seeing only the screen and using real keys and mouse, has finished two: the lost vote
  to The Long Opposition, and the won vote (4 to 3, tolls reopened) to The Holt Charter, chronicle and credits. The
  winning run was made at `7679456`; the builds after it have not been run through by the bot.
- **Played by hand in a window, latest builds:** the letter, the council page, Rolf's offers breaking off a wait, Holt's
  claim, all of the seal and one ending, and arrivals at the cathedral, Vale Keep, Oakwood village and its chapel.
- **Critics:** round two scored 4 to 6 of 10 (`docs/reviews/round-two.md`); its list has been worked through. Round
  three, five fresh critics on `38a89b0`, is under way.
- **Known failing tests:** none at the last full run on `38a89b0` (`bb-game` 77, every `bb-sim` suite).
- **Launch command:** desktop `cargo run --release -p bb-game`; web `scripts/build-web.sh release`, then serve `dist/web`.
- **Evidence:** window pictures, bot videos and saves, kept outside git.

**Unverified:** a real phone or graphics card, frame rate, the sound as heard, the step down in quality on a slow
machine, the way back after a lost graphics device, moving scenery as motion, the Windows package.

## Next task

1. Merge the findings of round three, check the serious ones, and hand them to fixers.
2. Run the bot's winning route on the newest build, and write the one command with which the owner can watch it.
3. Replay the vote on the phone, and every ending from its seal.
4. Final packages from the final source and the clean-install check.

## Environment

`scripts/setup.sh` prepares a fresh machine. Found on the cloud machine:

- Ubuntu 24.04, 4 cores, 15 GB memory, no GPU, no `/dev/kvm`, no `/dev/uinput`.
- Rust 1.97. Blender 5.3.1 as the `bpy` module from PyPI. Vulkan only through llvmpipe, a software driver, so no
  frame time measured here says anything about a real phone or desktop.
- Chromium 159 with touch emulation. WebGPU and WebGL2 both work in it through SwiftShader, also software. WebGPU
  canvases stay blank unless `--use-vulkan=swiftshader --use-angle=vulkan` accompany the WebGPU flags.
- Reachable: crates.io, PyPI, npm, Ubuntu packages, GitHub and, since the owner allowed them, Poly Haven, ambientCG and
  the sites with Crusader Kings 3 pictures. Refused: OpenGameArt, Freesound, Wikimedia Commons, archive.org.

## Requirements

| Brief | Area | Status | Evidence or note |
| --- | --- | --- | --- |
| 2 | Visual checklist | in progress | `docs/REFERENCES.md`; no captures to compare yet |
| 3 | Opening encounter and letter handoff | in progress | drawn with herald, guards and townspeople; both hands on the letter inspected at four moments with `examples/stage.rs`; arm reach tested in `cast.rs` |
| 4 | Five locations, interiors, roads, ferry | in progress | all six scenes visited in play in a desktop window; council chamber and Heron Bridge also by touch in emulated phone Chromium; doors, mill sails and a ferry that carries the player are tested by `moving.rs` on the real scene file, not yet ridden in a window |
| 4 | Toll investigation with four pieces of evidence | in progress | headless tests in `crates/sim/tests`; played through the interface by scripted test; in a desktop window the letter was followed to the ferryman and his book obtained; the other three pieces not yet found in a window |
| 4 | Routes: Beran, Maud, Agnes, losing or declining | in progress | headless tests in `crates/sim/tests`; played through the interface by scripted test, without a window |
| 4 | Live council and vote, including absence | in progress | headless tests in `crates/sim/tests`; played in a desktop window to a lost vote and to a win, 4 to 3; on the emulated phone as far as the first challenge |
| 4 | Winter as Warden and in opposition | in progress | headless tests; opposition played through in a window; as Warden the bridge settled in a window, the other two matters not yet |
| 4 | Years between, Edric's death, play as Hugh | in progress | headless tests; played in a window from 1463 to Hugh's inheritance and Holt's claim; the new death scene, witnesses and seal only drawn by a script |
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
| 9 | External bot and isolated session | in progress | plays the real game; opening passed on desktop and on an emulated phone by touch; its programs are cleaned up even when it is killed |
| 9 | Run: Investigation (touch) | not started | |
| 9 | Run: Bargain | not started | |
| 9 | Run: Family | not started | |
| 9 | Run: Defeat | in progress | one full run on the real desktop game (960x540, seed 1), passed by `bb-bot grade`; not by touch |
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

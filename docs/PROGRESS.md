# Progress

Update this after every integrated change and before a context window ends. Statuses: `not started`,
`in progress`, `implemented` (runs, not tested), `tested` (with evidence), `unverified` (cannot be checked
here, with the reason). Record facts, never estimates of duration.

## Now

- **State:** foundation. Simulation contracts, renderer, input, walking and app shell exist as code. Nothing playable yet.
- **Launch command:** desktop `cargo run -p bb-game`; phone `scripts/build-web.sh`, then serve `dist/web`.
- **Evidence:** none yet.
- **Blockers:** the network allows no texture, sound or image library (see Environment).

## Next task

1. Finish the parallel work agreed in `docs/CONTRACTS.md`: simulation core, renderer on desktop and in mobile Chrome,
   characters, opening set, interface, external bot. Merge each when its own checks pass.
2. Integrate them into the opening encounter, playable by touch and by keyboard, through its first consequence.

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
| 3 | Opening encounter and letter handoff | not started | |
| 4 | Five locations, interiors, roads, ferry | not started | |
| 4 | Toll investigation with four pieces of evidence | not started | |
| 4 | Routes: Beran, Maud, Agnes, losing or declining | not started | |
| 4 | Live council and vote, including absence | not started | |
| 4 | Winter as Warden and in opposition | not started | |
| 4 | Years between, Edric's death, play as Hugh | not started | |
| 4 | Three or more endings with causes from the run | not started | |
| 5 | Simulation, about 200 residents, economy | not started | |
| 5 | Knowledge, promises, event history | not started | |
| 5 | Saves, autosaves, recovery | in progress | round trip and damaged files tested in `crates/sim/tests`; no autosave |
| 6 | Renderer | in progress | a skinned, textured test model with shadows, sky and water was captured through llvmpipe; no game assets yet |
| 6 | Title, settings, menus, rebinding, accessibility | not started | |
| 6 | Locomotion, camera, staging | in progress | `crates/game/src/street.rs` |
| 6 | Street HUD and five interfaces | not started | |
| 7 | Research, asset licences, Blender pipeline | not started | |
| 7 | Principal cast, resemblance, portraits | not started | |
| 7 | Audio | not started | |
| 9 | External bot and isolated session | not started | |
| 9 | Run: Investigation (touch) | not started | |
| 9 | Run: Bargain | not started | |
| 9 | Run: Family | not started | |
| 9 | Run: Defeat | not started | |
| 9 | Additional tests | not started | |
| 10 | Two or more full critique cycles | not started | |
| 11 | Packages, clean-install check, handoff | not started | |
| 12 | Mobile Chrome build (WebAssembly) | in progress | starts and draws in emulated phone Chromium on WebGPU and WebGL2; never run on a real phone |
| 12 | Touch controls and phone layouts | in progress | simultaneous move and look checked with emulated touch; no interface yet |
| 12 | Interruption and return | not started | |
| 12 | Phone performance, heat, battery | not started | needs a real phone |

## Critic findings

None yet. Keep each review in `docs/reviews/` with the fields required by section 10 of the brief, and list
unresolved findings here.

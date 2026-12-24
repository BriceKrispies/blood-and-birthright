# Shared contracts

What separately built parts must agree on. Change this file and every user of it in one commit.

## Ownership

| Area | Files |
| --- | --- |
| Simulation, campaign, saves | `crates/sim/` |
| App shell, renderer, camera, movement, input | `crates/game/src/` except `ui/`, and `web/` |
| Interface | `crates/game/src/ui/`, `crates/game/examples/ui_*.rs`, `assets/ui/` |
| Characters | `tools/blender/characters/`, `art/characters/`, `assets/characters/` |
| Environment | `tools/blender/environment/`, `art/environment/`, `assets/environment/` |
| External bot | `crates/bot/`, `scripts/bot/`, `docs/BOT.md` |

Root manifests, `docs/PROGRESS.md` and everything else belong to the coordinator.

## Simulation

- `World::check` and `World::apply` are the only ways anyone acts. The interface shows `Refusal` as the reason on a
  disabled control.
- Events are append-only and carry causes and knowers. Nobody, including the Journal, uses what a person does not know.
- Identities in `ids.rs` are never renumbered. Money is whole pence, 240 to the gold.
- Saves carry a version. A new shape raises it and brings a migration.

## Assets

- Blender runs headless: `/opt/bb-blender/bin/python <script>` with `import bpy`. Scripts are repeatable, and the editable
  `.blend` is kept under `art/`. The game reads only `assets/`, as binary glTF.
- Metres. In glTF: +Y up, characters face +Z (Blender -Y), feet at the origin.
- Baked shade lives in vertex colours. Snow settles where the colour is above 0.85 and never below 0.62, so floors under a
  roof stay at 0.6 or less and open ground at 0.9 or more. Leaf materials have `leaf`, `leaves` or `canopy` in their name.
- In models built where they stand, vertex alpha is the height above the ground, 5 cm a step from 1 m below it; on window panes
  it decides whether the room is lit after dark. A `water` material carries a map of its banks (`env_high.py`).
  Red is the distance to stone, green where a pier meets the current, blue the nearness of a hull; foam lies at stone only.
- A material that names a kind of surface in `crates/game/src/render/surface.rs` gets that surface's grain and wear from the
  renderer. A new kind of wall, wood or cloth needs a line there.
- Things that move without being a part of their own say how in the first word of the material's name: `wind_` cloth hung
  by its upper edge, `swing_` a stiff thing hung up, `fly_` a flag, `afloat_` a hull on the river. Their vertex alpha is
  the distance from the fastening, not the height. `canopy`, `leaves`, `tuft`, `smoke`, `flame` and `ember` move by name.
- Every `flame` is a lamp: the renderer finds flames in the models and lets the nearest light walls, ground and people.
- PBR metallic-roughness. Embedded textures are power-of-two JPEG, or PNG when alpha is needed, at most 1024 per side
  for phones, 2048 for a hero's face or costume. No Draco or meshopt compression.
- Characters: at most 35k triangles for a hero, 23k for any other named person, 18k for a townsperson, 4k for a crowd LOD
  named `<name>_lod1`. Files: 3 MB for a hero, 2 MB for the rest. Hair and beards are layers of narrow locks and take the
  difference; the whole folder stays under 45 MB (44.0 MB measured). Townsfolk and children are fetched only when one
  of them first comes into sight, so they are no part of the opening download.
  In the townsfolk's costumes the vertex alpha says how much of the dye chosen for that person a piece takes; fur, linen
  and leather hold 0. An instance's tint is the dye, and its fourth part the colouring of hair and skin with the years.
- Children have the bodies `child_boy` and `child_girl`, 1.30 m tall, scaled by age. Those younger than `cast::ABROAD`
  stay indoors: they are named in families and the census but never stand about.
  Four weights per vertex, at most 80 bones.
- Bones: `root pelvis spine1 spine2 chest neck head jaw eye_l eye_r`, and with `_l`/`_r`: `clavicle upperarm forearm hand
  thigh shin foot toe`, and fingers `thumb1..3 index1..3 middle1..3 ring1..3 little1..3`. Cloth bones: `cloak_*`, `skirt_*`.
- Sockets are bones named `socket_*`: `socket_hand_l`, `socket_hand_r`, `socket_hip_l`.
- Expressions are shape keys: `blink`, `brow_worry`, `brow_down`, `smile`, `frown`, `lips_part`, `mouth_oh`, `mouth_wide`.
- Clips are named `idle`, `walk`, `run`, `talk`, and `ysabel_offer`, `edric_take` and so on. 30 keys a second,
  in place, looped clips have identical first and last poses.

## Levels of quality

`Quality` in `crates/game/src/render/mod.rs`. `Quality::start` picks the level: `PHONE` in a browser that has only WebGL2 or
whose window's short side is under 600 points, `BROWSER` in any other browser, `DESKTOP` in the program for computers.

| | `PHONE` | `BROWSER` | `DESKTOP` |
|---|---|---|---|
| World's resolution, of the window's | 0.7 | 0.7 | 1 |
| Shadow map, pixels a side | 1024 | 1024 | 2048 |
| Shadows reach, near and far layer, m | 9, 70 | 9, 70 | 12, 110 |
| Mirror in the river, of the world's resolution | 0.22 | 0.3 | 0.5 |
| Frames between two mirrors | 3 | 2 | 1 |
| Flames that light what is near them | 3 | 4 | 6 |

`Renderer::pace` is told how long each frame took. When frames slower than 28 a second outnumber the quick ones by 90, it
takes one step down: first the mirror goes (the river then shows the sky, not the banks), then the resolution falls by a
fifth at a time until it is at most 0.6 of the window's. It never goes up again. Stops of over 0.2 s are loading and do not count.

## The opening set

Origin at Edric's feet on the arcade floor. +X right, -Z away from the camera toward the square, bridge and hill.
North lies 25 degrees to the right of -Z. Ysabel stands near (0.85, 0, -0.55). The square is 1.2 m below the arcade.
The herald's platform is near (5.5, -1.2, -13).

The arcade runs at an angle to the opening camera, as in reference 01: its line passes behind Ysabel and comes
nearer toward the right, so the balustrade rail falls from the middle of the picture to the lower right and a pier
stands close on the right edge. The turn may be anything up to 40 degrees; pier spacing stays between 2.4 and 3.2 m.
The set's JSON is the authority for piers, collision and walkable areas. The arcade has a rear wall and a vault, so
turning round never shows open sky.

The river is a broad reach of water seen over the square. The bridge crosses the view roughly side-on, between 32 and
62 m away, and both ends meet solid banks. Water shows in front of it and through its arches. The hill with the
castle and cathedral rises behind the far bank.

## The other places

One JSON per loaded scene in `assets/environment/`, in the same format as `crownmarket.json`. A scene is loaded when the
player arrives, so each is at most 8 MB with its own models, 300k triangles as drawn, and no model file over 4 MB.

| Scene file | Spots it holds (`bb_sim::Spot`) |
| --- | --- |
| `crownmarket.json` | Arcade, Market, Guildhall, Cathedral, RiverStairs, Lanes, Mill |
| `council.json` | CouncilChamber |
| `keep.json` | Keep, Archive |
| `heron_bridge.json` | Tollhouse, FerryLanding, Crossing, Cottages |
| `goldacre.json` | GrainStores, Farms |
| `oakwood.json` | Village, TimberYard, Chapel |

Every scene has `spots`: the `Spot` name to `arrive` (`position`, `yaw_deg`) and `stand`, at least four places
(`position`, `yaw_deg`) where people wait, all on walkable ground and clear of collision. Yaw 0 faces +Z and turns
counter-clockwise seen from above. `council.json` also has `seats`: seven places at the table, and the challenger's place.
`moving` lists parts that move, each with `name`, `file`, `position` (its pivot), `rotation_y_deg` at rest, and `when`
if needed. A door is open at rest and also has `closed_rotation_y_deg`. Sails have `axis` and no closed angle. A ferry
has `end`, its far mooring. A hen has `pecks`. The static models leave these parts out. `crates/game/src/moving.rs` moves them; the deck and
rails of the ferry are the walkable area and collision boxes that lie over it. In winter Goldacre shows
`goldacre_store_full` while the simulation holds a grain reserve, else `goldacre_store_empty`.

An instance, collision box, walkable area or prop may carry `when`: `"autumn"`, `"winter"` or `"later"` (the years as Hugh).
Without it, it is there always. The shell shows only what fits the date. Snow on upward faces and bare leaves in winter are
done by the shader, so winter parts are objects: shutters, braziers, stacked wood, a covered stall.
`exits` lists the ways out on foot: `to` (a `Spot` in another scene), `position` and `radius`. Walking within the radius
leaves for that scene, where the player appears at the exit that leads back, so an exit lies at least 1 m inside walkable
ground. The ways are Crownmarket to CouncilChamber, Keep and Crossing; Keep to Farms; Farms to Village; and back.
`sky` is `"open"` or `"indoors"`. Objects the player inspects are listed in `props`: name, position and file.

## Interface

- `Ui::frame(&mut self, &UiInput, &World, Viewport) -> UiOutput` builds one frame and returns a draw list and commands.
  It never changes the world; the shell validates and applies commands.
- `UiInput` holds pointers with stable ids (touch or mouse), wheel, navigation keys, text scale and which device was
  used last. `Viewport` holds pixels, pixels per dp and safe-area insets.
- The draw list is drawn by `ui::gpu` after tone mapping, at native resolution, in a single pass.

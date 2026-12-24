# Blood & Birthright
## Claude Code production prompt

You are the lead developer and game director. Build and ship this complete, original, single-player third-person dynastic political RPG in the current repository. Write the code, create the assets, integrate them, run the game, play it through, critique the result and iterate. Start now. The game is **mobile-first and works fully on desktop**: phones held in landscape are the primary platform, and section 12 governs wherever another section assumes a mouse, a keyboard or a desktop screen. Deliver playable mobile and desktop builds with a real ending, replayable political outcomes, editable art sources and a separate end-to-end bot.

Treat this document as the production brief. The six supplied images are the visual targets. Inspect the repository, its instructions, the actual images and the available tools first. Preserve unrelated work. Make routine implementation decisions yourself. Use real subagents throughout. A plan, a renderer demo, an automated simulation, a beautiful menu or a vertical slice is an intermediate result. Keep working through the entire campaign and verification.

## 1. What the player should feel

I recognize a face in the street, remember a promise I made to that person and realize I may have to live with it for a generation.

Make the political game happen in the same places the player walks through. Let the player overhear a conversation, notice an empty toll booth, watch a councillor enter a rival's house, recognize a seal and change plans without a quest marker telling them the answer. A walk across the city must reveal information, risk an encounter or show a consequence. Cut empty travel. Make ordinary administration convenient.

The core loop is to notice a change, find out who benefits, decide whom to trust, act, then see the city and household respond. Give NPCs enough agency to surprise the player and enough consistency that the player can explain what happened. Keep dialogue sharp. Express character through behavior, facial acting, interests and what people hesitate to say. Let players interrupt, leave and come back.

Build one dense, coherent valley. Aim for 60–90 minutes for a first campaign including playable succession. Treat that as a pacing target. Reward a knowledgeable player who makes a fast, costly bargain. Never pad the run to reach a duration.

## 2. Read the six references before designing the game

Open each image at full size. The bundled images are in the references directory next to this brief. When filenames differ, identify them by content. Make a short visual checklist from the images, including measured relative screen regions, color samples, typography hierarchy, camera framing, recurring faces, materials and lighting. Save it alongside captures of the implementation and update it throughout production.

| Reference | Reproduce in the running game |
| --- | --- |
| 01 Crownmarket | Close third-person camera behind Edric on the left. Ysabel offers the letter at arm's reach. A herald, guards, banners and the crowd stage the election against the river, bridge and cathedral skyline. Preserve the playable foreground and bright distant sightlines. |
| 02 Overview | Large in-world portrait, heraldry, house motto, heir, votes, income and an urgent personal development. Each row navigates. The right panel changes when the player deals with the letter. |
| 03 Dynasty | Pan and zoom a living family tree, inspect relationships and claims, arrange a marriage, see opinions and select contextual actions. Parents Aldren and Maud have two children, Ysabel and Edric. Elinor is Edric's wife. Hugh is their son. Draw the complete parent connector and keep Elinor off the sibling line. |
| 04 Council | Seven distinct portraits around a carved heron table. Seal shapes and colors show known positions. The selected person reveals office, relationship, demand and actions. Requesting an audience creates a real meeting. |
| 05 Estates | Authored illustrated map of five holdings, roads, water and bridge aligned with the playable geography. Select each holding to see its appearance, income, people, policies, risks and travel actions. |
| 06 Journal | A bound, illuminated book with dated, filterable letters and events, readable parchment, signatures, seals, illustrations and map links. Preserve Ysabel's letter and the chronology. Entries reflect what this character actually learned. |

Where a reference contains a drawing error, follow the underlying relationship and state. Use the images for visual guidance and comparisons only. Do not ship full screenshots, cropped portraits, baked interface labels or invisible hotspots over concept art. Generate actual game views. Render character portraits from the same models the player meets, with portrait-specific posing and light. Make the map an authored illustration with dynamic, aligned overlays. Keep all text, controls, hit regions and feedback live.

## 3. Establish the world and its rules

Start on 14 October 1462 in Crownmarket. Edric Vale already heads House Vale. His father Aldren's death has left the office of Warden of Crownmarket vacant. The house is hereditary. The wardenship is elective. State that distinction naturally in the herald's announcement. The council votes at noon on 17 October. Four of seven votes elect the Warden. Lord Rolf is the rival. Define a clear final choice between the two candidates for every elector.

Use these initial conditions everywhere.

- 342 gold, 68 influence, five holdings earning a combined 86 gold per month. House Vale bears an ivory heron on deep blue. Its motto is “Still Waters, Steady Wings.”
- Lady Ysabel, 29, Edric's sister, opinion +62, supports him. Sir Hugh and Bishop Oren also support him. Lady Maud and Treasurer Beran Holt, 48, opinion +12, are undecided. Lord Rolf and Lady Agnes oppose him. Distinguish Sir Hugh from young Hugh Vale in identity, portrait, dialogue and genealogy.
- Heron Bridge tolls are suspended. The projected gross gain from restoring them is 18 gold per month. Distinguish projected revenue, money collected, diversions, operating costs and money received. Reconcile the treasury with the ledger.
- The journal records Father's Funeral on 9 October, Beran's Price on 12 October and The Succession Vote on 13 October. Ysabel's private letter enters the journal when it actually reaches Edric. Show the Overview teaser as her spoken warning or a note on the outside. Keep the contents private until opened.

Make the first interactive scene match the street reference. Give control immediately. Ysabel checks for guards and offers the sealed letter while the herald speaks. Stage hand contact, transfer of the prop and her reaction. Allow Edric to leave. If he declines, the letter remains with her and she continues her day. A later meeting or a trusted messenger can reopen that lead. The election can proceed without it.

Preserve this text in the Journal.

> Brother,
>
> I found Father's toll ledger. For every ten silver pieces collected at Heron Bridge, only six reached our treasury.
>
> Beran signed every page.
>
> The ferryman has the other book. Speak to him before the vote.
>
> Ysabel

## 4. Build the entire playable campaign

### The three days before the vote

Give each location a recognizable silhouette, distinct social setting and a consequential reason to visit. Crownmarket contains the arcade, market, guildhall, council chamber and river stairs. Vale Keep contains the family quarters and archive. Heron Bridge includes the tollhouse, crossing and ferry landing. Goldacre has grain stores, mill and tenant farms. Oakwood has a village, timber yard and chapel. Make the roads, shortcuts, interiors and ferry usable. Populate them across morning, working hours and evening. Show where important people can be found through plausible public information.

Build a concrete mystery. Of the four missing pieces, three paid for emergency bridge repairs during a flood. Aldren authorized them privately. The fourth went to a company owned by Beran's relative for work never delivered. The ferryman's duplicate book, a mason's tally at Oakwood, a sealed order in the keep and the guild register establish different parts of this account. Make these actual objects and witnesses in the world. Let players inspect, compare and present evidence. Beran's signature alone cannot prove theft. Partial accusations can hurt innocent people. Revealing the full record also implicates Edric's father in hiding the payments.

Support these routes and combinations of them through common rules.

- Bargain with Beran. A promise can secure a conditional vote. Enacting the toll changes traffic, prices and receipts. A broken promise creates a political debt.
- Earn Maud's vote without Beran by endowing a protected grain reserve at Goldacre. Negotiate with Elinor and the tenants. Tie up real household resources and change winter outcomes.
- Corroborate evidence and win Agnes through an accountable audit. Decide whether to protect the family, expose the entire account or use incomplete information privately. Give Beran a chance to respond.
- Decline to campaign, break a pledge, lose a supporter or let Rolf win. Continue to play. Do not silently grant Edric the office.

Make initial supporters vulnerable to credible counteroffers. Let a conversation, a public action or a witnessed breach change a mind. Show how news reached the person. Give each councillor an individual aim, leverage, fallback position, voice and at least one way to affect play. Give Rolf an independent campaign and visible appointments. Avoid seven copies of a favor quest. Make promises, enactments, evidence, public accusations and proven findings distinct states.

### The live council

Let Edric enter the chamber, see who has arrived, address the room, present evidence, answer a challenge and watch named votes cast. Show reactions, pauses and changes of allegiance. Resolve known commitments and competing interests from the simulation. Account for absences through previously communicated proxy rules. If Edric misses the session, the council still decides and a messenger reports the result. Record the votes and explanations that became public. Respect the result in subsequent authority, NPC behavior, heraldry and correspondence.

### Winter and inheritance

Play through the consequences. As Warden, Edric must implement a settlement. If Rolf won, Edric can organize opposition and use his estates to protect tenants. Give both branches distinct actions and costs. Let the player walk through the changed market, see the queue or deserted tollhouse, inspect receipts, speak with affected people and answer a creditor or ally. Give one personal relationship time to breathe after the political climax.

Advance through winter with an explicit player-confirmed transition showing pending promises and issues. Then use dated milestones to carry the family forward until Hugh is an adult. Simulate the intervening household, politics and finances in meaningful intervals, summarize major changes and give the player consequential intervening decisions. Avoid multiplying unchanged monthly balances across decades. Establish the passage of time through aging, architecture, changing occupations and remembered commitments.

At Edric's death hand control to adult Hugh in the playable world. Transfer inherited rights, property, records, debts and reputation. Recompute personal loyalties. Do not automatically grant his father's elected office. Let Hugh return to Heron Bridge and settle a new dispute over its charter in person. The surviving witnesses, trust, available funds, inherited documents and officeholder must materially change the solutions. Require at least one substantial playable investigation or negotiation and a binding decision as Hugh. Show the resulting bridge and town before the final family chronicle, credits and return to title. Make at least three materially different endings reachable. An ending must describe actual causes from this run.

## 5. Build a simulation the player can understand

Use stable identities and one authoritative Rust world state. All views, AI decisions, dialogue, ledgers, notifications, world props and endings read from it. Validate player and NPC actions with shared domain rules. Keep rendering, audio and persistence at the edges. Use a seeded fixed-step simulation, deterministic ordering, integer currency in small units, an explicit calendar and a history of significant events with actors, causes, witnesses and knowledge. Persist enough to reproduce pending actions, random streams and future commitments after load.

Model roughly 200 persistent residents and a smaller fully authored principal cast. Simulate offscreen people coarsely. Give people households, work, needs, relationships, beliefs, routines and limited information. Reserve expensive animation and navigation for nearby people. Preserve identity when moving between approaches. Avoid public spawning, duplicates, impossible travel, everyone knowing secrets instantly and critical NPCs permanently wedged behind doors.

Make the following observable. A merchant pays a toll, the ledger changes, a shipment is delayed, a miller complains, an interested councillor hears and revisits a promise. Make that chain inspectable in tests. Balance the economy, travel and time so the player can meaningfully intervene. Avoid random reversals without signals. Use authored, conditional dialogue and systemic reactions that work offline.

Pause the clock while reading, in management screens, in player dialogue choices and on pause. Explicit actions that consume time show the cost before confirmation. Provide waiting until a specified hour, travel to known destinations, a warning before crossing appointments and an accessible reminder of the vote. Never make a player wait in real time for a scheduled event. Provide manual saves, rotating autosaves and graceful recovery from interruption. Test continuity across travel, council and inheritance.

## 6. Engineering and player controls

- Build a native Rust Cargo workspace. Use winit for window, touch and desktop input, wgpu directly for rendering, WGSL shaders and a custom game UI drawn through wgpu with proper text shaping and font rasterization. Build the mobile browser version and desktop from the same workspace (section 12). Use focused libraries for physics, animation, glTF loading, navigation, audio playback, serialization and tooling. Keep the simulation independently testable. Pin compatible dependencies, commit the lockfile and document the tested toolchain. Do not switch engines or turn this into a browser app.
- Implement a skinned character renderer, PBR materials, sun and sky lighting, stable contact and directional shadows, atmospheric depth, water, foliage, cloth motion, antialiasing, color grading, instancing, culling and sensible LODs. Keep UI crisp after tone mapping. Profile the actual crowded arcade and council. Meet the phone targets in section 12 first, and target 60 fps at 1080p on a documented desktop GPU. Report the measured frame-time distribution and hardware. Provide scaling settings. A software-rendered check cannot establish hardware performance.
- Ship a real title screen, New Game, Continue, Load, Settings, Pause, controls/help, accessible subtitles, credits and quit. Handle resizing, alt-tab, mouse capture, DPI, clipping, scroll, keyboard focus and input rebinding. Check the phone and tablet shapes in section 12, then 1280×720, 1920×1080 and ultrawide. Use icons and words alongside color. Make the experience playable offline without a developer console.
- Touch controls are specified in section 12 and are designed first. Default desktop controls are WASD movement, mouse look, Shift to run, E to interact, Tab for management, J for journal, M for estate map, Esc to back out or pause. Use left click to select, drag to pan, wheel to zoom or scroll, arrow keys to navigate and Enter to confirm. Keep prompts synchronized with bindings. Prevent click-through and remove stuck input on focus changes. Implement readable focus, hover, pressed, disabled-with-reason and confirmation states.
- Build responsive third-person locomotion, slopes, stairs, collisions, camera obstruction handling, smooth shoulder framing, turn-in-place, foot placement and crowd avoidance. Interaction requires plausible distance, facing and a clear line of sight. Let people move while the player watches. Stage eye lines, breathing, handoffs, seated conversations, interruptions and the reactions of listeners. Remove clipping, sliding, aimless head turns and characters snapping into poses.
- Rebuild the street HUD from the reference. Include the compass, place name, date, resources, diegetically illustrated minimap, contextual interaction card, election tracker and shortcuts. The reference shows the desktop arrangement; section 12 gives the phone arrangement. Update it when the vote is over. Use the same relationships, names and costs on all screens. Every visible action must work, including marriage negotiation, audience requests, travel, map links and letter handling. Adapt navigation, portraits and available actions after inheritance.

## 7. Art production, internet research and Blender

Actually use Blender and the internet. Assign an art lead to gather free visual references for late-medieval civic architecture, bridge engineering, clothing construction, tools, heraldic embroidery, manuscript ornament and everyday posture. Research open museum collections and openly licensed repositories. For usable assets, inspect individual source pages on Poly Haven, ambientCG, Wikimedia Commons, OpenGameArt and other reputable free collections. Verify each item independently. Do not assume a site-wide license.

Maintain a reference board with links and notes separate from the distributable asset manifest. Only include material you have the rights to ship and modify. Prefer public domain, CC0, CC BY and appropriately licensed fonts. Record original URL, author, exact license, attribution, modifications and game usage. Include required license files and credits. Avoid unclear rights, ripped game art, watermarks and assets with incompatible restrictions. Download only data from trusted sources. When a suitable asset is unavailable, author it in Blender. If internet access is blocked, continue original production and report the research gap honestly.

Use Blender for modeling, sculpting, modular building kits, terrain landmarks, bespoke props, fabric trim, hero characters, hair, rigging, weights, animation cleanup, UVs, baking and LODs. Create reusable Blender Python scripts and retain editable .blend sources for the actual content. Establish units, axes, origins, pivots, skeletons, sockets, materials, export settings and clip naming. Build a repeatable Blender-to-GLB pipeline. Validate missing textures, normals, scale, skinning, transforms, animation bounds and root motion. Inspect exported models inside the game, at phone size as well as on a desktop screen. Keep the runtime independent of Blender.

Art-direct downloaded assets into a coherent whole. Match the visuals of a warm autumn afternoon, cool blue shadows, golden raking light on stone, distant cathedral and river haze, believable wool, velvet, hammered metal, carved oak, worn vellum and restrained gilding. Preserve the deep blue and ivory heron of Vale against the ochre lion of its rivals. Build Edric, Ysabel and Beran as distinctive, recognizable people first. Extend that quality to the remaining cast. Give Hugh a believable family resemblance at both ages.

Use the opening as the quality benchmark. Place a camera at the real playable encounter and compare a live capture to the supplied image at matching aspect. Check camera height and field of view, character screen coverage, hand and letter silhouette, sightline to herald, crowd grouping, flags, bridge arches, skyline, value contrast and HUD spacing. Walk ten meters, turn around and come back. The illusion must survive movement. Repeat comparisons for all five interfaces. Avoid placeholder primitives, identical crowds, generic ornate panels, flat billboard scenery and indiscriminate bloom.

Use legally reusable recorded ambience and effects for steps by surface, cloth, crowds, toll coins, water, bells, parchment, seals and location acoustics. Balance them for dialogue and quieter emotional beats. Provide independent volume controls. Keep all important cues readable without audio.

## 8. Assign real subagents and enforce integration

You own the integrated build. Spawn specialist implementation subagents with explicit file ownership, small shared interfaces and acceptance criteria. Start parallel work immediately where tasks are independent. Queue roles if concurrency is limited. Review and run their work yourself. Resolve conflicting edits centrally. Do not accept separate disconnected prototypes.

1. Simulation and persistence owns calendar, households, beliefs, election, economy, succession, save/load and deterministic tests.
2. Campaign and narrative owns schedules, dialogue, investigation, evidence, branching, failure paths and consequences for Hugh.
3. Renderer and world owns wgpu, lighting, terrain, architecture integration, crowds, collision, streaming and performance.
4. Blender environment artist owns the landscape, authored landmark kit, interiors, props, illustrations and export pipeline.
5. Character and animation artist owns likeness, costumes, rigging, locomotion, facial expression, portraits and acting.
6. Interaction and interface owns controls, camera feel, HUD, management, Journal and accessibility.
7. Playtest engineer owns the independent external bot, scenario runner, capture, replay diagnostics and regression testing.
8. Build and content QA owns packaging, asset attribution, offline launch, audio integration, migration checks and clean-install tests.

Agree early on stable identity, action validation, visible interactions, save versions, asset paths and event semantics. Keep an integrated executable runnable after each major change. Start with the opening through the first meaningful consequence. Prove one complete end-to-end path early, then fill the other routes, improve quality and repeatedly retest. Begin the bot and art work in parallel with the simulation. Never defer either to the end.

## 9. Prove that a bot can play the same game a person plays

Ship a separate Rust playtester in the workspace. Launch the actual packaged game in a clean profile on an isolated desktop. Capture the game window and supply operating-system keyboard and mouse events to that window, including held keys, relative mouse motion, clicks, drags, key releases and wheel input. Use a dedicated graphical session that cannot type into the user's unrelated applications. Stop sending input on unexpected focus loss. Release held inputs on exit and failure.

The acceptance bot may observe rendered pixels and public settings. Use visual landmark matching, icon detection, OCR and visible UI feedback. It may remember observations, build a route from recognizable landmarks and use a human-authored strategy. It must still perceive where it is and react to what is on screen. No hidden coordinates, engine state, entity lists, navigation data, internal UI tree, test-only labels, object IDs, event bus, log tailing, save inspection, scripted teleports, console commands, forced outcomes, direct game actions or time acceleration. Do not add easier rules or special affordances for the bot. Keep offline grading telemetry inaccessible to its decision loop.

Build human-scale closed-loop play. Approach a visible person, adjust the camera, wait for the correct prompt, press E, check the resulting response and recover if the person moved. Read choices before acting, confirm the selected name and reorient after travel. Use plausible reaction, reading and movement times. Handle variable frame rates, NPC schedules, occlusion, focus changes, menu transitions, wrong turns and interruptions. Use bounded retries, detect lack of progress and preserve the failure. Never count a blind timed macro as a successful autonomous run.

Implement faster deterministic simulation tests and raw input replay for development as separate tools. Label results by method. These tests cannot substitute for the rendered external playthrough. Provide single-line launch commands for the game, each bot scenario, the full suite and reproduction of a failure. Include dependencies and isolated-session setup in the repository.

### Required real-input runs

Start each from the title, select New Game through normal controls and finish as Hugh through the final chronicle, credits and return to title. Play at least two of the four with touch input on the phone layout, including Investigation, and at least one with keyboard and mouse. Never pre-seed a midgame save for these runs. Use at least two resolutions and two publicly selectable world seeds across the suite. Keep the reference opening stable. Vary incidental crowd paths and schedules. Exercise every management tab, journal filters, minimap navigation, map pan and zoom, audience and promise actions across the suite.

| Run | Evidence required |
| --- | --- |
| Investigation | Accept the letter in the arcade, read it, inspect the four tabs, walk to Heron Bridge without fast travel, find the ferryman, corroborate the ledger, secure Agnes's vote through an audit, attend the council, win and see consequences. Save through the menu midway, quit, relaunch and load. |
| Bargain | Win with Beran's conditional support. Enact tolls and observe the resulting traffic, revenue and resentment. Prove the inherited settlement differs from the audit run. |
| Family | Secure Maud through the grain reserve without giving Beran tolls. Verify the resource cost, winter outcome and Hugh's new circumstances. |
| Defeat | Allow Rolf to win without a forced outcome. Play Edric's opposition response, succession and Hugh's final decision. Verify that losing office did not remove the family lands. |

Also test missing the vote, refusing the letter, a failed accusation, a broken promise, a marriage, interrupted travel, saving around inheritance and recovery after a missed interaction. Include a run where a normally used route or meeting time changes and the bot recovers through player-visible cues.

For each run retain the build identifier, seed, settings, real-time uncut video, timestamped input and observation trace, major decision frames, ending and failures. Keep evidence outside the shipping package. Grade after the fact against both visible outcomes and a separate event audit. Verify the displayed conclusions against the treasury, votes and inheritance. Rerun after relevant changes on the final build. If display access, OS input, capture or a GPU is unavailable, fix the environment where authorized, continue independent work and explicitly mark any unperformed test as unverified. Never fabricate screenshots, playtime, agent reviews, bot success or performance.

## 10. Independent artistic, pacing and gameplay criticism

Spawn separate read-only critic subagents. Each must be independent of the implementer being reviewed. Give them the supplied images, actual running-build captures and uncut play evidence, with no sales pitch from the implementation team. For a first-impression pass, withhold the intended solution. Have each critic record what they thought would happen before seeing the result. Use timecoded frame sequences and transcripts if a critic cannot inspect video directly. Disclose evidence limits.

- **Art director.** Compare the opening and every menu side by side with the references. Judge the phone layout on phone-sized captures as its own composition. Judge framing, silhouettes, spatial depth, faces, material response, typography, ornament, negative space, visual hierarchy and consistency across shots. Point to specific regions. Identify the three things that most make the build look less authored.
- **Performance and staging critic.** Review motion at normal speed and in slow motion. Inspect weight, foot sliding, hand-to-letter contact, idle repetition, gaze, interruptions, camera cuts, crowd attention, prop continuity and the silence before a difficult vote.
- **Pacing and timing critic.** Watch an uninterrupted first route and an alternative route, including menus and walking. Chart when the player learns, chooses, anticipates, acts and sees a result. Flag dead travel, repeated information, waiting, rushed revelations, fatigue and an anticlimactic succession. Distinguish bot hesitation from game-imposed delay. Recommend specific cuts, reordered beats and places to let a reaction land.
- **Gameplay and agency critic.** Attempt to ignore the apparent quest, take an unexpected route, exploit a dominant bargain and recover from failure. Judge whether information supports a reasonable decision, whether options have different costs, whether physical presence matters and whether losing remains engaging. Identify choices whose consequences collapse together.
- **Continuity and political logic critic.** Track individual knowledge, letter possession, vote arithmetic, time, ages, personal versus hereditary power, accounts and promises across all views. Try to catch impossible knowledge, dead people acting, inconsistent heraldry and cosmetic consequences.
- **Usability and first-player critic.** Review the first minute without a walkthrough. Identify what draws the eye, whether controls and stakes are apparent, how a player finds the ferryman and whether returning from menus preserves orientation. Do this on the phone build first, then on desktop. Test small text, touch target size, thumbs covering important things, navigation, missed prompts, color cues and recovery.

Run reviews at the first playable encounter, the first full campaign, after alternate paths and on the release candidate. Use applicable critics at each stage. Require each finding to cite build, timestamp or screenshot region, observed behavior, impact, proposed correction and a concrete retest. Keep dissent where critics disagree. Resolve by comparing playable revisions. Fix the highest-impact problems, capture fresh evidence and have the critic reassess. Run at least two full critique, revision and replay cycles. Do not manufacture issues to fill a quota. Bot success establishes operability. It cannot by itself establish that a human will enjoy the game.

## 11. Completion and handoff

Keep a concise progress file with implemented features, launch instructions, current evidence, blockers and next executable task. Save state before context limits and resume from it. If subagents or tools are genuinely unavailable, report which work could not be independently verified and keep building everything else. Never reduce the game to the opening scene without explicitly reporting unfinished scope.

Before claiming completion, run formatting, linting, unit, integration, simulation, asset, save/load and rendering checks. Exercise a clean release build outside the source tree, with no network or local development assets. Verify that no critical placeholder, dead control, softlock or divergent save remains on the tested paths. Check all six reference views and the actual final endings. Fix failures at their source.

Deliver the playable mobile browser and desktop packages, complete source, Blender sources and export scripts, credited asset manifest, controls, build and run instructions, external bot, test scenarios, captured evidence, side-by-side comparisons, critic reports and a short account of changes made because of the reviews. Give exact locations and single-line commands. Distinguish verified results, remaining defects and untested claims. Start implementation now.

## 12. Mobile first, complete on desktop

Design every screen, control and scene for a phone in landscape, held in two hands, and then extend it to desktop. Do not design for desktop and shrink the result. Desktop is a full platform with its own controls and layout, and never a phone interface stretched over a monitor. Both run the same campaign, simulation, content and save format.

### Platforms

- **Chrome on a phone** is the primary shipping build: the same Rust workspace compiled to WebAssembly, drawing through wgpu on WebGPU, with WebGL2 where WebGPU is missing. It is served as static files, can be added to the home screen and plays offline after the first load. Document the minimum browser version and the graphics features it needs. (Owner's change; it replaces the native Android package wherever this brief mentions one.)
- **Other mobile browsers**, including Safari on iOS, are welcome where they work and unverified until tried on a device.
- **Desktop** ships for Windows and Linux with every control listed in section 6.
- The engine stays Rust and wgpu on every platform, with the interface drawn by the game and not by HTML. The instruction in section 6 not to make a browser app now means only that.

### Touch controls

- The left thumb moves: a stick appears where the thumb lands in the left half of the screen, and pushing it to its edge runs. The right thumb looks, by dragging anywhere on the right half that is not a control. Both work at the same time, along with a tap on an action.
- The interaction card is itself the button. Tap “Take the letter”; never show a key name on a touch screen. Tapping the visible person selects them when more than one interaction is in reach.
- Management and Journal are buttons at the lower right, where the reference shows their shortcuts. Tap the minimap to open the estate map. A visible pause control and the browser's back gesture do what Esc does.
- In screens, tap selects, drag pans or scrolls with momentum, and pinch zooms around the fingers. A drag never triggers the control it started on. Provide on-screen zoom buttons too.
- There is no hover on a phone. Everything desktop shows on hover must be reachable by a tap, including the reason an action is disabled.
- Offer left-handed layout, look sensitivity, stick size, control opacity, text size and an option to turn vibration off. Camera assistance may keep a conversation partner in frame, but the player's thumb always overrides it.
- Switch prompts at once when the player changes between touch and keyboard or mouse, without losing held input or triggering an action.

### Phone layout

- The references are 16:9 desktop compositions. At phone size their body text and buttons become too small to read or press, so scaling them down fails this brief. Keep their materials, hierarchy, faces, heraldry and ornament, and reflow the content.
- Make every touch target at least 48 dp on its shorter side, with space between neighbours. Keep body text at least 16 sp at the default setting and support larger sizes without clipping.
- Lay out for phones from 16:9 to 21:9 and for 4:3 tablets. Keep controls and text clear of notches, rounded corners and system gesture edges. Let the world and the ornament run to the screen edge.
- On the street, move the minimap to the upper left beneath the portrait and resources, because the left thumb covers its place in the reference. Collapse the election tracker to its seven shields and expand it on tap. Keep faces, the letter and the interaction card out of the areas the thumbs cover.
- In management, let the selected person or holding open as a panel over the tree, table or map when both do not fit. Keep the primary actions in reach of the right thumb. In the Journal, show the entry list and the page as separate leaves that turn when the screen is too narrow for a readable spread.
- Lock to landscape where the browser allows it, and ask for the phone to be turned where it does not. Offer full screen. Support both landscape directions.

### Playing on a phone

- Phone play is interrupted. Save when the app goes to the background, and return to the same moment, paused, even if the system closed the app. Handle calls, lock screen, rotation, loss of the graphics surface and loss of audio focus without losing progress or leaving a stick held.
- On return after a long break, show a short reminder of the date, the next appointment and open promises, drawn only from what the character knows.
- Never require typing. Name saves automatically and allow renaming where a keyboard is available.
- Keep all cues readable with the sound off. Use light vibration only to support a visible event, such as a seal breaking.

### Performance and size

- Target 60 fps on a documented current mid-range phone, with a 30 fps battery setting, in the crowded arcade and the council. Measure frame-time distribution, memory, battery drain and performance after sustained play, when a phone slows down from heat.
- Treat phones as the content budget: tile-friendly render passes, limited overdraw in foliage and cloth, compressed textures in a format phones support, aggressive LODs, fewer simultaneous animated people with the same persistent population. Raise detail for desktop from the same sources.
- Use dynamic resolution for the world only. Draw UI and text at native resolution.
- Keep the opening recognizable at the phone quality setting. Lighting, faces, the handoff and the skyline are what the setting must protect. Report download and installed size.

### Proof

- Give the external bot a touch mode that sends real touch events, including simultaneous stick, look and tap, to a device, an emulator or a touch screen in the isolated session. All rules in section 9 apply: it sees pixels and nothing else. Label which of those three was used.
- Run touch checks at 16:9, 20:9 and 4:3, with a simulated notch, and test backgrounding in the arcade, in dialogue, during the vote and around inheritance.
- Capture the opening and all five interfaces in the phone layout, view them at real phone size, and have the art and usability critics judge them separately from the desktop comparisons.
- An emulator or software renderer can establish that controls and layout work. It cannot establish phone performance, heat, battery or how the controls feel in the hand. Mark those unverified until measured on hardware.

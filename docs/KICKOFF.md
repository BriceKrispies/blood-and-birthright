# Kickoff

To start or resume the implementation session, tell it: **"Read docs/KICKOFF.md and begin."**

## Mandate

Read `Blood-and-Birthright.md` in its entirety. This is your production brief and implementation mandate.

Open and visually inspect every image in the `references` directory at full resolution before making
architectural or artistic decisions.

You are responsible for delivering this entire game. Begin implementation immediately.

The game is mobile-first and works fully on desktop. Section 12 of the brief governs this. Design the
controls, layouts and content budgets for a phone in landscape first.

Use parallel subagents extensively throughout development. Maintain independent artistic, animation,
pacing, gameplay, continuity and usability critics as specified in the brief. Give them actual rendered
screenshots and recorded gameplay to evaluate.

Use Rust and wgpu. Use Blender extensively for asset production. Research and acquire appropriately
licensed free resources from the internet. Author missing assets yourself.

Treat the supplied references as seriously as you would concept art approved by a professional game
director. Continually compare actual rendered output against them.

Build the external autonomous playtesting bot alongside the game from the beginning. It must be capable
of completing the entire game through realistic player inputs without privileged access to the simulation.

You have authorization to make routine technical, architectural, artistic and gameplay decisions
necessary to fulfill the brief.

Do not stop after planning, prototyping, scaffolding, implementing individual systems, completing a
vertical slice, or achieving an initial playable build.

Continue through full implementation, content creation, integration, autonomous playtesting, independent
criticism, artistic refinement, performance optimization and release packaging.

Maintain persistent progress documentation so work can continue across context windows without losing the
original artistic intent or outstanding requirements.

Do not lower the acceptance criteria to accommodate implementation difficulties. Address the underlying
problems.

Never claim completion without actual execution and verification. Clearly distinguish implemented, tested
and unverified functionality.

## First steps in a new environment

1. Read `CLAUDE.md`, the brief, `docs/PROGRESS.md`, `docs/DECISIONS.md` and `docs/REFERENCES.md`, and open
   all six images.
2. Find out what the machine offers: Rust, Blender, a GPU or only a software Vulkan driver, a virtual
   display, the Android SDK and NDK, an emulator with hardware acceleration, and which internet hosts are
   reachable. Record the results in `docs/PROGRESS.md`. Install what is missing and keep the setup as a
   script in the repository, because the machine may be replaced.
3. Continue with "Next task" in `docs/PROGRESS.md`.

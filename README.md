# Blood & Birthright

A third-person dynastic political RPG set in one dense river valley in October 1462. Edric Vale's
father is dead, the wardenship of Crownmarket is vacant, and seven councillors vote at noon in three
days. Win or lose, the family lives with what was promised, and the player inherits it as Edric's son.

Mobile-first, and complete on desktop. Rust, wgpu and Blender.

**[Play it in the browser](https://bricekrispies.github.io/blood-and-birthright/).** On a phone, use Chrome and hold it
sideways. It runs on WebGPU, and on WebGL2 where WebGPU is missing.

![Edric arriving at Vale Keep](docs/pictures/vale-keep.jpg)

*A picture of the game running in its desktop window.*

## Status

The whole campaign can be played, from the letter in October 1462 to the seal set by Edric's son in 1476. Active
development has stopped. It has not been measured on a real phone. [docs/KNOWN_PROBLEMS.md](docs/KNOWN_PROBLEMS.md)
lists what is wrong or unchecked.

To run it on a desktop: `cargo run --release -p bb-game`. To build the web version: `scripts/build-web.sh release`.

## Documents

| Document | Contents |
| --- | --- |
| [Blood-and-Birthright.md](Blood-and-Birthright.md) | The production brief. Everything else follows it. |
| [docs/KICKOFF.md](docs/KICKOFF.md) | The mandate for the implementation session |
| [docs/KNOWN_PROBLEMS.md](docs/KNOWN_PROBLEMS.md) | What is wrong or was never checked |
| [docs/PROGRESS.md](docs/PROGRESS.md) | What is implemented, tested and unverified; blockers; next task |
| [docs/REFERENCES.md](docs/REFERENCES.md) | Visual checklist taken from the six references |
| [docs/DECISIONS.md](docs/DECISIONS.md) | Decisions made and the reasons |
| [docs/REFERENCE_BOARD.md](docs/REFERENCE_BOARD.md) | Research links that are not shipped |
| [docs/ASSETS.md](docs/ASSETS.md) | Licences and credits for everything that is shipped |
| [CLAUDE.md](CLAUDE.md) | Working rules for coding agents |

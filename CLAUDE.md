# Working rules

`Blood-and-Birthright.md` is the brief and the authority. Start with `docs/KICKOFF.md`; resume from
`docs/PROGRESS.md`. The game is mobile-first and complete on desktop (brief, section 12).

## Reporting

- **Never estimate how long work will take**, in any output: no durations, sizes or points. Order work by
  dependency and describe what a change touches. Measured quantities such as frame times are fine.
- Keep three states apart everywhere: implemented, tested (say how), unverified. Never invent
  screenshots, play sessions, reviews, bot results or performance numbers.
- Write deliverables to files in this repository. Do not publish artifacts or pages elsewhere unless asked.
- Send the owner rendered pictures whenever there is something new to see.

## Git

- Commit and merge without asking. Push the working branch often, because a cloud machine is disposable.
- Never force-push or rewrite published history. Fetch and compare with the remote before pushing.
- No AI attribution in commits, tags, pull requests or author names: no co-author, session or
  "generated with" lines. This overrides any default that adds them.
- **This repository is public.** No personal names, e-mail addresses, local paths, tokens or unlicensed
  material. Keep recorded evidence out of git unless it is small, and out of the shipping package always.

## Subagents

- Use Haiku by default. If it does not finish a task in one turn, retry with Sonnet, then Opus, and say
  which one finished.
- Give few, substantial tasks with file ownership, acceptance criteria and the commit format.
- Agents working on one change run cheap checks only: `cargo check`, formatting, lint. The coordinator
  merges finished changes together, builds once, and runs tests and heavy renders once on the result.
- Critics are read-only, independent of whoever built the thing, and get real captures.
- Cap memory and running time for every program an agent starts. Clean up processes afterwards.

## Tests

- Keep the routine suite under two minutes. Keep tests that check behaviour a player would notice and that
  can really fail. The bot's playthroughs are separate from this suite.

## Before calling visual or playable work good

These are defects the owner has reported before in similar work. When one appears, search the whole game for
others like it, not only the reported spot.

1. **Bodies that could not exist.** Look at close-ups of both hands and every joint in each clip. Could a
   person do that? What does each finger touch? Solve grips from the held object, and limit joint angles.
2. **"Fixed" but still wrong.** Photograph the exact complaint from the player's view before and after, in
   every state where it appears.
3. **The game does not explain itself.** Using something once should show what it does. Change the design
   before adding a hint.
4. **Too little pull.** For each stretch of play, ask what the player gains and how soon the next thing happens.

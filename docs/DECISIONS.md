# Decisions

Newest last. Each entry gives the decision, the reason, and who made it.

## Owner

- **Mobile-first, works on desktop** (2026-12-23). Added to the brief as section 12.
- **Public repository** (2026-12-23).
- **The phone version runs in mobile Chrome** (2026-12-24). The owner allowed a browser build in place of a native
  Android package if it is easier. It is: no Android SDK, nothing to install, and touch can be tested in Chromium.
  It is the same Rust and wgpu code compiled to WebAssembly. The rest of the brief stands.

## Made while setting up; the owner may overrule

- ~~Native apps, no web build.~~ Replaced by the owner's decision above. Desktop stays native.
- **Landscape only.** The references, the shoulder camera and the two-panel screens are wide compositions.
- **The phone minimap moves to the upper left.** In the reference it sits where the left thumb moves.
- **Phone screens reflow.** The reference is 941 pixels high. Shown on a phone about 390 points high, its
  buttons (about 63 pixels) come out near 26 points and its body text near 11, too small for touch and reading.
- **Default phone numbers.** 48 dp targets, 16 sp body text, 60 fps with a 30 fps battery setting.
- **`docs/PROGRESS.md` is the status record**, because a cloud session has only this repository.

- **Characters start from the CC0 MakeHuman body.** A first attempt to model people from nothing in scripts gave
  mannequins. The base brings real anatomy, hands, expressions and skin weights; clothes, hair and likeness are ours.

## Made while building; the owner may overrule

- **Published on GitHub Pages** from `main`, at the owner's word. Finished, checked work goes there without asking again.
- **If no majority is reached, Rolf holds the chain in trust**, so that there is always a Warden to name.
- **Who can be bought is shown.** A supporter whom nothing binds carries a coin mark, tells Edric of Rolf's offer, and a
  wait ends when such word comes. A lost vote must be a choice, not a surprise.
- **A seal is said before it is set.** The table answers each of the five; setting one is a second step.
- **People can be spoken to within twelve metres in one place**, whichever named spot they stand at.
- **Children under five are not met in the street**; they stay in the family tree and the count of residents.
- **Phones start at a lighter picture**, and give up reflections and then resolution if frames come slowly.

## Open

- **Licence.** None is chosen, so default copyright applies to the code and art.
- **Reference phone** for performance measurements.

## Packages

`scripts/package.sh` builds a Linux archive, a Windows archive and a static web folder. Each carries how to play, the
asset credits and the notices of every linked library, which `scripts/notices.py` collects from the locked dependencies.

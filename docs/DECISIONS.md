# Decisions

Newest last. Each entry gives the decision, the reason, and who made it.

## Owner

- **Mobile-first, works on desktop** (2026-12-23). Added to the brief as section 12.
- **Public repository** (2026-12-23).

## Made while setting up; the owner may overrule

- **Native apps, no web build.** The brief says not to turn the game into a browser app, and mobile-first
  does not require one. Android is the primary package, desktop ships alongside, iOS stays buildable.
- **Landscape only.** The references, the shoulder camera and the two-panel screens are wide compositions.
- **The phone minimap moves to the upper left.** In the reference it sits where the left thumb moves.
- **Phone screens reflow.** The reference is 941 pixels high. Shown on a phone about 390 points high, its
  buttons (about 63 pixels) come out near 26 points and its body text near 11, too small for touch and reading.
- **Default phone numbers.** 48 dp targets, 16 sp body text, 60 fps with a 30 fps battery setting.
- **`docs/PROGRESS.md` is the status record**, because a cloud session has only this repository.

## Open

- **Licence.** None is chosen, so default copyright applies to the code and art.
- **Reference phone** for performance measurements.

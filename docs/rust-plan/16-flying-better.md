# 16. Flying better: the jumper's speeds, feel, outside camera, displays, and what lies on the land

Part of [RUST_PLAN](../RUST_PLAN.md). **Agreed by the owner on 2026-12-23, the whole of it, the outside camera first: given to "UI - Jumper HUD", which begins it once the HUD's own plan ([12](12-the-jumpers-hud.md)) is done. Its displays (phase 4) are being built first, 2026-12-23: "Build them in the game, and respect closely the mockups"; the rest is not begun.** The owner: "Let's brainstorm a plan to improve the feeling and speeds of the jumper's flights, its UX and how we
can bring it on par with modern space games (like Elite and its menus's fluidity, layout etc, and how supercruise speeds scales up or down smoothly etc ...), ideas, how could we improve its
current HUD, should information be directly overlayed on land for example?"; then: "Oh and add "better external camera" to your reserarch too, it really needs improvements".

| Part | What it holds |
|---|---|
| [01-what-was-found.md](16-flying-better/01-what-was-found.md) | How it flies today, worked out from its code; Canonn's paper on Elite's supercruise; Elite's approach, glide and panels; NASA's tests of marks laid on the world; cameras; what could not be read |
| [02-the-ideas.md](16-flying-better/02-the-ideas.md) | Each idea, by subject: the outside camera, the feel, the speeds, the displays, the land; what is advised against |
| [03-the-outside-camera.md](16-flying-better/03-the-outside-camera.md) | Phase 1 step by step: what there is to build on, five steps, what must hold |
| [04-the-feel-of-speed.md](16-flying-better/04-the-feel-of-speed.md) | Phase 2 step by step: one set of numbers for speed; the view, the seat, the air, the sound, space |
| [05-speed-read-and-the-arrival.md](16-flying-better/05-speed-read-and-the-arrival.md) | Phase 3 step by step: a true time left, the quicker way in, one bar, the jumper that brings itself in |
| [06-the-displays.md](16-flying-better/06-the-displays.md) | Phase 4 step by step: quick displays, a place each, one list, keys alone, the ring; how they are organised, drawn three times ([mockup](16-flying-better/displays/mockup.html)); its third round agreed and being built, 2026-12-23 |
| [07-on-the-land.md](16-flying-better/07-on-the-land.md) | Phase 5 step by step: where to set down, the way, seeing in the dark, names, the sweep |

## In short

- **The speeds themselves are already Elite's** at an astronomical unit from the sun. What is missing is that nothing is felt or read of them: a trip is some two minutes, most of it watching figures fall.
- **On the land: yes, for what belongs to a place** (where to set down, the way to the gate, a river's name). What belongs to the jumper (speed, height, mode) stays on the glass's edge.
- **The outside camera** is the weakest part: always 22 m behind whatever the speed, through trees, with no speed nor height shown.

## The phases

One at a time, each tried in the open game by orders, then the owner's eyes. Hours are guesses.

| | Phase | Ends when | Time |
|---|---|---|---|
| 1 | **The outside camera** ([its five steps](16-flying-better/03-the-outside-camera.md#the-steps)) | hovering by the gate, crossing a forest low and leaving for space, the jumper is always seen whole, never through a tree, and the speed is seen | 6 to 7 h |
| 2 | **The feel of speed** ([its five steps](16-flying-better/04-the-feel-of-speed.md#the-steps)) | with the figures hidden, 100 m/s, 1 km/s and a cruise are told apart from the seat; nothing moves at 0 % of the comfort slider | 4 to 6 h |
| 3 | **Speed that is read, and the arrival** ([its six steps](16-flying-better/05-speed-read-and-the-arrival.md#the-steps)) | from one planet to another and down to a gate with no figure to work out | 5 to 6 h |
| 4 | **Displays as quick as Elite's** ([its eight steps](16-flying-better/06-the-displays.md#the-steps)); **in hand** since 2026-12-23, first of the five as the owner asked: all eight built, flown and mended three times, the owner's word on them waited for | a target picked in under two seconds, with the keys alone or the mouse alone | 15 to 18 h |
| 5 | **On the land** ([its five steps](16-flying-better/07-on-the-land.md#the-steps)) | at night, from 20 km, down onto a spot chosen by the marks on the ground | 6 to 8 h |

Before them, the nine faults of the HUD found on 2026-12-23 ([12, part 7](12-the-jumpers-hud/07-the-polish.md)), the owner to say which: they are the HUD plan's own.
The steps of phases 2 to 5 were written on 2026-12-23 (the owner: "Write the steps for the other four phases"), read against the code of that day: look them over again as each begins, the HUD's nine mends having moved some of it. Phase 3 changes the flight's rules (`sim`), today the same as the web game's to the last figure: its comparisons with today's
(`today/`) are let go where it does, knowingly.

## For the owner to say

1. Which phase first. **Settled, 2026-12-23: "The outside camera".**
2. Whether the rest is to be built. **Settled, the same day: "Have [UI - Jumper HUD] work on that whole plan when it's done with its current one".** In the table's order. The figures in part 2 are first guesses, for the owner's eyes at each phase's end.

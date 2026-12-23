# 16. Flying better: the jumper's speeds, feel, outside camera, displays, and what lies on the land

Part of [RUST_PLAN](../RUST_PLAN.md). **Agreed by the owner on 2026-12-23, the whole of it, the outside camera first: given to "UI - Jumper HUD", which begins it once the HUD's own plan ([12](12-the-jumpers-hud.md)) is done. Nothing is built.** The owner: "Let's brainstorm a plan to improve the feeling and speeds of the jumper's flights, its UX and how we
can bring it on par with modern space games (like Elite and its menus's fluidity, layout etc, and how supercruise speeds scales up or down smoothly etc ...), ideas, how could we improve its
current HUD, should information be directly overlayed on land for example?"; then: "Oh and add "better external camera" to your reserarch too, it really needs improvements".

| Part | What it holds |
|---|---|
| [01-what-was-found.md](16-flying-better/01-what-was-found.md) | How it flies today, worked out from its code; Canonn's paper on Elite's supercruise; Elite's approach, glide and panels; NASA's tests of marks laid on the world; cameras; what could not be read |
| [02-the-ideas.md](16-flying-better/02-the-ideas.md) | Each idea, by subject: the outside camera, the feel, the speeds, the displays, the land; what is advised against |
| [03-the-outside-camera.md](16-flying-better/03-the-outside-camera.md) | Phase 1 step by step: what there is to build on, five steps, what must hold |

## In short

- **The speeds themselves are already Elite's** at an astronomical unit from the sun. What is missing is that nothing is felt or read of them: a trip is some two minutes, most of it watching figures fall.
- **On the land: yes, for what belongs to a place** (where to set down, the way to the gate, a river's name). What belongs to the jumper (speed, height, mode) stays on the glass's edge.
- **The outside camera** is the weakest part: always 22 m behind whatever the speed, through trees, with no speed nor height shown.

## The phases

One at a time, each tried in the open game by orders, then the owner's eyes. Hours are guesses.

| | Phase | Ends when | Time |
|---|---|---|---|
| 1 | **The outside camera** ([its five steps](16-flying-better/03-the-outside-camera.md#the-steps)) | hovering by the gate, crossing a forest low and leaving for space, the jumper is always seen whole, never through a tree, and the speed is seen | 6 to 7 h |
| 2 | **The feel of speed** ([ideas](16-flying-better/02-the-ideas.md#the-feel-of-speed)) | with the figures hidden, 100 m/s, 1 km/s and a cruise are told apart from the seat; nothing moves at 0 % of the comfort slider | 4 to 6 h |
| 3 | **Speed that is read, and the arrival** ([ideas](16-flying-better/02-the-ideas.md#speeds-and-the-arrival)) | from one planet to another and down to a gate with no figure to work out | 4 to 6 h |
| 4 | **Displays as quick as Elite's** ([ideas](16-flying-better/02-the-ideas.md#the-displays)) | a target picked in under two seconds, with the keys alone or the mouse alone | 5 to 8 h |
| 5 | **On the land** ([ideas](16-flying-better/02-the-ideas.md#on-the-land)) | at night, from 20 km, down onto a spot chosen by the marks on the ground | 5 to 8 h |

Before them, the nine faults of the HUD found on 2026-12-23 ([12, part 7](12-the-jumpers-hud/07-the-polish.md)), the owner to say which: they are the HUD plan's own.
Phases 2 to 5 have their steps written, as the camera's are, before each begins. Phase 3 changes the flight's rules (`sim`), today the same as the web game's to the last figure: its comparisons with today's
(`today/`) are let go where it does, knowingly.

## For the owner to say

1. Which phase first. **Settled, 2026-12-23: "The outside camera".**
2. Whether the rest is to be built. **Settled, the same day: "Have [UI - Jumper HUD] work on that whole plan when it's done with its current one".** In the table's order. The figures in part 2 are first guesses, for the owner's eyes at each phase's end.

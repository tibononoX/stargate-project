# 16, part 4: the feel of speed, step by step

Part of [16. Flying better](../16-flying-better.md), its phase 2, **the first since 2026-12-24** (the owner: "starting with speed, then camera"). **Done**, all five steps, flown four times and mended, that day; its figures are the owner's to judge from the seat. How it is built: [the feel of speed](../../../rust/docs/systems/the-feel-of-speed.md). The ideas: [part 2](02-the-ideas.md#the-feel-of-speed). Every figure is a first guess, tuned in the open game.

## What there is to build on

- **The seat's lean**: `COCKPIT` (`rust/sim/src/views.rs`: 1.2° and 3 cm at most), eased each beat in `rust/desk/src/piloting.rs`, by the comfort slider (`motion`).
- **The view's width by speed**: made here (`sim`), for the seat; [the outside camera](03-the-outside-camera.md) takes the same rule later with a larger number. **To mend first**: the HUD's letters are made anew whenever the width changes
  (`rust/desk/src/hud.rs`, `made_for`), so at every frame of a widening. They are to be made for the player's own width, and laid a little larger or smaller.
- **The air**: `rust/sim/src/air.rs` tells its density, its pressure and the speed of sound with height. How hard it presses is half its density times the speed squared.
- **The engine's sound**: made by code (`rust/sound/src/foley.rs`, `Engine`: a hum, a whine, a rush), driven by two numbers, the throttle and the speed. A sound is a row in a table ([the sound](../10-sound.md)).
- **The windshield's own passes**: `shipGlass`, `shipGlow` ([the jumper](../../../rust/docs/systems/the-jumper.md)); the glass's edge is one line laid by `rust/desk/src/hud_edge.rs` (`rail_line`, with a fade told along it).

## The steps

| | Step | What it does | Ends when | Time |
|---|---|---|---|---|
| 1 | **One set of numbers for speed**. **Done** | A pure rule in `sim`: from its speed, the air and what is asked of it, three numbers from 0 to 1: how fast it feels (by the logarithm of its speed, so that 100 m/s, 1 km/s and a cruise each count), how hard it is pushed, how hard the air presses. All the rest reads these, the outside camera too | its test: the three speeds a clear step apart; all of them nothing at rest | 30 min |
| 2 | **The view and the seat**. **Done** | The view widens by up to 5° as one is pushed and eases back as one slows. The seat gives up to 3° and 8 cm. The change of the HUD's letters above | pushed from 100 m/s to full, one feels thrown back; the HUD's figures stay as sharp and where they were | 1 h |
| 3 | **The air**. **Done** | A tremble by how hard the air presses: two or three slow waves of different lengths laid together, 0.15° and 4 mm at most, never a random shake; none in space. **No glow, no hot air over the glass** (the owner, 2026-12-24, with a page that says a jumper has no noticeable heat of re-entry: it comes down under control, its dampers and engines sparing it the air's friction). Both were built and flown, and are out | a fast dive into the air is felt begin, peak and end; at 0 % comfort nothing trembles | 1 to 2 h |
| 4 | **What is heard**. **Done**, by its levels, measured; not heard by an ear yet | The engine's strain by how hard it is pushed, no longer by its speed; the air's rush by how hard the air presses, so silence comes by itself as one leaves it (since 2026-12-25 from outside alone, a trace in the cabin: the owner); a low note as the mode changes | eyes shut, one tells pushing from coasting, and air from space | 1 h |
| 5 | **Space moves, and the change of mode**. **Done** | A few hundred faint grains drawn as short streaks in a box round the jumper that comes along with it, as long as its speed makes them, only while cruising. As the mode changes, a light runs along the glass's edge in 0.4 s and the seat gives one soft push | with the figures hidden, a cruise at 1 c and at 50 c are told apart | 1 h |
| 6 | **A smooth seat** (the owner, 2026-12-24, having flown it: "Internal camera motion is harsh and bugged I think, not smooth enough and reacts too easily"). **Done**, theirs to judge | Found: the view turned with the jumper at once and was pulled back after; any small turn at speed threw one's head 3 cm aside; near straight up or down a frame drawn between two beats could look aside. Now the view turns after the jumper by the outside camera's spring, 0.25 s behind; the head moves a centimetre at the most; the tremble half as far and twice as slow; the widening slower | a small turn comes through some two thirds as abrupt, none more than the jumper's own; no frame aside in a loop | 1 h |
| 7 | **A still view in space** (the owner, 2026-12-24: "When in space mode the interior camera shouldn't move anymore, or just subtly following the INPUT not the Gs, just to give feedback"). **Done** 2026-12-24, its feel the owner's to judge | In space mode neither its turning nor its pushes move the view from the seat, nor widen it; it leans by 1° at the most the way one steers, one's head goes 8 mm at the most the way one pushes; coming into space it settles in a second. Down in the air all is as before | hard turns and a full push in space: the view goes with the jumper. Flown: 0.2° at 12° a second, where in the air it is 2.7° | 1 h |

In all some 5 to 7 h.

## What must hold

- **Comfort first**: at 0 % no lean, no widening, no tremble, no push; the light along the edge, the grains and the sounds stay.
- **Never a strong blur** (it makes one feel slower), **never a tunnel of stars** (that is the gate's), nothing in the middle of the view.
- **The outside keeps still**: the tremble is the seat's alone.
- **A jumper never glows with the heat of the air**, from its seats or from outside (the owner, 2026-12-24).
- **The grains**: left out of view, none drawn; one list made once; none in the air or while hovering. Not stars: they are near, and fade out before the glass's edge.
- **The seat's rule is the web game's** to the last figure today (`its_views_follow_as_today`): the new most is a number of its own beside `COCKPIT`, which the test keeps.
- **Its cost**: under 0.2 ms on the card in all, no memory asked a frame (`desk --test memory`).
- **Its sounds go through the place** as the rest does: heard in the cabin by the hull, from outside by the air.

## How it is tried

One open copy, orders: hover; full push to 1 km/s low over the land; up into space; a cruise; back down into the air fast. Once at 100 % and once at 0 % comfort. What is felt is the owner's to judge: they fly it with the figures
hidden, which needs a way to hide the HUD if none is there.

## Added: its engine's start and stop

Agreed with the session Game - Sound on 2026-12-24 (the owner: "For sound coordinate with Game - Sound"): made here, in the engine's part of `rust/sound`.
Its hum winds up as the engine starts and down as it stops, the loop kept till it has; how far up it is, is told to it (a third figure beside its strain and the air's press), so that going aboard or out does not start it again.
The air over its hull is heard with the engine off too, falling. **Done** 2026-12-24, not judged by an ear yet. For the sound plan the owner chose that nothing newly made goes in the game before they have heard it; for the jumper's sounds, asked on
2026-12-24: "Put them in". To listen to with them: after two minutes of loud flight the ear has got used to it, and the land is quieter for a while as one steps out.

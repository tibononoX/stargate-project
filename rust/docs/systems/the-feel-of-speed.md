# The feel of speed

## Job

What tells the jumper's pilot how fast it goes, besides its figures: three numbers of its speed, and all that is moved, lit or heard by them. Its view
widens, its seat gives, trembles and pushes; in space mode level lines come at one and pass under; its
engines strain and the air rushes; as its mode changes a light runs along the glass's edge. [Plan 16, phase 2](../../../docs/rust-plan/16-flying-better/04-the-feel-of-speed.md). **Not its job**: how it flies ([play](play.md): nothing here is
read by the flight); its figures and the edge itself ([the HUD](the-jumpers-hud.md)); how a sound is made and reaches the ear ([sounds made](sounds-made.md), [what is heard](what-is-heard.md)).

## Owns

- `sim/src/felt.rs`
- `desk/src/sped.rs`
- `draw/src/sped.rs`
- `draw/shaders/sped.wgsl`, `draw/shaders/pass/sped_corners.wgsl`, `draw/shaders/pass/sped.wgsl`

**Door**: `sim::felt`: `Going`, `Felt`, `felt`, `fast_of`, `Mode` (`folded`, `out`: its pods in, out in space; `Orbit` both), `Feeling` (`step`, one beat; `half_wider`, how much it widens the view), `WIDEST`, `Seat` (`with`, `step`, `turned`, `pushed`), `Moves`, `seat_push`, `trembles`, `own_ways`. `desk::sped`: `Sped` (`lay`), `Told`, `cruises`;
`Flown::sped_laid`. `draw::sped`: `Block`, `Mark`, `MOST`, `BLOCK`, `MARKS`; `Scene::sped_put`, `sped_has`, `sped_told`.

Door sum: `afb09c16`

## In and out

In: the jumper each beat of the simulation (`Piloting`: its speed over the land, its engines' push, its height, its mode), its world's air (`sim::air`), the player's comfort (`motion`, the setting
"Motion of the view"); each frame, the frame's own eye. Out: `Piloting::feeling`, which the view's width (`Flown::wide`), the seat (`Piloting::eye_from`), the
HUD's running light (`hud_edge::runs`) and the sound (`heard.rs`) read; a list of marks on the card, none where there is nothing to see.

## How it is built

**Three numbers** (`felt`), 0 to 1, nothing at rest: how **fast** it feels, by the logarithm of its speed (100 m/s 0.26, 1 km/s 0.50, 1 c 0.81, 50 c 0.91); how hard it is **pushed** ahead by its own
engines (its space drive's push counted by the share its speed grows by), swelling in 0.18 s; how hard the air **presses**, 1 at the most speed the web game's air lets it have, whatever the height: by its own engines' speed (`Going::air`), as before its drive helped it in the air (the owner, 2026-12-25: "jumper keeps its current wind sound")
(coming down over an Earth at full throttle, pressed most some 10 km up). **None for heat**: a jumper does not glow nor trail hot air as it comes in (the owner, 2026-12-24; a glow and streaks were built, flown and taken out that day).

**The view** widens by up to 5°, 55 % of it by how fast it feels and 45 % by how hard it is pushed; there in 0.9 s, back in 1.4. All the frame is drawn with it; what steers, and the size the HUD's letters
are made at, go by the player's own width (`Flown::own_wide`). **From the seat** (`Seat`) the view turns after the jumper on the outside view's spring (`trail.rs`), 0.25 s
behind (its roll 0.15), the cabin some 13° aside in the hardest turn: no jolt of its turning comes through. It gives by up to 4.5 cm as it is pushed ahead, 1.4 aside and up, softly (any turn at speed is a hard push that way), a soft push at a change of mode; it **trembles** by how hard its world's air presses, never by a star's (the owner, 2026-12-29): three slow
waves laid together, 0.08° and 2 mm at the most. All of it times the player's comfort: none at 0 %.

**In space mode the view from the seat is still** (the owner, 2026-12-24: "the interior camera shouldn't move anymore, or just subtly following the INPUT not the Gs, just to give feedback"): no turning after the jumper, let go in 1 s as the mode
changes, no push, none of the widening by push. One's hand alone moves it (`Moves::hand`): it leans the way one steers, by 1° at the most, and one's head goes the way one pushes, by 8 mm, both in 0.6 s.

**On the card** (pass `sped`, after `tone`, before the HUD's marks): in space mode, level lines across its way, on the floor of a straight tunnel 4.5 m under it, 10 m wide all along (the owner, 2026-12-26: "a bunch of horizontal lines that moves towards the jumper and gets wider the closer the are"; "imagine the jumper is flying inside a rectangle tunnel"): they rise faint 98 m ahead, out of the point it flies to, 5 m apart, come at it, wider by their nearness alone, and
pass under the sill and behind. From 1.3 a second to 14, by the logarithm of its speed (`passes`); none under 1 km/s, all their light from 6. They turn with the jumper, from its seat and from outside. Each a line in the eye's frame, laid on the window by its two ends, its light added, soft at both, hidden by what is nearer.

**Heard**: the engine's hum and whine by how hard it strains whichever way it pushes (`Feeling::strain`), the air torn past by how hard it presses, from outside the jumper alone (a trace in its cabin, the owner, 2026-12-25), so silent in space; a low note felt through the hull as its mode changes, one a mode.

**The change of mode**: a light runs from the mode's tab both ways along the rail in 0.4 s and dies (`hud_edge::runs`), at any comfort. Back and forth over the edge of space within 4 s is no change.

## What is modular

Anything else that goes by speed reads `Feeling`: never the speed itself. The outside camera's own widening is to be a number beside `WIDEST`. Each figure is a constant with its meaning over it, at the top of its file.

## What must hold

- Three speeds a clear step apart, nothing at rest, `three_speeds_are_told_apart_and_rest_is_nothing`; the air presses by its limit and not in space, `the_air_presses_by_its_limit_and_not_in_space`.
- From the seat its turns come through smooth, one's head hardly thrown: `from_the_seat_its_turns_come_through_smooth`; a frame between two beats looks between them, straight up too: `a_loop_is_drawn_with_no_frame_aside`.
- In space mode one's hand alone moves the view: `in_space_one_s_hand_alone_moves_the_view`.
- Nothing is drawn where there is nothing to see, `nothing_is_drawn_where_there_is_nothing_to_see`; none in the middle of the view, `the_lines_lie_under_and_widen_as_they_come`; 1 c told from 50 c, `a_cruise_at_1_c_and_at_50_c_are_told_apart`.
- Pushing is told from coasting by ear, and air from space from outside, `the_jumper_s_speed_is_told_by_ear`.
- A frame of it asks for no memory, `a_frame_at_the_jumper_s_controls_asks_for_no_memory`: the lines' list is made once, `nothing_is_drawn_where_there_is_nothing_to_see`.

## Why so

One set of numbers, so that all that is felt agrees: the view, the seat, the light and the sound begin and end together. A logarithm, since the jumper goes from 1 m/s to thousands of times light: by the speed itself nothing would be felt till the end.
No glow of heat on it and no hot air over its glass: the owner's word (2026-12-24), a jumper comes down under its own drive. The seat turned with the jumper at once and was then pulled back, and a turn of 7° a second at 300 m/s threw one's head all of 3 cm aside: "harsh and bugged ... not smooth enough and reacts too easily" (the owner, 2026-12-24). Grains of dust going by, there till 2026-12-26, told the speed less well than lines that come from one place and pass under: the owner's word. Never a strong blur, which makes one feel slower; never a tunnel of stars, which is the gate's.

## Cost

On the card, the pass `hud`, the 130 to 380 grains there were then and the HUD's marks in it: 0.04 ms, as in flight without them (0.04; in space 0.07; `desk/tests/hud.rs`, 2026-12-24, timed alone, 1584 × 861); the lines, some 21, not timed. No memory a frame: the
lines' list is made once. The three numbers are worked out once a beat of the simulation, a few sums and one logarithm.

## State

Built and flown in an open copy on 2026-12-24 (world 3000, from the ground to 242 c, down from 82 to 9.6 km at 2.5 km/s): the view 92° to 96° wide at 100 % comfort, still at 0 %. Its seat made anew the same afternoon, the same hand flown before and after at 208 m/s: one's head thrown 0.6 cm aside where it was 3. In space mode the same day (world 3000, 100 km up): turning at 12° a second the view leans by 0.2° where in the air it trails by 2.7°, and pushed by 118 m/s² one's head stays within 8 mm. **Not
heard by an ear**: its sounds go by their levels, measured. The outside camera has none of it yet (plan 16, phase 1).

# Marks on the land

## Job

What a ship's HUD lays on the land itself, in place of a figure on its glass: where it may set down, the land's shape in the dark (night vision), what a sweep crosses.
[Plan 16, phase 5](../../../docs/rust-plan/16-flying-better/07-on-the-land.md). **Its rule: what speaks of a place lies on the land; what speaks of the jumper stays on the edge.** **Not its job**: whether it may set
down ([its displays](the-jumpers-hud-displays.md), `clear.rs`, and `hud_relief.rs`); the places' own marks and the names on rivers and ranges ([places](the-jumpers-hud-places.md)); any way to follow: a path, a ribbon or a line with "until" on it was taken off by the owner (2026-12-23).

## Owns

- `desk/src/onland.rs`
- `draw/src/onland.rs`
- `draw/shaders/onland.wgsl`, `draw/shaders/pass/onland.wgsl`

**Door**: `desk::onland`: `OnLand` (`much`, `night`, `next`, `names`), `Print`; `Flown::onland_laid`. `draw::onland`: `Block`, `Print`, `BLOCK`; `Scene::onland_put`, `onland_has`, `onland_told`.
What others give it: `State::prints` (`displays/clear.rs`); `Displays::swept`, `fewer`.

Door sum: `63fcb5cb`

## In and out

In, each frame: the frame's own eye (`Flown::lens`), the jumper's place and mode, its height over the ground, how bright a white sheet on the land is to the eye as it is open now (`u_mistFog`: about 1 by day), the outlines the hover's own ground gives
(`State::prints`), whether what is under it was just called. Out: one block of numbers on the card, the pass drawn only where there is something in it.

## How it is built

**One pass over the view's depth** (`pass/onland.wgsl`, in the pass `hud`, before the grains and the HUD's marks): each pixel's place in the eye's frame from how far it is, so that a mark lies on the very ground one sees, over its bumps, hidden by what stands
before it. Left out: the sky, the jumper's own room (a box in its frame), from its seat all that is behind it. Its light is added as the HUD's is, faded with its power.

**Where it may set down** ([plan 16, part 11](../../../docs/rust-plan/16-flying-better/11-the-landing-mark.md); the owner, 2026-12-29): hovering under 60 m (whole from 50), where the ship will be in 1 s as it drifts (15 m on at the most). **Its shape is the ship's own**, seen from above, measured on its model ([its sole](what-a-ship-presses-down.md): `u_outlines`); in it, filled, what will bear on the ground, and an arrow head toward its nose. **How high it is**: a second, thinner line round it, 1.35 m out from far up, that closes on it as it comes down. **Its colours are the ship's** (`colours`): the jumper's blue-green, orange where it may not; the Tel'tak's gold, deep red; pale while the ground is not all read yet. **Where it may not** the line is broken, and what refuses it is lit where that is (`clear.rs` `Against`): a ring round each thing in its way, four at the most, bars over the part of its ground that is too steep or under water.
By the same rule as the hologram's (`judged`), so the two never disagree; why it does not is said there, once, and its outline is drawn there by the ship too (`Spec::outline`). A second mark on the land is the clear place, the outline alone: the one it is guided to (white, the ship's colour once over it), the one in hand as the display is out (white), the nearest where it may not set down. It leans as the ground does over a third of the ship's length each way, and lies on the ground alone: what stands a seventh of that length off that plane has none of it (2.4 m at the most). Down on its legs, gone.

**Night vision** (the owner, 2026-12-28: "a toggle option "night vision" for both ships, with its own bindable key / And the visual of it should match both ship's HUD style"; `OnLand::night`, `binds::NIGHT_VISION`, N at first; one of the ship's settings, on at first, apart from Ground marks): in the dark, a line on the edge of land that stands before land farther off or before the sky (how much nearer a pixel is than those beside it: nothing along a slope, however it leans), and only where what is behind is much farther, from 40 m to 140 m: counted by its share alone, every crown of a wood had its line, and the hills were lost among them, and **between the lines the things themselves, faintly** (the owner, 2026-12-29: "should faintly "color" the things themselves, not just their outlines", for "better usability"; `thing_`): each pixel's own light as the eye has it (`u_smoothed`), over that of a white sheet on the land (`lifts`), so that grass, rock, leaves and water stay as pale or as dark beside each other as by day, by a moon or by stars alone; half of it whatever that is, so that a dark tree is still told from the snow under it; in the ship's colour, hardly any of their own; the ground lowest, what stands on it twice that (`upright_`: how steeply it goes from a pixel to those over and under it); paler from 400 m to 8 km; **a hologram, faint** (the owner the same day, of one four times as strong over snow: "too bright, the land should really be only faintly lit, in a "holo" effect, just enough to distinguish the ground and what's on it"); none on what a lamp lights already. **No lines of equal height**: the
owner wants none. As strong as the eye lacks light: whole under a sheet of 0.04, none over 0.25, so none by day. In the colour of the ship's HUD, told with the rest (`Block::edge`): the jumper's rim's blue, the coral of the Tel'tak's screens. **Its cabin's bright white lights go low with it** (the owner, 2026-12-29: "should automatically dim the cockpit's lights, only the bright, whiter ones"; the option "Dim white lights" under it in the list, on at first; `whites_asked`): nine tenths of their light, in half a second, as dark as it is outside (none over 40 lux) and as far as night vision reaches up; each light by its own colour (`dimmed_`, draw/shaders/ship.wgsl), so what a red, an amber or a gold lamp lights stays as it is, in any ship; a panel or a strip that glows itself, white, is as good as out, a coloured one down to a third (`glowsLow_`: the eye, opened by the dark round it, had a red strip pink); the eye opens for it (`Group::white`), and the ship's own screen shows what is left. It fades over 12 km. (Till 2026-12-28 it faded from 60 m to 20 m up too, as nobody had asked for it; a switch that did nothing near the ground would look broken.)

**The sweep**: as what is under it is called (H, then the land), a ring of light goes out over the ground in 1.9 s, slowly at first or the land near by is not seen lit, to 3 km and 3.5 times the jumper's height more (from 1 km up, all one sees is farther than 2 km). What it crossed stays lit 2 s: bare ground that is steep, water, the gate in gold; nothing on leaves (`even_`: the depth goes evenly for 7 px about), which lit one by one were marbled. None from higher than 3 km. Once, then nothing is left.

**Never more than two at once**, in this order: the outline, the dark, the sweep, the names on rivers and ranges (`OnLand::names`).

**A key for less** (`binds::ON_LAND`, L at first; the option "Ground marks" among the settings of [its display](the-jumpers-hud-displays.md)): all, the outline alone, none; it stays as it is left.

## What is modular

A mark on the land of a new kind is a few numbers in `Block` and a function in the pass, from the pixel's place `at`. 

## What must hold

- Nothing of it by day but the outline and the sweep; its edges fade far up: `it_is_laid_only_where_the_eye_lacks_light_and_low`; the pass is not drawn where its block is empty: `nothing_is_drawn_where_there_is_nothing_to_lay`.
- An outline lies on the slope under it, to the centimetre: `an_outline_lies_on_the_slope_under_it`. The outline and the hologram agree, and what is in the way is shown where it is: `the_outline_on_the_land_is_judged_as_the_hologram_s`.
- A sweep is seen once and gone, and the key goes round the three: `a_sweep_is_seen_once_and_gone`.
- Night vision lifts what light there is to a day's, and stops where there is none: `it_is_laid_only_where_the_eye_lacks_light_and_low`.
- What it lets down of a ship's lights comes back: `night_vision_lets_white_lights_down`; every ship tells how white its lights are: `each_ship_has_its_plan`.
- Night vision is an option and a key by itself, its colour the ship's: `each_option_is_put_to_work_and_kept` (`hud_options.rs`).
- A frame of it asks for no memory, `a_frame_at_the_jumper_s_controls_asks_for_no_memory`.

## Why so

By the depth, not by the land's own meshes: one pass whatever is drawn there, exact to the pixel, and a hill hides what is behind it by itself. The ridges by how depth changes, not by the ground's heights: it works on land of any distance, trees too. For fog and cloud it would serve as well: there is no haze over the land since
2026-12-22 (the owner, till the weather is worked on), so the light alone is asked for now.

## Cost

On the card, 2560 x 1440, an RTX 4060 Ti, timed alone (2026-12-27; world 3000's gate, a night without a moon, on and off twice): the ridges over a dark wood from 90 m 0.047 ms a frame, the landing's outline alone from 15 m 0.035. Night vision's faint land from the jumper's seat, on worlds 27 and 3000, 1584 x 861, an RTX 4060 Ti, timed alone (2026-12-29), the game held to 60 frames a second: 60.0, no frame over 17.4 ms; by itself not timed. The sweep not timed.

## State

Flown by orders on 2026-12-25: the outline from the seat and from above, over woods by the gate of world 3000; the ridges there and on a black plain with calderas on its edge, none by a night that rings light (world 114); the sweep by day and night, over woods and from 0.9 km. River names seen along their rivers from some 370 km up; a range's on its crest from 300 and 500 km over world 114 (2026-12-27, 22.3545,63.5997, looking straight down), its letters deep blue over snow and pale where the ground is dark, by day and by night (five views). By a count on worlds 3000, 114 and 7, straight over them, 64 of 73 ranges have room for theirs from 300 km, 56 from 500. The landing's mark of each ship's own shape and colours, seen by day on 2026-12-29; what night vision colours faintly, by night over a wood and over snow in both ships, left as the owner saw it that day ("leave the nightvision as it is for now"). Not tried: the ridges on a screen wider than 16:9.

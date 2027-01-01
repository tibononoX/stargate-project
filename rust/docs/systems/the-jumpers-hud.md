# The jumper's HUD

## Job

What the jumper's glass shows the one at its controls, collimated: lit on the glass where the view through it ends, laid over the world as far as the eye
sees, as the second round of its mockups shows it ([its research and mockups](../../../docs/jumper-plan/14-hud.md), `edge.html`). Its phases:
[part 12 of the plan](../../../docs/rust-plan/12-the-jumpers-hud.md), 1 to 7 built, the polish begun: its edge, figures and marks; in flight, the horizon; in hover, the relief under it, what stands there and whether it may set down; [in space](the-jumpers-hud-space.md), where it goes; [places and destinations](the-jumpers-hud-places.md); [the displays](the-jumpers-hud-displays.md) it is asked for. **Not its job**: the flight it tells of ([play](play.md)); the
windshield's own signs ([the jumper](the-jumper.md)); the Tel'tak's own HUD ([its page](the-teltaks-hud.md)); the screens and menus over the view ([screens](screens.md)).

## Owns

- `draw/src/hud.rs`, `draw/shaders/hud.wgsl`, `draw/shaders/pass/hud_corners.wgsl`, `draw/shaders/pass/hud.wgsl`
- `draw/src/holo.rs`, `draw/shaders/holo.wgsl`, `draw/shaders/pass/holo_flat_corners.wgsl`, `draw/shaders/pass/holo_flat.wgsl`
- `draw/shaders/pass/holo_cards_corners.wgsl`, `draw/shaders/pass/holo_cards.wgsl`, `draw/shaders/holo_land.wgsl`, `draw/shaders/pass/holo_ground_corners.wgsl`, `draw/shaders/pass/holo_ground.wgsl`, `draw/shaders/pass/holo_ship_corners.wgsl`, `draw/shaders/pass/holo_ship.wgsl`
- `draw/src/solids.rs`, `draw/shaders/solids.wgsl`, `draw/shaders/pass/solid.wgsl`, `draw/shaders/pass/solid_corners.wgsl`
- `draw/shaders/pass/solid_land.wgsl`, `draw/shaders/pass/solid_land_corners.wgsl`, `draw/shaders/pass/solid_world.wgsl`, `draw/shaders/pass/solid_world_corners.wgsl`
- `desk/src/hud.rs`, `desk/src/hud_lens.rs`, `desk/src/hud_edge.rs`, `desk/src/hud_where.rs` (where on the planet it is, small over the figures' tab), `desk/src/hud_flight.rs`, `desk/src/hud_ladder.rs`, `desk/src/hud_modes.rs`, `desk/src/hud_painter.rs`
- `desk/src/hud_relief.rs`, `desk/src/hud_stands.rs`, `desk/src/hud_holo.rs`, `desk/src/hud_pictured.rs`, `desk/src/hud_solids.rs`, `desk/src/hud_words.rs`, `desk/src/hud_outside.rs`
- `ui/src/letters.rs`, `desk/tests/hud.rs`

**Door**: `draw::hud`: `Block`, `Mark` (a line, a letter, one turned along a curve (`Painter::along`), a triangle, a box with rounded corners (`Painter::boxed`), the hologram's picture or a ship's map (`Painter::cutaway`)), `Hud`, `pictured`, `pictured_depth` (what its small pictures are drawn into), `BLOCK`, `MARKS`, `GLASS`, `LETTERS`, `MOST`, `CORNERS`; `Scene::hud_put`, `hud_has`, `hud_told`. `draw::holo`: `Holo`, `Block`, `Flat`, `Hull`, `Told`, `BLOCK`, `LAND`, `PLACES`, `PARTS`, `PICTURE`, `FORMAT`, `DEEP`, `FLATS`, `depth`;
`Scene::holo_sized`, `holo_size`, `holo_told`. `draw::solids` (the displays' solids in their picture): `Solid`, `Part`, `Corner`, `Spot`, `Form`, `Mesh`, `Drawn`, `Solids`, `SAMPLES`, `MOST`, `PARTS_MOST`, `HIGHS_MOST`;
`Scene::solids_put`, `solids_has`, `solids_sized`, `solids_size`, `solids_high`, `solids_told`. `desk::hud_lens`: `Lens` (`of`, `turned`, `on_window`, `way`; `stilled`, `at`, `from_window`, `to_window`, `ahead`, `bounds`, `in_view`, `px_a_radian`; the frame's own: `Flown::lens`), `Pane` (`at`), by `desk::hud` too; `desk::hud`: `Hud` (`hid`: F5), `POINTS`, `SIZES`;
`Flown::hud_marks`, `hud_took`, `hud_relief`, `hud_landing`, `hud_picture`, `hud_path`, `hud_places`, [the displays'](the-jumpers-hud-displays.md); `hud::seated`, `seated_at`, the seats for tests. `desk::hud_outside`: `Outside` (`on`, `turned`, `unit`), `moved`. `desk::hud_edge`: `Rail` (`of`, `foot`, `at_across`, `at_up`), `Mode`, `Flight`, `Engine` (`RUNS`, `of`), `runs`,
`Laid`, `Edged`, `edge`. `desk::hud_where`: `kept`, `coordinates`. `desk::hud_flight`: `Seen`, `compass`, `Horizon` (`place`, `along_to`, `under`), `horizon`, `oriented`, `flight`, `degrees`. `desk::hud_ladder`: `ladder`, `rung`, `Rung`.
`desk::hud_modes`: `ByMode` (`lay`, `pictured`, `picturing`, `path`: its path in space, [in space](the-jumpers-hud-space.md); `places`), `Land` (what the land is read by, a frame).
`desk::hud_relief`: `Relief` (`radius_for`, `grid_for`, `beat`, `held`, `height`, `ground`, `wet`, `slope`, `share`, `stood`, `kept`, `stands_near`, `stands_round`,
`landing`), `Landing`, `KEPT`, `RADII`, `CELLS`, `READS`, `STEEP`. `desk::hud_holo`: `Shown`, `Kept` (`zoomed`; `wide`, `word`, `nearest`, `view`, `through`: as [the display under it](the-jumpers-hud-displays.md) asks), `View` (`of`, `above`, `edge`, `holds`, `own`, `chart`, `lift`, `at`, `eye`, `camera`, `unit`,
`projected`, `window`, `seen`), `Flat`, `Looks`, `BLUE`, `Sink` (`new`, `face`), `holo`, `mapped`, `beam`, `SIDE`, `EASE`, `FADES`, `P3`, `add`, `sub`, `scale`, `dot`. `desk::hud_pictured`: `Pictured`
(`begin`, `ground`, `part`, `tree`, `told`, `mark`), `Aside`, `see`. `desk::hud_solids`: `stands`, `gate`. `desk::hud_stands`: `Stands`, `Tree`, `Form` (`top`, `reach`, `reaches`), `Near` (`of`), `Room` (`holds`, `points`), `around`, `SHARES`, `LOW`, `LONG`, `WIDE`, `TALL`, `ROOM`, `HEADROOM`.
`desk::hud_painter`: `Painter` (`begin`, `own` and `wider`: its width against the player's; `line`, `path`, `path_faded`, `path_by`, `triangle`, `picture`, `ring`, `diamond`, `word`, `cap`, `wide`; the displays': `solid`, `fade`, `round`, `grown`, `pane_piece`, `pane_quad`, `thrown`, `dimmed`, `dimmed_by`), `Pen`
(`of`, `glowing`, `faded`), `Ink`, `Align` (`turned`), `Words` (`grouped`), `speed`, `height`, `light`, `C`, its colours (`GOLD`, `PALE`, `CYAN`, `BLUE`, `LIGHT`, `AMBER`, `GREEN`, `WHITE`). `desk::hud_words` (the words on the glass read back from its marks, for a copy driven, `here all`, and the tests): `words` (`Said`), `told`, `over_each_other`; `Flown::hud_said`, `hud_crossed`. `ui::letters`: `Letters` (`of`, `wide`, `advance`), `Letter`, `made`, `MORE`, `COUNT`.

Door sum: `51644716`

## In and out

In: the jumper flown (`sim::flying::Flying`), the radio height (`Piloting::high`), the throttle, the planet's spin, the sea's level; the frame's eye
and its width; the glass's outline and its face (`forms::jumper::hull`); hovering or flying, the land's heights (a `world::worlds::Ground` of its own), the
sight (`Sight::in_view`, `shows_under`), the planet's pole, the gate's place; hovering, what stands near (`Forest::tiles`, `model`; `Lying::big_tiles`,
`ball`) and the trees' models on the card (`draw::trees`). Out: a list of marks on the window, the pane's plane as the eye sees it and the glass's outline,
each frame; hovering, the hologram's own picture; the letters' picture, once a width.

## How it is built

**On the CPU, each frame** (`Flown::hud_beat`): from either pilot's seat, up with its power (its brightness), its engine on or off, from the frame's own eye. The
rail (`Rail`: the near pillar, then the sill) is the glass's outline seen in the face's plane, laid a few pixels inward, straight along the rim (the owner, 2026-12-23: no
bump, no notch) (`hud_edge.rs`), raised over two tabs of the sill (`Tab`), each level on the highest of the sill under it though that steps: the mode and its bar (`bar`: how much of the most it may go here it goes, the throttle's own mark, its notch, at its end who holds it back, or that most), speed (small under the time left with a place picked) and both heights past the axis (near where flight and space mode change, a small bar up to there); [what they read](the-arrival.md); tabs and displays over faint soft panes. Where it goes (gold, in
brackets; the nose unmarked) is a way at infinity (level part grown by `(R + h)/R`); figures written on the stack (`Words`); 771 px a radian.

**Its engine off** (`hud_edge::Engine`; the owner, 2026-12-24): the mode's tab reads ENGINE OFF in amber, beating as it falls, no bar; the rail is faint (`FAINT`); no hologram; speed, height, places and
displays stay. As it comes on, light runs from that tab along the rail (`runs`), whole behind it (`Run::strong`).

**Fixed to the glass** (`hud_lens::Still`; the owner, 2026-12-28: "make the jumper HUD fixed to the jumper as well, right now when panning view, elements tends to move/morph depending on how you look"): its points were on the glass, its words, boxes and lines upright on the window and always as large, so they slid against each other as one's head turned. Now all of it is laid once, on the window of the eye at rest in the seat (`Hud::stilled`: its head straight, no lean, the width the player set), and the card draws that picture where the glass is seen from where the eye truly is (`Block::laid`). So "px" wherever a HUD is laid is of that eye's window. What is out there (names, brackets, horizon, ladder) is laid where its way from the true eye goes through the glass (`Lens::on_window`), so it stays on what it marks; the cursor is brought the other way (`from_window`). Never write `size` and `focal` sums of your own to find a way: `Lens::at`. The Tel'tak's and the one seen from outside have no such glass: their window is the eye's.

**Its seat left** ("when engines are on and you leave the seat, it'd be nice to have the hud still displayed at its place"): with the engine on, it stays lit at its place while one walks in the ship, either ship's, laid for the seat last flown from (`Hud::from_seat`): `Hud::lit`, drawn; `Hud::up`, at hand too, its keys, its cursor and its hints. Its displays then throw no light on the cabin, and the Tel'tak's lines are as much finer as it is smaller. What is laid on the land itself is for the seat alone.

**From outside** (`hud_outside.rs`; the owner, 2026-12-24: "a version of the HUD for external view as well, toggleable one"): seen from [outside](the-outside-view.md), the same laid on the window itself, a pane a metre before the eye with no outline: its rail a level line along the window's foot, fading at both ends (`Rail::foot`), the same two tabs on it, the heading told between them and no horizon, the marks and docks up to the window's edges but the keys' hints; the displays' sheet flat on the window (`Sheet::flat`), where to go and the jumper moved to its sides, what is under it down to its foot. Hovering, no hologram till its display is called: whether it may set down is said alone. As large however wide the view. The key O (`binds::HUD_OUTSIDE`) or the option "Outside HUD" (the gear) turns it on or off, one choice, kept with the settings.
**In flight** (`hud_flight.rs`): the horizon, where level ways fall on the window, from the near rail into the glass, broken round the heading and
the sill's tabs; ticks every 10° from north. Over and under it a pitch ladder (`hud_ladder.rs`; the owner, 2026-12-26), each rung where its angle truly is, over the way it goes: a long one every 10° with its figure, its ends turned to the horizon, a short one between, dashed under the level; to 90 straight up and straight down, each in a ring, and on down the other side, so that nothing jumps as one flies over the top; off whatever else is told, and none from outside. On the glass alone: while the level is behind the sill (its nose high) the heading is told between the sill's two tabs. Its track on the land, a line every 15 s, was taken off (the owner, 2026-12-23): what is ahead is for a display to say.

**In hover** (`hud_relief.rs`, `hud_stands.rs`, `hud_holo.rs`, `hud_solids.rs`, laid by `hud_modes.rs`; in full, part 12's phase 3): up to 80 m over it in the jumper, 120 in the Tel'tak, no higher (`Spec::shows_ground`: faded out, neither read nor drawn; back 5 m lower; the owner, 2027-01-01; 200 till then), the ground within
25 m (twice the ship's length, if that is more) up to 20 m high, then wider by the same share of itself each metre, to 400 m where it goes off (`Relief::radius_for`; the owner, 2027-01-01: "smoothly and linearly zoom in/out as you get high, and not by steps"; eased, `Kept::zoomed`), is read on a grid fixed to the land, one for each doubling from 32 m (`RADII`, `grid_for`; the last one kept too), 10 cells to the half side; as it widens its places and its lines come to what the next grid has (`hud_pictured.rs` `coarser`), so that nothing jumps; 32 points a frame nearest first, as far as
the block's corners: its height, whether it is the sea. What stands is told one way whatever it is (`Stands`: a crown on a trunk, round or a block, the
word a landing is refused by), its sources listed in `around` alone, a quarter a frame, all within 200 m kept. It may set down where nothing over
0.4 m stands in its room (hard things within a metre of its outline, leaves within it, a crown over its roof not), none of it the sea or over 15°. It is
drawn as one smooth round piece of the land, seen in perspective from behind and over the ship and gone gently toward its rim (the owner, 2026-12-29: "less "blocky", with gently fading edges"): ground
where it fits green, too steep amber, the sea blue, each running into the next; lit by its turn, its hills' edges with light of their own; thin lines that lie on the land itself, so that they go by under
the ship; the ship's own outline where it would stand, broken where it may not; a tick, or a cross and the sign of why, and which way and how far a clear place is. What stands on it: trees within 200 m by
their pictures (the owner: "only for near trees anyway, not far ones"; past 35 m the taller the farther, up to 30 m, the small fading), fading from 40 m up to gone at 80, their height eased as a whole; all
else within 35 m and the gate's ring as lit solids of their form; amber what is in the ship's room. The ship, and each that stands by (in what stands' colour), is its own model, as it is now, its ramp, pods, wings and gear with it (`Flown::holo_drawn`,
`Shipped::outer`; the owner, that day: "native" so it works for later ships too): nothing is told of a ship for it. A HUD of its own colours has its `Looks`; on a screen the same is a flat map with the ship
from its side ([the Tel'tak's](the-teltaks-hud.md)).

**On the card** (pass `hud`, after `tone`, onto the view, reading the depth; its lists and letters made as it is first put, `Scene::hud_put`): one
instance a mark, four corners (`pass/hud_corners.wgsl`): a line widened by its half width and the light round it, mitred where a path's pieces meet; a
letter its box; a triangle its three. Each corner is put back onto the pane's plane for its depth and its place on the glass; a pixel off the glass's
outline is dropped (`hud.wgsl`), the cockpit's depth hides it where the frame is nearer. Letters: Chakra Petch semi-bold by egui's rasteriser, their 2 px edge the light round them. No dark edge: each mark lit in its own colour, its core laid over what is behind, the light round it added (the owner, 2026-12-22, of Elite Dangerous's). A line's core ends round at its corners: where two pieces turn back on each other their mitre is long, and would shine as a spike.
The hologram's picture (`holo.rs`, a pass of its own before the frame, as the sun's maps): the ground (`hologround`: 64 by 64 pieces, between heights told at 40 by 40 places of the land), the ship
(`holoship`), the solids (`holoflat`), then the trees
by their pictures (`holocards`: a square turned to the eye, its picture the nearest of the 12 x 12, lit by its surface), laid as a mark, four pixels read, two of them for one of the window's.
The displays' solids (`solids.rs`, a pass of its own before the frame too, only while one shows any): a form's faces and edges lit by where they are turned (`solid`), a mesh laid on heights kept on the
card (`solidLand`), the world's own land on a ball (`solidWorld`), all behind a line of light that forms them; a corner of their picture is a mark of its own kind, as the hologram's is.
A display's pane is darker over land than over sky, asked of the depth at 96 places of it: 2.3 times, up to 3.7 where that land is as bright as snow or a moon's dust by day (`hud::over_land`, by the light the land sends up).

## What is modular

Another mark: a call to `Painter` (`line`, `path`, `ring`, `word`) in the file of its phase (`hud_edge.rs`, `hud_flight.rs`, `hud_holo.rs`). Another size
of letters: `SIZES`; the relief's radii: `RADII`. Another thing that stands (a building): told in `around`,
drawn by `hud_solids::stands` as a solid of its form.

## What must hold

- What marks the world is where the frame's own matrix puts its way, `a_way_at_infinity_falls_where_the_frame_puts_it`; from either seat, looking anywhere, the edge lies on the glass, `the_edge_lies_on_the_glass`, and no line of it goes through a word of its tabs, `the_tabs_hold_their_words`.
- It stands still on the glass however one looks, standing far back too, and what is out there is drawn where it is, `it_stands_still_on_the_glass`; its seat left with the engine on, it is lit and its keys nobody's, `desk/tests/hud.rs`.
- Speed and height are said as the second round shows them, `figures_are_said_as_the_second_round_shows_them`; its pass reads no land, `every_renderer_asks_the_sight`; a path's pieces meet, `a_line_s_corners_are_mitred_so_its_pieces_meet`; each letter is drawn, `every_letter_asked_is_drawn`.
- Sat in, it is laid in hover, flight and space, there still with its engine off, none up from the seat: `it_shows_from_the_pilot_s_seat_in_each_mode`; its hologram goes over its ship's height, `hovering_high_its_hologram_goes`.
- Each rung of the ladder is where its angle is, `each_rung_is_where_its_angle_is`, on the glass and off what is told, `it_is_on_the_glass_and_off_what_is_told`. The horizon is the level, `the_horizon_is_the_level`, run into the glass, `the_horizon_runs_into_the_glass_at_any_bank`, never off it, `the_horizon_keeps_to_the_glass`, nothing of it over the sill's figures, `nothing_of_the_compass_is_over_the_sill_s_figures`; a heading from north toward east, `a_heading_is_from_north_toward_east`, `north_leans_to_the_pole_and_east_is_to_its_right`.
- A pane is darker over bright land alone, `a_pane_is_darker_over_bright_land_alone`.
- The relief's points are read once, nearest first, `a_point_is_read_once_nearest_first`; over 15° is too steep, `a_slope_over_fifteen_degrees_is_too_steep`; what stands in its room refuses it, `what_stands_in_its_room_refuses_it`, as do the sea and a slope, said once all is told, `it_may_set_down_only_where_nothing_stands_and_the_ground_is_fit`; the ship is its own model where it is, `the_ship_is_its_own_model_where_it_is`, whatever ship it is, `each_ship_is_seen_from_outside_as_it_is`; green where it fits, `its_ground_says_where_a_ship_would_be_clear`.
- The block lies as the jumper heads, `the_block_lies_as_the_jumper_heads`, its zoom eased, `its_zoom_eases_to_the_new_radius`, even with its height, `it_zooms_evenly_with_its_height`, with no step from grid to grid, `nothing_jumps_as_one_grid_gives_way_to_the_next`; its picture 2,048 px at the most however large it is seen, `its_picture_has_a_most`; flat, it lies in its screen, `its_map_lies_in_its_screen`; a face turned away is not drawn, `faces_turned_away_are_not_drawn`; what stands is a solid of its form, `what_stands_is_a_solid_of_its_form`; its picture sees as the block does, `the_picture_sees_as_the_block_does`; a tree where it stands, its shape kept, `a_tree_is_told_where_it_stands`.
- A frame at the controls, hovering then flying, the land read, asks for no memory: `a_frame_at_the_jumper_s_controls_asks_for_no_memory`; what stands is kept in room made once, `what_stands_is_kept_in_room_made_once`.

## Why so

In the frame, not the screens: egui cannot cut to the glass nor be hidden by the cockpit, and asks for memory each frame. Marks laid on the CPU: the frame's eye is known there to the bit, a mark
keeps its width in pixels; what stands on the hologram in a picture with a depth: the trees' and the ships' models are on the card already, and thousands of corners each. Its ground there too (2026-12-29): laid by the painter it was flat cells of one colour each, which read as squares.

## Cost

Some 500 marks a frame in flight, fewer than 800 in space, 1,600 hovering, of room for 8,192 (512 KB, kept), the glass's outline (128 corners) and its block; the letters' picture 1,024
px wide, as high as its ten sizes ask, made again as the window's or the view's width changes. The reader of the land, some 6 MB, made the first time it
hovers or flies; the relief's slots, 100 KB, and its room for 8,192 things standing, 0.9 MB, made once; the hologram's picture, some 600 by 400 px (2 MB), its flat corners 1 MB. In `desk/tests/hud.rs`, its middle
frames: 0.20 ms in flight, 0.28 with two displays out, 0.37 in space, 0.43 with the list there; hovering 0.34 low, 0.61 at 31 m (34 and 883 trees by their pictures); no frame over 0.62; the hologram's pass on the card 0.01 ms (2026-12-23, timed alone; the ships' models in it since not counted). Hovering with what is under it out, in both ships, on worlds 27 and 3000, 1584 x 861, an RTX 4060 Ti, timed alone (2026-12-29), the game held to 60 frames a second: 60.0, no frame over 17.4 ms.

## State

The rail runs straight along the rim since 2026-12-23 (the owner: "Make the lines frollow the windshield rim straight tho, avoid weird jumps like these"). Phases 1 to 7 written on 2026-12-22 (the owner: "Alright start building it!", then "Finish the HUD plan"), and the polish begun: [each of the owner's notes](../../../docs/rust-plan/12-the-jumpers-hud/07-the-polish.md)
on its pictures by `desk/tests/hud.rs` (`out/hud-*.rgba`, 1584 by 861; world 3000 in hover, low and 31 m up, flight and space). What is under a hover, round and fading, with the ships' own models in it, flown on 2026-12-29 (low, at 15 and at 91 m, by night and by day). It ends on the owner's OK from the pilot's seat, not given yet.
Not yet: a slope's limit from the jumper's own rule; a lake's water on the relief; letters upright, not slant on the glass.

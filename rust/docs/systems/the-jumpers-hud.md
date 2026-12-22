# The jumper's HUD

## Job

What the jumper's glass shows the one at its controls, collimated: lit on the glass where the view through it ends, laid over the world as far as the eye
sees, as the second round of its mockups shows it ([its research and mockups](../../../docs/jumper-plan/14-hud.md), its pick `edge.html`). Its phases are
[part 12 of the plan](../../../docs/rust-plan/12-the-jumpers-hud.md); phases 1 to 3 are built: the rail along the glass's edge, the mode's tab and the
throttle, the nose, where it goes, the speed and the height beside the nose with their companion; in flight, the horizon, the heading and its track on the
land; in hover, the relief under it. **Not its job**: the flight it tells of ([play](play.md): `sim::ship`, `sim::aloft`, `sim::drive`); the windshield's own
signs, drawn with the jumper ([the jumper](the-jumper.md)); the screens and menus over the view ([screens](screens.md)).

## Owns

- `draw/src/hud.rs`
- `draw/shaders/hud.wgsl`
- `draw/shaders/pass/hud_corners.wgsl`
- `draw/shaders/pass/hud.wgsl`
- `desk/src/hud.rs`
- `desk/src/hud_edge.rs`
- `desk/src/hud_flight.rs`
- `desk/src/hud_modes.rs`
- `desk/src/hud_painter.rs`
- `desk/src/hud_relief.rs`
- `desk/src/hud_track.rs`
- `ui/src/letters.rs`
- `desk/tests/hud.rs`

**Door**: `draw::hud`: `Block`, `Mark`, `Hud`, `BLOCK`, `MARKS`, `GLASS`, `LETTERS`, `MOST`, `CORNERS`; `Scene::hud_put`, `hud_has`, `hud_told`. `desk::hud`:
`Lens` (`turned`, `on_window`, `way`), `Pane` (`at`), `Hud`, `POINTS`, `SIZES`; `Flown::hud_marks`, `hud_track`, `hud_relief`. `desk::hud_edge`: `Rail`
(`of`, `at_across`, `at_up`), `Mode`, `Flight`, `Laid`, `Edged`, `edge`. `desk::hud_flight`: `Seen`, `compass`, `Horizon` (`place`, `along_to`, `under`),
`horizon`, `oriented`, `flight`, `degrees`, `chosen`. `desk::hud_modes`: `ByMode` (`lay`). `desk::hud_track`: `Mark`, `Land`, `Track` (`beat`, `held`),
`MARKS`, `EVERY`, `seen_from`, `bent`. `desk::hud_relief`: `Relief` (`radius_for`, `beat`, `held`, `height`, `slope`), `Shown`, `relief`, `RADII`, `READS`,
`STEEP`. `desk::hud_painter`: `Painter` (`begin`, `line`, `path`, `path_faded`, `path_by`, `ring`, `diamond`, `word`, `cap`, `wide`), `Pen` (`of`, `glowing`,
`faded`), `Ink`, `Align`, `Words`, `speed`, `height`, its colours (`GOLD`, `PALE`, `CYAN`, `BLUE`, `LIGHT`, `AMBER`). `ui::letters`: `Letters` (`of`, `wide`,
`advance`), `Letter`, `made`, `MORE`, `COUNT`.

Door sum: `18fff10e`

## In and out

In: the jumper flown (`sim::flying::Flying`: its body, high up its own frame, in space its mode), the radio height (`Piloting::high`), the throttle
(`Controls::throttle`), the planet's spin (`Piloting::spin`), the sea's level; the eye of the frame and how wide it sees; the glass's outline and its face
(`forms::jumper::hull::glass`, `face_surface`); hovering or flying, the land's heights (a `world::worlds::Ground` of its own over the made squares), the
sight's hills and woods (`Sight::in_view`, `shows_under`), the planet's pole (`Globe::from_map`), the body's turn, the gate's place (`Placed::gate`). Out: a
list of marks (a line or a letter each) on the window, the pane's plane as the eye sees it and the glass's outline on it, told to the scene each frame; the
letters' picture once a window's width and a view's.

## How it is built

**On the CPU, each frame** (`Flown::hud_beat`, in `seen_beat`): from the pilot's seat or the co-pilot's, not the chase view, while its power is on (its
brightness the power's ramp). The eye is the frame's own (`dhd_hand::view_axes`, the chart's eye); the pane's plane and the frame's face round it are kept in
the jumper's frame and turned with it. The rail (`Rail`, for a seat on either side: the near pillar, then the sill across) is the glass's outline seen in the
face's plane, where the view through the glass ends: each point is put on the window, and the lines are laid a few pixels inward of it, notched where the
mode's tab rises, at the axis and twice up the pillar (`hud_edge.rs`). The nose and where it goes are ways at infinity (collimated): the jumper's nose, and
its velocity as seen against the land (in flight its horizontal part grown by `(R + h)/R`, high up its own frame's). Figures are written on the stack
(`Words`), never a `String`. Sizes are by angle: 771 px a radian, the mockups' (`POINTS`), however wide the view.

**In flight** (`hud_flight.rs`, `hud_track.rs`): the horizon is where level ways fall on the window, a straight line at any bank, turned to run from where it
crosses the near rail into the glass; broken round the heading (where the level part of its way meets it) and across the figures by the nose; ticks every 10°
where the ways from north (the pole, on the chart at the eye) meet it. The track is where the jumper will be every 15 s up to 2 min, bent by its turn now:
each place's ground read by the HUD's own reader (two of the eight read anew a frame, in turn; one at once where it has moved 200 m), then laid on the
planet's ball as the frame lays the land (`seen_from`); a line is left out where the ground is not held, past the planet's edge or behind what the sight
knows, past half a turn, and on the figures or under the heading's.

**In hover** (`hud_relief.rs`; each mode's laying in `hud_modes.rs`): the ground within a radius by the radio height (25 to 400 m, the least five times it)
is read on a grid fixed to the land, 8 cells to the radius, kept in 20 by 20 slots (a cell's slot its place modulo 20), 32 read a frame nearest first; a
world, a chart or a radius changed reads it again. The plate is laid from them each frame on the sill's middle notch before the eye: the beam, the mesh
(heights mixed from the four points round; brighter and wider higher; none not read yet), too steep (over 15°) hatched amber, its rim in four arcs, the gate,
the jumper over the spot under it.

**On the card** (pass `hud`, after `shafts`, onto the view, reading the depth; its lists and letters made as it is first put, `Scene::hud_put`, its program
waiting for them, again in another view): one instance a mark, four corners (`pass/hud_corners.wgsl`): a line is widened on the window by its half width, its
dark edge and its glow, its ends mitred where pieces of a path meet; a letter is its box. Each corner is put back onto the pane's plane for its depth
(reversed, `0.05 / far`) and its place on the glass; the pixel is dropped off the glass's outline (even-odd, `hud.wgsl`), and the cockpit's depth hides it
where the frame is nearer. Lines have a soft core, a glow and a dark edge under them; letters are read from their picture's cover and dark edge
(`ui::letters`: Chakra Petch semi-bold, the game's, by egui's rasteriser at the five sizes, an edge of 2 px).

## What is modular

Another mark: a call to `Painter` (`line`, `path`, `ring`, `word`) in the file of its phase (`hud_edge.rs`, `hud_flight.rs`, `hud_relief.rs`). Another size
of letters: `SIZES`; the track's step and length: `EVERY`, `MARKS`; the relief's radii: `RADII`.

## What must hold

- What marks the world is where the frame's own matrix puts its way, however the eye is turned: `a_way_at_infinity_falls_where_the_frame_puts_it`.
- From either pilot's seat, looking ahead, down and round, every line of the edge lies on the glass: `the_edge_lies_on_the_glass`.
- Speed and height are said as the second round shows them: `figures_are_said_as_the_second_round_shows_them`; its pass reads no land:
  `every_renderer_asks_the_sight`.
- A path's pieces meet, mitred: `a_line_s_corners_are_mitred_so_its_pieces_meet`; every letter asked has its place: `every_letter_asked_is_drawn`.
- Sat in, powered, it is laid in hover (its relief read), in flight (its track found fast, slow and turning) and in space, none with its power off:
  `it_shows_from_the_pilot_s_seat_in_each_mode`.
- The horizon is the level at any bank, `the_horizon_is_the_level`, and runs from the rail into the glass, `the_horizon_runs_into_the_glass_at_any_bank`; a
  heading is from north toward east, north to the pole and east to its right: `a_heading_is_from_north_toward_east`,
  `north_leans_to_the_pole_and_east_is_to_its_right`.
- A track line lies on the ball as the land is drawn, `a_mark_lies_on_the_ball_as_the_land_is_drawn`; a turn bends it its way,
  `a_turn_bends_the_track_the_way_it_turns`; past the planet's edge it is hidden, `what_is_past_the_planet_s_edge_is_hidden`; the quarters as the second
  round's, `the_quarters_are_chosen_as_the_second_round_s`.
- The relief's points are read once, so many a frame, nearest first, `a_point_is_read_once_nearest_first`; over 15° is too steep,
  `a_slope_over_fifteen_degrees_is_too_steep`; the plate lies as the jumper heads, `the_plate_lies_as_the_jumper_heads`.
- A frame at the controls, hovering then flying, the land read, asks for no memory: `a_frame_at_the_jumper_s_controls_asks_for_no_memory`.

## Why so

In the frame, not in the screens: egui draws after the frame, cannot cut what it draws to the glass nor be hidden by the cockpit, and asks for memory each
frame. Marks projected on the CPU, few hundred a frame: the frame's eye is known there to the bit, and a mark on the window keeps its width in pixels.

## Cost

Some 400 to 500 marks a frame, 1,100 hovering (the mesh), of room for 4,096 (256 KB, kept), the glass's outline (128 corners) and its block; the letters'
picture 1,024 px wide, as high as its five sizes ask, two bytes a pixel, made again only as the window's width or the view's changes. The reader of the land,
some 6 MB, made the first time it hovers or flies; the relief's slots, 13 KB. Laid in 0.11 ms a frame hovering before the relief, 0.17 to 0.45 ms in flight,
in `desk/tests/hud.rs` beside other work; the relief in some 60 % of the edge's time more, 0.5 ms hovering as reading.

## State

Phases 1 to 3 written on 2026-12-22 (the owner: "Alright start building it!", "Start phase 2", "Start phase 3"; on phase 2, "a good start, we'll have polish
pass at the end of plan"). Seen in pictures by `desk/tests/hud.rs` (`out/hud-*.rgba`, 1584 by 861) from the pilot's seat on world 3000, in hover (low, 31 m
up), flight (fast, slow, turning) and space. Not yet seen in the window by the owner. Not yet: phases 4 to 7 and the polish (part 12 of the plan); a slope's
limit from the jumper's own rule; in fast flight low over the land, the first minute's line under the heading is left out; letters stand upright on the
window, not laid slant on the glass; where a mark meets the dash's edge it may shimmer by a pixel.

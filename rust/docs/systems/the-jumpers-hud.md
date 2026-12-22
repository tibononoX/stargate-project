# The jumper's HUD

## Job

What the jumper's glass shows the one at its controls, collimated: lit on the glass where the view through it ends, laid over the world as far as the eye
sees, as the second round of its mockups shows it ([its research and mockups](../../../docs/jumper-plan/14-hud.md), its pick `edge.html`). Its phases are
[part 12 of the plan](../../../docs/rust-plan/12-the-jumpers-hud.md); phase 1 is built: the rail along the glass's edge, the mode's tab and the throttle, the nose, where it goes, the
speed and the height beside the nose with their companion.
**Not its job**: the flight it tells of ([play](play.md): `sim::ship`, `sim::aloft`, `sim::drive`); the windshield's own signs, drawn with the jumper ([the
jumper](the-jumper.md)); the screens and menus over the view ([screens](screens.md)).

## Owns

- `draw/src/hud.rs`
- `draw/shaders/hud.wgsl`
- `draw/shaders/pass/hud_corners.wgsl`
- `draw/shaders/pass/hud.wgsl`
- `desk/src/hud.rs`
- `desk/src/hud_edge.rs`
- `desk/src/hud_painter.rs`
- `ui/src/letters.rs`
- `desk/tests/hud.rs`

**Door**: `draw::hud`: `Block`, `Mark`, `Hud`, `BLOCK`, `MARKS`, `GLASS`, `LETTERS`, `MOST`, `CORNERS`; `Scene::hud_put`, `hud_has`, `hud_told`. `desk::hud`:
`Lens` (`turned`, `on_window`, `way`), `Pane` (`at`), `Hud`, `POINTS`, `SIZES`; `Flown::hud_marks`. `desk::hud_edge`: `Rail` (`of`, `at_across`, `at_up`), `Mode`,
`Flight`, `Laid`, `edge`. `desk::hud_painter`: `Painter` (`begin`, `line`, `path`, `path_faded`, `ring`, `diamond`, `word`, `cap`, `wide`), `Pen` (`of`, `glowing`,
`faded`), `Ink`, `Align`, `Words`, `speed`, `height`, its colours (`GOLD`, `PALE`, `CYAN`, `BLUE`, `LIGHT`, `AMBER`). `ui::letters`: `Letters` (`of`, `wide`,
`advance`), `Letter`, `made`, `MORE`, `COUNT`.

Door sum: `3cf9b359`

## In and out

In: the jumper flown (`sim::flying::Flying`: its body, high up its own frame, in space its mode), the radio height (`Piloting::high`), the throttle set
(`Controls::throttle`), the planet's spin (`Piloting::spin`), the sea's level; the eye of the frame and how wide it sees; the glass's outline and the face it is
sunk in (`forms::jumper::hull::glass`, `face_surface`). Out: a list of marks (a line or a letter each) on the window, the pane's plane as the eye sees it and the
glass's outline on it, told to the scene each frame; the letters' picture once a window's width and a view's.

## How it is built

**On the CPU, each frame** (`Flown::hud_beat`, in `seen_beat` after the rest is seen): only from the pilot's seat or the co-pilot's, not from the chase view,
and only while its power is on (its brightness is the power's ramp). The eye is the frame's own (`dhd_hand::view_axes`, the chart's eye); the pane's plane and
the frame's face round it are kept in the jumper's frame and turned with it. The rail (`Rail`, for a seat on either side: the near pillar, then the sill
across) is the glass's outline seen in the face's plane, where the view through the glass ends: each point is put on the window, and the lines are laid a few
pixels inward of it, notched where the mode's tab rises, at the axis and twice up the pillar (`hud_edge.rs`). The nose and where it goes are ways at infinity
(collimated): the jumper's nose, and its velocity as seen against the land (in flight its horizontal part grown by `(R + h)/R`, high up its own frame's). The
figures are written into a buffer on the stack (`Words`), never a `String`. All sizes are by angle: 771 px a radian, the mockups' (`POINTS`), so they keep
their size on the glass however wide the view is.

**On the card** (pass `hud`, after `shafts`, onto the view, reading the depth; its lists and letters made as it is first put, `Scene::hud_put`, its program
waiting for them till then, and again in another view): one instance a mark, four corners (`pass/hud_corners.wgsl`): a line is
widened on the window by its half width, its dark edge and its glow, its ends mitred where pieces of a path meet; a letter is its box. Each corner is put back
onto the pane's plane for its depth (reversed, `0.05 / far`) and its place on the glass; the pixel is dropped off the glass's outline (even-odd, `hud.wgsl`),
and the cockpit's depth hides it where the frame is nearer. Lines have a soft core, a glow and a dark edge under them; letters are read from their picture's
cover and dark edge (`ui::letters`: Chakra Petch semi-bold, the game's, drawn by egui's own rasteriser at the four sizes asked, each with an edge of 2 px).

## What is modular

Another mark: a call to `Painter` (`line`, `path`, `ring`, `word`) in `hud_edge.rs`, or in the file of its phase. Another size of letters: `SIZES`.

## What must hold

- What marks the world is where the frame's own matrix puts its way, however the eye is turned: `a_way_at_infinity_falls_where_the_frame_puts_it`.
- From either pilot's seat, looking ahead, down and round, every line of the edge lies on the glass: `the_edge_lies_on_the_glass`.
- Speed and height are said as the second round shows them: `figures_are_said_as_the_second_round_shows_them`.
- A path's pieces meet, mitred: `a_line_s_corners_are_mitred_so_its_pieces_meet`.
- Every letter asked has its place in the picture: `every_letter_asked_is_drawn`.
- Sat in, powered, it is laid in hover, in flight and in space, and none with its power off: `it_shows_from_the_pilot_s_seat_in_each_mode`.
- A frame at the controls asks for no memory: `a_frame_at_the_jumper_s_controls_asks_for_no_memory`.
- Its pass reads no land: `every_renderer_asks_the_sight`.

## Why so

In the frame, not in the screens: egui draws after the frame, cannot cut what it draws to the glass nor be hidden by the cockpit, and asks for memory each
frame. Marks projected on the CPU, few hundred a frame: the frame's eye is known there to the bit, and a mark on the window keeps its width in pixels.

## Cost

Some 400 marks a frame, of room for 4,096 (256 KB, kept), the glass's outline (128 corners) and its block; the letters' picture 1,024 px wide, as high as
its four sizes ask, two bytes a pixel, made again only as the window's width or the view's changes. Not timed yet.

## State

Phase 1 written on 2026-12-22 (the owner: "Alright start building it!"). Seen in pictures drawn by `desk/tests/hud.rs` at 1584 by 861 (`out/hud-*.rgba`) from
the pilot's seat on world 3000, in hover, flight and space: the rail along where the view through the glass ends, the tab, the nose, the vector, the figures.
Not yet seen in the window by the owner. Not yet: phases 2 to 7 (part 12 of the plan); letters stand upright on the window, not laid slant on the glass; where
a mark meets the dash's edge it may shimmer by a pixel (the depth the edges' smoothing moves).

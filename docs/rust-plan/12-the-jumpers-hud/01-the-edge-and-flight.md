# 12, phases 1 and 2: the edge, and flight

Part of [12. The jumper's HUD](../12-the-jumpers-hud.md): what phases 1 and 2 were built as, and how they were checked. **Changed since** by the owner's notes ([part 7](07-the-polish.md)): the nose has no
mark, where it goes is a small point in brackets, speed and height are in a tab of the sill, and no mark has a dark edge ([part 6](06-the-land.md)). Below, "by the nose" is where they were.

## Phase 1

Built on 2026-12-22: [the jumper's HUD](../../../rust/docs/systems/the-jumpers-hud.md). Its pictures are drawn by `desk/tests/hud.rs` from the pilot's seat (`out/hud-*.rgba`).

- **draw**: the pass after `shafts` reading the depth; the program `hud` (one instance a line or a letter, widened on the screen, put back on the pane's plane
  for its depth and its place on the glass; a soft edge and a dark one; the letters from their picture); the block, the list and the glass's outline;
  `Scene::hud_put` when the letters are made, `Scene::hud_told` each frame.
- **ui**: the letters' picture, Chakra Petch (its semi-bold, the game's; the mockups' HUD is drawn in it alone) at the sizes asked, with a table of where each letter is and how wide.
- **desk**: each frame from the pilot's seat (none from the chase view, other seats or the power off): the eye in the jumper's frame, the glass's edge and the
  marks projected, the figures written, the lists told.
- **Docs**: a page, `rust/docs/systems/the-jumpers-hud.md`; MAP's jumper row; `play.md` and `the-jumper.md` point to it.

**Checked by itself**: the pass's place and its reads (the frame list's tests), the sight's guard (a pass of no land), no memory asked flying powered
(`desk/tests/memory.rs`, a new case seated at the controls), a mark at infinity landing where the frame's own matrix puts that way, the glass's edge inside the
glass, the figures' words, the letters' table. **By the owner**: how it looks from the seat, in each mode.

## Phase 2

The owner, 2026-12-22: "Start phase 2". In flight mode only (hover and space have theirs, phases 3 and 4); as `edge-flight` shows it (`edge.html`, `horizonLine`,
`track`), its numbers measured on the real view rather than on a picture's.

- **The horizon**: the level through the eye, square to the planet's up there (an artificial horizon: the land's own edge lies √(2h/R) under it, 1.4° at 2 km
  on 3000's world); a straight line on the window at any bank, cyan, 1.4 points; from 20 points past where it meets the near rail (a tick there, 18 points
  into the glass) into the glass to the window's far edge, turned so whatever the bank, upside down too; broken 92 points either side of the heading with a
  tick of 12 across each end, and across the speed and height by the nose where it meets them (no tick there); as bright as the mockup's gradient along it,
  .3 by the rail, .85 from .42 to .58 of its way, .2 at its far end.
- **The heading**: where the level part of its way meets the horizon, a cyan triangle 12 points under it and the heading in degrees from north, three
  figures, 34 under. North is the planet's pole (`Globe::from_map`), on the chart at the eye. Ticks every 10° where those ways are on the horizon
  (collimated: E is east), 4 points long, 8 under N, E, S and W with the letter 21 under the line; none in a break.
- **Its track on the land**: where it will be every 15 s up to 2 min, along its way over the land now, bent by how it turns now (the body's turn about the
  up), a line 120 m long across its way lying on the land: the land's own height there (a `world::worlds::Ground` of the HUD's own, raised to the sea), placed
  on the planet's ball as the frame draws the land. The minutes (1 min .95, 2 points wide, with "1 min · 1.8 km"; 2 min .45 with "2 min"); the quarters
  between at .6 only where 30 points from the line drawn nearer and from the next minute's. None where its ground is not held finely (no line off the
  land), behind the planet's edge, behind the hills and woods the sight knows (6.5 km round; a line as wide as it is long, no higher than its ground),
  past half a turn at the turn it makes now (the track would come back on itself), on the speed and height by the nose, or under the heading's figures: at
  speed the far minutes lie a few points under the horizon, where the heading is said. Where the first minute is not drawn, the farthest line before it is
  named instead ("15 s · 4.6 km").

**Checked by itself**: the horizon on the window is the level, a level way on it at any bank (`the_horizon_is_the_level`); it runs from the rail into the
glass from either seat at any bank, upside down too (`the_horizon_runs_into_the_glass_at_any_bank`, which fails with the line left unturned); a heading of
90° is east, north leans to the pole and east is to its right (`a_heading_is_from_north_toward_east`, `north_leans_to_the_pole_and_east_is_to_its_right`); a
line lies on the ball as the frame draws the land, 36 km off where the ball's own angles put it (`a_mark_lies_on_the_ball_as_the_land_is_drawn`); the
quarters chosen as the mockup's for its numbers (`the_quarters_are_chosen_as_the_second_round_s`); a turn bends the track the way it turns
(`a_turn_bends_the_track_the_way_it_turns`); a place past the planet's edge is hidden (`what_is_past_the_planet_s_edge_is_hidden`); no memory asked in flight
mode, its track read on the land in the frames told (`a_frame_at_the_jumper_s_controls_asks_for_no_memory`); pictures flown fast, slow and in a gentle turn
(`it_shows_from_the_pilot_s_seat_in_each_mode`, with the HUD's time a frame). **By the owner**: flown over world 3000 beside `edge-flight`.

Built on 2026-12-22 (`desk/src/hud_flight.rs`, `hud_track.rs`). Its pictures at 2 km over world 3000: at 304 m/s the lines past the first ridge are hidden
and the 15 s one named; at 41 m/s the quarters and "1 min · 2.5 km"; in a turn of 0.74°/s the track bent to its right over the two minutes. Flown low (45 to 127 m) toward hills at 200 to 290 m/s, in the memory test, every
line is hidden behind nearer rises, its ground still read. Laying the HUD
took 0.17 to 0.45 ms a frame in flight against 0.11 hovering, timed beside another session's work (not alone).

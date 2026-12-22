# 12. The jumper's HUD, built into its glass

Part of [RUST_PLAN](../RUST_PLAN.md). The owner, 2026-12-21: "a better UI and a HUD better built into the Jumper itself"; the pick and its second round in
[jumper-plan/14-hud.md](../jumper-plan/14-hud.md) (its pictures `edge-*`); 2026-12-22, on the second round with the path's lines made flat: "Alright start building
it!". It is phase 8's HUD ([06](06-the-phases.md), row 8), which the plan had said would "stay as they are" until the owner reopened it. Hours are guesses.

## What there is

- **Today's** (WebGL): five panes on the dashboard before each pilot's seat (`jumperHud.ts`, `hudPicture.ts`, `glHudPane.ts`), the target marked on the glass as
  Elite's (`navMark.ts`, `glNavMark.ts`). The pick leaves them on purpose: the HUD moves onto the glass and its edge.
- **The Rust game**: no HUD (`rust/docs/systems/play.md`, "Not yet"). It has what one is built on: the frame's passes after the smoothing (`draw/src/list.rs`),
  the cockpit drawn into the depth, the glass's outline (`forms::jumper::windshield::glass`), the eye from the seat (`desk/src/piloting.rs`), the flight's figures
  (`sim::ship::Body`, `sim::flying::Flying`, `sim::aloft::apses_of`, used by no screen yet), the game's two faces (`ui/src/look.rs`).

## How it is drawn, in every phase

1. **A pass of its own**, `hud`, onto the view after the sun's light through what stands (`shafts`): crisp, never smoothed over frames nor kept in their
   history, never spread as the sun's shafts.
2. **On the glass.** Every mark lies where its way from the eye meets the pane's plane, at that depth: what is nearer than the glass (the pillar, the dash) hides
   it as it hides the land, and each pixel is cut where the glass ends (its outline, as today's nav mark is), whichever way one looks.
3. **Collimated.** What marks the world (where it goes, the nose, the horizon, places, the path) is placed by the view's turn alone, so it stays on what it marks as
   the head and the seat move; what belongs to the frame (the rail, the tab, the displays) is fixed to the glass.
4. **No memory asked in a frame.** desk lays it out each frame into lists kept from frame to frame, told the card in one write; its letters are a picture made
   once (again when the window or the view's width changes) from the game's faces by `ui`; figures written a digit at a time. No egui each frame.
5. **Sizes by angle.** The second round's pictures are 1,584 px wide at 91.5° (771 px a radian): a point there is 1/771 of a radian here. Letters 20′ at least.
6. **Readable** (14-hud's research): a dark edge round every mark; a colour a meaning (gold the jumper and destinations, white names, cyan the land and what
   displays show, blue the frame, amber danger only); its brightness eased in and out.

## The phases

One at a time, each with its tests, then the owner's eyes; the next only on their OK.

| | Phase | Ends when | Time |
|---|---|---|---|
| 1 | **The painter and the edge**: the pass, its program, the letters' picture, the lists; the rail along the pillar and the sill (doubled, notched, its node at the corner), lit as the power comes up; the mode's tab with the throttle; the nose; where it goes; speed and height beside the nose with their companion (radio height in flight, height over the sea in hover, apoapsis in space) | seen from the pilot's seat in hover, flight and space; no memory asked flying powered; a mark at infinity stays on its way as the head turns; nothing drawn off the glass | 3 to 5 h. **Built** 2026-12-22, its tests run (rust/docs/systems/the-jumpers-hud.md); the owner's look from the seat to come |
| 2 | **Flight**: the horizon on the land out of the pillar's level tick, the heading under where it goes; the ground under its path every 15 s, the minute named with its distance | flown over world 3000 beside `edge-flight` | 2 to 3 h. **Built** 2026-12-22, its tests run (below); the owner's look from the seat to come |
| 3 | **Hover**: the ground's relief as a hologram on a beam out of the sill's middle notch, brighter higher, too steep hatched amber, the gate on it | set down by the gate beside `edge-hover`; the relief read without a frame slowed | 2 to 4 h. **Built** 2026-12-22, its tests run (below); the owner's look from the seat to come |
| 4 | **Space**: its path till it meets the ground (Kepler's; the drive counted, or said not), the X where it does, its apses; where it goes docked on the edge when off the glass | beside `edge-space`; a path into the ground marked before it gets there | 2 to 3 h |
| 5 | **Places and destinations**: the land's places (far from where one looks a diamond, near it a name and one fact), a destination docked on the rail when out of sight, the target kept | world 3000's places marked; the gate docked when behind | 3 to 4 h |
| 6 | **Displays**: H calls one out of the pillar, its rows on its spine; F held picks a row and runs its line to the world; the orbit's comes by itself, warned in amber first; the key, the dimmer | beside `edge-flight-display`, `edge-space-display`, `edge-flow` | 3 to 5 h |
| 7 | **The land's information** from the planet's making, in the rows (rock, cover, water, air) | the rows from world 3000's own numbers | 2 to 3 h |
| 8 | **The polish** (the owner, 2026-12-22, on phase 2: "a good start, we'll have polish pass at the end of plan"): what the owner sees from the seat in every mode, mended together | the owner's OK | as the owner's look asks |

**In all 17 to 27 h**, and the polish.

## Phase 1

Built on 2026-12-22: [the jumper's HUD](../../rust/docs/systems/the-jumpers-hud.md). Its pictures are drawn by `desk/tests/hud.rs` from the pilot's seat (`out/hud-*.rgba`).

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

## Phase 3

The owner, 2026-12-22: "Start phase 3". In hover mode only (the jumper not flying: hovering, or set down powered); as `edge-hover` shows it (`edge.html`,
`holo`), its sample relief made the land's own.

- **The beam**: out of the sill's middle notch (the one before the eye), 24 points wide there, 44 at the plate 50 points into the glass, .4 fading to nothing:
  bands across it (the painter draws lines, not fills). Fixed to the glass as the rail is: it moves with the notch on the window and is cut where the glass ends.
- **The plate**: the ground under the jumper within a radius by its height (25, 50, 100, 200 or 400 m, the least that is five times its radio height), its
  heading ahead (away from the eye) and its right to the right; laid as the mockup's, 400 points across, 96 deep, narrower behind (by .18), the land's height
  over the spot under it raised at the plate's own scale (true to its width, eased past 60 points). A mesh as the mockup's: 11 lines across, 13 along, each
  in 28 pieces, each piece as bright and as wide as its ground is high (.28 to 1, .8 to 1.5 points; its dark edge thin, .4 points, or the close lines read
  dark); its rim level, cyan, in four arcs (the mockup's gaps).
- **Too steep to set down**: where the ground slopes more than 15° (a guess: the jumper has no rule for it yet), hatched amber (never colour alone), and the
  rim amber beside it.
- **The gate on it**, where it is, gold, when it is on the plate; **the jumper** over the spot under it, gold, a dashed line down to a ring on the ground, as
  high over it as it is at the plate's scale (12 to 40 points).
- **Read without a frame slowed**: the heights are read on a grid fixed to the land (17 by 17 cells across the plate), 32 of its points a frame nearest the
  jumper first, each kept while its cell is the same (a world, a chart or a radius changed reads it again); the mesh is laid from them each frame
  (bilinear), none where a point is not read yet. The HUD's reader of the land is one, the track's and the plate's.

**Checked by itself**: a point is read once and kept, so many a frame, the nearest first, moved by a cell only the new ones, another radius all again
(`a_point_is_read_once_nearest_first`); a slope over 15° is too steep and one under is not, heights mixed between points
(`a_slope_over_fifteen_degrees_is_too_steep`); the plate's middle is under the jumper, its far side ahead, its right the jumper's, a rise lifts it, the gate
on its side (`the_plate_lies_as_the_jumper_heads`); no memory asked hovering, its relief read (`a_frame_at_the_jumper_s_controls_asks_for_no_memory`, a
stretch hovering first); pictures hovering low by the gate and 31 m up (`it_shows_from_the_pilot_s_seat_in_each_mode`, the HUD's longest frame told).
**By the owner**: set down by the gate beside `edge-hover`.

Built on 2026-12-22 (`desk/src/hud_relief.rs`; each mode's laying moved to `hud_modes.rs`, the track and the relief sharing one reader of the land). Its
pictures by the gate on world 3000: 2.7 m up, a plate of 25 m, the gate on its left, the ground there level; 31.6 m up, a plate of 200 m. Its 313 points
are read in 10 frames. Laid from its slots, the relief takes some 60 % of the edge's own time more (1,100 marks against 400); the longest frame hovering,
the land read, 0.50 ms for the whole HUD, no longer than one in flight (0.40 to 0.52 ms), timed beside other sessions' work (the processor at 93 to 100 %).

### Phase 3, what stands on it, in 3D

The owner, 2026-12-22, on phase 3: "a much simplified and generic version of the trees shows on the hover hologram. It'll need to show future structures too
so make it future proof, so it can seamlessly show what's around no matter what it is, and it needs to make it clearer if the jumper can land there or not.
Also, the "icon" representing the ship on it, should be a simplified jumper cylinder shape, matching the actual size ratio regarding its surrounding". On
the first pictures: "This is unreadable, make the trees plain not hollow, and make them actual 3d shapes like the jumper should, that hud hologram part
shouldn't be flat 2d but a 3d simplified representation of what's directly below the jumper", with a terrain hologram for reference ("More in line with
this, but with our own artstyle"). Built:

- **Whatever stands, told one way** (`desk/src/hud_stands.rs`): each thing as its foot and one of three forms, a crown on a trunk (trees: their model's
  leaves' box, its trunk), round (rocks, bushes, a fallen tree: their kind's ball), or a block turned so (what is built), with the word a landing is refused
  by. Its sources are listed in `around` alone: the trees near, the big things lying, the gate and its DHD. A thing of a new kind (a building, a ruin) is
  told there, and the hologram shows it and counts it.
- **Read without a frame slowed**: of the tiles near alone, a quarter of them a frame, kept to those near by their cells on the planet's lattice (over a
  face's edge, by their way); the tallest of each cell kept, on a grid half as fine as the heights' (some 100 on the block). The heights read as far as the
  block's corners (13 cells round, 529 points, 32 a frame).
- **The block** (`desk/src/hud_holo.rs`), as the reference: the land under the jumper cut out square, turned with its heading, seen in perspective from
  behind and over it (26°), fixed to the glass on the beam out of the sill's middle notch. Its top the ground on a 16-cell grid, each face lit by its turn
  (dark blue, too steep amber, the sea blue), its grid's lines bright cyan; its front wall gridded down to its floor, its floor's corners lit. Heights true
  to its width, eased past 60 points. No contour lines (the owner's rule against wavy contour patterns).
- **Solids** (`desk/src/hud_solids.rs`), lit, light cyan: a crown on a trunk (a cone when much taller than wide), a dome, a box; amber in the jumper's room.
  The gate's ring, gold. The jumper, gold, a cylinder as long, wide and tall as it is (9.11 by 3.61 by 2.75 m), its section a rounded box, lower at its
  nose, laid over all else so it is never hidden.
- **Faces in order**: the pass draws a filled triangle as a mark of its own (`draw/src/hud.rs`, its marks now 8,192 at most); faces and lines are laid far
  first, sorted each frame (`Kept`), a face turned away from the eye not at all, the grid's lines over the nearer of the faces beside them.
- **Can it set down?** Its room: something over 0.4 m in it (what is hard within a metre of its outline; leaves within its outline, a crown over its roof
  and half a metre not), ground over 15° or the sea refuses it. Its room drawn on the ground cyan or amber, and its word beside the beam: CLEAR TO LAND, or
  NO LANDING and why (TREES, ROCKS, BUSHES, THE GATE, TOO STEEP, WATER); none until all is told.

**Checked**: a tree, a rock, a block in its room refuse it, one beside it does not, nor a crown over its roof; the sea, a slope; the tallest of a cell kept;
the block as the jumper heads; a face turned away not drawn, the far first; a solid of each form; the jumper as wide as a dome as wide, a quarter as wide on
a block four times wider; pictures hovering low by the gate (clear to land at its own spot) and 31 m up; no memory asked hovering among trees; the
hologram 0.3 ms a frame (its block 0.1, what stands 0.1, its sort 0.07). **By the owner**: in the window.

### Phase 3, the trees by their own models

The owner, 2026-12-22, asked whether the trees' middle level could be shown ("They should technically be already in memory since we have them drawn in the
forest, the hud hologram would just need a "mask" to make it look holographic"), then: "Build the pass, but only for near trees anyway, not far ones". Built:

- **A picture of its own** (`draw/src/holo.rs`, `holoflat` and `holotrees`): drawn before the frame by a pass of its own, as the sun's maps are, from the
  block's own eye; its colour and a depth of its own, as large as the block is seen (in steps of 64 px). The HUD's pass lays it on the glass as a mark of
  its own (kind 3), between the block's ground and the jumper, read between its four nearest pixels.
- **The trees within 150 m of the jumper by their models' middle level** (the corners already on the card, read as the sun's near map reads them, their
  leaves and twigs cut the same): their foot where the block puts it, their reach turned onto the block's ways at its scale, their height eased as a whole
  (as much as their top is), so their shape is kept; lit by their turn and turned to the eye, light cyan, amber in the jumper's room. Farther trees, rocks,
  bushes and the gate's ring: solids of their form, lit, into the same picture (`desk/src/hud_pictured.rs`).
- **In depth**: the block's ground is drawn into the picture's depth first, so what stands behind a hill is hidden by it; all of it is cut at the block's
  sides, as the reference's block is cut.

**Checked**: the picture's eye sees as the block's (a place falls at the same place of the window, the nearer nearer); a tree told where it stands, its
height eased as a whole, none past the sides, by runs of the pool's; pictures hovering low by the gate (34 trees by their models, clear to land) and 31 m
up (32 near by their models, the farther as cones); the pass 0.08 ms on the card low, 0.03 high; the HUD laid in 0.3 ms in the middle frame hovering low,
0.43 high (its solids no longer laid as marks: 1,600 marks, not 2,500). **By the owner**: in the window.

## Risks

- The hologram's trees are the tallest of each of its cells (some 100), not every tree: on the 25 m block a cell is 6 m; a thick wood shows thinner.
  Its programs are made as the game opens: till they are, nothing that stands is drawn on it.

- The depth the cockpit leaves is a hair aside each frame (the edges' smoothing): where a mark meets the dash's edge it may shimmer by a pixel.
- Letters stand upright on the screen, not laid slant on the glass: a little off where the glass is seen at a slant.
- Shared files with the phase 9 sessions (`desk/src/flown.rs`, `draw/src/list.rs`, `draw/src/programs.rs`, MAP): small edits, merged often.
- Phase 2: a line's ground is read by the land's exact rule at a point (`bedAt`), not on its triangles as drawn, and far land is drawn coarser: a line may sit
  a few metres off it, under a pixel at its distance. Each of the eight points reads another tile: two are read anew a frame, in turn, and one at once where
  it has moved 200 m or was not held; between, its height is kept.
- Phase 3: too steep is 15°, a guess, until the jumper has a rule for where it may set down; a lake's water is not raised (the sea's is), the relief
  shows its bed.
- Phase 2: in fast flight low over the land the first minute's line lies under the heading's figures and is left out (the farthest line before it named):
  for the owner's look, as the mockup never shows that case.
- No way to start in the pilot's seat from the command line: the pictures are drawn by a test that sits, powers and flies it (`desk/tests/hud.rs`); in the
  window, by hand.

# 12, phase 3: hover, its hologram

Part of [12. The jumper's HUD](../12-the-jumpers-hud.md): what phase 3 was built as (the relief, what stands on it in 3D, the trees by their own models), and how it was checked. **Changed since**
by the owner's notes ([part 7](07-the-polish.md)): every thing standing within 200 m is kept, not the tallest of each cell; the trees are drawn by their pictures, not their middle level, the small far ones
left out; a tree before the jumper is drawn before it; ground where it may land is green; the zoom is eased.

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

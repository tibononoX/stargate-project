# Its weapon bays (`src/tuner/ships/weapons.ts`, 2026-12-13)

## In the Rust game, since 2026-12-22

Asked by the owner with pictures of the show and of its drone: "focus mostly on the pods arms and the weapon bay", "Wepon#s bay is suppose to have 3 of these
drones on each sides", "Drastically lower the number of bars holding the drones, and make the more coherent in their shape and structure". It is in
`rust/forms/src/jumper/weapons.rs` and `weapons/`; the rest of this page is the web game's.

- **The panel**: the whole aft end of the lower fore plate, up to the channel over it (2.73 m round, where it stopped at 2.42). Its front edge slants, so it slips
  3.5 cm aft first, clear of the plate, then goes straight out, 0.5 m.
- **The drones** (`drone.rs`): three a side, one over another along the panel's curve: a yellow veined bulb under a cowl that runs back in five points, a dark neck
  in teal leaves, ten ringed arms drawn together aft; 53 cm long.
- **The rack** (`rack.rs`): two frames alike, one under the drones' necks, one under their bulbs: a post on the arm's inner end, three level bars to the panel, a
  cradle on each; a rail at the posts' feet and one at their heads. Ten members a side.
- **Checked** by `rust/forms/tests/jumper_ways.rs`: on its way it goes through neither the hull nor a pod, shut or out.
- **Not done**: nothing in the Rust game opens the bay yet: no key asks for it (`Look::weapons` is 0 in `rust/desk/src/jumpered.rs`). The drones never leave.

## What the owner asked

- "The green area needs a cutout, like the pods, because it'll hold the weapon bay of the jumper (it can deploy and retract too, like the pods, independently,
  and it goes as far as half the deployed pods go)", drawn over the side just fore of the pod's panel. Asked, they chose: its front edge straight as drawn,
  out straight sideways (a drawer, no tilt), drone launch tubes in it, the ship kept under its 95,000 triangles.
- Then, over the first try: "That's how the drones should be mounted, not encased in a box like right now" (the drones drawn bare, held to the panel by thin
  mounts); "Make the mounts follow the curvature of the panel"; "make the weapon pod's arm hold it only on its low part, no up part. and make its arm wide as
  70% of the panel's length, and make it look more sturdy"; "Make the weapon bay open half less", then "make it open a bit more so the drones can be out with
  a bit of margin".
- To keep the ship under its triangles: "These can be just a texture, with the depth illusion with parallax or something", over the windshield's glyphs.

## What it is

- **The panel**: cut out of the fore plate (a notch in its outline, `WEAPON_PANEL`): its aft edge down the plate's own, just fore of the channel by the pod's
  bay; its top at 2.42 m round the hull, level with the pod's panel's fore corner; its foot at 1.65 m, where drawn; its front edge straight through where the
  owner drew it (`seamAt`), steeper than the face's lines. The face on the plate is cut along that edge (jumper.ts `cutBy`): what lies aft of it, most of the
  strip put back along its top, goes out with the panel (`FACE_OUT`); a thin sliver of the strip stays (`FACE_KEPT`). 13 cm thick, as a pod's panel.
- **The bay** behind it, cut in the base a ledge in from the panel's edge (`OPENING`, `weaponOpenAt`): from 1.754 to 2.392 m round, two corners the hull's
  section has anyway (no new strips), its floor 4 cm over the cockpit's floor, which reaches out to the hull under it; its back 1.12 m out from the middle,
  just outside the cockpit's wall (1.095); dark, the less lit the further in. Nothing of it is seen from inside the cockpit.
- **The drones**: seven, gold, each turned out of an outline (a fat front, a pointed tail), 0.6 m long, 9 cm thick, their noses forward (`DRONES`); in two
  staggered columns along the panel's curve, 8.5 and 20 cm in from its inner face, square to it; each held by a flat bracket square to the panel.
- **The arm**: one, along the bay's floor, under the drones only (`ARM`): three stages one on another, each narrower than the one under it, the widest 0.75 m
  along the ship, seven tenths of the panel's length where it meets it, 3, 2.5 and 2.5 cm thick; two ribs along the last's top, its foot up the panel's
  inner face. The middle stage goes half as far as the panel; all the way out each stage is still 16 cm in the one under it.
- **How far**: straight out of the side, just far enough for every drone to be out of the hull's side, round its whole section, with 5 cm to spare
  (`WEAPONS.out`, 0.435 m, reckoned from where the drones are), in a second, eased as the pods. On its own switch: "Its weapon bays out" in the viewer
  (`&weapons`, `&weapons=0.5`), with or without the pods.
- **Both sides** the same, the starboard one mirrored.

## The triangles it took

- The bay with its panel, drones and arm costs some 2,900 triangles both sides. To stay under 95,000: the windshield's glyphs are a picture now
  (windshield.ts `glyphOutlines`, glShip.ts `glyphPicture`, 2048 by 1756 pixels, some 1.2 mm each), their depth told by the way one looks at the frame (a
  ray marched through their 6 mm height: the top of one, its side, or the frame between them; the frame's face carries its place on the face's plane, its
  walls are left alone); the day's light (in the paint till 2026-12-29, its nooks' since: [the shade](../../rust/docs/systems/the-nooks.md)) on the nose's face and its pockets is worked out every 13 cm instead of 10 (jumper.ts `FACE_CELL`), on the floors of
  what is cut in the sides every 7 cm instead of 5 (side.ts `FLOOR_CELL`). The ship, shut, is 94,788 triangles.

## What is not done

- The drones never leave; they do not glow; the show's launch is not drawn.
- The panel's front edge is the owner's line as drawn; no source of the show was read for the bay.

## How it is checked

- `test/jumperWeapons.test.ts`: the panel where drawn and the face cut along its edge, shut nothing of the bay showing; out as far as the drones need with
  5 cm to spare, the panel met that much further out; the drones on the curve, clear of one another and of the hull out, their noses and brackets where they
  are; the bay clear of its walls, the cockpit's wall and floor, unseen from inside; one arm, none over the drones, its stages still in one another; the
  glyphs a picture, the frame's face carrying its place, its walls not glyphed. Thirteen faults put back on a copy, each caught (`faults2.py`, outside the
  repo).

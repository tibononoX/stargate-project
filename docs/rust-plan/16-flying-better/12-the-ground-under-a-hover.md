# 16, part 12: the ground under a hover

Part of [16. Flying better](../16-flying-better.md). **Asked by the owner on 2026-12-29**: "little fix need for the hover hologram showing the ground beneath the ship / I think we need to rework the visuals a bit, make it look less "blocky", with gently fading edges and a better visual clarity / In the tel'tak it actually clips through the UI, and I think the tel'tak should display those informations differently anyways (maybe an actual menu with a flat map on it, just an idea?)". Shown the mockups: **"Build them"**; and, that day: "Oh and make sure the correct models are displayed in holo for the ships too (make it "native" so it works for later ships too)".

**Mocked up** that day: [`hover.html`](hover.html), its drawing in `hover/mockup.js` ([the jumper](hover/pictures/jumper.jpg), [where it may not land](hover/pictures/jumper-refused.jpg); [the Tel'tak](hover/pictures/teltak.jpg), [where it may not](hover/pictures/teltak-refused.jpg)).

## What there was

One block for both ships: 16 by 16 flat cells, each of one colour, lines over all of them, walls down its four sides. What may be landed on changes a whole cell at a time, so it reads as squares; trees are glass balls. The Tel'tak's stands on a screen a third as high as the block needs, so it runs over the screen's title and frame.

## How it goes

- **The jumper: the same place on the sill, the ground alone.** Round, no walls, gone gently toward its rim; the ground smooth, its hills lit and rimmed with light; a thin grid, fainter outward. Where one may land is a soft green, too steep amber, water blue, each running into the next. Trees are soft crowns, amber only when in the ship's way. Under the ship its true outline.
- **The Tel'tak: a flat map on its own screen**, seen from straight above, the ship in its middle, its nose up. The same colours in its gold and dark red; too steep is hatched as well. It fills the screen and cannot leave it.
- **Beside its map, the ground from the side**: a cut from behind its tail to ahead of its nose, the ship over it as high as it is, since a flat map does not tell heights.
- **The ship in both is its own model**, the one drawn outside, as it is at that moment (its ramp, pods, wings, gear): a later ship needs nothing told for it. The ships that stand by are theirs too, in what stands' colour (amber in its way): the first flight showed the parked Tel'tak as a plain box.
- The keys, the reaches, the clear places and what is said of them stay as they are.

## The steps

1. The mockup, looked at by the owner: **done**, 2026-12-29, "Build them".
2. The ground drawn on the card as one smooth sheet between the heights desk reads (`draw/src/holo.rs`, `pass/holo_ground.wgsl`, `holo_land.wgsl`; `desk/src/hud_pictured.rs` `ground`), its fade and its lines in its shader, in place of the cells the painter laid: **built and flown**, 2026-12-29.
3. The Tel'tak's map and its side view (`desk/src/hud_modes/flat.rs`), the same picture seen from above: **built and flown**, 2026-12-29.
4. The ship's own meshes in both (`pass/holo_ship.wgsl`, `desk/src/switched.rs` `holo_drawn`, `shipped.rs` `outer`, `displays/deck/parts.rs` `outer`), the solid of three sections taken out: **built and flown**, 2026-12-29.
5. **Flown, its tests passed**, 2026-12-29: the first flight (2026-12-29) mended the ship's shape (a flat yellow lump), the trees before it (now let through), the Tel'tak's screen (laid for his own eyes, seen from others: `piloting::eyes_in` for both) and why one may not land (it lay on the coordinates). Both flown low and high, by trees, a slope and water, by day and by night. What the owner makes of both is awaited.

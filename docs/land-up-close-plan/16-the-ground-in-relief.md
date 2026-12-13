# Part 16: the ground in relief, near: displacement, the bulges, parallax

A part of [LAND_UP_CLOSE_PLAN.md](../LAND_UP_CLOSE_PLAN.md), its index.

The owner, 2026-12-13: "make a 'bulge' around it to show it's well anchored inside the ground. Maybe use parallax only for this and displacement
mapping? I wanted to add those things to the ground anyway", then "Start working on parallax/displacement mapping for the close ground in general,
that'll include the bulge at the base of the gate".

## What is there

- The land's finest points are some 2.4 m apart (quadtree.ts `LEAF`, depth 16, its 32 by 32 quads a piece), drawn within 200 m (`finest`) and
  wherever a piece is nearer than 4 times its side (`K`). Too coarse for anything under a few metres: a berm, stones, ruts.
- The ground walked on (land.ts `groundAt`) follows those triangles exactly, worked out on the processor from the same formula the card's
  pieces are made from (terrainGlsl.ts `landAt`, land.ts `landOf`): one's feet, the grass (its tufts' heights are `groundAt`'s) and the land agree.
- The ground's painted textures (groundPaint.ts) hold each material's height and slope, read for the light only (`groundOf`'s tilt).
- What stands on the ground takes its colour at its foot (foot.ts), but meets it at a line: the gate's ring, the DHD, the rocks.

## The design

1. **Finer near the eye.** Five more depths than `LEAF` (17 to 21: points 1.2 m to 7.5 cm apart), by `K`'s ranges alone (within some 154, 77,
   38, 19 and 10 m of the eye on the trial's planet; `finest` stays `LEAF`'s); in phase 1 only where the ground has relief of its own (the bulges:
   glTerrain.ts `finer`), so they cost nothing elsewhere. They never work out the land again: their heights are the
   finest triangles' (three `landAt` a point, as `groundAt` reads them) plus the ground's own relief R. So the land drawn, the ground walked on and
   what stands on it still agree to the millimetre, and nothing of the land's own changes.
2. **R, the relief added**, one formula on the card and the processor (integer noise, the same bits in both): faded by a piece's spacing, so
   coarse pieces never alias it; `groundAt` adds it whole.
   - The bulges (phase 1): a low berm along each of the gate's legs where its ring goes into the ground, three to six times narrower inside the ring;
     a low mound round the DHD's feet; ragged. Each world its own, from its seed, in the world's block (bulges.ts `BULGE_RANGE`): at the gate 2.5 to 7 cm
     high and 6 to 13 cm wide, one face up to a third higher than the other; at the DHD 1.5 to 4.5 cm and 5 to 10 cm (the owner: "smaller, and
     procedural so it changes for every world", "it shouldn't spread that much on the inside of the gate"). The grass on it too (turf.ts).
   - The ground's own, by its material (phase 2): stones and grit over scree and bare rock, ruts and a trodden crown on a path, ripples on sand,
     litter's hummocks, a few centimetres; none under snow but its own.
   - A mound round each rock sunk in (phase 3), so the rocks sit in the ground rather than on it (foot.ts `SINK`).
3. **Parallax** (phase 4): within some 10 m the ground's painted heights give its look depth finer than the mesh's 15 cm (pebbles, cracks), at
   most 8 steps, the two strongest materials' biggest size alone, as part 15 plans for the snow's footprints.

## What it costs (guesses, to be timed)

Some 4 by 12 more pieces near the eye, 2,000 triangles each (about 100,000 more drawn, a 4.8 m piece made about every second when running); three
`landAt` a point for the finer pieces (made a few a beat, never while drawn). Parallax: at most 0.2 ms at 1920 by 1080.

## Phases

1. The finer depths and the gate's and the DHD's bulges. **Done** 2026-12-13 (1df633e): five depths, only round the bulges; the walked ground, the
   grass and the gate's dirt line follow them; tested (bulges.test.ts, terrainGround.test.ts). Not yet timed on the owner's card, nor seen up close in a picture.
2. The ground's own relief by its material.
3. The rocks' mounds.
4. Parallax in the ground's textures.

One at a time, each with the owner's OK; each timed with frameProfile.mjs before and after.

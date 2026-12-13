# Part 16: the ground in relief, near: parallax, the berms and lips, its materials

A part of [LAND_UP_CLOSE_PLAN.md](../LAND_UP_CLOSE_PLAN.md), its index.

The owner, 2026-12-13: "make a 'bulge' around it to show it's well anchored inside the ground", "Start working on parallax/displacement mapping for the
close ground in general", then "pure displacement should be avoided as it tanks framerate, and for the gate's bulge too", and, with a game's parallax
ground as the example (chunky stones, deep gaps, crisp shadows in them): "I'm not aiming for photorealism, but controlled layers of detail that adds
to the world" (docs/LOOK_RULES.md).

## What is there

- The land's finest points are some 2.4 m apart (quadtree.ts `LEAF`), the ground walked on their triangles (land.ts `groundAt`). Never moved finer:
  five finer depths near the eye were built (1df633e) and taken out again for the frame rate.
- The ground's textures (groundPaint.ts): 11 materials (8 till phase 4), 2 variants each, painted in code by the card for each world, laid at three sizes in hexagons;
  each layer its brightness, height and slope. The land's pixels take each place's two strongest materials (glTrial.ts GROUND_LAY).

## The design

1. **Relief in depth by parallax** (phase 2): each pixel follows the view under the surface through its two materials' heights at the middle size
   (groundPaint.ts `DEPTH_SIZE`, its stones some 30 cm; sand's ripples at the smallest), each a decimetre or so deep at most (`DEPTHS`: scree 14 cm,
   rock 10, snow 8, earth 5, mud 4, litter 3, grass 2, sand 1.5), and reads its textures where the view meets them; then follows the sun back up from
   there: what stands between takes the sun, the sky's light is left (`PARALLAX`: 14 steps, 6 looking straight down, 6 towards the sun). Within a
   setting's reach (detail.ts `parallax`: none in Low, 6, 10 and 15 m).
2. **What stands up from the ground, in the same parallax** (phase 3): the view starts as high as it reaches there and goes down through it.
   - The berm round the gate's legs, little of it inside the ring, and round the DHD's feet (the line round them as it stands): each world its own, in the
     world's block (bulges.ts `BULGE_RANGE`: at the gate 2.5 to 7 cm high and 6 to 13 cm wide).
   - A lip round each near rock sunk in (mounds.ts): as high as it lies deep, as wide as it is big; the nearest 96 in a block of numbers, binned in a grid
     round the eye, so a pixel looks at the few beside it alone (the land's shader has no texture unit left: see "Texture units" below).
   - The shade where the ground meets the gate's legs and the DHD's feet, on the ground (bulges.ts `contactAt`) and on the stone (foot.ts `CONTACT_STONE`).
   - The gate's and the DHD's foot colour the ground the land draws there (foot.ts `landsGround`), not a rock's foot's.
   - The painted heights in several sizes each (groundPaint.ts PAINT_FS): stones with rough tops and smaller ones in their gaps, pebbles and grit in the
     earth, twigs and needles in the litter, blades in the grass, facets and pits in rock, scoops in snow, pebbles in sand, lumps in mud.
3. **Its materials** (phase 4): what makes the ground believable at one's feet, in our look.
   - Height blending: where two materials meet, the higher of them shows (sand between stones, soil between grass clumps), not a blur of both.
   - Wetness: wetter ground darker, its hollows first, by its climate's rain, near its water; a soft sun glint on the wettest.
   - Colour variation at several sizes (some 2 to 30 m): its tone and warmth, damper and drier patches, broad and soft (no marbling).
   - More materials: dark organic soil under woods and in wet places, gravel on steppes and badlands, a dry crust on deserts, each painted its own way.
4. **Later**: a fourth, finer size of the textures near; relief at two sizes at once. To be timed on the owner's card first. No small debris scattered
   near (twigs, pebbles, sprigs as things: tried in phase 5 and taken out, the owner: "keep bigger stuff in forests like fallen trunks, logs etc, not
   individual branches"); the woods' fallen trunks bigger instead.

## Texture units

The land's program reads 17 textures (vertex and pixel shaders together; 16 a stage is what many cards allow). Anything more the land reads goes into an
array it has (the ground's textures take new layers there) or into a block of numbers, never a new texture.

## What it costs (guesses, to be timed)

Parallax with its shadows: some 20 texture reads a pixel within its reach, none past it; some 0.3 to 0.6 ms at 1920 by 1080. Height blending, wetness and
colour variation: a few operations a pixel. New materials: 2 layers each in the ground's array (some 1.3 MB each with its smaller copies), painted once a world.

## Phases

1. The berms, by a finer mesh. **Done** 2026-12-13 (1df633e), then **taken out** (the frame rate): the berms by parallax in phase 3.
2. The ground's relief by its material, in depth (parallax). **Done** 2026-12-13 (1639df0); deepened, at the middle size and shading itself in phase 3.
3. What stands up from the ground in the parallax: the berms, the rocks' lips, the contact shade. **Done** 2026-12-13; tested (bulges.test.ts, mounds.test.ts,
   groundDepth.test.ts, foot.test.ts). Not yet timed on the owner's card.
4. Its materials: height blending, wetness, colour variation, more materials. **Done** 2026-12-13: humus, gravel and a crust, each laid by its covers in
   patches some metres wide (`PATCHES`), mud on wet flat ground; the higher of two showing where they meet (`BLEND`), their colours so, the near ground's
   own detail kept; wetter ground darker, hollows first, a soft sun glint (`WET`); tone and warmth over 2.6, 11 and 29 m (`VARY`). Tested
   (groundMaterials.test.ts). Not yet timed, nor seen on a desert or a steppe.
5. Debris on the ground: built 2026-12-13 (the scene's small things at their smallest, by patch and cover) and **taken out** the same day at the owner's
   word. Kept: the woods' fallen trunks some 1.3 to 7 m long, some 45 a hectare (thingPlaces.ts; 0.9 to 3.3 m and 34 before); a small stone's foot
   no higher than a third of it (foot.ts FOOT.pebble: the ground's colour had covered pebbles whole).
6. A finer size near, relief at two sizes (with the owner's OK, after timing).

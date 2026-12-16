# 12. The water near: lakes, rivers, salt flats

Part of [the biomes plan](../BIOMES_PLAN.md), its phase 4: how it works. What it checked and left is in [part 09](09-what-each-phase-did.md). Code in
web/src/tuner/camera unless said.

**The cause of the dry disc.** The planet's map had its lakes, rivers, salt and gravel, and the land near read none of them: painted from afar alone, they
went as one came near. Now the land itself is made from them, so that they are one thing from space to a man's height.

## What a tile of the map says of its water (globeMap.ts `tileOf`, its card's twin tileGlsl.ts)

| Number | What it is |
|---|---|
| Surface | Its sea's level (0), its lake's, or none. A lake is level all over (`lakeAt`: its own cells' level alone). At its end its surface falls away under a sill of land that holds it (`LAKES`), so that water never ends in the open |
| Salt, gravel, loess | As before |
| Its rivers | For each of the three nearest, once: how far off its middle (m, signed), half its width, its bed's height, how much of a river it is yet (`besideAt`; from its source to its whole width in 3.5 km, `HEAD`), its number; by its mouth, which one it runs into and by which side |
| Calm | 0 on a lake, 1 clear of it: how far its land is held down to it |

**Why a river is kept as a distance, not as a picture.** The finest cells are some 330 to 640 m wide. A river 3 m or 3 km wide is then as sharp as the
ground's own points; a share of each cell could show none under a kilometre.
From one cell to the next a river is known by its number (`stem`, since 2026-12-16; [DETAIL_PLAN](../DETAIL_PLAN.md) phase 1): a place blends each river's own numbers over the nine cells round it, as much of a
river as the share of them that know it (`KNOWN`), and keeps the four nearest. So none is gone all at once: matched by how far off they were, as before, a third river had the land tear in walls to 750 m high.

**Rivers meet, they never cross** (the owner, 2026-12-16: "they merge at a confluence and continue downstream as a single channel"). A stream ends at the first river it meets on its way, its bed
that one's there, its water that one's from then on (valleys.ts `twigsOf`, `crossing`); one in twenty ran over another before. At its mouth its water comes down to the other's level over the last
220 m (`RIVER.meets`), and ends in the first of its channels it reaches: nothing of it on the far side (nearWater.ts `keepOf`).
A river that begins where a finer stream already runs is that stream going on, at least as wide as it comes (`Fed`, `chordsFed`): it began as nothing, its bed dry for a kilometre under a full stream.

**A hollow lower than the sea** is land, or its own lake, never the sea's level drawn flat over it: the sea is held back from it by a sill (`SEA_OVER`), and
each place knows whether its sea reaches it (land.ts `seaAt`; the card's `sealess`). No beach there.

**A district's small lakes** take one level each, its ground's at its own middle, and hold the ground round them to it (shapes.ts `lakeGround`).

## What its water makes of the land (nearWater.ts: one rule, the card's and the processor's)

1. **Its land over its water** (`overWater`): what its relief goes by near a shore, the lake's as the sea's.
2. **Its banks** (`banksAt`): a river's plain at its bed's height; its hills rise from it over 800 m and two widths, down to about their lowest by the
   water: a brook runs in a valley, never in a trench through a hill. A salt flat is flat, and its hollow's hills come back by degrees above it, over 10 to
   150 m up (globeMap.ts `SALT_SIDES`: a tenth of its salt's share, too little to see), so that it ends on a gentle rim.
3. **Its bed and its water** (`waterOn`): cut into the ground, deepest in its middle, its edge shallow enough to wade in (no steeper than 1 in 3). Others
   part round islands.
4. **Too narrow for a piece of the land**: none of its bed is cut there, and each pixel draws it all the same (riverPixels.ts, since 2026-12-16; [DETAIL_PLAN](../DETAIL_PLAN.md) phase 2). Each point of a piece
   keeps the two rivers nearest it: how far off each one's middle it is (signed, so that a river passes between two points even when it is far narrower than they are apart), its width, its threads, which it is. The
   pixel works out its water, its bars and its banks from those by the same rule (`riverBed`), and what is narrower than it goes into its mean (`riverLook`). Before, it was a share of each point: a
   brook of 8 m of water was a stain of 13 from 800 m up and of 6 from 10 km, and a braided river a string of beads.

**Its bends** (riverBends.ts, 2026-12-16). The map's cells are 330 to 640 m wide: a river narrower than some 100 m had no bend there and ran as straight as a
canal. So the rivers alone (their offs, widths, beds and threads: `bent`) are read a little aside of the place, by the planet's own noise in six sizes from
2,100 m down to 13 m (`BENDS`: 6 to 22 % of each). The same for every river, so that they still meet where they did; none at the edge of the map's faces.
The map itself is unchanged: its tiles, its stored copies and its picture from afar, within half a cell of it.

**A river in several threads** (`THREADING`, `threadsAt`; the owner's sketch, 2026-12-16). The water follows the river: it parts round a long island tapered at both ends and joins
again, and **no arm runs aside into the bank and stops** (so the first try did, its threads taken from a noise that knew nothing of the river's way: refused). So each thread is how far off the
river's middle it runs, by a noise ten of its half widths long, which hardly changes from bank to bank: it goes on all the river's length, and where two cross an island ends.
A braided one (`RIVER.braided`) has its main thread and one beside it, in a bed 2.5 times its width; its bars are up to 0.7 m over the water, all bare gravel (`bedGravel`): nothing grows on
them. One in several channels (`RIVER.branches`) has three, weaving the same way.

Each piece keeps, with its slopes, how deep its water is (under 0: how high it stands over it), whether that is a river's, its salt and its gravel (terrain.ts
`WATER_KEPT`, 32 bits a point); and, at its mesh's own points, its two rivers (riverPixels.ts, in the number beside, which no world used).

## What is drawn and done of it

- **Painted** (nearWaterPaint.ts), in the planet's own colours from afar: a change to one is a change to the other. Its bed seen through its shallows, wet
  ground and bare ground along it, gravel, the salt's crust. Ice where its season or its year is cold; a hand's depth of still water on a salt flat
  after its rains (`FILM`), where its rain has a season.
- **Nothing grows** in it, on its salt nor on its gravel (`BARRED`); glasswort alone on a salt flat's rim (`RIM`).
- **Walked on**: one wades in to 0.4 m, as at the sea; its ice holds; the jumper lands on it as on the sea. Steps sound in water, on ice, on salt, on gravel
  (hearing.ts `underFoot`).
- **The gate** stands clear of its rivers' valleys and 3 m over a lake at least (place.ts).

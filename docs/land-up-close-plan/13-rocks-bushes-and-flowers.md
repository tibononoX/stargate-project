# 13. Rocks, bushes and flowers: one place each, however far

Part of [the land up close plan](../LAND_UP_CLOSE_PLAN.md): part 10's phase 5 (R3, R4), built 2026-12-12 ("Yes, start on the rocks, bushes and flowers").

Before (part 10, what is wrong, 5): each drawn at random in pieces of 40 m round one, in full within 80 m, roughly to 270 m, what is small within 50 m: a disc
of things that walked with you, the land past it bare. Their colours the gate's whatever the ground: green moss on a desert's rocks, summer bushes in an
autumn tundra. The bushes in the land's light, black green beside the trees'.

## Where each is

`web/src/tuner/camera/thingPlaces.ts` is the rule, pure; the graphics card works it out (`treePlacesGlsl.ts` GROWN_FS, LIES_FS) and, for the tests and the
check, the processor: a change to one is a change to the other.

- **Two lattices of the planet's own** (part 12's). What is big, a rock, a bush, a log or a stump, one at most in each of the trees' cells (4 to 5.6 m);
  what is small, ferns, stones, tufts, flowers, mushrooms, in cells a quarter as wide. Nothing goes by the chart or by who looks.
- **Which, and whether.** A cell's own numbers say where in it a thing may be, which and how big; its place, whether it is there: rocks in fields over hundreds
  of metres, more the steeper the ground up to where none would stay; bushes in patches, more of them among trees; flowers in drifts; ferns, logs and
  mushrooms where the woods are; none of what grows on ice, on bare rock or on sand.
- **As many as there were**, ground by ground, over eight places of each (a hectare of meadow: 95 bushes, 97 before; 27 rocks; 290 stones; 400 tufts; 560
  flowers). New: a few great boulders among many small rocks, to 4.3 in size (2.2 before).
- **Clear of one another.** What is big stands in no tree, in no other, nor before the gate; each lies on the ground walked on.
- **Told as its ground is**: its cover, its half of the planet, its year's warmth and its swing to an eighth of a degree, and how snow lies there (with the
  season, never over the trees' limit, always where no summer melts it). A whole degree was too coarse: in a tundra at -0.8 °C some rocks were snowy and others not.

`glLattice.ts` is what asks the card for a block, reads it back without waiting and keeps it: taken out of `glWoods.ts`, the trees' and these alike. One program
makes all three lattices, the land's own rule in it being most of its compile. In the page (`compareThings`), on five grounds: of the
23,258 of a block 5 at most that one of the two alone has, feet 4 mm apart at worst.

## Each at its size on the screen

`glThings.ts`, `thingsGlsl.ts`. A thing is its **model** while it is seen some 25 pixels across (thin ones, flowers and tufts, some 11), then a **speck**: one point of
the card's, showing a picture of itself, down to a pixel. A big bush goes to some 2 km, a boulder to the slider's end, what is small to 250 m (50 before).

- **The pictures.** Each kind seen from 8 by 8 ways over its ground, 32 pixels square, painted once by the card from the model; its two of the world's colours apart
  (leaves, rock, grass, moss, bark), so that one picture does for every ground and season. Lit by the land's own shader as the model is.
- **Three at once**, by how near each is to the eye's way (as the trees' impostors): with one alone each gave way to the next at once. The three chosen along the
  eye's way: cut the other way, near the sheet's corners all three were seen level with the ground, where a flat flower head is nothing.
- **As much colour as the models**, all of it added up over the same views, pictures against models: bushes 101 %, stones 100, flowers 92 to 94 (they began at 54).
  What was lost, for whatever else is drawn as small points: a pixel hardly covered is given one of its four samples, *always the same one*, near its edge, so what
  lay at a point's very edge went (half a pixel more round each point cures it); the card rounds to the nearest quarter (an alpha a little more or less at
  random, as much on the whole); a flower lit by its head and stalks mixed turned from the sun; a picture's shade looked up in the middle of the thing is its own shadow.
- **Only what is seen is sent**: each tile's the widest first, so that of one far off only those wide enough are drawn (150,000 points a frame, then 55,000).
- **In the trees' light** (canopy.ts): bushes and ferns, darker low down. Tufts take the grass's own colour there, moss a greener one; a desert's rocks have none.
- **Shadows** from all of what is big near one, its bigger bushes and rocks to 170 m as before, ferns within 50 m; what stands before the gate's lights hides them.

Nothing of them is in the ground's paint past their end (R4): with them or without, the mean colour of any band of the view changes by about one part in 255, 1.6 at most.

## What it costs

The owner's card, Direct3D, 1584 by 835, High, ms a frame:

| From | The things | The whole frame before | after |
|---|---|---|---|
| on foot at the gate | 0.32 | 8.4 to 9.2 | 6.1 to 6.3 |
| on foot in a meadow | 0.33 | 6.8 to 8.4 | 6.4 to 6.6 |
| on foot in the woods | 0.4 | 9.3 to 9.6 | 10.0 to 10.3 |
| 60 m up | 0.25 | 6.0 to 7.6 | 6.7 to 6.9 |
| 120 m up | 0.25 | 6.0 to 6.3 | 6.5 to 6.6 |
| 1 km up | 0.12 | 9.6 to 9.7 | 9.7 to 9.8 |

(Read again that evening on the land brought down to the Earth's height: 0.35 on foot at the gate's new place, 0.25 to 0.5 from 120 m, 0.1 to 0.4 from 1 km up, the same view one or the
other from one run to the next: the card's timer then counts the end of the land's work with theirs.)

Its share was 0.3. With Vulkan 0.17 on foot. All of Play in 3D's programs compiled from nothing: 14.8 to 15.1 s, 14.6 to 15.3 before. The processor: a block gathered and
sorted 1.1 ms, as new ground comes in; what is near listed again every 2 to 5 m, a millisecond; 120 frames a second running across country, as before.

**The slider**, Graphics > "Rocks and plants, how far" (detail.ts `things`): 3 km by default, 1 in Low, 2 in Medium, 5 in Ultra. "Near land, how far" is now "The ground's
fine look, how far": nothing is made piece by piece in it any more.

Looked at: ten grounds from 2 to 1,500 m up, by day, at dusk and at night with the gate open; climbing from 2 m to 1.5 km, what they show lessens all the way, no step.

## Gone

The pieces of 40 m and their lattice in space (cells.ts, land.ts `pieceIn`): what stands anywhere is now on the planet's faces' lattices. ?terrain=old keeps its ground in
pieces, and has these things on it.

## Not done, not checked

- **Their models are as they were**, flat-faced, a rock's moss whole triangles: beside the trees they look plain now. Redrawn in the trees' style, they would be painted into
  their pictures by themselves.
- Firefox; a weak card; 1440p and 4K, where the models reach farther.
- What is small ends at 250 m whatever the slider says: ferns, the widest, are some 4 pixels there, and go one by one.

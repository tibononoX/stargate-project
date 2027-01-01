# 10. A cliff, its arch and its needle, made whole

Part of [the coasts' plan](../37-coasts.md), **a proposal, nothing built**. Marks: [part 12](12-choices-risks-sources.md#marks). Our land is one height a place: it can be a wall, never a roof. What hangs over or is gone through needs something else. This part says what, so that the cliff, what stands before it and what is hollow in it are one rock, from orbit to one's feet. **Every figure of ours here is a first number to try.**

## Three ways we have already, and what each is for

| The way | Where it is today | For the coast |
|---|---|---|
| **The land as a wall, its face found by each pixel** | Canyons' walls: `world/rules/canyons.wgsl` lays the wall on the land's points, four points wide at the least; `rockWalls.wgsl` lets each pixel go into it to blocks, beds and ledges, by the stone. No triangle more [C; D: the ground's part 41] | **The cliff itself**, all of it: hundreds of km a world. Its lip, its foot, its bays and points, its hanging valleys |
| **A solid standing on the land** | Rocks: forms with their own light, stood on and walked under; an arch of 8 to 34 m exists (`forms/src/rocks/arches.rs`) [C] | **What stands free**: the needle, the stack, the stump, a thin arch's leg and span, fallen blocks |
| **A hollow under the land** | Caves: two sheets, walls from a field, the hole in the land where it lies between floor and roof [C; D: the caves' plan] | **What one goes into or through**: the sea cave, the cleft's head, the blowhole, and a tunnel through a thick headland, which seen from the beach is an arch |

**The rule between the last two**: a headland thick enough to be land with four points to each wall (some 40 m and more at its foot) is land, and its arch is a cave with two mouths. Anything thinner is a solid standing before the cliff, its landward end sunk in the cliff's face as every rock's foot is sunk in its ground (`arches.rs` `DEEP`).

## One rock

What makes them one is that all three read the same beds [sum]:

1. **One table of beds a stretch of coast**: each bed's thickness, how far it has gone back, its tone; its upright cracks, two sets. Told from the seed and the rock, as the caves' `Build` is today (`forms/src/caves/build.rs`), by height over the sea so that a bed runs on level from the cliff into the needle.
2. **The cliff's pixels** read it where they read the canyons' beds now (`canyons.wgsl` `canyonBed_`, `rockWalls.wgsl` `rockCut_`).
3. **The solid** is built from it: a column, a fin or a fin with a hole, from which each bed goes back by its own amount and blocks between two beds and two cracks have fallen, as a cave's wall is built ([the walls' field](../27-caves/09-the-walls-field.md)), turned inside out: rock within, air without. The sea's notch is the softest bed, at the water.
4. **The cave's walls** are built from it already.

So a flint row, a ledge, a soft grey bed is seen at one height on the cliff, round the needle and inside the cave. That is what a photograph of Étretat shows, and what a rock model set before a painted wall never does.

## The solid: coarse triangles, the cliff's own pixels

A needle 70 m high and 20 m through has some 4,500 m² of face [sum]. At the caves' cells of 0.25 m that is 140,000 triangles, for a thing mostly seen from a beach 200 m away: too many.

**Proposed**: its triangles from cells of 1 m (some 9,000), of 0.5 m within 60 m of the eye (36,000), a rough one of 240 from afar as the rocks have; **and on them the very pixel program the cliff's face has**, which finds blocks and ledges up to a metre deep by itself. Then its skin is the cliff's skin, to the pixel.

**This is the plan's one thing not known to work**: that program is written for the land's own pass (`made/pass_pack.wgsl` `rockMet_`), and a solid is drawn by another. **A trial of a day comes first** (step CO5): one needle of plain triangles beside a canyon's wall, drawn through it. If it does not carry, the fallback is the caves' way: the field's own triangles at 0.25 m near and the rocks' paint, which is known to work and costs triangles.

## From orbit to one's feet

| From | A beach | A cliff | Needle, arch, cave |
|---|---|---|---|
| **Orbit** | A pale, white or black thread, by its sand: the mean of its bands by their widths ([the shore](../20-the-ground/32-shore.md)) | A line of its stone's colour with its shade on one side, where the sun is low | Nothing: under a pixel |
| **30 km** | Its width; its spit, its lagoon | The wall as a band; bays and points; white at its foot | Nothing yet |
| **3 km** | Dune and berm as two tones, the wet band | Its beds as level lines, its hanging valleys as notches in its top, its foot's heaps | The needle and the stack as shapes (their rough triangles); a cave's mouth and an arch's opening as a dark patch the pixel paints on the wall |
| **300 m** | Cusps, weed line, gaps in the dune | Blocks, ledges, the flint rows; the platform and its pools | Their own triangles; the cave is made (caves are asked for within 2 km, `desk/src/caved.rs` [C]) |
| **One's feet** | Shells, stones, the drying edge | The notch; wet rock, weed and barnacle bands by height over the sea | The cave's walls, the light from its mouth |

**Nothing appears at a line** (the ground's rule for cliffs): the dark patch is painted exactly where the hole will be, with its outline, and the hole takes its place behind it. A solid's rough shape is there before its fine one. The wall is as wide as four of the land's points, whatever their spacing: **from 3 km a cliff of 100 m is drawn some 150 m wide at its foot**, a steep slope of 34° in its triangles [sum, from the ground's "no teeth"], and only its paint says wall. To be looked at from 5 km in the very first cliff's step; if it reads as a slope, the lip's shade is what to work on.

## Walking, falling, the water

- **The cliff**: one walks its top and its foot and falls off it, as it is drawn: it is the land (`sim/src/foot.rs` asks the land's height).
- **A solid**: stood on and walked under as rocks are (`sim/tests/met.rs` `an_arch_is_walked_under_and_stood_on` [C]); a needle needs only its column.
- **The sea at their feet** is World - Water's: the swell rising on a wall, white round a stack, the water inside a cave ([part 11](11-the-steps.md), "whose is whose").

## What it costs, to be timed in each step

| | A guess [M] | Timed in |
|---|---|---|
| A cliff filling the view | As a canyon's wall: 1.5 ms at 2560 by 1440 (basalt from the air, 2026-12-30 [D: the ground's part 41]) | CO2, alone, from its foot and from the air |
| A headland's solids | 0.3 ms: 50,000 triangles in view at the most | CO5 |
| Making a solid | 0.2 to 1 s of a job's thread, as a cave's field at 1 m | CO5 |
| The land's points by a cliffed shore | One more rule a point: under a tenth more of a coastal tile's making | CO2, and the shore's own cost first (CO1), which nobody has measured |

# 20, part 1: the ground as it is today

Part of [the ground](../20-the-ground.md). Read in the code of `rust-conversion` on 2026-12-23 (its docs first, then the rules they name). **The game was not
opened**: what follows is what the rules do, not what a picture shows; where a fault is only likely, it says so. Figures in ms are the game's own, timed by others.

## What it is made of

**Eleven materials, each painted by a rule** (`world/rules/made/inputs.wgsl`, `painted`): the card paints them from the world's seed when the world is made, a
layer a beat, 512 points a side with their half sizes (`draw/src/paint.rs`). Two layers a material, 22 in all, some 31 MB. A layer holds, at each point, its
brightness (one tone, no colour), its height, and its two slopes.

| | Material | What is painted | Its second layer | Deep (cm) |
|---|---|---|---|---|
| 0 | Grass | Clumps and tufts, blades lying over them | Other clumps | 2 |
| 1 | Earth | Clods, pebbles, grit, damper patches | Drier, cracked here and there | 5 |
| 2 | Litter | Leaves over one another, needles, twigs | Narrower leaves | 3 |
| 3 | Rock | Tilted faces, chips, pits, cracks, lichen | Other faces | 10 |
| 4 | Scree | Round stones, smaller ones and gravel in the gaps | More, smaller stones | 14 |
| 5 | Snow | Drifts, the wind's ripples, scoops, a crust | Small drifts for the ripples | 8 |
| 6 | Sand | Ripples steeper on their lee, a few pebbles, grain | Soft patches for the ripples | 1.5 |
| 7 | Humus | Crumbs, clumps, thin roots, pads of moss | More roots and moss | 4 |
| 8 | Gravel | Small angular stones, flat-topped | Coarser | 6 |
| 9 | Crust | A dry skin in plates, cracked, curled at the edges, flakes | Smaller plates, more pebbles | 3 |
| 10 | Mud | Smooth, wetter hollows, lumps | Dried cracks | 4 |

**Its colour** is that tone times one colour by the material: the soil of the cover there (darker for humus and mud, paler for crust and sand), the world's
stone, its litter or its snow, from the world's star, rock, biome and seed ([the land's colours](../../../rust/docs/systems/the-lands-colours.md);
`world/src/sky/seasons.rs`: three tones a cover, its plants', its canopy's and its soil's).

**How it is laid** (`made/groundPaint.wgsl`): each layer at three sizes, repeating every 1.7, 7.3 and 31 m, each turned; in hexagons, each reading the layer
from a place of its own, so that no repeat lines up; on three planes, so that steep ground is not smeared. A place takes **the two strongest of the eleven**,
the higher of the two showing where they meet. A size whose shapes are under a pixel is not read.

**What it adds near**: its relief seen in depth by parallax, with its own shade from the sun; crevices that see less of the sky; small stones of 1 to 12 cm and
cushions of moss told a pixel at a time (`littered.wgsl`, until the stones laid of [part 16](16-into-the-game.md)); its tone and warmth changing softly over 2.6, 11 and 29 m; a berm round the gate and lips round rocks.

## Where each lies

One rule for every world, by the place's covers (32 of them: `world/src/numbers/covers.rs`), read in `made/ring_paint.wgsl`:

| Material | Lies where |
|---|---|
| Sand | Desert, sand sea, beach |
| Grass | Where the cover grows it, never on bare covers |
| Litter | Under woods, near |
| Rock, scree | By the slope and the rock's line; scree and loose stones where a slope is too steep for soil |
| Snow | By the season's snow line |
| **Humus** | Jungle, tussock moor, heath, temperate rainforest and bog whole; taiga, woods, evergreen forest and tundra in part |
| **Gravel** | Badlands, high ground, frost-broken stone and fresh lava whole; steppe, mediterranean, the cold and polar deserts, lava plain and old lava in part; shores and river beds |
| **Crust** | Desert and dried sea bed whole; the cold deserts and savanna in part; salt |
| Earth | Whatever is left |
| Mud | Flat earth and humus where the climate rains over 1.1 m a year, in marsh covers, within 1.8 m over water |

Humus, gravel and crust come in patches 6.5, 8 and 9.5 m wide with crumbled edges; covers meet along the land's own hollows and rises.

## How it is kept

- **Near**: six rings round the walker, 2,048 points a side, from 3.9 mm a point (4 m each way) to 12.5 cm (128 m), painted from above, two to four tiles a frame, those too fine to be seen from so high left out.
  Three pictures a ring: its colour; its bumps' tilt, height and depth; how wet it is and how much of a wood stands over it. Some 320 MB with their tiles. Where
  a ring is read, nothing of the covers or the materials is worked out ([a world on the card](../../../rust/docs/systems/a-world-on-the-card.md)).
- **From 130 m**: worked out in each pixel, each frame.
- **From afar**: pages baked as they are seen, down to 0.24 km a point, what lies and what stands kept apart, 134 MB.

## What it knows of water and cold

- **Wet**: by the climate's yearly rain (from 1.1 m, whole at 3) and by water near; more on earth, humus and mud, less on rock, scree, sand and gravel, none on
  snow; hollows first. It makes the ground 0.76 of its colour and gives it a glint of the sun. **Nothing of it comes from the weather**: a desert is never wet, a jungle always.
- **Snow**: a line by the season's warmth.
- **Frost, ice on the ground, puddles, mud after rain, drought**: none.
- **Under a boot** ([GROUNDS](../../GROUNDS.md), the web game's): twenty surfaces and five that wet and cold make of them, for the footsteps' sound; what the Rust
  game's steps sound on was not found in this reading.

## Where it falls short

Read from the rules; the owner's own look at it comes first where they disagree.

1. **One cover, one soil.** A cover has its own soil colour, so a jungle's earth and a steppe's differ; but within a cover every bare ground is that one colour
   times a tone: nothing is redder on a drained rise, greyer in a waterlogged hollow, darker where litter rots, paler where salt or lime gathers.
2. **Thirty-two covers, four bare grounds.** Tundra, taiga, heath, bog and jungle floors are all humus; steppe, badlands, highlands, lava and the cold deserts
   all gravel. A lava field has no ground of its own; glacier ice has none; salt is the desert's crust.
3. **The second layer is not a second look.** It is read at the middle size everywhere, the first at the other two: earth's cracked layer and mud's dried one
   are part of every earth and every mud, wet or dry.
4. **Patches by noise.** Humus, gravel and crust lie in round patches of a set width; nothing says that fines lie in hollows and stones on rises, or that
   anything gathers in a lee.
5. **No state.** The ground of a place is the same at every hour of every year but for the snow line.
6. **Dry ground never shines**, wet ground always the same: with the new light this is where it will look wrong first.

## What it costs

The land's colour, ms a frame at 2560 x 1440 on a GeForce RTX 4060 Ti, 2026-12-23, after the speed pass of that day
([what was built](../13-one-flow-from-space/what-was-built.md)):

| On foot in a wood | A wet forest | A heath | A steep slope of snow | A jungle from 300 m | Wooded slopes from 200 m | Mountains from 60 km |
|---|---|---|---|---|---|---|
| 3.1 | 6.0 | 6.9 | **15.4** | 4.7 | **10.5** | 7.4 |

The whole frame ran at 44 to 84 a second in those views. That morning the same pass had taken 1.8 to 6.5 ms more than the day before, with the ground's own
work ([plant maker 22](../../plant-maker-plan/22-what-it-costs.md)); the speed pass took most of it back by not working out ground hidden under what stands on
it. What each part costs is in the table below (the plan's first step). Memory: 31 MB of layers, 320 of rings, 134 of pages for afar, beside 361 of the land's own pages.

### Part by part (G1, 2026-12-23)

Each part taken out alone, in one start of the game (`desk --tries`), the land's colour in ms at 2560 x 1440, world 3000 but the desert (world 66); what is under 0.1 ms is within what the same version gives twice.

| | Savanna, on foot | Wood, on foot | Moor, on foot | Desert flat, on foot | Steep scree, on foot | Wooded slopes, from 200 m |
|---|---|---|---|---|---|---|
| **The land's colour** | 1.5 | 5.5 | 5.0 | 3.0 | 14.3 | 8.1 |
| Kept ground: its depth, the sun's shade in it | 0 | 0.15 | 0 | **0.4** | 0 | 0 |
| of which the sun's shade | 0 | 0 | 0 | 0.25 | 0 | 0 |
| Kept ground: the crevices' sky | 0 | 0 | 0 | 0.1 | 0 | 0 |
| Painted anew: its depth, the sun's shade in it | not timed | 0.1 | 0 | 0 | **4.4** | 0 |
| of which the sun's shade | not timed | 0 | 0 | 0 | 1.9 | 0 |
| Painted anew: small stones | not timed | 0 | 0 | 0 | 1.2 | 0 |
| Painted anew: the three planes | not timed | 0.2 | 0 | 0 | 0.5 | 0 |
| The materials past 130 m | 0.15 | 0.4 | 0.4 | 0 | 0.2 | **1.3** |
| All that is painted anew | 0.15 | 0.5 | 0.3 | 0 | **7.0** | 1.5 |

So the kept ground's shades are worth 0.35 ms at the very most, on a flat desert that runs at 155 frames a second, and nothing elsewhere: **G2 is not worth its work**. What costs is ground painted anew: steep scree, whose
answer is to read it from the kept paint (a look the owner chooses, [what was built](../13-one-flow-from-space/what-was-built.md)), and the materials past the last ring seen from a little up. (The steep snow slope of
15.4 ms went with the mountains' move; read from the kept paint it took 4.1.)

## What binds any change

- Relief by parallax, never by the mesh (its points are 2.4 m apart). No marbled or contour-like pattern. No small debris as things. No grass painted on bare
  ground; what is still drawn is not painted as well. One ground at every distance: each kept picture the mean of the finer one.
- No world's own number in a shader's text. A new material is two layers more in the array, not a new picture bound.
- The 2D game's weather and ground rules, ported to `rules/src/ground.rs`, are what the weather plan replaces: nothing here stands on them.

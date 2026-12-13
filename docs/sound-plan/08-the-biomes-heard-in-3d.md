# The biomes heard in 3D, each from where it is

The owner's request (2026-12-13): "start transposing the 2D audio of biomes to the 3D game world, since it now has multiple biomes and day/night cycles",
then "You'll have to make sure it's localized too".

## What there was

Play in 3D played the 2D game's soundscape (parts 01 to 05) heard where the ear is (part 06), with one world's life:

- **One biome at a time**: the biome painted under the ear, whole. Its birds, insects and plants were heard all round as in the 2D game, from a
  2D scene's spots (left or right, so far), and changed at once when one crossed into the next cover.
- **Painted, not lived in**: each cover was heard as the 2D biome its ground is painted after. A stony desert, badlands, a polar desert and a
  cold desert are all painted after the 2D game's bare rock, so they sounded like it.
- **The server's hour**: its day and night were the server's moment. Play in 3D now has a clock of its own (dayClock.ts: held by ?hour=, faster
  by its pace), so a held night could sound like a morning.

## Phase 1: what lives and grows round the ear, from where it is (done 2026-12-13)

**The hour is the clock's.** The soundscape runs at the moment the 3D clock shows (hearing.ts `placeIn3d`, engine.ts `planetPlace` `time`).
Its sun is as high as the 3D sky has it (heavens.ts: the planet turning as the star map has it); its season and weather follow the same moment.
Life wakes and sleeps by that sun as in the 2D game (life.ts `activity`).

**Each cover heard as the biome it is.** Each cover now sounds like the 2D biome a gate standing there is in (biomeKit.ts `game`), not the one
its ground is painted after:

| Cover | Heard as |
|---|---|
| Stony desert, badlands, cold desert | desert |
| Polar desert | tundra |
| Beach | beach |
| Steppe, meadows | plains |

Where it is painted after that same biome, it keeps its season's look; otherwise it takes the 2D game's look for the season. The steps under the
feet stay the painted ground's (part 06).

**Heard from where it is** (lib/spatial/around.ts):

- **A ring of six sounds round the ear**, 12 m out and fixed to the land (`SIDES`, `RING`; audio.ts `hear3d`). Each is an emitter of the spatial
  scene, with its HRTF and two of the land's echoes. Turning the head turns the ring round it, as an ambisonic bed is decoded to loudspeakers
  (Resonance Audio's way). A sound from a way between two sides goes to both, at equal power. What goes into the ring passes through the planet's
  air as the rest of the soundscape does, under the gate's dips, at its volume (engine.ts Chain `placeAround`, its lanes).
- **The biomes round the ear** (`roundEar`): the land is looked at along 16 ways at 5, 14, 35, 80 and 180 m (log-spaced: a uniform crowd gives as
  much from each ring). Each biome found is weighed by how much of each side's land it fills. Its choruses and drones (a cricket field, the
  bees) count to some 200 m, the farther rings less for the air and the ground; its plants in the wind count near (`FIELD`).
- **Its beds** (`bedsRound`): each is as loud as the 2D game has it for one standing in that biome, times how much of the land round it fills
  (as power), from its sides. Standing in the woods, all of it from all round; at their edge, half as strong (power), from their side; 100 m
  into the meadow, some -15 dB. At most 10 of them play (`MOST_BEDS`), the quietest going first.
- **Its singers in their own patches** (`songsRound`): the land is cut into 40 m patches. Each patch within 180 m has its own of its biome's
  singers, as many as the 2D scene has over as much land (its 120 m). Each lives at its own place in the patch and stays there, drawn from the
  planet's, the patch's and the singer's seed: every player hears the same bird from the same tree. It sings as often as in the 2D game, and is
  hushed by the gate as there. A call is as loud as it is near (its level at 15 m over its distance), screened by the land between, its highs
  taken by the air (paths.ts `direct`, from 3 m over the ground), and comes from its way. A far singer (a howl) of the biome under the ear calls
  from as far as the 2D game has it, its way fixed on the land.
- **Here** (the soundscape's own way): the wind, the rain, what drips and what the wind lifts; the ground and the water under the ear.
- **No ring** (before the 3D scene is heard): all of it is played here, each sound as loud as all its sides together.

**Measured** in Play in 3D (world 3000, autumn woods by the gate, dev server):

- At 7 h, the bees and the dry leaves came from all six sides alike, at 0.41 each (the square root of a sixth). Birds called from their patches:
  one at -33 dB, others far off at -57 dB.
- At 23 h (sun -75°), there were crickets and owls hooting from their patches, none of the morning's birds.
- The mixer's first tick took 33 ms (the land's covers looked up, the biomes' sound worlds made); later ticks took about 1.3 ms. Looking round the
  ear costs 0.07 ms a point: 5 ms each time one has moved 8 m, nothing standing still (kept by 4 m patches).

**Tests**: soundAround.test.ts (the ring, the biomes round the ear, their beds, the singers' places, numbers and ways, windows joining);
ambienceEngine.test.ts (what is round the ear goes out through the ring, each from its side, none of it dry through the soundscape; without the
ring, all of it here).

**Not checked**: by ear; Firefox's cost for the six HRTF panners more; the sound of a border walked across (the beds cross-fade over 0.6 s as
the sides change).

**Left as it was**: the beds round the ear do not dip under a near thunder (the soundscape's own beds do). The air is taken twice for what is
round the ear, as for the steps (part 06, "Next").

## Next phases, each with its OK

1. **The beds placed better**: a chorus of the land round the ear spread through the patches as its singers are (a frog chorus from its pond),
   the plants of what stands round (a tree's leaves from the tree, the canopy overhead from above).
2. **Water where it is**: the land up close's lakes and rivers (water.ts) heard from them, the surf a line along the shore, a waterfall.
3. **The weather on the land round the ear**: rain on each cover as it falls there (on the woods' leaves, on the meadow), snow lying where it
   lies, from where it is.
4. **A forest's own echo** from the trees round the ear (part 06, "Next": trunks scatter round 1 kHz), none over a plain.

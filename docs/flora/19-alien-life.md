# 19. Alien life: what grows in each of the five families

Part of [the flora](../FLORA.md). Phase 10. The five families of the biomes plan (its part 04), each with the 2D game's plants
(`web/src/lib/alien.ts`, `flora.ts`) to be made in 3D. Their plants are described in [20](20-alien-plants.md). How the tables are read:
[01](01-how-to-read-it.md); a number with ~ is a judgement of mine.

## What holds for all five

- **Things that could be** (the owner): alien, close to real, **no giant mushrooms**. Each is drawn from something that lives or lived on Earth, taken
  to land or to size.
- **No tree, flower, fern or grass of Earth's stands in an alien grove**, and no alien plant in an Earth-like wood: they keep apart, in sharp patches
  (the plan).
- **One life a world**: its five families share the gate's pigment (`alienPigment`), one hue of glow, one habit: all ribbed, or all smooth; all
  coiled, or all straight.
- **What eats light is spread to it**: fans, feathers, skins. What doesn't (columns, caps) has no leaf, and stands where others have died or where it
  is dark.
- **Light**: glows are faint by day, lit at night each at its own moment (`glowSteps`), and light the ground by them; never a flicker, never a light
  with no plant under it.
- **Sizes** go by the same laws as trees ([03](03-why-plants-look-so.md)): the taller, the thicker its foot; taller in wet mild lands, low in wind and
  cold.
- **How much of the world**: from groves to every niche, by its seed (B2, to be confirmed when phase 10 starts).

## Column forest; lichen barrens

In place of woods and taiga; of tundra and alpine meadow. Pillars in mist, everything soft underfoot.

| Layer | What grows | How much | Rank |
|---|---|---|---|
| Tallest | `column`, 2 to 8 m, in groups of one age | ×0.8: ~140 a hectare in the forest; ~5, low, on the barrens | **must** |
| On them | `brackets` in steps; patches of foxfire where they rot | 1 column in 3 | **must** |
| Waist and knee | `bushLichen`, branched, pale | ~20 % of the floor; ~40 % of the barrens | **must** there |
| Low | `bellCluster`, `mushroom` as domes and parasols of their real size, `puffball` | ~600, ~300 and ~100 a hectare, in rings and lines | **must**; good; good |
| Ground | Felted moss and humus, threads running through it, faintly lit; crusts in bright rings on rock | All of it: paint | **must** |
| Dead | Fallen columns, hollow, ringed inside like a tree; bracket-covered | ~25 a hectare | good |

- **Its year**: caps open in the wet season, shrivelled black in the cold; spores drift in autumn like dust in a sunbeam; columns the same always.
- **Where**: deepest in hollows; barrens on ridges. **Edge**: the columns stop within ten steps; the crusts run on.

## Frond forest; giant fans

In place of the hot and wet forests; of savanna, thorn scrub and mediterranean. The sea's garden grown on land.

| Layer | What grows | How much | Rank |
|---|---|---|---|
| Tallest | `pen` as feathers of 8 to 20 m, and as whips with a plume at the top | ×0.9: ~150 a hectare | **must** |
| | `fan`, 3 to 9 m, all facing one way | ~20 a hectare in the forest; ~50 on the drier land, alone there | **must** |
| Waist | `pen` as a tuft of 2 to 4 from one foot; `barrel`; `tubes` | ~300; ~40; ~120 a hectare | **must**; good; **must** |
| Ground | Silt and pebbles, thin coloured films, coiled young fronds | ~30 % films | **must** (paint) |
| Dead | Bare ribs standing like combs; fans broken flat | ~15 a hectare | good |

- **Its year**: unrolled in the warm or wet season; coiled into crooks and fists in the other: the forest half as high, and one sees through it.
- **Where**: feathers in the wet hollows, fans on open slopes, barrels where rain is rare.

## Lantern marsh; lantern trees

In place of marsh, swamp, bog, mangrove; of the green ribbons. Black water, hanging lights.

| Layer | What grows | How much | Rank |
|---|---|---|---|
| Tallest | `lantern` as a tree, 5 to 12 m, on ribbons and dry humps | ×0.4: ~70 a hectare there | **must** |
| Over one's head | `lantern` as stalks of 2 to 5 m, in the water and by it | ~250 a hectare | **must** |
| Waist | `pitcher`, in clumps; `crook` | ~150; ~400 a hectare | **must**; good |
| Reeds | `reed`, dark, in the family's pigment, no plume: a bead at the tip | ~40 % of the water's edge | **must** |
| Ground, water | Dark sedge (`turf`), mud, a film that glows blue where water moves | Paint | **must** |

- **Its year**: lanterns lit and full in the dark season, pale, small and few in summer.
- **Where**: most lanterns along the water's line, so that at night they draw its shape.

## Floater groves

In place of meadows, steppe and heath, where the air is thick enough to carry them. Slow globes on strings over moss.

| Layer | What grows | How much | Rank |
|---|---|---|---|
| In the air | `floater`, 1 to 4 m wide, tied 3 to 25 m up | ~60 a hectare, in groves of 10 to 40 | **must** |
| | Some adrift in summer, one following another downwind | ~3 a hectare | good |
| Low | Young ones, fists on short strings, 0.2 to 0.6 m | ~150 a hectare | **must** |
| Ground | `floatLeaf`: flat leaves in stars, thick, each with a blister; moss paint | ~50 %; all | good; **must** |
| Dead | Burst skins draped over stones, strings lying | ~20 a hectare | good |

- **How thick the air must be** (worked out, mine): a bladder of hydrogen in a skin of a fifth of a millimetre floats if it is over ~1.1 m wide in our
  air, and over ~1.1 m divided by how many times denser the air is: 0.4 m in air three times as dense. Thin air has none.
- **Its year**: tied down low in winter; up, then adrift, in summer. **Wind**: they all lean one way on their strings, at one slope: the best wind
  gauge of all.

## Spire reefs

In place of beaches, flats and salt. Builders' towers, grown ring on ring.

| Layer | What grows | How much | Rank |
|---|---|---|---|
| Tallest | `spire`, 2 to 12 m, some worlds to 25 | ~80 a hectare in a reef, the tallest in its middle | **must** |
| Waist | Young ones, stumps of broken ones | ~150 a hectare | **must** |
| Ground | Mineral sand, rubble of shells, knobs of crust | ~30 % | **must** (paint, small stones) |
| In pools | `tubes`, small; films | ~40 a hectare | good |

- **Its year**: tips lit while they build, in the warm season; dull in the cold; one band laid each year, so a spire is a calendar.
- **Where**: rows along the old shorelines, across the current or the wind.

## Between two of them, and their year together

- **Borders**: no belt where both thin out (that is Earth's way): a stop, like a lava flow's edge, then the other life's ground.
- **Colours**: the ground's film, the low things and the tall ones take one pigment in three strengths; glows are the only other hue.
- **What can wait**: coral-like fungi, whip-thin climbers, a rare glowing pool. See the list in [04](04-the-one-list.md).

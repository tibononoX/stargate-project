# Relief

## Job

The land's height between what the map holds and the pebbles: hills, uplands, massifs, craters, each size as its country, its age and its climate make it.
**Not its job**: the map's own heights, rivers and valleys (phase 2); colours ([land](land.md)).

## Owns

- `world/rules/relief.wgsl`
- `world/rules/fromHigh.wgsl`
- `world/rules/craters.wgsl`
- `world/rules/glaciers.wgsl`
- `world/rules/shallows.wgsl`
- `world/tests/today.rs`
- `world/tests/glaciers.rs`
- `world/tests/shallows.rs`

**Door**: none of its own: asked through `world/rules/land.wgsl` ([rules once](rules-once.md)), or by name from a shader (`reliefOf`, `reliefSlopes`, `cratersOf2`, `craterFresh`).

Door sum: `4fd0bfc1`

## In and out

In: a point, a step from the eye, m; how mountainous and how cut its country is; its height over its sea; its climate; the size of what looks at it (`px`, m). Out: m over the map's height, or the slope.

## How it is built

- Some 23 lattices of random values, each cell's size its own, each turned its own way so that none shows. Those finer than `px` are left out.
- Each size is held by the slope of the larger ones: steep land is not made rough twice.
- Where the map says mountains, ranges: ridges and the valleys between them some 10 to 50 km across, a ridged lattice of 25.6 km cells (the lattices' 17th, seed 3100), `world_.ranges_` (1,500 m, `numbers::RANGES`) from valley to ridge where all is mountains, about their mean; the finer crests rougher on the ridges and smoother on the valleys' floors, as rough on the whole (`rangesRead_`, `roughBy_`). Today's game's blocks end before `ranges_`: read as none, today's land; and worlds made as today's (`Worlds::as_today`, `Facts::ranges`: the tests held to today's game, and `desk --old-look`) have none.
- Glaciers (9b, o; the owner, 2026-12-22: "Real glaciers"): in mountains, from over the snow line (a summer of -1 °C) down its rivers' valleys as far as the climate feeds them (3 °C warmer where it is dry, 8 where its rain is 1.5 m a year or more), the land's own (`glaciers.wgsl`, laid into `landAt` by `tools/today/lean.mjs`): some 300 m either side of the river where fed, 25 times the river's width at the snout, at most 450; their ice over the valley's floor, thickest along its middle (100 m and three times the river's width, at most `world_.glaciers_`, 300 m: `numbers::GLACIERS`; no more than its valley is deep allows), thinner and narrower towards the snout as the square root of how far up it is; the floor worn under it into a trough, its finer crests taken off, 80 m at most, and some way past the snout. The ground one stands on is the ice; its water and rivers under it; the warmth the map gives there as cold as ice keeps it (some -8 °C of summer), so its cover is ice near as far, and nothing grows on it. Its far tongues by the same rule (`glacierTongues`, in the place of A4's `iceTongues`). By the warmth of the ground itself: the map's river's own level is its course's from the coarsest cells, some 1,500 m and more over the valley's floor in a wet range. Today's game's blocks end before `glaciers_`, and worlds made as today's have none (`Facts::ranges`).
- Banks, reefs and tidal flats (9b, p; the owner, 2026-12-22: "Add banks, reefs, flats"): new sea floor where the sea stays warm all year (its coldest month 16 to 20 °C and over, as corals need), the land's own (`shallows.wgsl`, laid into `landAt` and the far land's sea by `tools/today/lean.mjs`): banks, wide flat shoals in fields of some 100 km on shelves under 60 to 120 m, their tops 3 m to `world_.shallows_` (9 m: `numbers::SHALLOWS`) under the surface (the Great Bahama Bank's 3 to 10); reefs, their crests a metre under it, along the depth of 6 to 16 m off the coasts and round the islands, and along a shelf's edge (the map 150 m and more lower within 900 m), broken every few km; tidal flats, on low gentle coasts (the land within 15 m round, not mountainous) of a sea not frozen, the floor under some 3 to 8 m and the land within 1.5 m over it levelled to 0.4 m under. From afar, the banks and reefs by the depths they give (`shallowsUnder`) and the reefs narrower than a pixel by their share of it (`shallowsFar`): lighter shallows and turquoise on the shelves. Near, today's sea paint is turquoise at any depth but the last metre or two, so only the flats and the reefs' crests show. Today's game's blocks end before `shallows_`, and worlds made as today's have none (`Facts::ranges`).
- Craters: in each cell of seven lattices at most one, as many and as wide as its world's age and air allow; they wear, the young ones keep their rays. Those all too small to see give their mean. On a small moon, none as wide as 0.07 of its sphere's radius (`widest_`): those are its map's ([its plates and its sea](plates-and-sea.md)).
- A small moon, under 300 km of radius, has no hills (`hilly_`): no rolling land, no ridges and no valleys, its relief nothing and its slopes none; its craters and its finest bumps alone (the owner, 2026-12-21: "Do what is realistic").
- A lattice's cell and place are told from the eye in whole numbers (`Lattices`), so that the card's 32 bits hold anywhere on the planet.

## What is modular

A new size or form: in `relief.wgsl`, its lattice after the last one. What changes a height changes every world's land: free while the game is made, but no longer today's land: [leaving today's game](../recipes/leaving-todays-game.md). For one sort of world alone: by `World_`'s numbers (a world is airless where `craterRule_.y` is 0: the smallest crater its air lets through, km; `craterRule_.x`, its craters' rate; `kit_`: no water, no plants, ice caps, how high its life goes),
in the rule itself. Not by `world/rules/kit_airless.wgsl`: that moves what is drawn and not what is stood on.

## What must hold

- A small moon has no hills, where the same airless world 300 km or more round has them: `a_small_moon_has_no_hills` (world/tests/rock.rs).
- The ranges' slopes, written out by hand for the far light, are as true as the rest (today's leave out the hold's own slope: some 8 % off at the half of the points, 30 % at nine tenths): `the_ranges_slopes_are_as_true_as_the_rest`.
- Where all is mountains, the land 12 km apart differs by far more with its ranges than without, and stands as high on the whole (within a tenth): `mountains_have_ranges`.
- On world 3000's wet range by the equator (-7.96, 47.69), its valleys hold glaciers: where the ground stands over the same world's without them it is ice, no water on it, no thicker than its ice may be; elsewhere as it was or worn lower by 80 m at most (8 of 289 points a km apart on ice, up to 184 m thick): `the_ground_on_a_glacier_is_its_ice`.
- On world 3000's warm shelf at 1.5 N, 50.8 W, the sea floor is raised in banks and reefs and levelled in flats, never lowered, and no new land made but a flat's (131 of 289 points 4 km apart raised, up to 14.8 m): `warm_shallow_seas_have_banks_reefs_and_flats`.
- The relief and the craters are today's, over 4,000 points on each of the eight kept worlds (seeds 3000, 114, 41, 6, 86, 161, 107, 66: all with some air) (300 on two, where the answers are not written out): `the_relief_is_today_s`.

## Why so

Moved as it is, not bettered: a difference would hide a fault. Since 2026-12-21, changes of its own: no hills on a small moon; ranges where the map says mountains (9b, i; the owner: "New layer of relief"); real glaciers (9b, o, 2026-12-22: asked whether the near tongues could be paint alone, as the far land's were, the owner chose "Real glaciers": an ice surface near and far the same, one walks on it); banks, reefs and tidal flats in warm shallow seas (9b, p, 2026-12-22: "Add banks, reefs, flats"). From 400 km a range had no sunlit and shaded side: what gives a range its sides from orbit is its forms of 10 to 50 km, between the map's 120 km cells and the crests of 5 to 9 km, which the land had not; and its rugged ridges against its smoother valleys. Phobos, Deimos and the asteroids seen close (Eros, Itokawa, Bennu) have no rolling land: what makes it, wind, water, ice and a crust that moves, none has. Theirs is craters of every size, boulders, a dust that softens them and fills the small ones, and here and there long grooves (Phobos), which are left for later. Today's rock (`glRock.ts`) has none either; a world's hills, some 130 m high and 1.9 km wide, had come onto it with its land made as a world's. Tried first of all rules since it is the hardest (loops, pointers, tables, whole numbers).

## Cost

Processor: [rules once](rules-once.md); the ranges add some 10 % to a point (327 to 360 ns alone, 72 to 77 in eights: `how_long_a_point_takes`). Card: 1 ms at 1 km up, 4.9 at 37 km, 8.1 over a moon, at 2560 x 1440; the ranges, over all mountains, 0.08 to 0.2 ms of the land's 10 to 14 ms (2026-12-21).

## State

Works. Against today's TypeScript: 0.2 mm on average, 3.2 at most; craters under 0.3 mm. The figures of the big forms a wide pixel no longer shows (`fromHigh.wgsl` A2, A3: their slopes over 200,000 places) were measured before the ranges, which a pixel shows till some 5 km wide. The land's fine part (frost, peat, its bumps) is in `world/rules/made/relief.wgsl`, what the map adds in `made/pieces.wgsl` (`landAt`), both asked by [the ground](ground.md).

`fromHigh.wgsl` holds the look from high up (plan part 11), the game's own since 2026-12-21 (the owner: "Make --high-look the default"; `u_globe.w` 2 more), laid into today's shaders by `tools/today/lean.mjs`: with `desk --old-look`, the way back, each of its rules gives today's to the bit (and the land is made without its mountains' ranges, 9b, i). In it: the bare rock and shade of the land's big forms (A2, A3); haze by place (B2): of the world's haze only a share everywhere (a quarter up to a haze of 0.2, all of it from 0.5), the sky's light, its picture and the eye's metering by that alone, the rest low (1.5 km over the sea) where the climate puts it, along the far air's ways and in the near air where the eye is (2026-12-21: world 3000 0.045 at 550 nm everywhere, 0.14 over its land on the whole, 0.11 at the gate where the one air had 0.22); the covers' borders as wide as the land's heights within a pixel, and a ragged edge of 6, 24 and 80 km for snow, ice, bare rock and the covers alike, so that no edge follows the map's cells; the map's finer levels read between their cells by a cubic B-spline for a pixel wider than 30 m, all of it from 300 m (9b, k: `tileRead`, told the pixel's width by `mapWide_`, set where the far land and the planet's cube read the map), where a straight read drew a shelf's sharp drop as a saw of teeth one cell (some 6 km) apart; ice in tongues down valleys (A4; a world with real glaciers has its own, `glaciers.wgsl`) and in floes on the sea (A4); in the ground baked from afar alone (9b, h: `bakeWide_`, set by `pass/globed.wgsl`), today's surface.ts's coasts, lakes and lines, mixed by the land's rise within a texel (40 m on a plain to 1,540 m where it is all mountains, at most half the texel) and as wide again as what makes them changes across a texel (`shoreWide`, `lakeWide`, `linesRise`, `linesWide`); the lakes the map's levels leave out kept as their share of a pixel, the sea's depths within a pixel seen together, the star's glint spread by the wind (A5), as bright as a rough sea's facets give it (9b, j: `glintBy`, F D / (4 cos of the eye's way off the vertical)); the far air's picture in 16 steps, closer where the air is thickest (B5); the far land's warmth, so its snow and its sea's ice, by its height as the map's levels and its relief within a pixel have it, not by the points of a piece too coarse to hold its big forms (over 600 to 2,500 m apart), nor under its sea, where a coarse piece's points lie 100 to 1,000 m under its surface (`farHigh`, read in `draw/shaders/planet.wgsl`; 9b, n: snow and sea ice came and went with each piece split, 54 parts of 144 lacking from 3,000 km by `desk --pops-finer`, none after); one air while one flies, at any height: the near air's `airAt` gives the far air's picture's sum, the weather and the low mist on it (B6, with `world/src/sky/given.rs`, which has that picture made from the ground up with it); from as high as the planet's radius, its land's air summed at each pixel as that picture does (`airToSeen`, all of it from twice that; the owner, 2026-12-21, of the planet seen from its moon: "That shadow doesn't look right"), since its 96 ways round and 64 distances hold a small planet in a few and spread the lit air's light over the night side: `the_night_side_from_afar_stays_dark`.

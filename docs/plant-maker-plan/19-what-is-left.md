# What is left on the ground: stumps, driftwood, uprooted mounds, termite mounds

Part 19 of [the plant maker](../PLANT_MAKER_PLAN.md). Asked by the owner, 2026-12-23: "Yes, finish it" (p3-11 of "Finishing the game"). The four
things that were still today's models: a sawn stump, one log, one red mound, one mossy dome, the same on every world. Code:
`rust/forms/src/flora/remains`, painted by `rust/draw/shaders/remains.wgsl`.

## What is real, and what we take of it

| Thing | What was found | What we make |
|---|---|---|
| Stumps [F237] | A wood nobody cuts has no sawn stump: a trunk snaps in the wind and leaves a torn post, or rots where it stands | Four a world: snapped high, snapped low, hollow, all but gone under moss. **None is sawn**: nobody lives on these worlds who could have cut it. When a village comes, it brings its own |
| Uprooted mounds [F238] | Fresh ones 1 to 3 m high in two fifths of a pulled-down wood, 0.9 m at the most 25 years on; pits 0.95 m deep after a year, 0.65 after three, 0.52 after five. Bigger trees leave bigger ones | A mound across the way the tree fell, its pit behind it. A raw one, its roots still out of it, at the foot of every fallen tree near the eye; the older, lower, under litter and moss, alone: their trunk rotted long ago |
| Termite mounds [F239] | Cathedrals, cones, domes, mushrooms, open chimneys, and blades that stand north and south; about 1.5 m for common cones, over 4 m in the tropics | Six ways of building, one a world, by its savanna's rain (made anew on 2026-12-25: [part 25](25-termite-mounds.md)): a cap where it rains much, a blade where the ground floods, a chimney or a dome where it is dry |
| Driftwood [F240] | Bark stripped and wood bleached by the weather, not by anyone; roots often still on the butt | Four a world, of its own trees' thickness: a trunk with its roots, a bare one, a forked bough, a short butt; silver |

**Where they stand** is as it was (`world/rules/treePlaces.wgsl`): stumps and mounds in woods, termites in savannas alone, driftwood on beaches. A
world without trees has no stump, no driftwood and no uprooted mound; one without a savanna, no termites.

**Not known, and said so**: no page read gives how high snapped trunks stand on the mean, how long drift logs are, or how wide the six builds of
termites are at their foot. Those numbers are ours (~), chosen to look like the photographs' proportions.

## Their numbers

- A kind is four of its sort, each at two levels, as the bushes' and the chollas' are; at most 2,000 triangles whole and 700 at the middle level.
- Colours: the bark and the wood under it are the world's own trees'; the moss is its grass's green, darker; the earth goes from brown where it is
  cool to rust red where it is hot, and grey where the air has no oxygen to rust anything; since 2026-12-24 half way from there to the ground's own
  where it stands ([part 23](23-rocks-painted-better.md), T6).
- Salts 6160 to 6179.
- An uprooted mound is a hummock, its slopes running out into the ground, and so does the ring of earth round its pit: cut off short, both stood on a
  slope as drums with flat green tops (seen by the merging session in the game, 2026-12-23).
- A stump and a termite mound stop whoever walks; driftwood and an uprooted mound are walked through, as before.

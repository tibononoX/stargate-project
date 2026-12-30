# The ground, 42: how biomes meet, and their tones, from space

Part of [the ground](../20-the-ground.md). **Asked for by the owner on 2026-12-29, for later**: "A better transition between biomes is needed, as well as better textures tones, note it in plan for later". Not begun: it waits for the owner's word.

**The owner's two pictures**, kept with the references (`scripts/showRef.mjs --find="Planet from space"`): one of our worlds from space, and the Earth, Africa and Europe, from as far. The Earth's is a guide to rules, not a map to copy.

## What the two pictures show [seen in them; no cause looked for in the code yet]

| | Ours | The Earth's |
|---|---|---|
| **Where two biomes meet** | A line one can trace: desert, dry edge, savanna and forest lie one inside another as bands on a map, each of one width for thousands of km | No line. Desert goes to savanna to forest over hundreds of km, its colour sliding all the way; patches of each run far into the other |
| **Inside one biome** | One flat tone from end to end: a desert is one salmon sheet | A desert is many: cream sands, orange seas of dunes, dark stony plateaus and mountains, pale dry basins, old valleys |
| **The tones** | Salmon, mauve and grey-brown, near one another in lightness; forest a dull blue-green | Pale cream and sand, true greens under the blue of the air, near-black rock: far more between light and dark |
| **What crosses them** | Nothing | Rivers as green threads through a desert, mountains with their own climate, coasts that are not one even rim |

## What it must hold to

- The same from space to the ground, with nothing appearing on the way ([part 40](40-the-land-from-high-up.md); the owner: "coherent and smooth from space to ground"). So the change is made where a place's covers are chosen, for near and far at once, not in a layer seen from far alone.
- No camouflage print, no marbled or wavy lines, no soft blur in the place of an edge: near by, a border is patches of the one in the other, thinning out, each with its own clear edge.
- Each world's own colours, by its seed, its stone and its sands; quiet places kept.

## The steps

| Step | What | Done when |
|---|---|---|
| **S1. What stands today** | Why the bands are so even and so sharp, and why the tones are so close: where covers are chosen (`rust/world/rules/made/cover.wgsl` `coverWeights`), how the far land paints them (`made/globe.wgsl`), the climate's own map, the air over it; each named with its cause. The same views of five worlds kept as "before" | Said here, with pictures |
| **S2. How they meet** | Wide borders, as wide as the climate changes slowly there, narrow at a mountain or a coast; the one in patches in the other, by the land's height, its slope, its water and its stone; green along rivers through dry land | From space no line can be traced round a biome; on foot one walks from one to the other with no edge |
| **S3. Their tones** | More between light and dark, and several tones inside each biome, by what lies there: sands by their age and stone, dark plateaus, pale basins, two or three greens. Set side by side with the Earth's, for the span of tones alone | The owner's yes on pictures of several worlds, from space, from 30 km and on foot |
| **S4. Into the game** | Tests, timing, flights from space to the ground | As every ground |

S1 to S3 are proposed by Game - Rust conversion; the owner has not ruled on them.

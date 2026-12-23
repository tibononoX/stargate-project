# The flora: every plant each biome needs, described so that one can model it

The owner's request, 2026-12-13: "list types of flora/vegetation we need to model per biomes (includes trees, bushes, grass types and more), with
detailed descriptions, to guide the 3D modeling of it." For Play in 3D, for the families of [the biomes plan](BIOMES_PLAN.md). **A reference: nothing
is built, nothing in the game has changed.**

**In short.** The plan's 34 biomes, its ribbons and oases, its salt marsh and its five alien families take **98 models**: 35 trees, 42 low plants, 5
parts hung on trees, 14 alien plants, and 2 things that are no plants. **67 are musts**, 24 good to have, 7 for later; 11 exist already, to finish or
redraw. The first family, woods, meadows and mountains, takes 22: 16 musts (9 of them there already) and 6 good to have. Fire and the strange worlds
need none of their own.

They come from few makers: 27 of the 35 trees from the two we have, the broadleaf's and the spruce's, with other numbers and a few small additions (20
new ones were grown so on a scratch copy: 19 have the right outline). Palms, tree ferns, bananas, agaves and big ferns come from one new maker.

## The parts

| Part | What it holds | Lines |
|---|---|---|
| [01](flora/01-how-to-read-it.md) | How to read it: the marks, how much grows, what an entry says, the style, in what order to model a family | 72 |
| [02](flora/02-the-makers.md) | The makers: what each grows and must learn; one model, several plants; the grass place by place; triangles; **what stands in the way** | 164 |
| [03](flora/03-why-plants-look-so.md) | Why plants look as they do (water, gravity, cold, beasts, fire, wind); what a world's seed may change, and what it never may | 77 |
| [04](flora/04-the-one-list.md) | **The one list**: the 98 models in the order of the phases, counted, with their biomes, rank, maker and triangles | 177 |
| [05](flora/05-woods-the-places.md) | Phase 2's places: woods, open woodland, meadows, taiga, alpine meadow | 118 |
| [06](flora/06-woods-the-trees.md) | Its trees: oak, beech, birch, spruce, larch, pine, dwarf pine, blossom | 163 |
| [07](flora/07-woods-low-plants.md) | Its low plants: bush, berry shrub, fern, flowers, cushion, lichen, mushrooms, dead wood; moss and litter painted | 136 |
| [08](flora/08-savanna-and-deserts.md) | Phase 3's places and trees: savanna, thorn scrub, stony desert, sand sea; acacia, baobab, crooked tree | 129 |
| [09](flora/09-desert-plants.md) | Its low plants: thorn bush, grey shrub, tussocks, tall grass, cacti, agaves; termite mounds | 113 |
| [10](flora/10-jungles-and-warm-shores.md) | Phase 5's places: jungle, monsoon forest, cloud forest, beach, shingle and cliffs | 96 |
| [11](flora/11-jungle-trees.md) | Its trees: giant, forest tree, palms, tree fern, mossy tree, bamboo | 134 |
| [12](flora/12-jungle-low-plants.md) | Banana, elephant ear; lianas, hanging moss and perched plants; the shore's creepers, driftwood, weed | 90 |
| [13](flora/13-cold-and-dry-lands.md) | Phase 6, places and plants: tundra, polar desert, shrub steppe, steppe, tussock moor, bare rock, ice | 122 |
| [14](flora/14-mild-coasts.md) | Phase 7's places and trees: mediterranean, heath, temperate rainforest, evergreen forest | 181 |
| [15](flora/15-mild-coasts-low-plants.md) | Heather and lavender, gorse, bracken, big-flowered bush, nurse log | 85 |
| [16](flora/16-water-and-wet-ground.md) | Phases 4 and 8, places and trees: lakes, salt, marsh, swamp, bog, mangrove, oases; willow, poplar, swamp cypress | 148 |
| [17](flora/17-wet-ground-low-plants.md) | Lilies, reeds, cattails, papyrus, glasswort, iris, breathing roots | 90 |
| [18](flora/18-bare-fire-and-strange-worlds.md) | Phases 1, 9, 11: what stands on worlds with microbes alone; badlands, lava, ash, hot springs; where nothing grows | 81 |
| [19](flora/19-alien-life.md) | Phase 10's places: the five alien families, layer by layer, and how much of each | 104 |
| [20](flora/20-alien-plants.md) | Their plants: columns, lit bells, fronds, fans, lanterns, pitchers, floaters, spires | 106 |
| [21](flora/21-sources.md) | Every source with its link: read, abstract alone, or quoted by a search; the plant maker's sources, F148 to F199 and F201 to F227 | 204 |
| [22](flora/22-made.md) | What was made, kind by kind: heights and triangles at three ages, the year, how they are drawn | 125 |
| [23](flora/23-shrubs-dry.md) | Twenty-five real shrubs of dry lands, dry summers, savannas and the rainforest's floor, measured: heights, stems, lean, how they branch, leaves, flowers, thorns, life; its sources in [24](flora/24-shrubs-dry-sources.md) | 132 |
| [25](flora/25-shrubs-cool.md) | Twenty shrubs of cool lands, the same; its sources in [26](flora/26-shrubs-cool-sources.md) | 178 |

## What the owner chose (2026-12-13)

1. **Trees at their real height**, today's four raised to 20 to 25 m in phase 2, shown side by side first. "You can also vary the model's height or
   size to make some more or less tall": so each kind in three ages, and each tree of its own size ([02](flora/02-the-makers.md), "One model, three
   ages").
2. **Grass to the thigh at most** where one walks (0.5 to 0.9 m), lower round the gate; over one's head only in reeds, which one goes round.
3. **Worlds that differ**: cacti on some, hummock grass on others, never both; column poplars or broad ones; giant firs on one world in five. "This is
   why we'll need variety."
4. **The fungal family is the "Column forest"**, on their word, after they asked for a suggestion (why:
   [the plan's part 06](biomes-plan/06-decisions-and-risks.md), B13).

They also had the biomes plan take a list of trees of its own: [its part 08](biomes-plan/08-what-grows-in-each.md), a row a biome, which, how many,
how high. What this list had found wrong or missing in the plan's parts was mended there at the same time.

**The first three families' trees are modelled** (2026-12-13; `web/src/tuner/trees/kinds.ts`): the woods' eight, the savanna's three (umbrella
thorn, baobab, crooked bush tree), the jungle's eight (giant, canopy tree, mossy tree, gap tree, feather and fan palms, tree fern, bamboo), each
in three ages and through its year, nine leaves to a twig, on the 3D models page only ("Trees: the flora's", `?model=flora`); none stands in Play
in 3D yet. With them the savanna's and deserts' small plants: thorn bush, grey and wand shrubs, saxaul, column and barrel cacti, prickly pear,
agave, tussock, tall grass, termite mounds; the woods' and meadows' low plants; every plant of phases 4 to 8; phase 1's stromatolites; the grass of
twelve places (02, "The grass, place by place"). What they came to: [22](flora/22-made.md).

## Still open

| What | Where it is settled |
|---|---|
| **The wind** in the trees, bushes and flowers: only the grass near one moves | Proposed in the plan's phase 2 |
| **Kinds of trees at a time**: four in memory, six where woods meet taiga | Phase 2: [02](flora/02-the-makers.md), "What stands in the way" |
| **What twice the height costs** on the card | Phase 2, measured |
| `cover.ts` `GRASSY` gives the open ground of taiga, jungle and tundra as much grass as a meadow's: theirs is moss, shrubs, lichen or bare litter | Each with its family: phases 2, 5 and 6 |

## What it is worth

Sizes and forms come from some 200 pages and papers, most opened, some only quoted by a search: [21](flora/21-sources.md) says which. **How much of
each** is nearly all judgement (marked ~), to be looked at on real worlds. The trees were tried on a scratch copy, from the side (today's four at
their real height too), never in the game, its light or its seasons. No cost was timed.

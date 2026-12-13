# 02. The makers: what grows them all, what they must learn, what stands in the way

Part of [the flora](../FLORA.md). For whoever models. A maker is a piece of code that grows a plant from its numbers; the fewer makers, the faster a
family is done. Seven were tried on 2026-12-13 on a scratch copy outside the repository (broadleaf, conifer, leaves round a point, twigs, domes,
stalks, ribbed stems), their plants looked at from the side and their triangles counted; **nothing was drawn in the game**. Those scripts and their
picture sheets are in the notes folder shared with the session that asked for this list (`flora-trials`), not here.

## The makers

| Maker | Today | What it must learn | What it then grows |
|---|---|---|---|
| **Broadleaf** (`make.ts` `witnessBroadleaf`) | Oak, beech, birch | Five small things: its two upper tiers' height following how flat the crown is; its wood's grid following the trunk's width; plank roots or stilts in place of root flares; hanging strands; several trunks | 20 of the 35 trees; 14 new ones tried |
| **Conifer** (`make.ts` `witnessSpruce`) | Spruce | Its numbers, today written inside it, taken out: where its boughs start, storeys a metre, boughs a storey, their length, rise and thickness, its sprigs; a swollen foot | 7 trees; 6 tried, the candelabra conifer not right yet |
| **Leaves round a point** (new) | — | — | Palms, screw pine, tree fern, giant rosette, banana, elephant ear, agave, ferns, iris, sundew, the alien fronds: 13; 8 tried, ~60 lines of code for all |
| **Twigs** (new) | — | — | Thorn bush, grey shrub, wand shrub, tamarisk, saxaul, tumbleweed, the alien fan and lichen: 8; 4 made (`twiggy`) |
| **Leafy heap** (`things.ts` `leafy`) | Bush | The trees' leaf cards in place of balls with points; stems under them | Bush, gorse, big-flowered bush |
| **Dome** (new, small) | — | — | Heather, lavender, cushion, pale puffs |
| **Tuft** (`things.ts`) | Tuft | Sizes to 2 m, an arch, a skirt, heads | Tussock (five kinds), cotton grass, feather grass |
| **Stalks** (new) | — | — | Reed, cattail, papyrus, bracken, bamboo's poles |
| **Flower** (`things.ts`) | Three clumps | Four heads; its colour one of the world's tints (today three colours are written in it) | Every flower |
| **Turned shapes** (new) | — | — | Cacti; the alien column, barrel, tubes, pitcher, spire |
| **Log** (`things.ts`) | Log, stump | A trunk's size, moss, bleaching, its root plate | Logs, driftwood, nurse log |
| **Flat things** (new, tiny) | — | — | Lily pads, cactus pads, weed, runners |
| **Parts on a tree's wood** (new) | — | — | Lianas, moss beards, perched rosettes, brackets, ivy: five, put where the maker knows a limb runs |
| **Small ones** | Mushroom, rocks (`things.ts`) | Other caps; bands | Mushrooms, lit bells, puffballs; termite mound, stromatolites; new: curved rods (lantern, crook), a ball on a string (floater), spikes (breathing roots) |
| **Turf** (`turf.ts`, `grassCards.ts`) | One meadow | Height, thickness and heads by place; a twig, a cane or a candle in place of a blade | All grass; the carpets below |
| **Paint** (`groundPaint.ts`) | Eight materials | Moss (planned), in seven colours | Moss, pale lichen, bog moss, films, mats |

**Leaf cuts to add** (glTrees.ts `cut`; four today: beech, oak, birch, sprig): feather, long narrow leaf, paddle, heart, hand, fan, strap, fine twig.
**Barks to add** (four today): plates red above (pine), peeling patches (gum), rings (palm), fibre (tree fern, redwood), and a moss coat over any.

## One model, several plants

These need no model of their own: the same one, with other numbers or colours. Each is a row of numbers and a look at it.

| Model | Serves also as |
|---|---|
| `oak`, `beech`, `birch` | The open oak; the hornbeam, lime, maple; alders, darker, by the water; the aspen |
| `spruce`, `larch` | The thin northern spruce; young hemlocks under giants |
| `pine`, `dwarfPine` | The arolla, the Aleppo pine, the bog's sick pine; any tree crouched by the wind |
| `acacia`, `baobab`, `bushTree` | The scrub's low thorn; bottle trees; the first tree on lava |
| `canopyTree` | Teak and sal, bare in the dry; the flame tree and the silk cotton in flower; the swamp's trees on props |
| `palm`, `fanPalm`, `treeFern` | Coconut, date palm, trunkless creek palm; doum, dwarf palm; lava's small fern tree |
| `mossyTree` | The southern beech of the mild rainforest |
| `laurel`, `cypress`, `poplar` | Holm oak; juniper; the broad cottonwood (with the broadleaf maker) |
| `bush` | Maquis, willow thickets, shore shrubs, oleander, salmonberry |
| `dwarfShrub`, `heather` | Alpenrose, dwarf birch, crowberry; lavender, thyme, rosemary |
| `greyShrub`, `gorse` | Sagebrush, saltbush, cistus; broom |
| `fern`, `bigPaddle`, `bigHeart` | Sword fern, lava ferns; heliconia, ensete; gunnera, skunk cabbage, the cold islands' herbs, sea kale |
| `tussock` | Bunch grass, dune grass, hummock grass, moor tussock, sedge tussock |
| `columnCactus`, `spikyRosette` | The candelabra tree; aloe, yucca, agave |
| `cushion`, `log` | Moss hummocks, giant cushions, thrift; driftwood, nurse logs |
| `lilyPad`, `reed`, `iris` | Giant pads, lotus; cane, the lantern marsh's reeds; rushes |
| `mushroom`, `pen`, `lantern`, `spire` | Alien domes and parasols; whips and tufts; the lantern tree; stumps |

## One model, three ages

The owner, 2026-12-13: real heights, and "you can also vary the model's height or size to make some more or less tall". The game holds three shapes of
each tree and draws each tree at 0.75 to 1.2 of its shape's size: make the three shapes three ages, and a wood has every height from a sapling to a
veteran, for no more memory.

| | Young | Grown | Old |
|---|---|---|---|
| Shape | Narrow, leafy nearly to the ground, one stem | The entry's own | A fifth higher, its trunk half as thick again, fewer and heavier boughs, its top broken |
| Of ten in a wood | 3 | 5 | 2 |
| Maker | For a broadleaf, **the conifer's**, with the kind's own leaves on rising boughs (tried: oak, beech, birch: 1,900 to 3,600 triangles) | The kind's | The kind's |

Heights to model, m: young, grown, old; in brackets how wide the grown one's crown is. Judgement, from the real sizes in the entries.

| Family | Heights |
|---|---|
| Woods, mountains | `oak` 11, 22, 27 (13; in the open 13 high, 18 wide) · `beech` 12, 24, 30 (12) · `birch` 9, 18, 21 (8) · `spruce` 8, 24, 29 (11) · `larch` 7, 20, 25 (9) · `pine` 7, 19, 22 (11) · `dwarfPine` 1, 1.8, 2.5 (6) · `blossom` 3, 6, 8 (6) |
| Savanna, deserts | `acacia` 3, 8, 10 (14) · `baobab` 7, 13, 16 (14) · `bushTree` 4, 8, 11 (6) · `saxaul` 2, 4, 6 (4) |
| Jungles, warm shores | `giant` none young, 48, 55 (36) · `canopyTree` 16, 36, 40 (12) · `palm` 5, 14, 20 (7) · `fanPalm` 5, 13, 20 (4) · `treeFern` 1.5, 4, 7 (5) · `mossyTree` 3, 8, 11 (9) · `bamboo` 6, 12, 16 (8) · `umbrellaLeaf` 4, 10, 13 (8) · `screwPine` 3, 6, 9 (6) |
| Cold lands | `giantRosette` 1, 3, 5 (1.2) |
| Mild coasts | `olive` 3, 6, 8 (7) · `stonePine` 5, 16, 20 (14) · `cypress` 6, 15, 20 (3) · `laurel` 7, 17, 22 (12) · `gum` 12, 32, 42 (14) · `giantFir` 22, 55, 68 (13) · `mossMaple` 8, 16, 19 (17) · `araucaria` 10, 26, 32 (12) |
| Wet ground | `willow` 6, 14, 17 (13) · `poplar` 9, 23, 28 (5 as a column, 14 broad) · `swampCypress` 10, 26, 30 (10) · `mangrove` 2.5, 6, 9 (7) · `tamarisk` 2, 4, 6 (5) |

### Made: the first three families (2026-12-13)

In `web/src/tuner/trees/kinds.ts`, shown on the 3D models page (`?model=flora`): each kind young, grown and old, how high (m) and its triangles in
full; every one within the sizes below (`web/test/flora.test.ts`). Young broadleaves, the larch and the young pine come from the conifer's maker; the
grown and old broadleaves from the broadleaf's, their crowns filled along their limbs (`fill`), their wood on a wider grid (`grid`); the spruce's
boughs are drawn one by one, each a stalk with a comb of hanging twigs (`arms`), as photographs of many show them.

| Kind | Young | Grown | Old |
|---|---|---|---|
| `oak` | 11.1, 2,900 | 21.3, 15,800 | 26.3, 23,700 |
| `beech` | 11.5, 3,500 | 24.0, 15,000 | 28.4, 20,200 |
| `birch` | 8.9, 2,300 | 18.2, 13,000 | 20.4, 18,700 |
| `spruce` | 8.0, 4,500 | 23.2, 14,900 | 28.5, 15,200 |
| `larch` | 8.0, 1,500 | 21.4, 7,500 | 25.5, 8,400 |
| `pine` | 8.0, 1,800 | 18.6, 13,400 | 21.4, 21,900 |
| `dwarfPine` | 1.0, 3,000 | 1.9, 4,800 | 2.5, 7,700 |
| `blossom` | 3.4, 4,000 | 6.0, 9,100 | 7.4, 14,900 |
| `acacia` | 3.1, 3,900 | 7.1, 16,500 | 9.4, 10,700 |
| `baobab` | 7.7, 4,300 | 13.8, 12,400 | 15.2, 14,500 |
| `bushTree` | 4.3, 2,900 | 8.1, 8,100 | 10.4, 8,700 |
| `giant` | 15.2, 4,500 | 46.4, 12,600 | 51.6, 13,900 |
| `canopyTree` | 16.9, 3,900 | 34.9, 11,900 | 41.4, 14,000 |
| `mossyTree` | 3.0, 4,200 | 8.8, 14,500 | 11.0, 19,100 |
| `umbrellaLeaf` | 4.2, 1,200 | 11.0, 4,300 | 13.3, 8,200 |
| `palm` | 4.9, 330 | 14.2, 410 | 19.6, 330 |
| `fanPalm` | 5.0, 300 | 13.0, 460 | 19.8, 480 |
| `treeFern` | 1.4, 350 | 4.0, 610 | 6.8, 660 |
| `bamboo` | 6.0, 2,000 | 11.8, 4,800 | 15.4, 6,400 |
| `thornBush` | 0.9, 2,400 | 2.5, 3,700 | 4.1, 4,600 |
| `greyShrub` | 0.6, 1,300 | 1.3, 1,600 | 2.3, 2,300 |
| `wandShrub` | 1.6, 600 | 3.8, 2,600 | 4.6, 3,800 |
| `saxaul` | 1.9, 700 | 4.4, 1,000 | 5.7, 1,200 |
| `columnCactus` | 2.1, 500 | 8.2, 2,300 | 13.2, 4,600 |
| `barrelCactus` | 0.4, 500 | 1.1, 740 | 1.7, 880 |
| `padCactus` | 0.6, 100 | 1.2, 540 | 2.0, 1,100 |
| `spikyRosette` | 0.5, 220 | 1.2, 260 | 5.7, 430 |
| `tussock` | 0.3, 80 | 0.6, 250 | 0.8, 350 |
| `savannaGrass`, a patch | 0.3, 1,600 | 0.7, 3,100 | 0.9, 4,000 |
| `termiteMound` | 1.1, 310 | 2.7, 610 | 4.6, 920 |

Their year: each leaf card has a number of its own; a season keeps the cards under its share and tints them between two tones, so leaves turn and
fall, oaks and beeches keeping a few dead ones; bare twigs in winter; the blossoming tree flowers in spring, red berries in autumn. The savanna's
go by the rains: the umbrella thorn flowers with the first rain, nearly bare at the end of the dry, the baobab bare some eight months, the bush
tree's new leaves red; the jungle's evergreen, the giant bare a few weeks in flower, bamboo yellowing in the long dry; the deserts' flowers and
fruit on buds of their own (a cactus's, an agave's mast, grass heads), grass gold then straw, its dead blades the same all year. Seen near and
far: in full, at the middle level, and as impostors baked for each season.

**Nine leaves a card** (the owner, 2026-12-13: one big leaf a card looked too big beside a man; leaves of their real size then too small, the crown
too thin, and dear): a broadleaf's card is a twig with four pairs of leaves and one at its end, each a third of the card long (an oak's ~25 cm),
as full as one big leaf was; a pixel tests five leaves. The larch's tufts are ten to a twig, the pine's needles three brushes.

- **Raising today's four is not scaling them**: twice as high, they keep the crowns they have, 8 to 13 m wide, and gain trunk. Tried, with their
  numbers: [06](06-woods-the-trees.md).
- Their crowns still sit too high: the maker's limbs leave the trunk from 0.7 of its height up; let them from half, for a deep crown.
- Low plants vary the same way, 0.7 to 1.3 of their size, in drifts of one age.

## What covers the ground whole

Heather, berry shrubs, pale lichen, moss, salt grass cover more than half of some lands. They can't be things: the small things' cells hold 5,100 to
10,000 a hectare, one a square metre at the most. Three layers instead: **paint** in the plant's colour now, in patches; on it **a kind of turf** (a
twig with its leaves and flower where grass has a blade: 32 tufts a m² as today); out of that, here and there, **a thing** standing up (a dome of
heather every ~4 m²). Far off only the paint is left, already right.

## The grass, place by place

Today one grass grows everywhere, 6 to 46 cm high, in its ground's colour. It wants a row a place (its cover's row in the plan's table):

| Place | Height, m | How thick (today 1) | Heads | Its year: spring, summer, autumn, winter |
|---|---|---|---|---|
| Meadows | 0.15 to 0.6 | 1 | Fine, ~1 blade in 12 | Yellow-green, deep green, straw-green, dull olive |
| Woods' floor | 0.1 to 0.25 | 0.15 | None | Fresh, dark, yellowing, flat and brown |
| Open woodland | 0.3 to 0.9 | 0.8 | ~1 in 8 | Green, straw-gold, straw, grey-brown |
| Taiga | None (today it has as much as a meadow) | 0 | | Moss, shrubs, needles |
| Alpine meadow | 0.05 to 0.15 | 1.3, fine | ~1 in 20 | Straw then green, green, gold, snow |
| Savanna | 0.5 to 0.9, its heads a hand higher (the owner: to the thigh at most where one walks; real ones to 2 and more); lower round the gate | 0.9 | Red-brown or silver, ~1 in 5 | Wet: green; dry: gold, straw, black and green after fire |
| Thorn scrub, deserts | None: tussocks alone | 0 | | |
| Steppe | 0.2 to 0.5, plumes to 0.8 | 0.5, bare ground between | Plumes, for a month | Green, silver then straw, grey, brown |
| Short cold steppe | 0.05 to 0.15 | 0.3, on gravel | None | Yellow-green, yellow, straw, snow-blown |
| Tundra | None but sedge tussocks | 0.1 | | |
| Monsoon glades | 0.5 to 0.9 | 0.8 | Silver | Wet: green; dry: straw |
| Mediterranean | 0.1 to 0.3 | 0.3 | ~1 in 6 | Green from the autumn's rain to spring; straw all summer |
| Heath | 0.2 to 0.4, tough | 0.3 | None | Green, tawny, russet, bleached |
| Cliff tops | 0.03 to 0.08 | 1.5 | None | Green all year |
| Wet meadow | 0.4 to 0.9 | 1.2 | ~1 in 8 | Deep green, straw in winter |
| Salt marsh | 0.3 to 0.8, one level | 1.4, stiff | One-sided, ~1 in 15 | Grey-green, green, red-brown, straw |

## Their sizes in triangles

Today: the 70 trees nearest one cost 2.2 of the forest's 2.9 ms on foot; a tree is in full to 30 m, at its middle level to 70, a picture to 400, then
a dot: **times its size**.

| | Today | To aim at |
|---|---|---|
| A grown tree of 8 to 30 m | 4,900 to 19,400 in full, 2,100 to 6,200 at its middle level | The same: 5,000 to 20,000; 2,000 to 6,000 |
| A young one | None | 2,000 to 4,000; 800 to 1,600 |
| A giant of 45 to 60 m | — | No more than 25,000 and 8,000: its leaf cards as much bigger as it is (0.6 to 1 m), its wood on a wider grid |
| A palm, a tree fern, a giant rosette | — | 300 to 800, no middle level needed |
| A bush, a heather, a tussock | 456, —, 52 | ~700 to 900, ~120, ~150 |
| A flower clump, a fern | 20 to 28, 128 | ~60, ~320 |

## What stands in the way

Seen while reading the code; none of it is this list's to change.

1. **Four kinds of trees at a time.** A kind is three shapes and their pictures, 42 MB, four of them 170 (the plan's part 02). Six kinds stand where
   woods meet taiga, five in a jungle, up to seven where two families meet. Ways out: two shapes for a family's lesser trees; palms, tree ferns,
   rosettes, bamboo and the dwarf pine kept as cheap things with small pictures. A tree's number has four bits (`treePlaces.ts`): sixteen shapes, five
   kinds of three.
2. **Thirty-two kinds of low things** in all: a thing's number has five bits (`thingPlaces.ts`). This list has some sixty over every world; no world
   holds more than ~30 of them: each world would number its own, as the plan says of its covers.
3. **Crowns wider than some 16 m** can't be kept off each other: trees look two cells round them (`ROUND`), 8 to 11 m; so a shape's crown stays under
   13 m before its size, in a closed wood. Giants (30 to 40 m) need cells of their own, some 40 m wide.
4. **A taller tree is seen as big from farther.** If its levels went as much farther out, a wood twice as high would hold four times as many trees in
   full, a wood of giants sixteen times. So today's 30, 70 and 400 m first, whatever the height, then by how many are in view; looked at, then
   measured.
5. **Nothing but the near grass moves in the wind** (`turf.ts`). Trees, bushes, ferns and flowers stand still in a gale: every "Wind" line of this
   list waits on it.
6. **Only the spruce keeps its leaves** (`treePlaces.ts` `leavesOf`): evergreens with broad leaves, and each tree's own weeks of gold, need a word a
   kind.
7. **Today's trees are half as tall as real ones**: oaks, beeches and birches stand 8 to 16 m high, a real wood 20 to 35. Settled (the owner,
   2026-12-13): raised in phase 2, "One model, three ages" above.

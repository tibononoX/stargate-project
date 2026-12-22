# 16. Bushes, as built

Part of [PLANT_MAKER_PLAN](../PLANT_MAKER_PLAN.md). Slice 6 of [part 12](12-the-later-slices.md), built in the night of 2026-12-22, on the owner's go
for the night, relayed. What a shrub is and what the research asked: [part 09](09-bushes.md). Where it lives in the code: rust/docs/systems/plants-made.md,
a-worlds-numbers.md, where-things-stand.md, things-drawn.md.

## What there is now

- **Nineteen forms** (`forms::flora::shrubs`, one table, `RANGES`): stool, hedge, canes, holly, thicket, bilberry, heather, lavender, mat, thorn bush,
  grey shrub, thorn cushion, mound, mallee, broom, gorse, tree heath, understorey, krummholz. Each can be asked by name (`Shrub::of`).
- **A world's own**: eight at most, no two of a form, by eight sorts of places (mild, cold, wet, savanna, desert, dry summers, heath, jungle): at most
  a tall kind and a low one a place; its genes by its seed and its place's year, its leaf and its bark as a tree's are drawn there.
- **Placed** (`bushPlaces.wgsl`): the things' kinds 0, 18, 22, 24, 34, 35, 56 and 57, by two rows a kind of the world's block. One big cell in ten
  may have a tall one (today's three in a hundred were some 10 a hectare at most). Counted as the game lists them, on the mean of three places a cover:

| World 3000 | A hectare | | World 66 | A hectare |
|---|---|---|---|---|
| woods, a hedge form | 25 | | savanna, thorn bush | 57 |
| meadows, the same | 10 | | jungle, understorey | 45 |
| savanna, thorn bush | 36 | | desert, grey shrub | 17 |
| jungle, understorey | 35 | | desert, thorn cushion | 18 |
| cold desert, grey shrub | 95 | | dry summers, thorn cushion | 64 |

- **Drawn** by the programs of a world's own kinds, their leaves cut and their bark painted as the trees' (`shrubs.wgsl`: the plants' pixels knew
  neither), **their depth first, then lit once a pixel** (`sown_early`), with the trees' passes; past their models by their pictures, in the colour
  of their leaves, their bare twigs and their flowers now. In the sun's maps as every big thing.
- **Cost**: 1.2 ms a kind to make; 724 to 2,100 triangles whole, 210 to 760 at the middle level. **Not timed on the card.**

## What differs from part 09

- **Tall ones are not grown by the trees' grower** (its O15, `Build::Shrub`): stems, shoots and sprays are laid straight from the genes, tall and low
  alike, by one maker. A shrub's stems all start at its foot and its outline is its genes'; the trees' grower gives neither without a second grower
  beside the first, some 76 ms a kind for 1.2. Reopened if a tall one looks laid rather than grown.
- **Krummholz stands on no world**: by name only. No cover is the tree line's band, and its leaders lean away from no wind of the world's.
- **Past their pictures** (3 km the tall, 250 m the low) the ground does not take their colour yet: a heath seen from the air is its ground's.
- **Not tested**: a snow's depth on their stems, the wind's flag, how the pictures meet the ground's paint.
- Today's six stay in `kinds.rs` and its tests, as the mushroom does: drawn on no world but one held to today's; they go with the last of today's.

## Found on the way

- A low form of stems alone looked like saplings: a dwarf shrub is closed. Three in four of its sprays lie anywhere under its outline, its rim's down
  to the ground.
- A cover without a low kind fell back on kind 0, the tall one: `bushAt_` answers none, and `keptAt` keeps none.

# The ground, 11: by the stone a world is made of

Part of [the ground](../20-the-ground.md). **Asked for and begun on 2026-12-24**, by Game - Rust conversion. The owner, of the nine grounds painted a third time ([part 9](09-making-the-textures.md#a-third-time)):
"I don't know if it already follows that but stone type should be taken into account properly too". Marks: [C] read in the code; [S] sourced in [the stones' page](../../plant-maker-plan/06-stones.md), which has
the sources; [M] from memory, a guess.

## What follows it today

Each world has one bedrock of six, by its crust, its water and its air [C: `rules/src/environment.rs` `rock_of`]: granite, basalt, sandstone, limestone, slate, quartz.

| | Follows the stone | |
|---|---|---|
| The colour of bare rock, scree and gravel | **Yes** | `u_rock` [C] |
| The shape of standing rocks and of stones made as things | **Yes** | `forms/src/rocks/families.rs` [C] |
| How bare rock is painted: its cracks, its blocks, its grain | **No** | One rule for all six [C: `made/inputs.wgsl` `painted`] |
| Scree, gravel, the small stones in soil and sand | **No** | The same |
| The grain and the colour of soil and sand | To be looked at | [Part 2](02-real-ground.md) says what the rock does to them |

## What each stone does

No pattern folds or runs in wavy lines (the look rules): bands are straight, edges broken.

| | Broken | Worn | Its own way | Up close | Its small stones |
|---|---|---|---|---|---|
| **Granite** | Big blocks, joints far apart, corners worn | Broad and smooth; shallow pans with flat floors [S] | Sheets that peel, a low curved step apart [S] | Crystals of 2 to 10 mm, pale and dark, standing a little proud [S] | Chunky, rounded, speckled |
| **Basalt** | Small angular blocks, tight against one another | Dark, pitted by bubbles in patches [S] | Columns seen from above: five or six sides, narrow joints [S] | Fine, even; a brown rind in the joints [S] | Blocky, dark, some with bubbles |
| **Sandstone** | Slabs, their edges rubbed round | Smooth, faint straight bands | Ledges, bed over bed [S] | Sugary, soft [S] | Flat slabs, rounded |
| **Limestone** | Blocks in beds, their edges softened by rain [S] | Pans and straight flutes 1 to 3 cm wide [S] | A pavement of blocks with deep gaps between [S] | Nearly no grain; dark specks | Blocky, pale, smooth |
| **Slate** | Plates and splinters, flat, sharp | Fine straight lines along its cleavage | On edge: thin plates side by side, all one way | A sheen; no grain | Thin flat plates |
| **Quartz** | Sharp splinters, curved breaks [S] | Hard, bright, hardly worn [S] | Splinters leaning together | Glassy, bright edges | Sharp shards |

So a rock's three looks stay for every stone: **broken** where ranges are young and steep, **worn** where they are old and low, **its own way** by the region.

## How

- **The paint is told the stone** by a number of its own in the block every shader reads, never in a shader's text; the rules read a small table by it: how far apart its joints, how sharp, how flat its pieces, its
  crystals, its bubbles, its bands. A new stone is a new line.
- **A world paints only its own stone**: no picture more than today, nothing more in a frame.
- **In the Texture Viewer**: a choice, "Its stone": the world's own, or any of the six.
- **One stone a world, as today.** Several in one world, by the region ([terrain, 2](../../terrain/2-geology.md)), would each want their own pictures: not planned here.

## The order

1. The paint told its stone, the choice in the viewer. 2. Bare rock, its three looks. 3. Scree and gravel; the sheet of stones; stony earth. 4. The grain of soil and sand, if the pictures ask for it.
**1 to 3 are done in the Texture Viewer, 2026-12-24**, tested and seen there: basalt's columns, limestone's pavement and slate on edge are told apart at a glance; granite is known by its crystals up close; the
sheets of quartz and sandstone, the third look, are the faintest of the six. 4 is not begun.
Nothing goes in the game before the owner is happy with the pictures: they are, 2026-12-24 ([part 16](16-into-the-game.md)).

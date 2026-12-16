# 09. Into Play in 3D

Part of [the seeded trees plan](../SEEDED_TREES_PLAN.md), phase 4. Started 2026-12-16 (the owner: "Alright replace all the trees in play 3d, do phase 4"). What is decided, then how far it is.

## How

**The 31 kinds stay as roles, their models go.** Which tree stands where (`camera/treePlaces.ts` kindOf and its twin on the card: a conifer by its warmth, a palm on a warm beach, a willow in a marsh) is tested,
written twice, and the land's far colours go by it. So a kind is now a place to fill: "the wood's tree that bears shade", "the cold's conifer", "the savanna's umbrella". Each world fills it with a species of its own:

- **Its climate** is the mean of the cells of the world's map where its rule puts it (`camera/worldTrees.ts`), not its cover's: a birch of the taiga and a birch of the heath are one species, grown for both.
- **What it must be** is as little as its place asks: a conifer or not, a palm, a fern, a giant, an umbrella. The rest is the seed's. Of the broad ones, the one that bears shade, the one that comes first on open ground,
  each unlike those already taken (`cast.ts` unlike).
- **Standing dead trees are no kind any more** but an age of every species.
- Bamboo and the column cactus are no trees: they keep their makers until phase 7.

**Seven ages**: the pool is 31 kinds in 7 ages (217 of the 512 a tree's number has room for); a world has some 15 to 25 kinds.

**Colours are the species' own**, its year too (04), no longer the woods' paint times a tint. The land painted as woods, far off, already reads its colour off the trees' pictures (`canopy.ts` coverCrowns): it follows.

**Its sizes** (how far its crown reaches, how thick its trunk is) are each world's, so they go in the block every shader reads (`worldGlsl.ts`), never in a shader's text.

**How they stand** (07) comes after, in the same two copies. The lower storey takes the cells the roof left empty, so a cell still holds one tree at most and no tree's numbers grow.

**Loading**: what must be there before the view shows is each species young, grown and old; the half-grown, ancient and dead come after, in the background, one picture a beat. Until its own age is there a tree is
drawn as the nearest age that is, at its own size; taken over only where it is out of view or a dot.

**Memory**: a corner packed in 20 bytes, not 48, each corner kept once: the seven ages of a world take less than its three did.

## How far

| | |
|---|---|
| A species for each role, from the world's map | Done: `worldTrees.ts`; 20 species a world at the most, the rarest kinds sharing another's |
| Drawn near, far, in shadow, through its year | Done. Leaves in the shadows too: the old trees' shadows were of their boughs alone; a fifth of the sun still reaches a shaded leaf. A larch at the trees' limit leafs out in what summer it has |
| Corners packed | Done: 20 bytes a corner, each once (`packed.ts`); a world's 20 species in 7 ages some 20 s of one thread, in up to 6 workers |
| Loading in two goes | Not done: all its trees are grown before the view shows |
| How they stand, on the card | Done (`treeStands.ts`, part 07's rule): the card and the processor agree to within some trees in 40,000. One tree a cell of 5.6 m: a roof tree that finds no room leaves its cell to a young one under the others. Some 170 trees a hectare in a mild wood, 40 of them under others (140 to 195 before, none under); the owner, 2026-12-16: "The wood density can change from the old versions, we'll need to readjust the settings for performance anyways" |
| Dead wood | Roots bent to the slope, fallen trunks laid along it from end to end, a young tree on two broken or fallen ones in five. The hand-made logs are gone (the owner, the same day: "You can get rid of old 3d logs"); the stumps and the beach's driftwood stay |
| Measured against before | **Not done**: the one run was stopped. To time with no other copy open, from a worktree of 38f8ad4b beside it: the load (the first one after a change also compiles the longer rule on the card), the card's and the page's time a frame, memory |
| The hand-made trees' code gone | **Not done**: the makers of `kinds.ts` and `make.ts` are used by the model viewer alone now, but for the bamboo and the column cactus (phase 7) |
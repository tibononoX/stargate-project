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
| A species for each role, from the world's map | |
| Drawn near, far, in shadow, through its year | |
| Corners packed | |
| Loading in two goes | |
| How they stand, on the card | |
| Measured against before | |
| The hand-made trees' code gone | |

# 07. How they stand: where each tree grows, and beside whom

Part of [the seeded trees plan](../SEEDED_TREES_PLAN.md), phase 3b. The owner, 2026-12-16, seeing a patch of forest in the Tree maker: "We'll need to rethink how the trees are distributed as well,
add that to the plan". **Nothing here is built or researched yet**: what is there, what was measured, what is to be answered, the way proposed (J: our judgement). What is measured of real woods is in
[the biomes plan, part 10](../biomes-plan/10-each-biome-its-structure.md), with its sources (its S and F numbers below).

## What is there

One rule for every land (`camera/treePlaces.ts`): the ground cut into cells of some 5 m, at most one tree in each, by the cell's own numbers; a noise opens gaps or clumps; of two whose crowns would reach more than
half into each other, one goes. Three trees in four are their stand's kind (60 m across), the young more at edges. `trees/patch.ts` runs it on flat ground with a world's grown species: the tool's "A patch of forest".

**Measured in it** (five lands of the Earth's, 8 spots of 250 m each; R as in part 10: 1 is chance, over 1 evenly apart, under 1 in clumps):

| Land | Trees a hectare | R | What real ones are (part 10) |
|---|---|---|---|
| Mild woods | 206 | 1.40 | A little over 1 |
| Wet jungle | 84 | 1.39 | About 1, its roof in layers (S234) |
| Cold taiga | 307 | 1.38 | Over 1 within a patch of one age only |
| Dry savanna | 63 | 1.30 | Under 1 at 5 m: small clumps (S236) |
| Mild, trees alone | 59 | 1.31 | Under 1: groves (flora/05) |

**So every land's trees stand like an orchard's, and alike**: two trees can never be near, whatever they are. The eye tells it in the patch: trunks evenly apart to the horizon.

## What is wrong with it, to the eye

1. **Never two trunks together**: no pair, no clump from one stump, no thicket of young ones, no tree leaning out from another.
2. **One storey.** All stand in the same roof or its gaps; nothing grows *under* a tree. A wood has its roof, a lower storey of those that bear shade, and saplings.
3. **Age by chance.** The young come anywhere; in life, in the gaps, at the edges and round their mothers. An old tree has room round it, and has shaded out what was there.
4. **Every species stands alike.** One that loves water, one that comes first after a fire, one that bears shade and one that stands alone are all drawn by the same numbers.
5. **No reason to be there.** A tree line, a dry slope, a stream bank, a windy ridge change how many there are, hardly which or how they stand.

## The way proposed

**A species' own way to stand, as genes** beside its others, weighed by its climate as they are, and telling in its form (a shade-bearer has a deep crown, part 01):

| Gene | What it does |
|---|---|
| Shade it bears | Grows under others, or only in gaps and the open |
| First or last to come | After fire, on bare ground and at edges; or in old woods |
| How far its seed goes, whether it sprouts from its roots | Its young round it, or anywhere; groves of one tree (an aspen's) |
| How near it bears its own kind | Stands of one species, or never two together, as most of a jungle's |
| Wet feet, dry feet, wind | Along water, on slopes, on ridges |

**Two scales in place of one**: a wide lattice of stands (30 to 60 m: which species, what age, since what fire or fall), then within it the trees, more than one to a cell where they are small, kept apart by **storey and
kind**, not by crowns alone: a sapling may stand under a roof, two of the roof may not. Clumps are drawn as clumps: a middle, and its few round it.

**Told by measure, not by eye alone**: R for the whole and for the roof's trees, how often a tree's neighbour is its own kind, gaps by count and size, trees by height; each land's against part 10's figures.

## What any rule must hold

- **One place a tree**, whoever looks and from however far, the same for every player, from the seed alone, nothing stored.
- **Worked out from near by alone**: the graphics card makes a tile by itself, so a tree may depend only on what is within some tens of metres. (A wood *grown* year by year, each tree answering to the next, is
  out but as a small pattern made once and laid again.)
- **Written twice, the same** (`treePlaces.ts`, `treePlacesGlsl.ts`), tree for tree: so it is settled in the tool first, on the processor, before the card's is written.
- **What it costs**: more trees are more to draw. Saplings and the lower storey have a limit a hectare of their own, agreed before (part 05), and are hidden like all that is not seen.
- The far land's painted woods show each make-up's mean: measured again after.
- No wavy bands nor contour lines (the owner's no-go).

## How to go about it

1. **Research** what is measured of it and how others do it: storeys and stems a hectare by land; how near trees stand to their own kind; gaps; tree lines; other games' and films' ways to plant a wood.
2. **Agree** on the rule with the owner, from pictures.
3. **In the tool**: the patch by the new rule beside today's, the same species, the measures under each; then on a slope, by a stream, at a tree line.
4. Only then the game's two copies, with phase 4.

| | For the owner to choose | Proposed |
|---|---|---|
| T6 | How thick may a wood be to walk through? | Real young woods can't be walked through. Thickets here and there, one can always go round |
| T7 | A lower storey in every wood? | Where its roof lets light in; none under the darkest, as in life |

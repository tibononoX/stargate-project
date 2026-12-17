# 07. How they stand: where each tree grows, and beside whom

Part of [the seeded trees plan](../SEEDED_TREES_PLAN.md), phase 3b. The owner, 2026-12-16, seeing a patch of forest in the Tree maker: "We'll need to rethink how the trees are distributed as well,
add that to the plan". **Researched and tried in the tool the same day** ("The new rule, as built" below), for the
owner to judge; the game still stands its trees by its own rule, until phase 4. What is measured of real woods: below, and in [the biomes plan, part 10](../biomes-plan/10-each-biome-its-structure.md), with its sources (its S
and F numbers). (J): our judgement.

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
3. **Age by chance.** The young come anywhere; in life, in the gaps, at the edges and round their mothers. An old tree has shaded out what was there. (It has no bare ring
   round it, though: the five nearest a giant of Białowieża stand 3.4 to 5.3 m off, about what chance gives; it is other *big* trees that stand apart.)
4. **Every species stands alike.** One that loves water, one that comes first after a fire, one that bears shade and one that stands alone are all drawn by the same numbers.
5. **No reason to be there.** A tree line, a dry slope, a stream bank, a windy ridge change how many there are, hardly which or how they stand.

## The way proposed, before the research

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

## What is measured of real woods (read 2026-12-16)

| What | Measured | Where |
|---|---|---|
| R of an old beech wood | All trees 0.97 and 1.08; the roof's 1.32 and 1.14; under 10 m high 0.78 and 0.82. Managed: 1.21 to 1.33 | [Bílek](https://dialnet.unirioja.es/descarga/articulo/3642185.pdf) |
| R by height on a mountain | Lowland 1.20 to 1.34, middle 1.05 to 1.09, harsh 0.63 to 0.84, **tree line 0.47**; young growth 0.46 to 0.82 | [Sudetes](https://jfs.agriculturejournals.cz/pdfs/jfs/2016/07/01.pdf) |
| How many a hectare | Over 10 cm thick, old beech: 261 and 338; by height (under 10, 10 to 20, over 20 m) 90, 50, 63 and 77, 63, 140 | [Slovenia](https://pmc.ncbi.nlm.nih.gov/articles/PMC3538742); Bílek |
| Patches of one species | Half of them under 50 m², three in four under 150; hardly ever over 20 to 30 m wide | [Busing](https://andrewsforest.oregonstate.edu/pubs/pdf/pub2676.pdf) |
| Nearest is its own kind | 49 % where chance gives 23 (a swamp's hardwoods) | [Dixon](https://arxiv.org/pdf/0810.0758) |
| Several trunks from one foot | 1.3 stems a plant, shrubs with them; sprouted trees 3 %, limes 12 | [SCBI](https://esapubs.org/archive/ecol/E094/195/metadata.php) |
| Standing dead | A tenth of the trunks; as much wood lies as stands | [Nilsson](https://lup.lub.lu.se/search/files/4369568/644960.pdf) |
| Savanna | 46 to 267 a hectare by how open it is (over 5 cm thick); clumps 4 to 10 m wide; 82 % of 876 African sites clumped at 20 m | [miombo](https://connectsci.au/view-large/9299644), [Axelsson](https://bg.copernicus.org/preprints/bg-2017-7/bg-2017-7-manuscript-version3.pdf) |

Not found: R of any savanna, how many trunks a clump has in a temperate wood. The public stem map of SCBI would tell both, if we may download it (the owner's to say).

**How others do it**: Horizon Zero Dawn tests density maps against a fixed pattern, one footprint a layer, so that layers never collide (GDC 2017); Ghost Recon Wildlands has big trees spawn the smaller; Deussen (1998) and
Lane and Prusinkiewicz (2002) grow whole woods year by year, which no tile can do alone. Ours keeps the way of today (of two too near, the first by its number stays: Matérn's second), each layer reading only those finished before it.

## The new rule, as built (`trees/stands.ts`)

1. **Stands**, 45 m across (a savanna's 70): each its main species, its second, and its stage: a thicket, a grown wood, an old one. Each tree reads its stand up to 9 m aside, its fire up to 26, and one burnt tree in
   twenty lives on: no line where two meet (the owner, of a burn drawn as with a ruler).
2. **Kin**: in seven squares of 20 m in ten stands a mother tree, her kind thicker for 5 to 12 m round her. A density alone, so that a cell need know only the mothers near it.
3. **The roof**: one candidate a cell, its species its stand's, its mother's or any; the biggest first. Two stand no nearer than 0.4 to 0.56 of the wider crown's width, each pair its own: no rows, and **never one crown mostly in
   another's** (the owner, of clumps that were four whole trees on one spot: "they load one onto another fully").
4. **Several trunks from one foot** are one tree, grown so (`growth.ts` `stems`): one crown, one tree's triangles. One species in ten or so of a wood, one in three where it is dry.
5. **The lower storey**: a lattice of its own, once the roof stands. Under a crown the young and half-grown of kinds that bear shade; under the sky those that come first; by their mothers, never by a trunk.
6. **On dead wood** 40 cm thick or more, in two dead trees of five, a young tree (the owner: "maybe a new baby tree can grow out of a dead one"): the model its species has anyway.

| | Mild woods | Aim | Dry savanna | Aim |
|---|---|---|---|---|
| R, all | 1.16 (today's 1.40) | 1 to 1.15 | 0.85 (1.29) | 0.7 to 0.85 (J) |
| R, the roof's | 1.31 | 1.15 to 1.3 | 1.06 | 0.9 to 1.1 (J) |
| R, under it | 0.86 | 0.6 to 0.8 | 0.67 | 0.5 to 0.7 (J) |
| Trees a hectare, of them under others | 227, 88 | 260 to 340, 75 to 90 | 60, 18 | 50 to 270 |
| Nearest is its own kind (chance) | 39 % (33) | 35 to 50 | 64 % (54) | 40 to 60 (J) |
| Crowns mostly in another | 0 (today's 2 %) | 0 | 0 | 0 |

**What it costs**: drawn, nothing more (all round the eye in a wood 153,000 triangles in full and 557,000 at the middle level, today's 153,000 and 561,000; a savanna a quarter fewer). Worked out, a second lattice a tile and each looked at
5 to 8 cells round in place of 2: to be timed on the card in phase 4.

**On a slope** (the owner: "will those lay flat on a slanted terrain?"; `trees/lay.ts`, the tool's "Ground"): a standing tree upright, its roots bent to the slope; a fallen one along the ground from its foot to its far end, over a
hump between. In the game: three of the ground's heights for each that lies.

Cold woods and jungles, once phase 3 had their trees: part 08, "What was measured". **Left for later**: tree lines, streams, dry slopes; how many of the lower storey at most.

## What any rule must hold

- **One place a tree**, whoever looks and from however far, the same for every player, from the seed alone, nothing stored.
- **Worked out from near by alone**: the graphics card makes a tile by itself, so a tree may depend only on what is within some tens of metres. (A wood *grown* year by year, each tree answering to the next, is
  out but as a small pattern made once and laid again.)
- **Written twice, the same** (`treePlaces.ts`, `treePlacesGlsl.ts`), tree for tree: so it is settled in the tool first, on the processor, before the card's is written.
- **What it costs**: more trees are more to draw. Saplings and the lower storey have a limit a hectare of their own, agreed before (part 05), and are hidden like all that is not seen.
- The far land's painted woods show each make-up's mean: measured again after.
- No wavy bands nor contour lines (the owner's no-go).

## For the owner

| | For the owner to choose | Proposed |
|---|---|---|
| T6 | How thick may a wood be to walk through? | Real young woods can't be walked through. Thickets here and there, one can always go round |
| T7 | A lower storey in every wood? | Where its roof lets light in; none under the darkest, as in life |

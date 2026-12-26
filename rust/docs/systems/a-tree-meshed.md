# A tree meshed

## Job

A grown tree's corners, in full, at its middle level and at its far one, as today's game makes them: its thick wood one smooth surface, its thin wood tubes, its last shoots twig cards, its leaves cards on them (a crown's sprays, a spire's needles, a tuft's fronds); its bounds, its crown, and the numbers the trees' shader reads of its leaf and its bark.
**Not its job**: growing its wood ([a tree grown](a-tree-grown.md)); a species' numbers ([a world's species](a-worlds-species.md)); drawing it, its pictures from afar, picking which stand in view (to come: plan, part 06, the trees' steps d to g).

## Owns

- `forms/src/mesh/mod.rs`
- `forms/src/mesh/tree.rs`
- `forms/src/mesh/lay.rs`
- `forms/src/mesh/wood.rs`
- `forms/src/mesh/fold.rs`
- `forms/src/mesh/leaves.rs`
- `forms/src/mesh/fronds.rs`
- `forms/src/mesh/packed.rs`
- `forms/src/flora/ribbed/mod.rs`
- `forms/src/flora/ribbed/lay.rs`
- `forms/src/flora/ribbed/tube.rs`
- `forms/src/flora/culms/mod.rs`
- `forms/src/flora/culms/forms.rs`
- `forms/src/flora/culms/profile.rs`
- `forms/src/flora/culms/lay.rs`
- `forms/src/flora/culms/tube.rs`
- `forms/src/climbers/lay.rs`
- `forms/tests/climbers.rs`
- `forms/tests/far_level.rs`
- `forms/tests/meshed.rs`
- `forms/tests/ribbed.rs`
- `forms/tests/culms.rs`

**Door**: `mesh::tree`: `made`, `made_in` (the game's: its boughs sagging by its world's gravity, [a tree grown](a-tree-grown.md); a column cactus, a bamboo its own maker's), `LIMITS`, `Made` (`packed`; `foot`: its trunk's radius at its foot, its first joint's, for whoever walks into it; `feet`: a bamboo's posts, x, z and radius, empty for every other), `tree_from`, `Tree`; `mesh::packed`: `Packed`, `Level`, `CORNER`; `mesh`: `STRIDE`, `mat` (the materials' numbers). The column cacti (`flora::ribbed`, plant-maker-plan/04): `whole` (a `Whole` of `Sort::Ribbed`, of a form asked or its seed's), `whole_in` (the same from a table of the forms' ranges given, as the Ascended Editor saved it: `Columns`), `made`, `Ribbed` (`of`, `of_in`; its `most` and `ribs` from the table it was drawn by, what laying it out reads), `ColumnForm`, `COLUMN_FORMS` (each by its name), `FORMS` (`Range`, `Ribs`), `AIMS`, `RATIO`, `most_triangles`, `laid` (`Laid`, `Stem`, `Ring`: its stems' rings and their ribs). The bamboos (`flora::culms`, plant-maker-plan/03): `whole` (a `Whole` of `Sort::Culms`, of a form asked or its place's and its seed's), `whole_in` (from a table of the forms' ranges given: `Bamboos`), `made`, `Culms` (`of`, `of_in`; `Node`, what its nodes are painted by; its `own`, its form's own numbers from the table it was drawn by: laying out and meshing read nothing else), `BambooForm`, `BAMBOO_FORMS` (each by its name), `FORMS` (`Range`, its `odds_at` a place; `Own`), `RATIO`, `most_triangles`, `laid` (`Laid`, `Culm`, `Ring`, `COUNT`), `Joints` (a culm's internodes: `below`, how many lie under a place; `SHORT`).

Door sum: `ce1c0f8f`

## In and out

In: a species whole, the tree's number in it, its age (`made`); or a skeleton and what it is made of (`tree_from`). Out: a `Tree`: two lists of corners, twelve 32-bit numbers each (its place, the way it is lit from, its colour or the way its wood runs, its material with a leaf's own number over it, its two own), three corners a triangle; its bark's colour, its crown's middle and half-size, the sphere round it, its leaf's and its bark's numbers. Any thread; nothing kept; some 76 ms a tree with its growing.

## How it is built

`tree.rs`: each level in turn, full first, within the triangles its age may have (`LIMITS`): a third for its wood, the rest for its leaves, each bigger for those missing.

1. **Its wood laid** (`lay.rs`): every limb from its foot on, as a line of joints: what is thick enough is a length of the smooth surface; thinner, a tube with fewer bends the higher it stands; the thinnest a card from its foot to its end. Where each joint lies on what was drawn is kept, so each shoot starts on its wood, not where it grew. Coarser and coarser until its thin wood fits its share.
2. **Its thick wood** (`wood.rs`), once for all its levels: a field on a grid near the wood alone (each limb a tapered capsule, blended into what is there: each joint filleted), its roots flaring in; what its breaks took cut out of the field, and bits left in the air removed; surface nets over it; then folded (`fold.rs`, Garland and Heckbert's edge collapse: the cheapest edge first, never one that turns a triangle over) down to the full level's share, and on from there to the middle one's. Each corner's normal from the field, its colour the way the wood runs. A triangle wholly on a break is flat, torn wood.
3. **Its leaves**: a crown's (`leaves.rs`): its last shoots gathered in masses by their bough, each mass lit as one round heap; sprays in turn over all its shoots, as many as lie as deep as its leaf's area asks, each in a plane near level low and inside, steeper on top and outside. A spire's: a spray on each side twig, lit a bough at a time. A tuft's (`fronds.rs`): each frond a curve of its own, leaflets in two rows, a fan on its stalk, or a sword. Its bare twigs last.
4. A dead tree's pieces not reached from the ground are taken away (`settle`).
5. **As the game keeps it** (`packed.rs`, `Made::packed`): each corner once, in 20 bytes in place of 48 (its place 16 bits each way over the tree's own box, its own number with it; its normal 8 bits each way with its material; its colour 10 bits each; its place on its card two half floats), and which makes each corner of each triangle; where its twigs begin; how it is stretched to fill its pictures (`squash`).

The field is kept in 32 bits and every sum is in today's order, as in the growing: the folding picks the cheapest edge each time, and one last place would pick another.

**A bamboo** (`flora/culms`), nothing grown: its form's ranges are one table (`forms.rs`). `lay.rs` places 6 to 8 culms (a clump's round its foot, leaning out, a grove's 1.5 m apart and more), each a line that bends over at its top as far as its form arches, one or two of this year's white with wax, a shoot or two in their sheaths, an old one's last dead. `profile.rs` gives each its internodes, short at the foot, longest at some 0.42 of their count. `tube.rs` meshes them: rings by length and by bend, never one a node: each corner tells how many internodes lie below it (`mat::CULM`), and the paint draws a node at every whole number, so the middle level's few rings keep them all. Branches leave the nodes on one side and the other in turn (full level only); leaves are the trees' sprays, few leaves to each, hanging, each culm's lit as one plume, as many as its triangles leave room for and bigger for those missing.

**Its far level** (docs/plant-maker-plan/26; the game's own, none of today's), the last before its pictures: made as the middle one is, within the third number of its `LIMITS`, some two fifths of its triangles: its wood folded on till it strays 12 cm, its sprays under half as many, each longer by as much and further back on its shoot, so that its crown ends where it did (`leaves.rs` `FAR`). A bamboo's has two fifths of its middle one's; a column cactus's is its middle one. Its box is the other two's (`packed.rs`).

**What climbs it** (`Matter.climbers`, [a world's species](a-worlds-species.md); none on a tree of today's). `climbers/lay.rs` lays it after the wood and before the leaves, on the skeleton's joints and what was drawn of them, within 0.17 of the level's triangles (`SHARE`), which the leaves then have less; none on a sapling or a fallen tree, each form from its own age on (ivy half-grown, ropes grown, shelves old). Each thing carries its own number over its material (`mat::ROPE`, `CREEPER`, `CREEPER_FALLS`, `BEARD`, `SHELF`: 64 to 68), so that each standing tree shows its own share ([trees drawn](trees-drawn.md)). The ball counts them at both levels; the crown's box does not.

## What is modular

A kind of leaf: an arm of `Meshing::mesh` and its file. A material: a number in `mat`, and its painting in the trees' shader (to come).

## What must hold

- Their roots' ends taken off (they lie under level ground, each corner), 888 trees (one species in four as described; one in sixteen at all seven ages) are today's to the bit at both levels, with their bounds, crowns, leaf and bark numbers, and packed as the game keeps them, but the 52 on plank roots, held to their growing, leaf and bark alone (their planks are ours): `a_species_trees_are_meshed_as_today_s`, where today's answers are at hand (`tools/today/answers/main.ts trees`, then `meshed`).

- A far level under two thirds of the middle one's triangles, its crown as wide, as high and as thick with leaves: `a_tree_s_far_level_is_its_middle_one_with_fewer_triangles`.
- A climbed tree within `LIMITS` at every age, its climbers within its ball at each level, its twigs last, none on a sapling, the same made again: `a_climbed_tree_holds`; each form within its ranges, some 92 of 100 right-handed: `each_form_is_drawn_within_its_ranges`; none where it is dry or open, beards and shelves alone where it is cold: `a_place_has_its_own`.

## Why so

To the bit, not to a likeness: the same reason as the growing, and here it costs nothing more once every sum is in today's order.

## Cost

Some 76 ms a tree on one thread, growing and both levels together (measured over the test's 888); a grid of up to seven million cells for a moment.

## State

2026-12-22: the bamboos (kind 18) are made here, nothing grown: five forms (thicket, giant, thorned, grove, mountain), each of seven ages within its form's aim (`culms.rs`), some 3 ms an age. Their branches are of `mat::BARK`, whose paint reads the bark's twelve numbers: a bamboo's twelve mean its nodes, so that paint must not read them for one.

2026-12-23: a standing tree's roots go on into the ground (`root_ends`, ticket 108): their ends, 12 cm down, hung in the air on a slope's downhill side. Each has a piece more from its very end, as thick, a straight taper nearly upright, as deep as it lies far out (a knee in it came out of steep ground beside the root), all of it under level ground, so nothing changes there. Laid apart, first in each level (`Tree::ends`, their corners), over `LIMITS`: 70 triangles in full, 40 at the middle level; its wood, its leaves, its bounds and its pictures' fit are as without them.

2026-12-22: the plank roots are the Rust game's own, no longer today's (the owner: "their trunk's base is doubled and spiky", "reshape the plank roots in Rust"): stood round the trunk's own middle (round the model's, they met beside a trunk that stands off it, two of them a pointed cone), some 4.5 m high at the most (7.5), a wedge a third of the trunk's width where it meets it, their top edge a fuller curve (`planks`). A tree on plank roots is meshed otherwise than today's since.

2026-12-22: the column cacti (kind 12) are made here, nothing grown: five forms (saguaro, cardon, organ pipe, tree cactus, woolly), each a ribbed tube of rings whose ribs follow its girth one at a time, spines a fin on the crests (mat 35), its middle level a painted smooth tube, a dead one a cage of its ribs' wood; each age within its form's aim (`ribbed.rs`).

Written on 2026-12-20. Not yet called by the game: the trees' shaders, their drawing and their pictures from afar come next (plan, part 06, steps d to g).

# Rocks made

## Job

A world's own rocks and stones: which kinds its grounds call for, each a rock come one way (in place, fallen, by a river, the sea, ice, wind, frost, a crater or a volcano, or lain in its soil; ice standing on ice, and what broke off it; what is left standing of a wall of rock, an arch or a hollow wall), what each looks like, how many of each size there are; each kind's two to four forms, whole, at a middle level and in as few faces as their outline takes.
**Not its job**: which bedrock a world has ([what a seed is](a-seeds-world.md): `rules::environment::rock_of`); which grounds it has and where stones lie ([a world's numbers](a-worlds-numbers.md), [where things stand](where-things-stand.md)); drawing them and their paint ([things drawn](things-drawn.md)); what whoever walks meets of them ([play](play.md)).

## Owns

- `forms/src/rocks/mod.rs`
- `forms/src/rocks/families.rs`
- `forms/src/rocks/laws.rs`
- `forms/src/rocks/kinds.rs`
- `forms/src/rocks/looks.rs`
- `forms/src/rocks/ways.rs`
- `forms/src/rocks/arches.rs`
- `forms/src/rocks/solid.rs`
- `forms/src/rocks/shape.rs`
- `forms/src/rocks/skin.rs`
- `forms/src/rocks/breaks.rs`
- `forms/src/rocks/whole.rs`
- `forms/src/rocks/grain.rs`
- `forms/tests/rocks.rs`

**Door**: `rocks::kinds`: `stones` (a world's: from its seed and its `Grounds`: its bedrock, what its crust makes, its ways with each one's `Place`; `stones_in`: from a table of ranges told), `Stone` (`of`: one of any rock and any way, askable by name; `of_in`, its rock's ranges told, as the Ascended Editor saved them; `name`, `size_at`), `WAYS`, `Way`, `Turned`, `Paint`, `whose`, `Stone::room`, `MOST` (16 kinds), `FORMS_MOST`, `ALL_FORMS` (40); `rocks::looks`: `PAINTED` (each rock's looks: how many, its beds, rind and lumps), `Picture`, `Worn` (`Stone::wears`), `worn_by`, `wearing`, `rock_of`, `pictures`; `rocks::families`: `FAMILIES`, `Family`, `Ranges`, `Breaks`, `RANGES` and its type `Rocks`; `rocks::laws`: `Law`, `lots`, `Lot`, `KNOTS`, `FLOOR` (0.3 m), `BIG` (0.6 m), `CAPS`; `rocks::whole`: `form_of` (a kind's form: `Form`, its `full`, `middle` and `rough` `Mesh`, its `shape` for whoever walks), `CORNER`, `ACROSS`, `FULL_MOST`, `MIDDLE_MOST`; `rocks::shape`: `Shape`, `shape_of`, `Open` (what of it one goes in under, `Shape::opened`), `SIDE`; `rocks::arches`: `Drawn`; `Way::stands` (an arch or a hollow wall); `rocks::grain`: `grain_blocks` (the two blocks every rock is painted with), `smaller`, `SIDE`.

Door sum: `29fd1865`

## In and out

In: a world's seed and its grounds. Out: its kinds (`Stone`: numbers alone), and for each form its meshes: nine 32-bit numbers a corner (its place, its way out; how far up its rock's beds it is, how light it is there; how much of an edge it is, with its side's own way out: `edged`), three corners a triangle (16 bits). Its foot at y 0, a metre long; what of it is over its ground lies in its kind's ball (`Stone::ball`).

## How it is built

1. **Its kinds** (`kinds.rs`, `stones`; docs/plant-maker-plan/06-stones.md): a world's rocks (its bedrock; one more its crust makes, brought by its ice and its rivers; scoria where it has volcanoes) by the ways it has, one a way or two, 16 at the most. Each kind's numbers from its rock's ranges (`families.rs`: nine rocks, granite to quartzite, and ice, each how it breaks, how fast it wears, what it is painted with), bounded by its way (a shore's flat, a river's blades and discs) and worn by its place's climate: split above the trees, round where it is warm and wet.
2. **How many of each size** (`laws.rs`): stony ground by Golombek's law (the share of ground under stones over D is k e^(-qD)), what fell or was thrown by a power of its size, a river's and a shore's round a middle size. Nothing under 0.3 m (the ground's own: LOOK_RULES, "no pebbles as things"), nor under 5 cm out of its ground: a flat rock's begin a little wider, 0.36 m at the most, where the ground's widest painted stone ends (`floor_of`). Under that floor the same law tells how much of the ground its painted ones cover, large, middle and small, and how round (`Stone::under`, `round`; docs/rust-plan/20, small stones); a river's and a shore's have pebbles of a size of their own there. From 0.6 m on, the big things' cells. `lots` gives each lattice how many a hectare, and four knots of their sizes.
3. **How it lies** (`ways.rs`): a stone turned, dipped and sunk in its ground, each form of a kind to its own depth between its way's two (from a fifth of it to over two thirds; the first the deepest), deeper where a leaning block's raised end would stand clear (`stands`), a thin plate flatter and never wholly under; every third of the fallen, a volcano's and a crater's a heap of three to five; the bedrock itself as it stands (granite in tiers, basalt in columns, sandstone in ledges, limestone in blocks with gaps, slate on its edge, quartzite in spires). Ice that stands (`tower`, `blades`; docs/rust-plan/20, 15, I5): a spire of seven flat sides leaning in, its top broken off aslant twice, most cracked across and slid; what split from it beside it, lower; blades three to five side by side, all one way. Its size is its height, its room narrower for that (`Stone::room`).
4. **How it breaks** (`breaks.rs`): blocks cut by three pairs of flat sides nearly square, corners and edges off (`block`); beds (`bedded`), columns of three to eight sides (`column`), splinters (`splinter`); lumps, some 26 sides round it (`lump`), for what rolled, bubbled or has no crack to follow; facets where wind or ice ground it.
   - **An arch and a hollow wall** (`arches.rs`, since 2026-12-30): no flat sides hold what one walks under. Each is a row of outlines joined, an arch's from one foot to the other, thinner at its crown, one leg the slighter; a wall's from end to end, up its back, over its top to its brow, in under that. Its beds stand out by turns, a line between each and the next. Two to four blocks that fell from it lie by it. Its light is hidden by its own few faces (`Drawn::hides`), which throw its far shadow too; what of it one goes in under is told with its shape (`shape.rs` `Open`: its underside over a grid, and its lowest faces).
5. **Its faces** (`solid.rs`): what is inside all of a piece's sides, cut out of a great cube side by side; corners closer than a splinter joined.
6. **Its skin** (`skin.rs`): each face flat but for a narrow rim along its edges, where it turns softly into the next; no triangle's edge too long (`split`). Each corner knows the side it is of (`Skin.side`; one on an edge, two sides': none). Worn (`weather`): each corner drawn to the middle of those round it, then made uneven by a soft noise, as many rounds as its wear.
7. **The whole** (`whole.rs`): fitted to its ball; the light left at each corner (forty ways over half a sphere: what its ground and its other pieces hide), finer where it goes quickly; what is deeper than its ground left out. The first corner of each triangle is one of its side alone, and tells that side's own way out in the number of its edge (`edged`; a worn stone's sides are gone: none), so that the paint finds where one side ends and the next begins without the screen's own steps, which came out as a comb of fine lines. Its middle level is the same skin folded edge by edge to a quarter of its triangles (`folded`, the trees' `mesh::fold`); its rough copy, sixteen flat sides that just hold it, for the sun's far map.
8. **What it wears** (`looks.rs`; docs/plant-maker-plan/23-rocks-painted-better.md): which of its rock's looks, broken or worn, by the way it came, and where that says nothing by its world's seed, one body of rock alike; slate's may be two, by each stone's own number.
9. **Their grain** (`grain.rs`, today's `rocks/grain.ts`): two blocks of 64 numbers a side, four bytes a place, the same for every rock of every world: a soft noise and how it climbs along each axis; round spots strewn in space, a fleck's own number, two more soft noises. Each goes on past its sides. The card reads them in place of some forty sums a pixel, their smaller ones farther off (`smaller`).

## What is modular

A rock: one more of `Family` with its row of `Ranges`. A way: one more of `Way`, an arm in `Stone::of`, `law_of` and `ways.rs`, then where it lies (`world/src/numbers/stones.rs`).

## What must hold

- Every rock come every way is whole, in its ball, within 3,300 triangles, 800 at its middle level and 240 rough, its middle level as high as itself within 5 cm: `every_stone_is_whole_and_in_its_ball`.
- A river's and a shore's are rounder than what fell or frost split, whatever the rock: `a_stone_is_as_worn_as_the_way_it_came`.
- A world's kinds are its grounds', 16 at the most, 80 forms, the same seed the same: `a_world_s_kinds_are_as_its_grounds_call_for`; made in time: `a_world_s_stones_are_made_in_time`.
- Each triangle of a broken stone tells its own side's way out, a worn one's none, at both levels: `a_side_s_way_out_comes_back_as_it_was_told`, `a_broken_stone_s_triangles_know_their_side`.
- Most lie a third of their height and more in their ground, and no end of a broken one stands clear of it: `stones_lie_well_down_in_their_ground_each_its_own_way`, `no_end_of_a_broken_stone_stands_clear_of_its_ground`.
- What stands on ice is taller than wide, down in its ground, no two forms alike: `what_stands_on_ice_is_tall_and_of_its_ice`; ice stands and lies on ice alone, and nothing else is of it: `a_world_s_kinds_are_as_its_grounds_call_for`.
- One walks right through under every arch, a hollow wall has room under its brow and a whole back: `one_goes_in_under_an_arch_and_a_brow`; what stops a walker there, and what he stands on: `an_arch_is_walked_under_and_stood_on` (`sim/tests/met.rs`).
- A law's stones as many as the plan's table has them: `a_law_lies_as_the_plan_has_it`; what they cover, each one's disc summed: `a_law_covers_what_its_stones_do`.
- Where a kind's things begin its ground's paint ends, none between: `under_a_kind_s_floor_its_ground_is_painted_with_it`, `a_flat_one_begins_wider`.
- Every look is worn somewhere, a river's stones its worn picture, a fresh break its broken one: `every_look_kept_is_worn_somewhere`, `a_stone_wears_what_became_of_it`.
- The grain's two blocks go on past their sides with no seam: `the_rocks_grain_has_no_seam`.

## Why so

Today's game has ten forms in its bedrock alone, whatever its ground. The owner, 2026-12-22: "don't limit to the few types we have already", "It's a full rework": so they are no longer today's, and the test that held them to it is gone.

## Cost

A world's forms with their levels, 76 to 80 since 2026-12-25: 243 to 380 ms of one thread by its rock (beside other tests; sandstone and slate, many beds, the longest), on a job's thread as the world is opened; the grain 35 ms, once.

## State

2026-12-22, the plant maker's slice 5. Seen in the engine: some thirty of the 99 pairs of rock and way close, and three grounds of two worlds. Not timed on the card. 2026-12-25: six forms a kind, four on a shore, each its mirror image too; a thin plate lies flat where, tipped, an end of it would stand clear of its ground, and one broken so aslant that its edge does even then is broken again (`ways.rs` `one`).

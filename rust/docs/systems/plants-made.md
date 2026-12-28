# Plants made

## Job

The plants that grow among the trees and the stones, and what is left on the ground, each world's own: its low cacti, mushrooms, bushes, small plants, and its stumps, driftwood, uprooted and termites' mounds; each in full and at its middle level, with its bounds, its crown and its year. What every thing's kind is called, how big it is and the room it keeps (`things.rs`).
**Not its job**: the forest's trees, grown another way ([a tree grown](a-tree-grown.md)); where plants stand ([where things stand](where-things-stand.md)); drawing them ([things drawn](things-drawn.md)); a world's rocks ([rocks made](rocks-made.md)).

## Owns

- `forms/src/flora/mod.rs`
- `forms/src/flora/parts.rs`
- `forms/src/flora/supple.rs`
- `forms/src/flora/shut.rs`
- `forms/src/flora/year.rs`
- `forms/src/flora/makers.rs`
- `forms/src/things.rs`
- `forms/tests/things.rs`
- `forms/src/flora/cacti/mod.rs`
- `forms/src/flora/cacti/shapes.rs`
- `forms/src/flora/cacti/chollas.rs`
- `forms/tests/cacti.rs`
- `forms/src/flora/fungi/mod.rs`
- `forms/src/flora/fungi/shapes.rs`
- `forms/tests/fungi.rs`
- `forms/src/flora/shrubs/mod.rs`
- `forms/src/flora/shrubs/dress.rs`
- `forms/src/flora/shrubs/homes.rs`
- `forms/src/flora/shrubs/table/mod.rs`
- `forms/src/flora/shrubs/table/mild.rs`
- `forms/src/flora/shrubs/table/cool.rs`
- `forms/src/flora/shrubs/table/dry.rs`
- `forms/src/flora/shrubs/table/hot.rs`
- `forms/tests/shrubs.rs`
- `forms/src/flora/herbs/mod.rs`
- `forms/src/flora/herbs/shapes.rs`
- `forms/src/flora/herbs/bursts.rs`
- `forms/src/flora/remains/mod.rs`
- `forms/src/flora/remains/mounds.rs`
- `forms/src/flora/remains/shapes.rs`
- `forms/tests/remains.rs`
- `forms/src/flora/herbs/blooms.rs`
- `forms/src/flora/herbs/table.rs`
- `forms/tests/herbs.rs`

**Door**: a plant's year (`flora::year`: `Look`, one of its four moments; `look_now`, its look at a moment, `LookNow`; its flowers in its world's colours, `Blooms`, `BLOOMS`; `mean_leaf`; `BARE_TWIGS`); `flora`: `Plant`, `plant_of`, `Level`, `Mesh`, `Rng`, `STRIDE`, `mat`; the makers a world's own kinds still use, their numbers (`flora::makers`: `palm`, `tuft`, `lilies`, `pencils`) and their parts (`flora::parts`: `limb`, `path`, `card`, `buds`, `rosette`, `turned`); `things`: `KINDS`, `MANY`, `name`, `sized`, `size_of`, `size_in`, `room`, `STONES`, `stone_of`, `Ball`. A world's low cacti (`flora::cacti`): `low_cacti` (its own, four at most; `low_cacti_in`, from a table of the forms' ranges given, as the Ascended Editor saved it: `Lows`), `LowCactus` (`of`, a form asked; `of_in`, its ranges given; `cholla_of`, one way of growing; `made`, `plants`, `stands`, `painted`, `seen`, `look`, `picture_look`, `year_in`, `tubercles`, `joints`), `Cholla`, `HABITS`, `CHOLLA_MOST`, `LowForm`, `LOW_FORMS`, `RANGES`, `Ranges`, `pull`, `tubercles_on`, `MOST`, `FULL_MOST`, `MID_MOST`, `FROST`, `LEAN_SPREAD`, `GOLDEN`, `SPINE_COLOURS`. A world's mushrooms (`flora::fungi`): `mushrooms` (its own, four at most, by its `Grounds`; `mushrooms_in`, from a table of the forms' ranges given: `Fungi`), `Mushroom` (`of`, a form asked; `of_in`, its ranges given; `made`, `standing`, `look`, `picture_look`, `name`), `Form`, `FORMS`, `RANGES`, `Ranges`, `Outline`, `Under`, `Top`, `Stem`, `Home`, `One` and `laid` (how one group stands), `MOST`, `HAND`, `FULL_MOST`, `MID_MOST`. A world's bushes (`flora::shrubs`): `shrubs` (its own, eight at most, by its `Grounds`; `shrubs_in`, from a table of the forms' ranges given: `Shrubs`), `Shrub` (`of`, a form asked; `of_in`, its ranges given; `name`, `low`, `made`: its `Made`, the plants, their ball, their leaves' colour; `painted`, `look`, `picture_look`, `far`), `Form` (`ranges`), `FORMS`, `RANGES`, `Ranges`, `Grows`, `Blade`, `Lay`, `Where`, `Flowers`, `Marked`, `Home` (`forms`), `HOMES`, `MOST`, `STANDS`, `GROWN`, `FULL_MOST`, `MID_MOST`. A world's small plants (`flora::herbs`): `herbs` (its own, 22 at most, by its `Grounds`: each a `Ground`, its place, its area, its `Turf`; `herbs_in`, from a table of the forms' ranges given: `Herbs`), `Herb` (`of`, a form asked; `of_in`, its ranges given; `name`, `low`, `casts`, `beds`, `made`, `painted`, `look`, `picture_look`, `far`), `Form` (`ranges`, `grassy`), `FORMS`, `RANGES`, `Ranges`, `Cut`, `Flowers`, `Head`, `End`, `Law`, `Home` (`needs`: `Need`), `HOMES`, `MOST`, `FULL_MOST`, `MID_MOST`. What is left on a world's ground (`flora::remains`): `remains` (its own, a kind of each its `Ground` calls for: its trees' `Wood`, its savanna), `Remains` (`of`, a form asked; `name`, `plants`, `foot`, `painted`, `look`, `picture_look`), `Form` (`name`, `nest`, `sized`), `FORMS`, `Nest` (`small`), `NESTS`, `EACH`, `MOST`, `earth_of`. The things' kinds (`things`): `KINDS`, `MANY`, `name`, `sized`, `size_of`, `size_in` (by sizes given: a world's own kind's), `room`, `Ball` (`NONE`: of a kind its world has not), `STONES`, `stone_of` (the numbers a world's own stones have: [rocks made](rocks-made.md)).

Door sum: `d2bf5b0c`

## In and out

In: a world's seed, its climate by place, its ground, its trees (`Ground`, `TreeWorld`), its flowers' colours (`Blooms`). Out: a `Plant`: two lists of corners, twelve 32-bit numbers each as a tree's (its place, the way it is lit from, its colour or the way its wood runs, its material with a leaf's own number over it, its two own), three corners a triangle; its bark's colour, its crown's middle and half-size (none where it has no leaf), the sphere round it.

## How it is built

Four makers of the game this one comes from (`trees/make.ts`), moved line for line, which some small plants are still made by with their own world's numbers: each a short function from a seed and a handful of numbers, drawing from a run of its own (`Rng`). They share a few parts (`parts.rs`): a limb along points, a card along a curve, buds round a point, a rosette of leaves or fronds, a shape turned round an upright axis. A plant is made twice from the same draws (`plant_of`): in full, then at its middle level, where a maker halves its counts; each leaf carries a number of its own, drawn as it is made, for what the season does to it.

**The things' kinds** (`things.rs`): 43 numbers the land's rules write for a thing (`world/rules/lies.wgsl`), eight of them rocks, two stones, the rest plants and what is left on the ground, each with its name, how big it is (its least and how much more, in a byte), the room a big one keeps round it. What each is drawn as is its world's own; one its world has not has no ball (`Ball::NONE`), and is drawn nowhere.

**A world's low cacti** (`flora::cacti`, the plant maker's slice 2, docs/plant-maker-plan/04-cacti.md): made anew from a world's seed, not today's. Which forms a world's deserts call for (barrel, globes, cholla, prickly pear: none colder than a form's frost, never two of one form, four at most), each kind's genes drawn within its form's ranges (one table, `RANGES`), taller under a weaker pull; each made as the plants are, full and middle, at its true size: a barrel's ribbed tube leaning to the sun's side (+z: the game turns it) with a fringe of spines on its crests and a crown of flowers, a mound of globes with their tubercles on Vogel's angle, a cholla in one of five ways of growing (`HABITS`: teddy-bear, jumping, cane, staghorn, pencil: `chollas.rs`), joint on joint into the room its crown has left, what carries many old wood, four plants a kind as a bush's (`LowCactus::plants`), with a paint of its own (materials 69 to 71, `draw/shaders/chollas.wgsl`), a prickly pear's pads each from its last one's rim facing east and west. Their skin is painted by the plants' program as a cactus's (mat 35 and 36, its colour the plant's bark); their flowers and fruit are bud cards by their year. Every form can be asked by name (`LowCactus::of`), for the Nature Viewer.

**How much of the sky's light is left inside** (`flora::shut`; docs/rust-plan/22-how-plants-look, PL3, 2026-12-25; the bushes alone for now): worked out once as a plant is made. Its leaves' area is laid in a grid of twelve cells at the most, from each cell the sky is looked at nine ways, each way's light less by the leaves it goes through (Beer's law). What is left rides as the length of a corner's way out (0.06 to 0.99; a length of 1 tells none, and its plant is lit by its ball as before). A leaf's colour goes from its kind's deep to its sunny by the light it grew in, a third by its own chance. The middle level reads its full one's grid, and is brought to the same light on the whole (`levelled`).

**How each gives way to the wind** (`flora::supple`: `Supple`, `STILL`, `Whole::supple`, `herbs::Form::supple`, `shrubs::Form::supple`; docs/plant-maker-plan/21-the-wind.md): how far its top goes over, its boughs swing, its twigs flutter, how long it takes; by what it is, a tree by how slender its trunk is too. Cacti, cushions, mats, mushrooms and what is left on the ground never move.

**A world's mushrooms** (`flora::fungi`, the plant maker's slice 4, docs/plant-maker-plan/05-mushrooms.md): made anew from a world's seed. Seven forms (agaric, bolete, funnel, parasol, ink cap, puffball, wood tuft), four at most a world, no two of one form: its woods' by their trees' needles and warmth, its moist meadows'. Each kind's genes are drawn within its form's ranges (one table, `RANGES`), no cap over a hand (25 cm). A kind's model is one group: a bolete alone, a tuft of a dozen, each mushroom of its own age, its cap's outline between a bud's and an old one's; a cap and a stem turned round, 224 triangles a mushroom at most, 64 at the middle level. What is finer is painted (`draw/shaders/fungi.wgsl`, mat 46 of the plants' program): gills, pores, ridges, warts, scales, lines, shag, pimples, a skirt, a net, bands. Every form can be asked by name (`Mushroom::of`).

**A world's bushes** (`flora::shrubs`, the plant maker's slice 6, docs/plant-maker-plan/09-bushes.md, 16): forty forms, each after real shrubs measured (docs/flora/23, 25), from a mat at the ankle to a mallee of 6 m, eight kinds at most a world, no two of a form: at most a tall one and a low one for each of twelve sorts of places (`homes.rs`), four of which (steppe, cold desert, a desert's green ribbon, moor) take first what their likes have (`kin`), and none a form its winter would kill (`bears`). A kind's genes are drawn within its form's ranges (`table/`), its leaf, bark, greens and year as a tree's of its place are (`leaf`, `bark`, `pigment`, `age::look_of`). A kind is four plants (`STANDS`): young, grown, marked by its place (`Marked`: blown to its lee, bitten level, or neither), old; each grown bud by bud from its foot by [the trees' grower](a-tree-grown.md) (`grow::shrub`), then dressed (`dress.rs`) at its true size: its wood in tubes, the last twigs and thorns cards, its leaves on its newest joints alone, as its form bears them (`Lay`: fanned, level, along the shoot, in a rosette), all lit as the one mass; its flowers and fruit on its shoots' ends or along its wood; its dead stems bare and grey. All four are brought to where the grown one is just its kind's height, in one ball. 4,000 triangles a plant at most, 1,000 at the middle level; nothing under its ground. Every form can be asked by name (`Shrub::of`).

**A world's small plants** (`flora::herbs`, the plant maker's slice 7, docs/plant-maker-plan/10-small-plants.md, 17, 27): forty-four forms, ferns, flowers (sixteen forms; a kind's come in up to four sorts, `Sort`, each its own petals and colours: `blooms.rs`), creepers, domes, big leaves, what is like grass, what stands in water, 22 kinds at most a world. Moss, lichens and cushions (`heaps`) are domes that go on under the ground, smaller ones out of their rims, with sprigs, and lean as the ground does (`Turned::Lying`): stood upright and smooth, a slope cut them in dark ovals (ticket 177). Each of nine sorts of places (`HOMES`) asks for parts, the numbers of today's kinds that had them (`needs`): its first two always, the rest in the world's own order, so that not every world has bracken or feather grass; a form already had is not made twice but for what a place needs the most, one kind then taking the part in both, or what is like it (`like`). Genes within the form's ranges (`table.rs`), greens and year as a tree's of its place, what is like grass in its place's grass's; flowers of the colours, and as many of each, as eight floras of the Earth. Laid at true size (`shapes.rs`); a frond, a leaf or a head is one card cut by its kind's numbers (`painted`; materials 60 to 63, `draw/shaders/herbs.wgsl`). 1,500 triangles at most, 720 at the middle level, which is its whole model where it stands in closed beds (`beds`). Every form can be asked by name (`Herb::of`).

**What is left on a world's ground** (`flora::remains`, docs/plant-maker-plan/19-what-is-left.md): five forms (stump, driftwood, uprooted mound, termite mound, small termite mound), a kind of each its ground calls for: the first three where it has trees, the mounds where it has a savanna. No stump is sawn. Termites build in seven ways (`NESTS`, `mounds.rs`; docs/plant-maker-plan/25-termite-mounds.md), five big, two small. A kind is four plants (`EACH`), at their true size, 3,200 triangles one at most, 1,400 at the middle level; painted as dead wood or earth (materials 72 and 73, `draw/shaders/remains.wgsl`). Every form can be asked by name (`Remains::of`).

## What is modular

A family: a folder of `flora/`, its forms' ranges in one table, a maker a form. A form: a row of its family's table and its shape.

## What must hold

- Each of the things' numbers has a name of its own and, but for the stones', a size; only what is big keeps room round it: `each_number_has_its_name_and_size`. A year goes through its four moments, round and round: `a_year_goes_through_its_four_moments`.
- A world's mushrooms within their forms' proportions, no cap over 25 cm, four at most and no two of a form, each within its triangles and its size, on 2,330 kinds: `a_world_s_mushrooms_hold_their_forms`; the same seed the same, two apart: `the_same_seed_makes_the_same_mushrooms`.
- A world's bushes within their forms' ranges, eight at most and no two of a form, every form met; each of its plants within its triangles, over its ground, in its ball, none stunted, the grown one just its height, on 6,422 kinds of 1,000 worlds (those of the first dozen, and each form by its name, made): `a_world_s_bushes_hold_their_forms`; their leaves shed or kept, their flowers and fruit in their time: `a_bush_lives_its_year`; the same seed the same, two apart: `the_same_seed_makes_the_same_bushes`.
- A world's small plants within their forms' ranges, 22 at most, no part taken twice in a place, each on its ground and within its triangles, on some 7,900 kinds of 400 worlds, every form met: `a_world_s_small_plants_hold`; each form by its name: `each_form_is_made_by_its_name`.
- What is left: a kind of each its ground calls for and none it does not: `a_world_has_what_its_ground_calls_for`; each within its triangles: `each_holds_together`; no stump sawn level: `no_stump_is_sawn`; a blade mound's faces east and west: `mounds_stand_as_they_are_built`; the same seed the same: `the_same_seed_the_same_to_the_bit`.

## Why so

Today's 32 plants, the same on every world, stood here to the bit until 2026-12-23, when each kind had become its world's own (the plan's step p3-12): their table and the makers nothing calls left with them. To see them: the commit before.

## Cost

A world's mushrooms: 0.24 ms a kind; its bushes: 76 ms a kind, for its four plants at both levels (2026-12-23); its small plants: 0.19 ms a kind.

## State

Every plant made here is its world's own, from its seed, in full and at its middle level: its low cacti (a cholla in five ways of growing), its mushrooms, its bushes, its small plants, what is left on its ground. A world makes its kinds in its lists (`world/src/numbers/`), the game puts them on the card (`desk/src/quarry.rs`, `desk/src/sown.rs`), and the Ascended Editor makes a form by its name (`ascended/src/families/`). Of the makers of the game this one comes from four are left (`flora::makers`), called by the small plants alone (`herbs/shapes.rs`).

Not yet: how much of the sky's light is left inside (`flora::shut`) is worked out for the bushes alone.

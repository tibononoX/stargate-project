# Plants made

## Job

The plants that grow among the trees and the stones, as today's game makes them: 32 of them (a bush, a stump, a fern, cup, globe and umbel flowers and a spike of them, a mushroom, shrubs, a tussock, big leaves, driftwood, cotton and feather grass, earth hummocks, bracken, heather, gorse, glasswort, a lily pad, a reed, a cattail, papyrus, an iris, breathing roots, a termite mound), each in full and at its middle level, with its bounds and its crown, and how many times smaller it is drawn than it is made.
**Not its job**: the forest's trees, grown another way ([a tree grown](a-tree-grown.md)); where plants stand ([where things stand](where-things-stand.md)); drawing them ([things drawn](things-drawn.md)); a world's rocks ([rocks made](rocks-made.md)).

## Owns

- `forms/src/flora/mod.rs`
- `forms/src/flora/parts.rs`
- `forms/src/flora/year.rs`
- `forms/src/flora/makers.rs`
- `forms/src/flora/more.rs`
- `forms/src/flora/kinds.rs`
- `forms/src/things.rs`
- `forms/tests/plants.rs`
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
- `forms/src/flora/remains/shapes.rs`
- `forms/tests/remains.rs`
- `forms/src/flora/herbs/table.rs`
- `forms/tests/herbs.rs`

**Door**: `flora::kinds`: `kinds` (all of them: `Kind`, its `name`, `seed`, `scale`, `made`; `Kind::plant`), `Made`; a plant's year (`flora::year`: `Look`, one of its four moments, which `Kind.year` holds; `look_now` and `Kind::look`, its look at a moment, `LookNow`, its flowers in its world's colour, `Blooms`, `BLOOMS`; `Kind::picture_look`; `mean_leaf`, `speck` and `Kind::flowering`, what its pictures far off are told; `BARE_TWIGS`); `flora`: `Plant`, `plant_of`, `Level`, `Mesh`, `Rng`, `STRIDE`, `mat`; the makers and their numbers (`flora::makers`, `flora::more`: `bush`, `palm`, `flower`, `domes`, `mushrooms`, `stump`, `tuft`, `twiggy`, `mound`, `log`, `beads`, `bracken`, `lilies`, `stalks`, `pencils`), their parts (`flora::parts`: `limb`, `path`, `card`, `clump`, `buds`, `rosette`, `turned`). A world's low cacti (`flora::cacti`): `low_cacti` (its own, four at most; `low_cacti_in`, from a table of the forms' ranges given, as the Ascended Editor saved it: `Lows`), `LowCactus` (`of`, a form asked; `of_in`, its ranges given; `cholla_of`, one way of growing; `made`, `plants`, `stands`, `painted`, `seen`, `look`, `picture_look`, `year_in`, `tubercles`, `joints`), `Cholla`, `HABITS`, `CHOLLA_MOST`, `LowForm`, `LOW_FORMS`, `RANGES`, `Ranges`, `pull`, `tubercles_on`, `MOST`, `FULL_MOST`, `MID_MOST`, `FROST`, `LEAN_SPREAD`, `GOLDEN`, `SPINE_COLOURS`. A world's mushrooms (`flora::fungi`): `mushrooms` (its own, four at most, by its `Grounds`; `mushrooms_in`, from a table of the forms' ranges given: `Fungi`), `Mushroom` (`of`, a form asked; `of_in`, its ranges given; `made`, `standing`, `look`, `picture_look`, `name`), `Form`, `FORMS`, `RANGES`, `Ranges`, `Outline`, `Under`, `Top`, `Stem`, `Home`, `One` and `laid` (how one group stands), `MOST`, `HAND`, `FULL_MOST`, `MID_MOST`. A world's bushes (`flora::shrubs`): `shrubs` (its own, eight at most, by its `Grounds`; `shrubs_in`, from a table of the forms' ranges given: `Shrubs`), `Shrub` (`of`, a form asked; `of_in`, its ranges given; `name`, `low`, `made`: its `Made`, the plants, their ball, their leaves' colour; `painted`, `look`, `picture_look`, `far`), `Form` (`ranges`), `FORMS`, `RANGES`, `Ranges`, `Grows`, `Blade`, `Lay`, `Where`, `Flowers`, `Marked`, `Home` (`forms`), `HOMES`, `MOST`, `STANDS`, `GROWN`, `FULL_MOST`, `MID_MOST`. A world's small plants (`flora::herbs`): `herbs` (its own, 22 at most, by its `Grounds`: each a `Ground`, its place, its area, its `Turf`; `herbs_in`, from a table of the forms' ranges given: `Herbs`), `Herb` (`of`, a form asked; `of_in`, its ranges given; `name`, `low`, `casts`, `beds`, `made`, `painted`, `look`, `picture_look`, `far`), `Form` (`ranges`, `grassy`), `FORMS`, `RANGES`, `Ranges`, `Cut`, `Flowers`, `Head`, `End`, `Law`, `Home` (`needs`: `Need`), `HOMES`, `like`, `MOST`, `FULL_MOST`, `MID_MOST`. The things' kinds (`things`): `KINDS`, `MANY`, `name`, `model_of` (`Model`: a world's rock, a plant, the tuft), `sized`, `size_of`, `size_in` (by sizes given: a world's own kind's), `room`, `balls` (`Ball`), `class_of`, `CLASSES`, `tuft`; `forms::things`: `STONES`, `stone_of` (the numbers a world's own stones have: [rocks made](rocks-made.md)).

Door sum: `6752ecf2`

## In and out

In: nothing but what is written here, and for its year its world's flowers' colours (`Blooms`): a plant's model is the same in every world. Out: a `Plant`: two lists of corners, twelve 32-bit numbers each as a tree's (its place, the way it is lit from, its colour or the way its wood runs, its material with a leaf's own number over it, its two own), three corners a triangle; its bark's colour, its crown's middle and half-size (none where it has no leaf), the sphere round it.

## How it is built

Today's flora makers (`trees/make.ts`), moved line for line: each a short function from a seed and a handful of numbers, drawing from a run of its own (`Rng`). They share a few parts (`parts.rs`): a limb along points, a card along a curve, a clump of leaf cards in an ellipsoid with bare twigs under them, buds round a point, a rosette of leaves or fronds, a shape turned round an upright axis. A plant is made twice from the same draws (`plant_of`): in full, then at its middle level, where a maker halves its counts and a clump keeps three leaves in ten, bigger; each leaf carries a number of its own, drawn as it is made, for what the season does to it.

Which maker makes which plant, with what seed and numbers, is `kinds.rs`: **written by `tools/today/answers/plants.ts`**, which reads today's own `trees/kinds.ts` with its makers swapped for ones that say what they were asked, so that no number is typed by hand. Today's game has three ages of each; the things use the grown one.

**The things' kinds** (`things.rs`; today's `camera/things.ts` and `thingPlaces.ts`): 43 kinds, a number each as the land's rules write it: a world's eight rocks, its two stones, the grass tuft, and the flora's 32 plants (the bush, the stump and the fern among them). For each: which model it is drawn as, how big it is (its least and how much more, in a byte), the room a big one keeps round it, the ball it fills over its ground (a rock's its form's own, a plant's and the tuft's from their models at their size), and which of 28 classes of width it is of (the widest are drawn the farthest). The tuft's model is made here (26 blades of two faces).

**A world's low cacti** (`flora::cacti`, the plant maker's slice 2, docs/plant-maker-plan/04-cacti.md): made anew from a world's seed, not today's. Which forms a world's deserts call for (barrel, globes, cholla, prickly pear: none colder than a form's frost, never two of one form, four at most), each kind's genes drawn within its form's ranges (one table, `RANGES`), taller under a weaker pull; each made as the plants are, full and middle, at its true size: a barrel's ribbed tube leaning to the sun's side (+z: the game turns it) with a fringe of spines on its crests and a crown of flowers, a mound of globes with their tubercles on Vogel's angle, a cholla in one of five ways of growing (`HABITS`: teddy-bear, jumping, cane, staghorn, pencil: `chollas.rs`), joint on joint into the room its crown has left, what carries many old wood, four plants a kind as a bush's (`LowCactus::plants`), with a paint of its own (materials 69 to 71, `draw/shaders/chollas.wgsl`), a prickly pear's pads each from its last one's rim facing east and west. Their skin is painted by the plants' program as a cactus's (mat 35 and 36, its colour the plant's bark); their flowers and fruit are bud cards by their year. Every form can be asked by name (`LowCactus::of`), for the Nature Viewer.

**A world's mushrooms** (`flora::fungi`, the plant maker's slice 4, docs/plant-maker-plan/05-mushrooms.md): made anew from a world's seed. Seven forms (agaric, bolete, funnel, parasol, ink cap, puffball, wood tuft), four at most a world, no two of one form: its woods' by their trees' needles and warmth, its moist meadows'. Each kind's genes are drawn within its form's ranges (one table, `RANGES`), no cap over a hand (25 cm). A kind's model is one group: a bolete alone, a tuft of a dozen, each mushroom of its own age, its cap's outline between a bud's and an old one's; a cap and a stem turned round, 104 triangles a mushroom at most, 64 at the middle level. What is finer is painted (`draw/shaders/fungi.wgsl`, mat 46 of the plants' program): gills, pores, ridges, warts, scales, lines, shag, pimples, a skirt, a net, bands. Every form can be asked by name (`Mushroom::of`). Today's one mushroom stays in `kinds.rs` and its tests, drawn on no world made now but one held to today's: it goes with the last of today's plants.

**A world's bushes** (`flora::shrubs`, the plant maker's slice 6, docs/plant-maker-plan/09-bushes.md, 16): forty forms, each after real shrubs measured (docs/flora/23, 25), from a mat at the ankle to a mallee of 6 m, eight kinds at most a world, no two of a form: at most a tall one and a low one for each of eight sorts of places (`homes.rs`). A kind's genes are drawn within its form's ranges (`table/`), its leaf, bark, greens and year as a tree's of its place are (`leaf`, `bark`, `pigment`, `age::look_of`). A kind is four plants (`STANDS`): young, grown, marked by its place (`Marked`: blown to its lee, bitten level, or neither), old; each grown bud by bud from its foot by [the trees' grower](a-tree-grown.md) (`grow::shrub`), then dressed (`dress.rs`) at its true size: its wood in tubes, the last twigs and thorns cards, its leaves on its newest joints alone, as its form bears them (`Lay`: fanned, level, along the shoot, in a rosette), all lit as the one mass; its flowers and fruit on its shoots' ends or along its wood; its dead stems bare and grey. All four are brought to where the grown one is just its kind's height, in one ball. 4,000 triangles a plant at most, 1,000 at the middle level; nothing under its ground. Every form can be asked by name (`Shrub::of`).

**A world's small plants** (`flora::herbs`, the plant maker's slice 7, docs/plant-maker-plan/10-small-plants.md, 17): thirty-six forms, ferns, flowers, creepers, domes, big leaves, what is like grass, what stands in water, 22 kinds at most a world. Each of nine sorts of places (`HOMES`) asks for parts, the numbers of today's kinds that had them (`needs`): its first two always, the rest in the world's own order, so that not every world has bracken or feather grass; a form already had is not made twice but for what a place needs the most, one kind then taking the part in both, or what is like it (`like`). Genes within the form's ranges (`table.rs`), greens and year as a tree's of its place, what is like grass in its place's grass's; flowers of the colours, and as many of each, as eight floras of the Earth. Laid at true size (`shapes.rs`); a frond, a leaf or a head is one card cut by its kind's numbers (`painted`; materials 60 to 63, `draw/shaders/herbs.wgsl`). 1,500 triangles at most, 720 at the middle level, which is its whole model where it stands in closed beds (`beds`). Every form can be asked by name (`Herb::of`).

## What is modular

A plant: a line of `kinds.rs` (from today's text) and, if its maker is new, the maker. A maker: a function, its numbers, an arm of `Made`.

## What must hold

- Each plant's look through its year, north and south, its pictures' numbers far off, its leaves' mean colour and the look its picture is painted in are today's to 1e-12: `the_plants_year_is_today_s`.
- Every kind's ball, size, room and class of width are today's, and the tuft's model to the bit: `the_things_kinds_are_today_s`.
- A world's mushrooms within their forms' proportions, no cap over 25 cm, four at most and no two of a form, each within its triangles and its size, on 2,330 kinds: `a_world_s_mushrooms_hold_their_forms`; the same seed the same, two apart: `the_same_seed_makes_the_same_mushrooms`.
- A world's bushes within their forms' ranges, eight at most and no two of a form, every form met; each of its plants within its triangles, over its ground, in its ball, none stunted, the grown one just its height, on 6,422 kinds of 1,000 worlds (those of the first dozen, and each form by its name, made): `a_world_s_bushes_hold_their_forms`; their leaves shed or kept, their flowers and fruit in their time: `a_bush_lives_its_year`; the same seed the same, two apart: `the_same_seed_makes_the_same_bushes`.
- A world's small plants within their forms' ranges, 22 at most, no part taken twice in a place, each on its ground and within its triangles, on some 7,900 kinds of 400 worlds, every form met: `a_world_s_small_plants_hold`; each form by its name: `each_form_is_made_by_its_name`.
- The 32 plants are today's to the bit, in full and at their middle level, with their bounds, their crowns and their scales: `the_plants_among_the_things_are_today_s`, where today's answers are at hand (`npx tsx --conditions=development rust/tools/today/answers/main.ts plants rust/answers`, from the repository's top; it writes `kinds.rs` again too).

## Why so

To the bit, as the trees and the rocks. The kinds' numbers read off today's text, not copied: 32 plants of a dozen numbers each are a few hundred chances of a slip.

## Cost

37 ms for all 32, at both levels, on one thread. A world's mushrooms: 0.24 ms a kind; its bushes: 76 ms a kind, for its four plants at both levels (2026-12-23); its small plants: 0.19 ms a kind.

## State

Written on 2026-12-20; the chollas made again on 2026-12-23 (docs/plant-maker-plan/04-cacti.md); made and drawn by the game since (`desk/src/sprigs.rs`). Not moved: a palm's mast and its robe of dead leaves (no plant among the things has them).

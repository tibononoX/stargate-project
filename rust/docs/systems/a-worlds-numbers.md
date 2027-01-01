# A world's numbers

## Job

The one block that every rule of land reads of a world, on the card and by the processor, filled from its seed, its body and its planet's map; and its own trees, as far as those numbers need them: which species fills each kind's place, how big, how it stands among others, how many grow ancient or stand dead; and its own kinds of grass (the plant maker's slice 1, docs/plant-maker-plan/02-grasses.md): which kinds its places call for, their genes, which grows on each cover.
**Not its job**: where a tree stands ([where things stand](where-things-stand.md)); what it looks like; a kind of grass's genes and how it is drawn ([grass](grass.md)).

## Owns

- `world/src/numbers/*`
- `world/tests/numbers.rs`
- `world/tests/cacti.rs`
- `world/tests/fungi.rs`
- `world/tests/bushes.rs`, `world/tests/thickets.rs`
- `world/tests/herbs.rs`, `world/tests/fields.rs`
- `world/tests/climbers.rs`
- `world/tests/bamboo.rs`
- `world/tests/stones.rs`
- `world/tests/grass.rs`
- `world/tests/grass_sheet.rs`
- `world/tests/names.rs`
- `world/src/saved.rs`
- `world/tests/saved.rs`
- `world/tests/saved_families.rs`
- `desk/src/saved.rs`
- `desk/tests/saved.rs`

**Door**: `Mapped::grows_the_same` (whether what is saved changes anything a world grows, its grass apart); `world::saved` (`Saved`: the grass's forms, the column cacti's (`columns`), the low cacti's (`lows`), the bamboos', the mushrooms' (`fungi`), the small plants' (`herbs`), the stones' (`rocks`), the climbers'; `lay`, `of`, `CODE`, `FAMILIES`, `file_of`; `Row`, `rows_of`: each thing's numbers as the editor's bars try them and its Saved writes them, [its families](ae-families.md)), `numbers::family_rows` (the five families' names and rows; `moot`), `desk::saved` (`FILES`, `read`, `numbers_of`, `built`, `on_disk`, `ships_on_disk`: what is saved now, from the files), `numbers::grass_laid` (a block's grass laid anew); `own_forms::blooms_of` (a world's flowers' colours); `of`, `with` (its trees and its grass known), `trees`, `grass`, `Whose` (its `saved`: what the Ascended Editor saved over the code's, `UNSAVED` for none); the grass's forms one table by name, given to its maker as a value (`grass::FORMS`, `Forms`, `Form` with its `NUMBERS`, `values`, `with`, `NAMES`, `grass_with`); `WorldTrees` (its `species` as told, its `wholes` beside them), `roles_of`, `roles_by`, `trees_by`; `covers_of`, `cell_areas`, `covers::beside` (the map's covers a narrow one lies by); a world's grass (`grass`): `grass_of` (by its world to living things, `TreeWorld`, as a test tries one), `grass_for` (by its own), `WorldGrass` (`rows`, the block's; `covers`, each cover's grass's colour, `CoverGrass`: its kinds' green and straw by their shares, what its plants are made of), `rows_of`, `Lines` (`of`, `c4_at`), `Niche`, `Place`, `Slot`, `Group` (`group_of`), `Home`, `wooded`, `where_grows` (where a kind grows on the map, as the Nature Viewer goes there), what may grow where (`may_take`, `fits`, `dry_form`, `tall_bunch`, `one_level`), how unlike two kinds are (`unlike`, `TWINS`), `GRASSY`, `OWN`, `RINGS`, `TALL_RAIN`, `TALL_BUNCH`, `C4_LINE`; `own_forms::forms_of`, `bulges_of`; `kinds::TRUNK` (each kind's grown trunk at its foot, by hand, where a world has none of its own: today's `TRUNK`). Its low cacti (`cacti`, the plant maker's slice 2): `WorldTrees::low` (the things' kinds `trees::LOW_AT`, 43, and on), `low_of` (by its forms and its desert's place; `low_of_in`, the low forms as saved), `column_whole` (a world's column, its forms as saved), `bamboo::bamboo_whole` (its bamboo, a clump a tree), `cacti_rows` (`COLUMN_ROWS`, `LOW_ROWS`, `COLUMN_NAMES`, `LOW_NAMES`, `column_numbers`, `column_with`, `low_numbers`, `low_with`: the cacti's numbers as the Ascended Editor saves them, A6), `trees_of_in`, `trees_by_in` (a world's trees, its cacti's forms as saved: `Whose::saved`), `rows_of` (the block's `lowMany_`, `lowKinds_`, `ROWS`), `big` (a grey shrub's cells or a tussock's), read back by kind from a block: `low` (`Low`); any thing's size and room, whichever maker's (`sown`: `sized_of`, `room_of`, `size_of`; else today's `forms::things`). Its mushrooms (`fungi`, slice 4): `Mapped::mushrooms`, `of_map`, `fungi_of`, `grounds_of`, `laid` (the block's `fungiMany_`, `fungiKinds_`, `ROWS`), `KINDS` (17, then 47 to 49), `sized`. A species itself: [a world's species](a-worlds-species.md); a world's stones (`stones`): `of_map`, `Stone`, `which` and `size_of` (one read back from the block), `KINDS`, `BIG`.

Door sum: `ab088167`

## In and out

In: `Whose` (a seed, an environment, its star system, its body) and its `GlobeMap`, made. Out: `given::World_`, as `world/rules/world.wgsl` has it (today's 976 bytes, then the Rust's own: its ranges, their spurs, glaciers, shallows, grass, low cacti, mushrooms, stones, bushes and small plants). Any thread; made once a world.

## How it is built

1. `covers_of`: the cover that has most of each cell of the map, by the land's own rule ([the gate's place](the-gates-place.md), `MapCovers`).
2. `roles_of`: in some nine thousand cells, which kinds the trees' own rule grows there; so each kind's share of the world's trees and the climate it has.
3. `species_of`: for each kind some are drawn for that climate and that world, the one that fills its place best is kept (the most shade, the first on open ground, the most unlike the others). Over twenty, the rarest take the species of the likest.
4. `grass_of` (none where nothing grows): its grassy places read as the trees' are, every so many cells by their areas (each cover by how much grass it takes, the land's `grassOf_`; thin where dry, none without a summer), on a mountainous cell's ridges and in its valleys too (the land's own rule there), the narrow covers by the map's they lie beside, salt marsh on its coasts, old lava by its live volcanoes. A niche is a cover's places on one side of the world's lines: its cold line (a summer of 8 to 11 °C), its warm path's (a mean year of 12.5 ± 3 °C, lower where it rains in summer), under its trees on a wood. Each niche of over 1 % of the grassy land gets a kind (as one that no kind made yet may take), four drawn by their own seeds (`seed_in`, salts 6000 to 6005) and the most unlike those taken kept: its form by its places (a hay meadow, a grazed sod, alpine turf, mats, tall bunches, the shade's, the steppe's bunches, warm mats, a dry savanna's, sedges, fine bunches, cushions, a wet meadow's soft sod, rushes, a salt sod), then its genes within the form's ranges, its height by the rain and as g^(-1/3). A smaller niche takes its likest that may grow there (`may_take`); past 16, the rarest is folded into its likest. Each cover's slots from its niches, from the coldest summers to the warmest; a grassy cover met nowhere takes an akin one's.
5. Its low cacti (`cacti.rs`, docs/plant-maker-plan/04-cacti.md), only on a world with the cacti's form (`own_forms::CACTUS`, half of them) and a desert: `forms::flora::cacti::low_cacti` by the desert's place (its column's role), four kinds at most, no two of a form. In its block two rows a kind (`rows_of`): its form, its size's least and how much more, its room; the warmth of the coldest season it lives through (its coldest hours' and `FROST`), its share of its cells (the big ones 0.6 of a desert's grey shrubs together, cholla 1.5 times the others; the globes 0.15 of its tussocks' cells), big or small, its lean. Where they stand: [where things stand](where-things-stand.md).
6. Its mushrooms (`fungi.rs`, docs/plant-maker-plan/05-mushrooms.md): `forms::flora::fungi::mushrooms` by its woods' mean place, how much of them is needles, and its meadows' (those with rain over 0.7 of their dry edge); none on a world without water or plants. In its block two rows a kind (`laid`): its size's least and how much more, the covers it grows on (a bit each); its share of the mushrooms' cells there, in woods or in grass, how many squares have a ring of it.
7. Its stones (`stones.rs`, docs/plant-maker-plan/06-stones.md): the ways stones came to its grounds (`grounds.rs`: each with its covers and their mean year; no river's, shore's, ice's or frost's without water, old craters' and no wind's without air), the kinds they call for (`forms::rocks::kinds::stones`), five rows a kind (`laid`: its sizes, how many a square metre on the small cells and the big, its knots, its covers a bit each, its pattern, its room); where the kinds of one cover come to more than its cells may hold (4,000 small and 250 big a hectare), each as much less.
8. Its bushes (`bushes.rs`, docs/plant-maker-plan/09-bushes.md): `forms::flora::shrubs::shrubs` by the mean place of each of eight sorts of covers it has and how much land that is (the wet ones, too narrow for the map's cells, by those they lie beside); none without water or plants. Two rows a kind (`laid`): its size's least and how much more, the covers it grows on (a bit each); how thick it stands, how much of that under trees, its room (0: a low one, on the small cells).
9. Its small plants (`herbs.rs`, docs/plant-maker-plan/17-small-plants-as-built.md): `forms::flora::herbs::herbs` by the mean place of each of nine sorts of covers and the grass that grows the most there; none without water or plants. Their numbers are today's 22 (`KINDS`), a kind keeping its part's where it is free. Two rows a kind (`laid`): its size's least and how much more, its room, how thick it stands; its law. Then, for each cover, which kind takes each part (`herbHere_`: 32 covers of 22).
9. `tree_rows`, the grass's rows (`WorldGrass::rows`: its kinds' seen shares [1, 0] till their pictures are measured), then the rest of the block from the body, the map's kit and its craters.

**What the Ascended Editor saved** (its phase A5; docs/ascended-editor-plan/03-tabs.md §4): `rust/saved/<family>/<thing>.json`, a thing's numbers by name, built in by `desk/build.rs` (`FILES`, read again as a file there changes) and read by `desk::saved::read` into `world::saved::Saved`, the code's with each thing laid over by name (`Saved::lay`: what is not the game's thing, name, count of numbers, finite, a range the right way up, refused in words, never laid). `Worlds::saved` ([worlds](worlds.md)) gives it to the facts of each world made (`Facts::saved`), but one held to today's (`as_today`); its makers read it as a value (`Whose::saved`): today the grass's 20 forms (below). A world made before a file changed keeps what it was made with. Worlds seen from afar (`desk/src/afar.rs`) are made with the code's: no blade shows there.

**What climbs its trees**: `trees.rs` `host_of` says what a kind of tree is to a climber (broad, giant, needled, mossy, swamp, or none); `forms::climbers::climbers` then draws three forms at most by its role's place, kept in its `Matter` ([a tree meshed](a-tree-meshed.md)); nothing of it is in the block.

## What is modular

- A number more: in `world.wgsl`, in a hole or at its end, then in `with`: the compiler asks for it. Before that, [the recipe](../recipes/a-number.md).
- A kind of tree: in `Kind`, at its end, what it asks in `ASKS`, where it grows in `Spot::kind`; the card's own rule with it.

## What must hold

- All that grows and lies on a world is named (`names.rs`: `Names`, `Called`, asked by `Mapped::names`, kept nowhere; how: docs/rust-plan/35-the-first-loop/08-names.md), no two of what grows alike in Latin, a rock one name: `all_that_grows_and_lies_is_named`.
- A world's kinds of grass are its places' (600 worlds of 24 cells a face's side): the warm path only where the mean year is over 8.9 °C, sedges and rushes only on wet or cold covers, rolled leaves and bunches in rings only where dry or cold, tall bunches only where the rain is over 0.6 m a year, a salt marsh's of one level, the shade's thin and headless: `a_world_s_kinds_are_plausible_by_place`.
- Grass only where life can be, and on covers that take some; a shade kind on woods alone: `grass_grows_only_where_life_can`.
- Where a kind grows is where its slots or its shade put it, its places apart (world 3000): `a_kind_grows_where_it_is_said_to`.
- Every kind within its ranges, none taller than real grass grows (2 m blades), its tint its green over its home cover's grass: `every_kind_is_within_its_ranges_as_tall_as_real_grass`.
- 16 kinds at most, a slot for each grassy cover a world has: `a_world_has_a_slot_for_each_grassy_cover_and_sixteen_kinds_at_most`.
- No two kinds of a world twins: `no_two_kinds_of_a_world_are_twins`; two seeds of the same places, their kinds apart: `two_seeds_of_the_same_places_grow_kinds_apart`; the same seed, the same kinds to the bit: `the_same_seed_grows_the_same_kinds`.
- A world tells whether it would grow the same by what is saved (its grass apart): `a_world_tells_whether_it_would_grow_the_same`.
- Under more gravity, shorter or stiffer: `shorter_or_stiffer_under_more_gravity`.
- The block holds the grass as made: `the_block_holds_the_grass_as_made`; the covers' share of grass is the land's `grassOf_`: `the_grassy_covers_are_the_land_s`.
- World 3000 has a believable meadow, alpine turf, wood floor, open woodland, steppe, savanna, tundra, wet meadow and salt marsh, each within today's nine rows' numbers times or over 1.5 (a yardstick only): `world_3000_s_grass_is_believable_place_by_place`; its kinds made in under 10 ms: `a_world_s_kinds_are_made_in_under_10_ms`.
- What is saved lies over the code's by name, what is not the game's refused: `the_saved_lie_over_the_code_s`; a world's grass is made from its forms, the code's to the bit: `a_world_s_grass_is_made_from_its_forms`; each form where `form_of` names it: `each_form_is_where_it_is_named`; every file saved is a thing the game has: `every_saved_file_is_a_thing_the_game_has`; one read back the same: `a_thing_saved_is_read_again_the_same`; read again by a running copy, on the card and on another once one is lost: `the_saved_reach_the_card`.

- The bamboos', mushrooms', small plants', stones' and climbers' numbers (`numbers::family_rows`): the code's tables, the same world, one form saved, that form alone changed (`a_world_s_little_things_are_made_from_their_forms`); each number at either end of its row makes a form still, whole, under 100,000 triangles, and changes it, or is left out under it (`moot`): `each_number_at_its_ends_makes_a_form_and_changes_it`.
- A world's low cacti only with the cacti's form and a desert, four at most, no two of a form, their kinds under 64, the same seed the same; its block's rows read back as made, sizes as the processor reads them: `a_world_s_low_cacti_are_its_deserts_and_its_block_tells_them`.
- A world's bushes eight at most, no two of a form, a tall and a low kind a cover at the most, none where nothing grows; its block's rows read back as made: `a_world_s_bushes_are_its_places_and_its_block_tells_them`.
- A world's small plants the same for the same seed, no number twice, none where nothing grows; its block's rows read back as made: `a_world_s_small_plants_are_its_places_and_its_block_tells_them`.
- A world's mushrooms four at most, no two of a form, a wood's only where it has woods, a meadow's where it has meadows; the same seed the same; its block's rows read back as made: `a_world_s_mushrooms_are_its_woods_and_meadows_and_its_block_tells_them`.
- A world's stones its grounds', its block's rows read back as made, sizes as the processor reads them: `a_world_s_stones_are_its_grounds_and_its_block_tells_them`.
- The blocks of two worlds (3000, 107) are what they were, number by number (`given/ours/blocks`, kept again with `STARGATE_KEEP=1`): `the_numbers_of_a_world_are_as_they_were`.
- Of 66 worlds (four without plants), every kind's place, every species, every size are what they were, from the covers kept; and every cell's cover but one in a thousand, on a border: `the_plants_of_a_world_are_as_they_were`.

## Why so

- The map's warmth is in tenths of a degree, so cells stand right on a border: which cover is taken there is the land's rule's, in 32 bits, since 2026-12-20, and no longer today's way of adding halves. One in 1,800 is its neighbour's, and a world's trees follow (a species' size by a few thousandths; here and there another species for a kind).
- `Kind`'s rule is the shaders' too (`world/rules/made/pass_grown.wgsl`): today's has it twice as well. Asked here of a whole world and not of a cell. To be made one as the trees are moved (phase 4): the card's is inside its pass, with no door to ask it by yet.

## Cost

2026-12-17, one core, a map of 96 cells a face: 7 to 9 ms with its trees, 6 µs without plants. Its grass, 2026-12-22: 2.3 to 2.6 ms for world 3000's, its covers read for its trees.

## State

Works. Of a species, only what these numbers and the choice need: its size, its ways, its form, its habit, what its leaves and its bark are. Left for the phase of plants: its boughs' numbers (lead, angles, years), its fronds, needles and spires, its colours, its leaves through the year, its ages, and all that grows and meshes a tree. Also left: a world's autumn, its bark's tint and its flowers' colours (`forms.ts`). Its grass (2026-12-22): its kinds and slots are in its block, read by no rule yet (the plant maker's slice 1 draws them); their seen shares wait for their pictures; some 12 kinds a world on the whole, the cap of 16 reached by one in ten (482 of 600 worlds grow grass): a salt marsh, which no other kind may take, has one of its own however small.

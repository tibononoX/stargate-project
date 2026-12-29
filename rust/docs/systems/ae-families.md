# The Ascended Editor's families

## Job

What grows, in the Ascended Editor: the Nature Viewer, one tab with a page for each family (trees, grass, cacti, bamboo, bushes, small plants, mushrooms, climbers, stones; its plan, [part 03](../../../docs/ascended-editor-plan/03-tabs.md) §3 and §4). A page shows what the world has, then, but for the trees, the numbers of the form chosen, which hold on every world, tried and Saved a thing at a time; the trees are only looked at (W12).
**Not its job**: making what grows (the game's makers: [grass](grass.md), [a world's numbers](a-worlds-numbers.md) for what is saved over them); the trees' and the grass's pages themselves, and the view they are shown in ([the editor's page](the-ascended-editor.md)).

## Owns

- `ascended/src/families/bamboo.rs`
- `ascended/src/families/cacti_low.rs`
- `ascended/src/families/bushes.rs`
- `ascended/src/families/climbers.rs`
- `ascended/src/families/herbs.rs`
- `ascended/src/families/little.rs`
- `ascended/src/families/mushrooms.rs`
- `ascended/src/families/nature.rs`
- `ascended/src/families/recipes.rs`
- `ascended/src/families/small.rs`
- `ascended/src/families/standing.rs`
- `ascended/src/families/stones.rs`
- `ascended/src/saved.rs`
- `ascended/tests/families.rs`
- `ascended/tests/grown.rs`
- `ascended/tests/pages.rs`
- `ascended/tests/small.rs`
- `ascended/tests/stood.rs`

**Door**: in the editor, Windows › Families › Nature Viewer. In the crate: `ascended::families::nature` (`Nature`, its `turned`: another page shown; `Page`, what a family's page is; `Side`: the pages; `taken_in`: what the families' tabs there were had kept), `ascended::families::recipes` (`Recipes`: `opened`, `kept`, `rested`, `tried`, `is_tried`, `unsaved`, `ui`; `Thing`, `moved`, `things_of`), `ascended::families::standing` (`Standing`, `Want`, `row_of`, `ages`, `SPOT`, `CLEARING`: rows of what grows as the trees do), `ascended::families::little` (`Little`, `Stand`, `Show`, `laid_out`: small things stood), `ascended::families::cacti_low` (`Low`, `Asks`, `lows_of`, `ways_of`, `SHOWN`, `WAYS`, `shown_of`), `ascended::families::small` (`Small`, `Family` with its `now`: what its time of year hides, said as measured, `Made`, `made`, `Which`, `SEEDS`: the one page of the bushes, `Bushes`, the mushrooms, `Mushrooms`, the small plants, `SmallPlants`, the stones, `Stones`), `ascended::families::bamboo` (`Bamboo`, `read_in`, `whole_of`), `ascended::families::climbers` (`Climbing`, `read_in`, `Read`: its `host`, `climber`, `dressed`; `Tree`), `ascended::saved` (`write`, `write_heard`, `write_ship`, `write_way`, `on_disk`, `heard_on_disk`, `file`, `folder`), `Sown::whole`, `given` and `alone`, `sown::laid`, `sown::Whole` (the world's grass put in the view whole, or a kind alone). In the game's crates, for them: `world::saved::Row` (`range`, `one`, `snapped`, `holds`), `world::saved::rows_of`, `numbers::grass::FORM_ROWS`, `numbers::grass::form_drawn`, `WorldGrass::form_of_kind`.

Door sum: `d241c80c`

## In and out

In: what is saved under `rust/saved/<family>/` (read from the files when the tab opens, not from what the copy was built with); the world the editor's view is on (`Placed::mapped`); the bars moved. Out: a thing's file, written on its Saved; the Nature Viewer's view (the world's grass and cacti made again); what it keeps in the editor's state (the page, each page's choices, what was tried and not saved).

## How it is built

**One tab, a page a family** (`nature.rs`, a line each in its `pages!`; the owner, 2026-12-22, of the pages and the three tabs there were beside them, Grass, Column cacti and Low cacti: "What's the difference between the pages and the tab for vegetation? Aren't they redundant?", then "Yes, one place"): the page chosen by a dropdown, each made the first time it is shown. As a page is turned, what the last one stood in the view is let go of (`View::cleared`) and the new one's stood again, the eye brought back from wherever it was sent (`Orbit::away`). A layout or a state kept with the old tabs opens on this one: their names are its own (`Tab::WAS`), a second place in the dock dropped (`dock::joined`), what was tried in them taken in (`taken_in`).

**The numbers under a page** (`recipes.rs`): every family's things as saved and as tried, one for all the pages, so what is tried on one stays tried on the others. The thing's rows as bars, from its family's (`world::saved::rows_of`): a range two bars (its least, its most, pushed along to stay the right way up), on its row's step within its ends (`moved`, `Row::snapped`); amber where it is not as saved, its saved and its own figures under the pointer. "Saved", on a line of its own (the three buttons together are wider than a narrow column); "Back to saved", "Back to its own". Once a change has rested 0.18 s a page is given every thing as tried (`Recipes::rested`) and makes the world's plants again if its own things are others than those it last made them from. What is tried and not saved is kept in the editor's state and tried again at the next start; how many are is the tab's `unsaved`.

**Saved** (`saved.rs`; part 03 §4): a thing's numbers written whole to `rust/saved/<family>/<thing>.json` (`world::saved::file_of`), each on its row's step, keys sorted, beside then renamed over; read back with every file there, as the game reads them (`desk::saved::read`). The game builds them in at its next build (`desk/build.rs`), laid over the code's as each world is made ([a world's numbers](a-worlds-numbers.md)); a running copy built with `watch` reads them again as they change, and the editor's World view is given them at once (`Flown::saved_anew`: the grass there made again in its place; for any other thing that world grows, the world made again where one stands: [`remade.rs`](the-trip-through.md)). **The Helpbook** tells each family's rows under the Nature Viewer's page, each its ends and its step (`Tab::rows`, `helpbook::row_said`).

**Grass** (`grass.rs`, on [the editor's page](the-ascended-editor.md)): one of the world's kinds, or one of the 20 forms (`numbers::grass::NAMES`), each choice carrying the other: a kind's form found again by its seed (`WorldGrass::form_of_kind`), a form's first kind here; a form this world has no kind of can be chosen for its numbers. Ten numbers a form (`FORM_ROWS`: eight ranges, a stiffness and a wetness); its family, habits, blades and heads are the code's. The world's grass is made again whole from the forms as tried by the game's own maker (`grass_with`), its pictures painted and its kinds seen far off measured on them as the game does (`made`), and laid in the view (`Sown::whole`), again in a view made again (`Sown::given`).

**What grows as the trees do** (`standing.rs`: the column cacti, the bamboos, what climbs the trees): a species' whole grown on the pool as the game grows it (`trees::grown`) and stood in rows by the gate (`Stood`): one, its seven ages, twelve of it, the chosen one's measures told.

**Small things** (`little.rs`: the low cacti, the bushes, the mushrooms, the small plants, the stones): five kinds at the most put on the card past the world's own and stood by the game's own door (`Flown::sow_shown`, `strew_shown`, `show_things`, the plant generator's, 19e05e65), drawn by its own programs as the world's are, on the ground as read there (`stood::land_at`): one, twelve from the least it stands at to the most (two rows of six, turned by the golden angle), its kinds side by side, or a stone's own shapes, a bush's four plants, a cholla's (`ShownThing::model`: which one; a bush or a cholla alone is its grown one). The eye is let within 25 cm of them, 5 cm over their ground (`Orbit::close`, `Flown::lowest`: the game holds a flying eye at a man's height, which looked over a mushroom).

**The one page of the small families** (`small.rs`, A8 to A11; each an `impl` of `Family`): what its kinds are made from is read once of a world (its grounds); its own kinds are made by the game's own maker from the forms as tried (`mushrooms_in`, `herbs_in`, `stones_in`, `shrubs_in`), any form or rock by a dropdown (a stone's second: how it came), the world's own kind of it first (seed 1), each other seed another made where it would grow or lie; five seeds side by side. All on the pool, its facts and its triangles with it. What the world grows there, its grass and its things (`Flown::leave_out`), left out unless its box is ticked.

**Low cacti** (`cacti_low.rs`, A6): the plant maker's four low forms (`LOW_FORMS`) on the cacti's list after the five columns, the world's own where it has the form (seed 1), else made on its column's place (`LowCactus::of_in`, on the pool). A cholla (the plant generator's five ways of growing, `HABITS`: teddy-bear, jumping, cane, staghorn, pencil) grows as its seed has it or in the way asked (`LowCactus::cholla_of`, whatever the cold there); its four plants young to old, or its five ways side by side (`ways_of`, five kinds on the card in place of the four forms), are shown too.

**Bamboo** (`bamboo.rs`, A7): the five forms, the world's own whole where it has one of that form, else grown from the same seed on its monsoon forests' place (`culms::whole_in`), or on one as the Earth has where it has none.

**Climbers** (`climbers.rs`, A12): the nine forms on one of the world's own trees, which is only looked at (W12): that species grown with the one form alone, as the world's seed draws it for the place that tree stands in (`Climber::of_in`). A tree standing shows what its own turn draws ([trees drawn](trees-drawn.md)): one tree and its ages are given a load past which all of it shows, twelve theirs in the world, each turned its own way (`Stood::turned`). A world with no tree to climb: a broad one of a warm wood, grown there.

**The cacti's numbers** (A6): two families, as a column's numbers and a low one's differ: `column-cacti` (the five forms, fourteen rows: `numbers::cacti_rows::COLUMN_ROWS`) and `low-cacti` (the four, eleven rows), the page's list going through both (`Cacti::thing`); their colours, flowers and fruit their own, never saved. The world's cacti are made again from the forms as tried by the game's own maker (`read_in`, `trees_of_in`, on the pool), the eye left as it was turned while a bar is moved. The makers take their tables by value (`ribbed::whole_in`, `LowCactus::of_in`, `low_cacti_in`; the plant generator's files, handed over for it), a world's laid over the code's (`Saved::columns`, `lows`).

**The other families' numbers** (`numbers::family_rows`): `bamboo` (28 rows), `mushrooms` (7), `small-plants` (19), `stones` (18), `climbers` (6), `bushes` (35; a leaf's length laid over the rest of its leaf: `Figure::over`), each family's rows one table, read out and laid back by the same line. A row that does nothing to a form (`moot`: a fern's flowers, a beard's stem) is left out under it: each was moved to both ends of its bar, which found a rock's beds at 0 laying beds without end and a fern of no leaves (both held by their makers since).

## What is modular

- **A family**: its things and rows in the game's crates (`world::saved::FAMILIES`, `rows_of`, `Saved::lay`, `Saved::of`); its page in a file of its own (`Page`, given `Recipes`: `rested` to make its plants from, `ui` under it) and its line in `pages!`; a small one an `impl` of `small::Family`.

## What must hold

- A page turned to shows its own in the one view, wherever the last one had sent the eye, what is tried still tried: `a_page_turned_to_shows_its_own`; the view comes back for what is to stand by the gate, a page left leaves nothing waiting: `the_view_comes_back_for_what_is_to_stand_there`.
- What is tried is kept, no plant made from it while a bar moves; what the old tabs had tried is taken in: `what_is_tried_is_kept_and_what_the_old_tabs_tried_is_taken_in`; a layout kept with them keeps the rest: `a_layout_kept_is_read_again_the_same`.
- The grass's page's grass is the world's own with nothing tried, its pictures the card's; a form tried, the game's maker makes the same, that form's kinds alone changed: `the_grass_page_makes_what_the_game_makes`.
- A bar moved is its row's number on its step, a range the right way up: `the_grass_rows_are_its_maker_s_numbers`.
- A thing Saved is written whole, on its steps, its keys sorted, and read again as the game reads it: `a_form_saved_is_read_again_as_the_game_reads_it`, `a_cactus_saved_is_read_again_as_the_game_reads_it`.
- A form of grass saved reaches a running copy's card, and another card once one is lost: `the_saved_reach_the_card`; any other thing, its world made again: `what_else_grows_is_made_again_where_one_stands` ([a world's numbers](a-worlds-numbers.md)).
- The cacti's page makes what the game makes from the forms as tried, the world's own with none tried, each form of its list over its own numbers: `the_cacti_page_makes_what_the_game_makes`; a world's cacti from the code's tables as before, taller from tables saved taller: `a_world_s_cacti_are_made_from_their_forms`.
- The Nature Viewer's low cacti are the world's own where it has their form, another seed another, a cholla in the way asked; one, twelve, the four, a cholla's four plants or its five ways stand apart: `the_viewer_s_low_cacti_are_the_world_s_and_stand_apart`.
- The small families' pages make what the game makes, the world's own whole at the first seed, any other form made, what is stood apart: `the_small_pages_make_what_the_game_makes`; from a form as tried, the game's maker's: `a_small_form_tried_is_the_game_s_with_it`.
- The bamboo's and the climbers' the same, a climber on the tree the game grows it on, all of it on a tree shown laden: `the_bamboo_page_grows_what_the_game_grows`, `the_climbers_page_shows_what_the_game_grows`.
- Each family's rows are its things' numbers, the code's within them (`each_family_s_rows_are_its_things_numbers`); every saved number within its row (`every_saved_number_is_within_its_row`); each kind of a world has its form (`a_world_s_grass_is_made_from_its_forms`).

## Why so

One tab: a family's plants were shown twice, in a page of the viewer and in a tab, and the grass had two sets of bars, one kind's, never saved, and its form's. One set of numbers under every page: a family brings its things, its rows and how it reaches the view, nothing of the bars or the files. The world's grass made again whole, not one kind's rows: a form tried can change which kinds a world has and where they grow. What is saved read from the files, not from what the copy was built with: a thing Saved is seen as saved at once.

## Cost

The world's grass made again and its pictures painted on the pool: 0.11 s on world 3000 (a Ryzen 7 5800X3D; the test's print). Nothing while nothing is tried.

## State

A5 to A12 built (2026-12-23): the numbers and Saved of the grass, the cacti, the bamboos, the bushes, the mushrooms, the small plants, the stones and the climbers, a page each. A thing of any family Saved is seen at once by a running copy and the World view (the Nature Viewer's own copy of the world: the next time it is opened). Left: the owner seeing a form of each Saved in their world.

# The Ascended Editor's families

## Job

The tabs of the Ascended Editor where a family of what the game grows is tried and Saved, a thing at a time (its plan, [part 03](../../../docs/ascended-editor-plan/03-tabs.md) §3 and §4; phase A5 on): one frame for all of them, and each family's own part. Grass first, its things the grass maker's 20 forms; then the cacti (A6), shown first in the Nature Viewer ([the editor's page](the-ascended-editor.md)).
**Not its job**: making what grows (the game's makers: [grass](grass.md), [a world's numbers](a-worlds-numbers.md) for what is saved over them); the Nature Viewer, a viewer where nothing is saved (W12, on [the editor's page](the-ascended-editor.md)).

## Owns

- `ascended/src/families/cacti_forms.rs`
- `ascended/src/families/cacti_low.rs`
- `ascended/src/families/family.rs`
- `ascended/src/families/grass_forms.rs`
- `ascended/src/saved.rs`
- `ascended/tests/families.rs`
- `ascended/tests/turns.rs`

**Door**: in the editor, Windows › Families › Grass, Column cacti, Low cacti. In the crate: `ascended::families::family` (`Family`, `Of`, `moved`, `things_of`: a family's tab), `ascended::families::grass_forms` (`GrassForms`, `made`, `HELP`), `ascended::families::cacti_low` (`Low`, `lows_of`, `laid_out`, `SHOWN`: the Nature Viewer's low cacti), `ascended::families::cacti_forms` (`ColumnCacti`, `LowCacti`, `Shown`, `COLUMN_HELP`, `LOW_HELP`: the cacti families' tabs), `ascended::saved` (`write`, `on_disk`, `file`, `folder`), `Sown::whole` and `sown::laid`, `sown::Whole` (the world's grass put in the Nature Viewer's view whole). In the game's crates, for them: `world::saved::Row` (`range`, `one`, `snapped`, `holds`), `world::saved::rows_of`, `numbers::grass::FORM_ROWS`, `numbers::grass::form_drawn`, `WorldGrass::form_of_kind`.

Door sum: `a01757a9`

## In and out

In: what is saved under `rust/saved/<family>/` (read from the files when a tab opens, not from what the copy was built with); the world the editor's view is on (`Placed::mapped`); the bars moved. Out: a thing's file, written on its Saved; the Nature Viewer's view (the world's grass made again, its pictures); what it keeps in the editor's state (the thing chosen, what was tried and not saved, its family's choices).

## How it is built

**The frame** (`family.rs`): `Of<F: Family>`, one `Tab` for every family (its line in `tabs.rs`: `Grass = Of<GrassForms>`). Its things in a dropdown, each with what the world makes of it (`Family::here`) and "tried" where tried and not saved; the family's facts and view (`Family::ui`); its rows as bars, from the family's rows (`world::saved::rows_of`): a range two bars (its least, its most, pushed along to stay the right way up), on its row's step within its ends (`moved`, `Row::snapped`); amber where it is not as saved, its saved and its own figures under the pointer. "Back to saved", "Back to its own", "Saved". A change rests 0.18 s, then the family is given every thing as tried (`Family::beat`). What was tried and not saved is kept in the editor's state and tried again at the next start; how many are is the tab's `unsaved`.

**Saved** (`saved.rs`; part 03 §4): a thing's numbers written whole to `rust/saved/<family>/<thing>.json` (`world::saved::file_of`), each on its row's step, keys sorted, beside then renamed over; read back with every file there, as the game reads them (`desk::saved::read`). The game builds them in at its next build (`desk/build.rs`), laid over the code's as each world is made ([a world's numbers](a-worlds-numbers.md)); a running copy built with `watch` reads them again as they change, and the editor's World view is given them at once (`Flown::saved_anew`: the grass there made again, on another card too). **The Helpbook** tells a family's rows under its tab's page, each its ends and its step (`Tab::ROWS`, `helpbook::row_said`).

**Grass** (`grass_forms.rs`): its things the forms (`numbers::grass::NAMES`), each with its family, habits, blades and heads (the code's, not tried) and its ten numbers (`FORM_ROWS`: eight ranges, a stiffness and a wetness). The world's grass made again from the forms as tried by the game's own maker (`grass_with`), its pictures painted and its kinds seen far off measured on them as the game does (`made`), put in the Nature Viewer's view whole, its kinds, slots and shade (`Sown::whole`). Each kind's form found again by its seed (`WorldGrass::form_of_kind`): the kinds of the form chosen listed, the view sent where the one chosen grows (`where_grows`), down in it at 15:00, the kind alone on every cover or among the others.

**Low cacti in the Nature Viewer** (`cacti_low.rs`, A6): the plant maker's four low forms (`LOW_FORMS`) on the page's list after the five columns, the world's own where it has the form (seed 1), else made on its column's place (`LowCactus::of`, on the pool); sown on the card past the world's own kinds and stood at the page's spot by the game's own door (`Flown::sow_shown`, `Flown::show_things`, the plant generator's, 19e05e65), drawn by its own programs as the world's are, on the ground as read there (`stood::land_at`); one at its own height, twelve at the heights it stands at in the world (two rows of six, turned by the golden angle), or the four side by side; the eye framed on them.

**The cacti families** (`cacti_forms.rs`, A6): two tabs, as a column's numbers and a low one's differ: Column cacti (`column-cacti`, the five forms, their fourteen rows: `numbers::cacti_rows::COLUMN_ROWS`) and Low cacti (`low-cacti`, the four, eleven rows); their colours, flowers and fruit their own, never saved. Each shows the Nature Viewer's Cacti page from outside (`Cacti::show`, `choices`): the world's cacti made again from the forms as tried by the game's own maker (`read_in`, `trees_of_in`, on the pool), the form chosen stood in the view; "this world's" on the forms it has; the tables tried given again on another world; the eye left as it was turned while a bar is moved; the view theirs while they are seen ([one view, a tab at a time](the-ascended-editor.md)). The makers take their tables by value (`ribbed::whole_in`, `LowCactus::of_in`, `low_cacti_in`; the plant generator's files, handed over for it), a world's laid over the code's (`Saved::columns`, `lows`).

## What is modular

- **A family**: its things and rows in the game's crates (`world::saved::FAMILIES`, `rows_of`, `Saved::lay`, `Saved::of`), its `Family` in a file of its own, its line in `tabs.rs`.

## What must hold

- The Grass tab's grass is the world's own with nothing tried, its pictures the card's; a form tried, the game's maker makes the same, that form's kinds alone changed: `the_grass_tab_makes_what_the_game_makes`.
- A bar moved is its row's number on its step, a range the right way up: `the_grass_rows_are_its_maker_s_numbers`.
- A thing Saved is written whole, on its steps, its keys sorted, and read again as the game reads it: `a_form_saved_is_read_again_as_the_game_reads_it`.
- A thing saved reaches a running copy's card, and another card once one is lost: `the_saved_reach_the_card` ([a world's numbers](a-worlds-numbers.md)).
- The cacti tabs make what the game makes from the forms as tried, the world's own with none tried; their rows their family's: `the_cacti_tabs_make_what_the_game_makes`; a world's cacti from the code's tables as before, taller from tables saved taller: `a_world_s_cacti_are_made_from_their_forms`.
- The Nature Viewer's low cacti are the world's own where it has their form, another seed another; one, twelve or the four stand apart: `the_viewer_s_low_cacti_are_the_world_s_and_stand_apart`.
- Each family's rows are its things' numbers, the code's within them (`each_family_s_rows_are_its_things_numbers`); every saved number within its row (`every_saved_number_is_within_its_row`); each kind of a world has its form (`a_world_s_grass_is_made_from_its_forms`).

## Why so

One frame for every family: a family brings its things, its rows and how it reaches the view, nothing of the bars or the files. The world's grass made again whole, not one kind's rows: a form tried can change which kinds a world has and where they grow. What is saved read from the files, not from what the copy was built with: a thing Saved is seen as saved at once.

## Cost

The world's grass made again and its pictures painted on the pool: 0.11 s on world 3000 (a Ryzen 7 5800X3D; the test's print). Nothing while nothing is tried.

## State

A5 built (2026-12-22): the frame, Saved, the Grass tab, a Saved read again by a running copy and after a lost card, the rows in the Helpbook; `card_pictures` took its grasses as a value already. Left: the owner seeing a form Saved in its world. A6 built the same day: the Nature Viewer's cacti, columns and low ones (the plant generator's door), the Column cacti and Low cacti tabs with their rows and Saved. Left: a cactus Saved seen at once by a running copy (its next world or start reads it: `Flown::saved_anew` makes the grass alone again), and the owner seeing one in its world.

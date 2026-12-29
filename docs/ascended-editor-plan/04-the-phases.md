# The Ascended Editor, part 04: the phases

Part of [ASCENDED_EDITOR_PLAN](../ASCENDED_EDITOR_PLAN.md). One phase at a time, each shown to the owner and agreed before the next (CLAUDE.md); a phase marked done
here when it is. The program is part 02, its tabs part 03, the Nature Viewer (the Tree viewer) part 01. Built on `rust-conversion`: the world left at a switch kept and drawn beside
(`c3138be6`: `Others.left`, `Making::keep`, which a world opened in place builds on), its culling test passing (`5e65aea6`), its runner quoting a `--who` with
spaces (`bbed9989`). ~: unsure.

**How each is checked.** In AE itself, by the dev runner, as the Rust game is tried (never a release build started by hand), from `rust/`:
`.\tools\dev.ps1 -Program ascended --who="<the session's title>"` (taught in A1's second step). A few pictures, each aimed (AE's `--shot`, or of its window); one's
own copy shut after. Before opening one, the copies already open are looked for (the game's and AE's): when anything is timed, `--who="<the session's title>, timing"`
and no other copy open, AE counting as one. Before each commit (`rust/docs/MAP.md`): `cargo fmt`, `cargo clippy --workspace --all-targets`, the tests of what changed,
`cargo run -p tools -- docs`, then `-- docs --check`. No tests run on a merge (the owner's rule).

**The order** (W11: the Tree maker rebuilt "right now"): A1, with only the doors its view needs and its tabs in a fixed layout; A2 at once, waiting for neither the
docking library (Q1) nor the Worlds tab; then A3 (worlds opened in place, the tabs docked, windows taken out) and A4 (layers and the lamp); a family whenever its
slice is built, after A2; AT whenever its session is ready, after A1; AP when the owner asks. Each merged into `rust-conversion` once agreed, so that the other
sessions have AE in their own builds.

## Running it

- **The dev runner** (`rust/tools/dev.ps1`) taught `-Program ascended` ~: built `-p ascended`, run from copies (`ascended-0.exe`, `ascended-1.exe`), the game's crates
  watched with `ascended` and `frames`, a status file of its own, `--resume` as the game's. AE writes its state as its main window shuts (the runner asks it, then
  kills it after 8 s). On `rust-conversion` the runner quotes options holding a space (`bbed9989`); at `66fba77c`, `--who="a b"` arrives as `--who=a`.
- **Its files, out of git** (`rust/.gitignore`): its state (`ascended.json` ~: the windows, their tabs, what each keeps, the world opened, the eye, the light); its logs
  (`logs/ascended/`).
- **Options**: `--world`, `--at`, `--who` (in every window's title), `--resume`, `--logs`, `--vulkan`, `--quiet` (no sound, as the game's), `--shot=<file>` (the
  view's picture once settled, as the game's) ~.
- **One game at a time when anything is timed**: AE draws the game's scene on the same card, so it is a copy. The launcher (`rust/tools/launcher.ps1`, on
  `rust-conversion`) learns `ascended*.exe` among the copies open (`Get-Open`), and gives each build whose worktree has `rust/ascended/` a line that starts it
  (`dev.ps1 -Program ascended` there); CLAUDE.md's look names only the web's copies (W14).

## A1. The program and its view

Three steps, each committed:

1. **The doors its view needs** (part 02 §2, those marked A1): the world's frame out of `window.rs` (its beat with it: a lost card met, shaders taken in, what is
   heard, the controllers), the game's overlays filled for any view, the white into the View, the settings' world part, the cursor caught at a given middle,
   `Screens::lend`, `ui`'s kit public (where one is and the toast's drawing with it), `ui::help`, the hint's verb, the toast's words, egui's whole input in `ui`.
   The game plays as before: its own tests say so.
2. **AE's program and its main window**: the crate, its `build.rs`, its options (`--quiet` among them), its logs folder and state file; the host (the card, a
   surface, the painter, one egui context, the whole input, a lost card met); the View tab (the world drawn into its picture and lent, the input over it, the
   controllers while AE has the focus, the size settled, the game's overlays over it, its key hints, where one is and the toast); heard as the game is; flying at
   start, F6 on foot, the jumper, the gate; the world by `--world` or where it was; the status strip; Windows' own frame round it; the runner's `-Program ascended`,
   the launcher's line, MAP's row (MAP joined or cut), its pages.
3. **Tabs, in a fixed layout**: the `Tab` door and the registry (part 03 §1); the View, and a column at its right holding the tab chosen over the Helpbook, a tab
   that wants room in the View's place till shut; the Windows menu by group; what is open kept; the Light and layers tab with the hour and the day; the Helpbook
   ("Pointed at", a page a tab, the view's page) and the "?".

**Done when** AE opens flying over the world it had, its view the game's picture at the same eye, hour and size, its overlays the game's, heard as the game is; F6
walks, the address book opens over the dial and the gate is dialled, the jumper flies; a shader changed is taken in live; a tab chosen shows in the column with its
Helpbook page; a lost card is met; and the owner has used it.

**Tests**: the game's own, unchanged (`whole_worlds_are_drawn_as_today`, `every_renderer_asks_the_sight`, `a_lost_card_is_met`, `every_screen_is_drawn`), and
`a_beat_of_a_whole_world_asks_for_no_memory` (`desk/tests/memory.rs:78`) run through the world's frame door; in `desk`, `the_world_s_frame_without_a_screen_is_the_window_s`
(the same pixels), `the_white_is_drawn_without_a_screen`; in `draw`, `a_lent_picture_is_drawn`; in `ui`, `the_whole_input_reaches_egui`; in `ascended`,
`tests/tabs.rs` (part 03 §2), `the_game_s_overlays_lie_over_the_view` (on foot over the dial: the book, the aim, the compass),
`the_controllers_reach_play_only_with_the_focus`, `ae_meets_a_lost_card`; the docs' check (AE in MAP's table).

**Checked**: World 3000 flown over at noon and at night, heard; on foot to the DHD, its address book open over the dial, dialled, through the gate (the tunnel and
its white in the view) to another world; the jumper boarded and flown, by the keys and by a controller; a shader changed while AE runs; a lost card; a frame timed
with AE alone, its view at 1280 by 720, against the game at the same size.

**Risks**: the world's frame moved out of `window.rs` while phase 9 changes it (made over `rust-conversion`'s latest, the culling test kept); MAP at its 120 lines; a
view resized often makes its pictures again (snapped, settled); a world's first frames without land light; AE beside the game, two copies on one card, and the
game reads the controllers whatever has the focus (both move while both are open).

**Cost** ~: the game's crates some 620 lines, half moved; AE some 1,100 (the host 300, the view and its overlays 350, the tabs and their fixed layout 150, the
Helpbook 150, the status strip 100, the rest 50); the tests some 300. Two to three sessions.

## A2. The Tree viewer (part 01), the Nature Viewer since 2026-12-22

Its grass's page (part 01 §10) built on 2026-12-22 on the plant maker's branch, after the grass's slice 1: a viewer's page, not A5's family tab.

Right after A1 (W11: "right now"): it needs A1's view, its `Tab` door and its Helpbook; its world is the one AE runs (`--world`, where it was, or through the gate).

1. **What `forms` lacks**: the free draw, the check's reasons and which try passed, names and shape, what a world's numbers did, the five climates and a place from
   six numbers, the season's word, `LIMITS` public; over the latest of the session expanding the trees (W11), each a function of its own.
2. **Its tab and panel**: the sections of part 01 §7, its list, its year's chart, its Helpbook page and "?" texts.
3. **Its trees on the card**: grown on the pool, a `Cache` of 60, AE's 64 slots, stood through the forest's door (part 02 §2: merged into its lists, culled by the
   sight in its loop, in the sun's maps; the culling test's forest row rewritten with it), the world's trees round the spot kept or cleared; the person stood by
   them while one flies (his door, part 02 §2).
4. **Its view**: Orbit round the spot, the sun's maps centred there (`Suns` given a middle), the year told to the trees and the world's clock.
5. **Before and now**, and all of it kept across the runner's restarts.

**How the session expanding the trees sees it**: A1 and A2 merged into `rust-conversion`; from its own branch, merged from there, `.\tools\dev.ps1 -Program ascended`
rebuilds AE as `forms` changes and opens it again where it was; the launcher starts it from each build that has it.

**Done when** a world's trees in AE are those the game grows (a test), every row of part 01 marked A2 works, nothing it does writes where the game reads, and the
owner, with the session expanding the trees, has seen a change of its code in AE after a rebuild.

**Tests**: part 01 §9. **Checked**: a broad tree, a conifer and a palm; one species' seven ages; twelve species of World 3000's woods, the person standing by; through
a year; a sheet timed from the click to its last tree; Orbit at 200 m, its shadows there; a change of the trees' code seen before and now.

**Risks**: the same `forms` files changed by the session expanding the trees, and `forest.rs` by phase 9 and the plant maker's slices; AE's 64 slots beside the
world's pool, which slices 2 and 3 widen (kinds 12 and 18); the eye written from the orbit in `Flown` ~; from afar left for later (the far pictures' lists stop at 217).

**Cost** ~: `forms` 500 lines, the tab 1,000, AE's slots and stands 330 (the forest's door 60 of it, the person's 30), the tests 300; two to three sessions.

## A3. Worlds and windows

Four steps, each committed. **Done** (2026-12-22): any world opened in place (the system's bodies and the canon worlds as dropdowns, the owner: "Always
prefer dropdown menu"; the address book not yet), the tabs docked with egui_tiles, the frame tiles one of them, our own frame; a tab taken out by its menu; since
2026-12-27 by a drag past the edge too, and a window out dropped where one wants it in the editor. Left: the address book, and several tabs in one window out, if asked.

1. **Worlds opened in place**: their doors (part 02 §2, §3: `Flown::open`, a new system's night sky); the Worlds tab (the canon worlds, the address book, the
   system's bodies with ground, a seed, a place, where the game was), "busy" said, the eye at the start place.
2. **Tabs docked**: the library the owner chose (Q1), or our own, in place of the fixed layout, drawn in the gate room's look; the arrangement kept.
3. **Our frame** round each window of AE: `frames`' chrome moved into `ui` once that branch is merged (part 03 §5, 11); its corners as the card allows (part 02 §7).
4. **Windows taken out**: the card's instance kept; windows of their own (by a tab's menu, or dragged past the edge), egui's viewports run by AE, the painter shared,
   one scale, every window drawn at any repaint asked; put back as they shut.

**Done when** a canon world, a moon and a seed open in place with no frame waiting; tabs snap and are arranged, kept across the runner's restarts, taken out and put
back; a lost card is met with a window out. **Tests**: in `desk`, `a_world_opened_in_place_is_one_made_anew` (its numbers, its land's heights, its night sky); in
`ascended`, `a_layout_kept_is_read_again_the_same`, `a_tab_taken_out_keeps_what_it_holds`, `a_tab_taken_out_redraws_when_its_thread_asks`, `ae_meets_a_lost_card`
with a window out. **Checked**: a canon world, then a moon of the system, opened in place; a tab taken out to the second screen and back; a lost card with a window out.

**Risks**: egui's viewports run by AE are read, not tried (else a context a window, a tab moved made again); two windows presented each with its vsync in one loop,
not measured; our frameless windows snapped by Windows, to try; `frames` not merged by the third step (then Windows' frame stays till it is).

**Cost** ~: the game's crates some 230 lines (150 of them moved); AE some 950 (the worlds 250, the dock 300, or 600 with our own docking, its windows 400); the tests
200, or 300 with our own docking. Two sessions.

## A4. Layers and the lamp

**Done** 2026-12-22: `draw/src/layers.rs` (16 layers, a bit each, `Scene::hide`); the northern lights, the hills' shadow and the lamp in `world::moment` (`Lamp`, the eye opened to it alone: `Sky::opened_by_lamp`), the shadows a flag of `Flown` and `Suns::give` writing 0, the weather held clear (`When::hold_clear`); AE's `editor/lit.rs` and its tab. Its lamp's `from_eye` is AE's (`Lamped`), the way told each frame; its world tests in `world/tests/lamp.rs`, not `moment.rs` (a file's systems). The rows of part 02 §6 left: the air's light and haze, the woods painted from afar and the grass under the cards not yet hidden (a number each in a block).


`draw/src/layers.rs`, the frame's switches (northern lights, the weather held clear, shadows, the hills' shadow), the shadows' switch a flag of `Flown` and writing
0, the lamp and its shadows (part 02 §6), in the Light and layers tab. **Done when** each layer goes and comes, and the lamp lights from any way, with or without its
shadows. **Tests**: in `desk`, `the_shadows_stay_off_across_beats`; in `draw`, `every_program_of_the_frame_has_its_layer_or_none`, against the card a layer hidden
changing only what it drew, the land hidden leaving the sky; in `world` (`tests/moment.rs`), `a_lamp_lights_as_told`, `a_lamp_casts_its_own_shadows`,
`a_lamp_without_shadows_reads_no_map`, `the_sky_keeps_its_sun_under_a_lamp`, `shadows_switched_off_are_gone`. **Checked**: the layers one by one; the lamp from the
eye at night. **Cost** ~: 260 lines in the game's crates, 150 in AE, 200 of tests; one session.

## A5 to A12. The families, each with its slice

**A5 begun** 2026-12-22: the game reads what is saved (`rust/saved/`, built in by `desk/build.rs`, `desk::saved`, `world::saved`, on each world's facts), the grass maker's 20 forms one table by name given as a value (`numbers::grass::FORMS`, `Form::NUMBERS`), a form the thing saved. The same day: the shared frame (`Family`, `Of<F>`), Saved (`ascended::saved`), the rows (`world::saved::Row`, `FORM_ROWS`) and the Grass tab, its things the forms, this world's kinds of each listed under it, the world's grass made again whole in the Nature Viewer's view (rust/docs/systems/ae-families.md). The Nature Viewer stays a viewer apart (W12), not cut into the frame. Then a Saved read again by a running copy (`Watch` looks at `rust/saved/`, `Flown::saved_anew`) and after a lost card (`the_saved_reach_the_card`), the editor's World view given it at once, the rows in the Helpbook; `card_pictures` took its grasses as a value already. **A5 built** the same day; done once the owner has seen a form Saved in its world.

**A6 built** 2026-12-22, on the plant maker's slice 2 (779b2d98) and its door for the viewer (19e05e65): the Nature Viewer's Cacti page, its five column forms grown on the world as it grows its own and stood in rows as its trees, its four low forms sown and stood by the game's own programs; the column cacti's and the low cacti's numbers (two families, as a column's and a low one's differ; tabs of their own for an hour, under the page since W16), their rows (`numbers::cacti_rows`) and Saved (`rust/saved/column-cacti/`, `low-cacti/`), the makers taking their tables by value (`ribbed::whole_in`, `LowCactus::of_in`, `low_cacti_in`, `trees_of_in`; the plant generator's files, handed over for it); what they show the game's own maker's (`the_cacti_page_makes_what_the_game_makes`). The chollas made again (the plant generator, 45890974) are on it since 2026-12-23: a cholla as its seed has it or in one of its five ways of growing, its four plants from young to old, the five ways side by side. Left: the owner seeing one Saved in its world.

**A7, A8, A9, A11 and A12 built** 2026-12-23, on the plant maker's slices 3 to 8 (58ca2820; the owner: "Yes have it catch up, it can start working on it"): the Nature Viewer's pages Bamboo, Mushrooms, Stones, Small plants and Climbers, each showing what the world has and any other form it could, by the game's own makers and programs; their numbers under the page and Saved (`rust/saved/bamboo/`, `mushrooms/`, `stones/`, `small-plants/`, `climbers/`; `numbers::family_rows`), a row that does nothing to a form left out under it. A climber is shown on one of the world's own trees, only looked at. The boxes of "Grown in it" are each family's own now. A small plant that has died back at that time of its year is said so under "Measured" (its clearing looked empty, 2026-12-23). **A thing of any family Saved is seen at once** by a running copy and the World view, since 2026-12-23: the grass in its place; for the others, where that world grows it, the world is made again aside and gone over to where one stands, a few seconds behind the loading screen. Left: rings and groups of mushrooms at a spot (each cap's group is the game's; where they stand is seen in a patch of forest), and the owner seeing them.

**A10 built** 2026-12-23, once the plant generator had made every bush again with the trees' grower (b3969c1a): the page Bushes, its forty forms, the world's own eight at most first; one grown, its four plants from young to old, twelve as they stand, five seeds; thirty-five numbers under it and Saved (`rust/saved/bushes/`). Left: the owner seeing one Saved in its world.

Each in the slice of the plant maker's plan that builds it in the game ([PLANT_MAKER_PLAN](../PLANT_MAKER_PLAN.md), part 08), in its order (its O1: grass, cacti,
bamboo, mushrooms, stones proposed); bushes, small plants, vines and lianas each a part and a slice of their own after stones, when the owner asks (its O12, whose
"its ranges Saved by family" predates W3: here each thing is Saved by itself, part 03 §4). Each needs only A2's view and `Tab` door.

| Phase | Family | Slice | Its own, beside part 03 §3 |
|---|---|---|---|
| A5 | Grass | 1 | **the shared frame** (`Family`, `Of<F>`) cut out of the Nature Viewer; **Saved** (part 03 §4: `rust/saved/`, the game's reading, `Watch`); the numbers' table in the Helpbook; `card_pictures` by value |
| A6 | Cacti | 2 | AE's slots for a column form; low kinds as things (stood through `lying.rs`, as trees through the forest) |
| A7 | Bamboo | 3 | a clump stood as the world stands it |
| A8 | Mushrooms | 4 | rings and groups at a spot; autumn alone |
| A9 | Stones | 5 | `pieces_of` by value; how a stone sits; twelve of a kind |
| A10 | Bushes | its own | which of a kind's four plants is shown |
| A11 | Small plants | its own | as bushes |
| A12 | Vines and lianas | its own | parts on a host tree, the host only viewed (W12) |

**Done**, each, when its members and rows are in AE, what AE shows is what the game makes (a test), a thing Saved is the game's at the next start and at once in a
running development copy, and the owner has seen it in its world. **Cost** ~: 300 to 600 lines a family in AE, beside its maker in the game; A5 some 1,200 with the
shared frame and Saved.

## AT. The frame tiles in Tools

**Done** 2026-12-22, with A3: a tab of the editor (`rust/ascended/src/tools/frames.rs`).

By the frame tiles session, in its own files, any time after A1 (its tab in the View's place in the fixed layout; docked from A3): part 03 §5's contract (its keys
while in front, any rect, its files and its threads its own, a drop that waits for nothing, `HELP`, `set_budget`, `is_video`, the shared input and frame), then the
adapter. **Done when** it opens in AE's Tools, a video is opened, stepped and its frames chosen there, its keys reach it only in front, it shuts at once, its Helpbook
page is there, a lost card is met with it open (its video opened again), and once tabs are taken out (A3) it redraws there as its frames come. **Tests**: `cargo test
-p frames`; AE's `tests/tabs.rs` with it. **Cost** ~: some 250 lines in `frames` (its files on its threads and its narrow layout among them), 30 for the adapter.

## AP. A planet edited (later)

W2's "and edit it for example (for future features etc)": a plan of its own when the owner asks. What is known now: the worlds' land may move while the game is made
(CLAUDE.md), so an edit is pinned to the map's frame and laid again on the ground; one file a world, `rust/saved/worlds/<seed[,body]>.json`, read as the world is made
(`Made::new`); an edit is data laid over the world's rules, never a second rule (law 4); what an edit can be (a thing placed, a species for a role, a cover painted)
is for its plan.

## Other work in the same files

- **`rust-conversion`'s phase 9** changes the files AE hooks into (`flown.rs`, `window.rs`, `beside.rs`, `switching.rs`, `screened.rs`, `forest.rs`, `pool.rs`,
  `made.rs`, `world/src/moment/suns.rs`): AE's doors are made over its latest, merged first.
- **The plant maker's slices** (`forms`, `pool.rs`, `forest.rs`, `lying.rs`, the made rules) and **the session expanding the trees** (`forms`' trees: W11).
- **The frame tiles session** (`rust/frames/`) and **the launcher's** (`rust/tools/launcher.ps1`).

## What it may cost the game

- **A player**: nothing: AE is in no player's build. The doors it adds are the game's own: the world's frame and the overlays' filling the window uses too; layers
  all on, the shadows' flag on, no lamp, no trees nor person stood from outside, idle.
- **The frame**: none: the world's frame door is the window's, held by `a_beat_of_a_whole_world_asks_for_no_memory` run through it.
- **The card**: AE open beside the game is a second copy: one at a time when anything is timed.
- **The tests**: those that hold the game to today's take the code's numbers, never the saved.

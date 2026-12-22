# The Ascended Editor

## Job

The owner's own program that runs the Rust game inside, to see and set all it makes in one place (the owner, 2026-12-21; its plan [ASCENDED_EDITOR_PLAN](../../../docs/ASCENDED_EDITOR_PLAN.md)): the game's world opened in a view, lit and heard as the game, its overlays on it, flying first and on foot by F6; tabs in a fixed layout beside it (docked from A3), the Helpbook and a "?" for help. Never shipped, served nor installed; in no player's build.
**Not its job**: the game's own menus (pause, options, the star map, F3's panel): its tabs stand for them; writing the player's settings or where the game was (`settings.json`, `resume.txt`: read, never written); the web game (W4).

## Owns

- `ascended/src/main.rs`
- `ascended/src/lib.rs`
- `ascended/src/host.rs`
- `ascended/src/view.rs`
- `ascended/src/views.rs`
- `ascended/src/orbit.rs`
- `ascended/src/stood.rs`
- `ascended/src/aim.rs`
- `ascended/src/overlaid.rs`
- `ascended/src/tab.rs`
- `ascended/src/tabs.rs`
- `ascended/src/layout.rs`
- `ascended/src/strip.rs`
- `ascended/src/state.rs`
- `ascended/src/helpbook.rs`
- `ascended/src/editor/mod.rs`
- `ascended/src/editor/seen.rs`
- `ascended/src/editor/light.rs`
- `ascended/src/families/mod.rs`
- `ascended/src/families/trees.rs`
- `ascended/src/families/patch.rs`
- `ascended/build.rs`
- `ascended/tests/tabs.rs`
- `ascended/tests/trees.rs`
- `ui/src/input.rs`

**Door**: `ascended [told]`, from `rust/`: `.\tools\dev.ps1 -Program ascended --who="<whose copy>"` (rebuilt as its Rust is saved), or `cargo run --profile live -p ascended -- --world=3000`; `--help` for its options, the game's own where they are the same (`desk::told`), and `--shot=<file>`. In the crate: `ascended::tab` (`Tab`, `Host`, `Group`, `tabs!`), `ascended::tabs` (`Which`, `Open`), `ascended::view` (`View`, `WORLD`, `OVER`), `ascended::views` (`Views`, `Shown`), `ascended::orbit` (`Orbit`, `Aim`), `ascended::stood` (`Stood`, `FIRST`, `SLOTS`, `land_at`), `ascended::host` (`Program`, `Opened`), `ascended::layout` (`Layout`, `left_text`), `ascended::strip` (`ui`), `ascended::state` (`read`, `write`), `ascended::helpbook` (`Helpbook`, `page`), `ascended::editor::seen` (`Seen`, `HINTED`, `hints`), `ascended::editor::light` (`Light`, `bar`), `ascended::families::trees` (`Trees`, `Shows`, `Facts`, `GENES`, `grown`), `ascended::families::patch` (`patches`), `ascended::HELP`. In the game's crates, for it: `desk::played`, `desk::forest::Shown`, `Flown::show`, `Flown::squares`, `desk::pool::numbers_of` (on [a world flown over](a-world-flown-over.md)), `ui::input` (`key_of`, `modifiers`).

Door sum: `89d3c90d`

## In and out

In: the game's world by `--world`, `--resume` (where the game was, flying), `--at`, `--from`, `--hour`; the player's `settings.json`, read; egui's whole input from its window; the controllers while it has the focus. Out: its window; its state, `rust/ascended.json` (out of git: the tab in front, what each tab keeps); its reports in `logs/ascended/`.

## How it is built

**A frame**: egui's layout first, which gives the View tab's rectangle; then the world's frame through the game's own door (`desk::played::beat`: play told what is held, the reports and grounds, the world's beat, the worlds' grounds), the scene drawn with no screen into its picture (`Scene::draw(.., None, ..)`, every pass but the screen's; the tunnel's white laid over it there too); then the game's own screens (`desk::screened::Screened`, made by `Screened::reading`, which never writes the settings) draw the game's overlays (the address book over the dial, the aim, the compass, the seated hints) into a picture of their own, cleared to nothing; both are lent to the painter (`draw::screens::Screens::lend`, egui's `TextureId::User(1)` and `(2)`) and drawn by egui in the View tab, the world's upside down (its first row the lowest). One submit, `Flown::sent`, the window presented.

**The view's size** snapped to 8 px; the scene made anew once a size has held 0.3 s, the last picture stretched meanwhile. **Input**: over the view only. The right button held looks round (the mouse caught, its moves to play); on foot a click catches it and Esc frees it; the keys are the view's after a click in it and while no field types, else egui's; the wheel sets the speed; a click out of the view lets every key go. The DHD's hand and the address book take the mouse and the keys as in the game. **The focus**: without it the world is not beaten, its sound is set to nothing, and egui draws only when asked.

**The Tree viewer's view** (the owner, 2026-12-22: "in its own render winder, showing a patch of forest"): a second `View` of the same world, made when the Tree viewer is first opened (`Views::want_trees`, before the next frame), silent, its pictures lent as egui's `User(3)` and `(4)`; tabs over the view ("World", "Tree viewer") choose which is shown, and only that one is beaten and drawn. Its eye is turned round a spot (`orbit.rs`: a button held and the mouse moved, the wheel, W A S D, the arrows; followed a little behind; never under 1.6 m over the ground), written each frame before the world's beat (`At::on_chart`). The spot is a patch of the world's own woods near its gate (`families/patch.rs`: its trees counted on the woods' tiles within 1,200 m, the thickest 40 m cells first, 160 m apart). The tab's trees are put on the card in AE's own slots (384 to 447, `stood.rs`) and stood there in rows (seven at most, twelve in two of six, 2 m between crowns) through the forest's door (`Flown::show`): listed with the world's own, culled by the same sight, in the sun's near map, kept at their middle level past it; the world's trees round them left out, near and by their pictures, as far as the eye framed on them. A patch of forest shows the patch alone, the eye in it.

**Tabs**: one `enum` made by `tabs!` (`Which`, `Open`), each method a `match`; a tab added is its line in `tabs.rs`. A1's: the View (in the middle), the Light and layers (the hour, the day), the Tree viewer (A2, a viewer only: the world's own species by kind, their seven ages, a tree by its number, its numbers tried live and never saved, each tree grown on the pool once a change has rested 180 ms, its facts measured from what was made), the Helpbook (what is pointed at, the page of the tab in front, made from its `HELP`). **The layout**, fixed in A1 and A2: the View; a column at its right with the Windows menu by group, the tab chosen, the Helpbook under it; the status strip along the bottom (the world, the hour, the height, on foot or flying, frames a second; a figure's digits each in a cell).

## What is modular

A tab: its file and its line in `tabs.rs`. A layer of the frame, the lamp, docking, a world opened in place: phases A3 and A4 of the plan, each its own files.

## What must hold

- Every tab has its Helpbook page, named once: `every_tab_has_its_helpbook_page`.
- The Editor's own tabs are its group: `the_editor_s_own_tabs_are_its_group`.
- Every key hinted in the view is told in its Helpbook page: `every_key_hinted_is_in_the_helpbook`.
- The view opens flying, draws the world, F6 puts one on foot, a click catches the mouse and Esc frees it: `the_view_draws_the_world_flying_then_on_foot`.
- The Tree viewer grows the game's own tree, to the mesh: `the_tree_viewer_grows_what_the_game_grows`; every number it tries is its species' own, once: `every_number_tried_is_its_own`.
- A key's place reaches egui by its name: `the_keys_reach_egui_by_their_place_s_name`.
- The Tree viewer's patches are the world's own thickest woods near its gate, apart: `the_tree_viewer_s_patches_are_the_world_s_thickest_woods`.
- A viewer's view turns round its spot, as far off as asked, over the ground, turned by the mouse held: `a_viewer_s_view_turns_round_its_spot`.
- Its rows stand as the web's tree maker lines them, no crown in another: `the_rows_stand_apart_twelve_in_two`.

## Why so

A program of its own, so that the game never knows the editor, its tools or their libraries; `desk` used as a library, so what it shows is the game's own world, passes, light, sound and controls, never a copy. Law 3: its frames lay out egui, so they ask for memory, as the game's screens do; the world's frame door asks for none. Law 9: tabs are an `enum` and a `match`.

## Cost

A copy of the game on the card: the world's own, its view's pictures (some 108 bytes a pixel) and the overlays' (4 a pixel). The Tree viewer's view, once opened, a second copy of the world and its pictures; the hidden view costs no time, only its memory. Its patches: some 25 tiles of woods made once on the pool (15 ms each).

## State

A1 built (2026-12-22): the program, its view of the game's world with the game's overlays, heard as the game, flying first and F6 on foot, the controllers while it has the focus, a lost card met; the fixed layout, the Light and layers tab (hour, day), the Helpbook and the "?", the status strip; the dev runner's `-Program ascended`. A2 (2026-12-22): the Tree viewer's tab, its tries and its facts, growing what the game grows; its own view of the world (W15), at a patch of the world's woods, its trees in rows in a glade or the patch alone, turned round. Not yet: the person stood by them, the sun's maps centred on the spot, before and now, the year's bar and chart, a patch's measures, the reasons a check failed and the triangles' limit (in `forms`, the tree session's files); AE's own place kept across the runner's restarts (each starts as told); A3 onwards.

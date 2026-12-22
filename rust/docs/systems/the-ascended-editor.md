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
- `ascended/src/dock.rs`
- `ascended/src/outs.rs`
- `ascended/src/strip.rs`
- `ascended/src/state.rs`
- `ascended/src/settings.rs`
- `ascended/src/bounded.rs`
- `ascended/src/helpbook.rs`
- `ascended/src/editor/mod.rs`
- `ascended/src/editor/seen.rs`
- `ascended/src/editor/day.rs`
- `ascended/src/editor/light.rs`
- `ascended/src/editor/worlds.rs`
- `ascended/src/families/mod.rs`
- `ascended/src/families/trees.rs`
- `ascended/src/families/grass.rs`
- `ascended/src/families/sown.rs`
- `ascended/src/families/rows.rs`
- `ascended/src/families/patch.rs`
- `ascended/src/tools/mod.rs`
- `ascended/src/tools/frames.rs`
- `ascended/build.rs`
- `ascended/tests/tabs.rs`
- `ascended/tests/trees.rs`
- `ascended/tests/grass.rs`
- `ascended/tests/grass_sent.rs`
- `ascended/tests/worlds.rs`
- `ascended/tests/dock.rs`
- `ascended/tests/outs.rs`
- `ascended/tests/bounded.rs`
- `ascended/tests/settings.rs`
- `ui/src/input.rs`
- `ui/src/chrome.rs`

**Door**: `ascended [told]`, from `rust/`: `.\tools\dev.ps1 -Program ascended --who="<whose copy>"` (rebuilt as its Rust is saved), or `cargo run --profile live -p ascended -- --world=3000`; `--help` for its options, the game's own where they are the same (`desk::told`), `--open=<world>`, `--shot=<file>` (the state file read, never written), `--size=<w>x<h>` and `--state=<file>`. In the crate: `ascended::tab` (`Tab`, `Tab::WAS`, `Host`, `Group`, `tabs!`), `ascended::tabs` (`Which`, `Open`), `ascended::view` (`View`, `Grown`, `WORLD`, `OVER`), `ascended::bounded` (`Bounded`, `BACKDROP`, `ground`), `ascended::settings` (`Settings`, `SIZES`), `ascended::editor::day` (`ui`, `told`, `HIGH`), `ascended::families::rows` (`REACHES`, `words`, `fact`, `pick`, `stepped`, `number`, `ticks`, `buttons`), `ascended::views` (`Views`, `Shown`), `ascended::orbit` (`Orbit`, `Orbit::sent`, `Orbit::home`, `Orbit::middle_way`, `Aim`), `ascended::stood` (`Stood`, `FIRST`, `SLOTS`, `land_at`), `ascended::host` (`Program`, `Opened`), `ascended::layout` (`Layout`, `left_text`), `ascended::dock` (`Dock`, `Kept`, `Done`, `Dock::held`, `Dock::rect_of`), `ascended::outs` (`Outs`, `Win`, `redraws`), `ascended::layout::Out`, `ascended::tools::frames` (`Frames`), `ascended::strip` (`ui`), `ascended::state` (`State`, `read`, `write`, `file`), `ascended::helpbook` (`Helpbook`, `page`), `ascended::editor::seen` (`Seen`, `HINTED`, `hints`), `ascended::editor::light` (`Light`, `bar`), `ascended::editor::worlds` (`Worlds`, `bodies_of`, `place_of`), `ascended::families::trees` (`Trees`, `Side`, `Shows`, `Facts`, `GENES`, `grown`), `ascended::families::grass` (`Grasses`, `GENES`, `IN_GRASS`, `PLACES`), `ascended::families::sown` (`Sown`, `block`), `ascended::families::patch` (`patches`), `ascended::HELP`. In the game's crates, for it: `desk::played`, `desk::forest::Shown`, `Flown::show`, `Flown::keep_within`, `Flown::grass_shown`, `Flown::squares`, `desk::pool::numbers_of` (on [a world flown over](a-world-flown-over.md)), `Mapped::grass`, `numbers::grass::where_grows` (on [a world's numbers](a-worlds-numbers.md)), `Scene::seen_deep` (on [memory on the card](memory-on-the-card.md)), `Scene::world_block`, `world_anew`, `meadow_pictured`, `meadow_layers` (on [grass](grass.md)), `Flown::open` (on [the trip through the gate](the-trip-through.md)), `desk::told::which`, `ui::input` (`key_of`, `modifiers`); `ui::chrome` (`window`, `edge`, `sizing`, `Asked`, `Edge`, `Part`, `CUT`: a window of ours from edge to edge, for any program of ours).

Door sum: `02559cd4`

## In and out

In: the game's world by `--world`, `--resume` (where the game was, flying), `--at`, `--from`, `--hour`; the player's `settings.json`, read; egui's whole input from its window; the controllers while it has the focus. Out: its window and its windows out; its state, `rust/ascended.json` (out of git: the tab in front, what each tab keeps, how they are docked, which are out and where); its reports in `logs/ascended/`.

## How it is built

**A frame**: egui's layout first, which gives the View tab's rectangle; then the world's frame through the game's own door (`desk::played::beat`: play told what is held, the reports and grounds, the world's beat, the worlds' grounds), the scene drawn with no screen into its picture (`Scene::draw(.., None, ..)`, every pass but the screen's; the tunnel's white laid over it there too); then the game's own screens (`desk::screened::Screened`, made by `Screened::reading`, which never writes the settings) draw the game's overlays (the address book over the dial, the aim, the compass, the seated hints) into a picture of their own, cleared to nothing; both are lent to the painter (`draw::screens::Screens::lend`, egui's `TextureId::User(1)` and `(2)`) and drawn by egui in the View tab, the world's upside down (its first row the lowest). One submit, `Flown::sent`, the window presented.

**The view's size** snapped to 8 px; the scene made anew once a size has held 0.3 s, the last picture stretched meanwhile. **Input**: over the view only. The right button held looks round (the mouse caught, its moves to play); on foot a click catches it and Esc frees it; the keys are the view's after a click in it and while no field types, else egui's; the wheel sets the speed; a click out of the view lets every key go. The DHD's hand and the address book take the mouse and the keys as in the game. **The focus**: without it the world is not beaten, its sound is set to nothing, and egui draws only when asked.

**The Nature Viewer's view** (the Tree viewer's till the owner, 2026-12-22: "make it part of the tree viewer, that we can rename "Nature Viewer" from now on"; "in its own render winder, showing a patch of forest"): a second `View` of the same world, made when the Nature Viewer is first opened (`Views::want_trees`, before the next frame), silent, its pictures lent as egui's `User(3)` and `(4)`; tabs over the view ("World", "Nature Viewer") choose which is shown, and only that one is beaten and drawn. Its eye is turned round a spot (`orbit.rs`: the left button held and the mouse moved; the right held slides the spot over the ground, the ground following the mouse, the owner, 2026-12-22: "holding right click allows you to pan the view like WASD does"; the wheel, W A S D, the arrows; followed a little behind; never under 1.6 m over the ground), written each frame before the world's beat (`At::on_chart`), its turn read on the world's own chart where the eye is. Its spot lies on the gate's chart, or on one laid where it was sent far off (`Orbit::sent`: a few metres there as on the ground, never the gate's chart stretched thousands of km), the ground read through the gate's chart as before. The spot is a patch of the world's own woods near its gate (`families/patch.rs`: its trees counted on the woods' tiles within 1,200 m, the thickest 40 m cells first, 160 m apart). The tab's trees are put on the card in AE's own slots (384 to 447, `stood.rs`) and stood there in rows (seven at most, twelve in two of six, 2 m between crowns) through the forest's door (`Flown::show`): listed with the world's own, culled by the same sight, in the sun's near map, kept at their middle level past it; the world's trees round them left out, near and by their pictures, as far as the eye framed on them. A patch of forest shows the patch alone, the eye in it. **Its patch alone** (the owner, 2026-12-22: "show only the patch of forest/grass/any vegetation shown, not the far distant horizon, make it like the webgl viewer", "at least 2/3 times larger"): 80 m to 1 km across, 500 m at first, or the whole world (`rows::REACHES`). The world's own trees and things only within it, kept or left whole by where their foot is (`Flown::keep_within`: none sliced, none in front of it, none casting a shadow into it, none as a dot; the owner, 2026-12-22: "Only that middle tree should be there", "now impostors shows"); its land reaching 30 m and 1.4 times as far (`bounded::ground`, the web's rule); past that, and where its sky would be, the web's backdrop (0.72, 0.84, 0.95), laid over its picture once its frame is drawn by the frame's own depth (`bounded.rs`: each place at `SO_NEAR / depth` along its way, the spot straight ahead, as far as the orbit has it). The patch stays where it was framed (`Orbit::middle`; the owner: "The actual displayed circled should stay on the tree/patch whatever, shouldn't follow the camera"): the eye slid or turned leaves it; the sun's far map keeps to it as the view does. In a patch of forest, boxes to tick what of the world's own grows in it (trees, grass, today's rocks and small plants; those to come faint); round one tree, its ages, twelve or the species, nothing at first (the rows alone), else the world's trees cleared round them or standing.

**The Nature Viewer's grass** (`families/grass.rs`; the owner, 2026-12-22: "I want a tool to explore grass variation"): a page of the same tab, chosen by a dropdown (Trees, Grass), the trees' rows let go of while it is shown. The world's kinds as the game makes them (`Mapped::grass`, on the pool), a kind by a dropdown: its form, its path, its height, what it was made for, the covers it grows on by their summers and the woods it grows under; its 32 far pictures painted on the pool (`forms::grass::card_pictures`, coloured as its cards are) and what it is seen as far off at three slants (`seen_of`); its numbers tried within the ranges every kind is drawn in, or another seed of it, painted once they rest 180 ms, never saved. Where it grows: places of the world's map found on the pool (`where_grows`, 8), the view sent to each (`Orbit::sent`, 4.5 m off a spot 0.2 m up, 20° down, its hour set to 15:00 there). In the view (`families/sown.rs`: `Sown`, put on the card in the view's own frame, once the game gave its far grass's pictures): the kind's rows as tried, its pictures and all the world's kinds' painted anew, or it alone on every cover (`block`), over a copy of the world's own block; nothing written where the game reads.

**The Nature Viewer's pages** (the owner, 2026-12-22: "make use of drop down, spread the space better, improve readability"): rows parted by faint lines, a row's name in a column of its own (over what it is in a column under 22 units wide), every one-of-many a dropdown cut to its row's width, a number's name, bar and figure on one line, the game's names in plain words (`rows.rs`); what it measured and its numbers in sections that fold. **Its size** (the owner, 2026-12-22: "make sure the UI size stays the same ... it should just make the viewport bigger"): a point of the editor is Windows' own size for the screen it is on (`host::scale`, one pixel at 100 %), never the window's (the game's follows its window: `ui::look::pixels_per_point`), times the interface's size set in the Settings menu (`settings.rs`, 60 to 200 %, taken as the mouse is let go: taken at once, its bar would move under it). A window sized otherwise gives all of it to the View: each row or column the View is in has its shares written in points from its tiles' last sizes (`Dock::held`), and read so at the next start (`Dock::fit`). Its window's first size `--size`'s, never under 1024 x 640 points. **The day bar** (the owner, 2026-12-22: "The viewport should always have a draggable day length timebar to shift the time live instead of using light & layers tab"): under the view's picture, so that the view's own mouse stops above it; one day of the world's clock, 0 to 24 h, its hours marked, the hour where the view is its handle; dragged or clicked, the clock goes there at once; ‹ › a day sooner or later.

**Tabs**: one `enum` made by `tabs!` (`Which`, `Open`), each method a `match`; a tab added is its line in `tabs.rs`. A1's: the View (in the middle), the Light and layers (its hour and day on the day bar since 2026-12-22; its layers and lamp in A4), the Nature Viewer (A2, the Tree viewer till 2026-12-22, found by that name in a state kept then: `Tab::WAS`; a viewer only: the world's own species by kind, their seven ages, a tree by its number, its numbers tried live and never saved, each tree grown on the pool once a change has rested 180 ms, its facts measured from what was made; its grass's page), the Helpbook (what is pointed at, the page of the tab in front, made from its `HELP`). **Its window's frame** is ours from edge to edge (A3, `ui::chrome`, the frame tiles' made winit-free; the owner, 2026-12-22: "Windows' frame until A3"): no title bar nor border of Windows', the gate room's frame at its edge, its corners cut (the ground's colour there: the game's card shows nothing through), moved by its heading (twice: the whole screen), sized by its edges, its own three at the top right. **The layout** (A3, `dock.rs`, the only file that names egui_tiles 0.19): the Windows menus in the frame's heading, a dropdown by group; the tabs docked under it, side by side, in rows, a grid or together under tabs, dragged by their titles, a cyan target where they land, the edges between dragged; any but the View shut by its cross (what it keeps kept, what it made let go of: the Nature Viewer's own view with it); the status strip along the bottom. At first the View, and a column at its right holding the Light and layers over the Helpbook; a tab opened from a menu joins the tabs of that column. The tab in front is the last one clicked: its keys are its own, the Helpbook shows its page. A view whose tab is behind another is neither beaten nor drawn. The arrangement is kept in the state file in our own words (`Kept`: a tab, tabs and the one in front, a row or a column of parts with their shares, a grid); one not whole (no View, a tab twice) gives the first. **A tab taken out** (A3, step 4, `outs.rs`; all but the View): by its menu, the right button on its title ("Take out into a window"); a window of its own in our frame, kept above the editor's and shut with it (Windows' owned window), its place and size kept in the state file; shut, its tab goes back in the dock as it was. One egui context for all, so a tab moved keeps what it holds and its pictures: each window is one of egui's viewports (`set_embed_viewports(false)`), declared in the editor's pass, its own pass run by the host, one after another on one thread; one painter, the editor's window's scale, a surface each made of the card's instance (`Card.instance`), presented without waiting on the screen's refresh (the editor's window does). A window out is drawn on its own input, when egui asks for it, and at any repaint asked of the editor's window: a tool's thread asks with no pass running, which egui gives the editor's window (`outs::redraws`). The world runs while any of the editor's windows has the focus. A Windows menu's tab that is out brings its window before the others. **The frame tiles** (Tools) are a tab through their own program's door (`frames::FrameTiles`, `tools/frames.rs`): their code in `rust/frames/`, their settings in their own file, their pictures held under 16 million pixels beside the world's.

**The Worlds tab** (A3): any world opened in place in the view through the game's door (`Flown::open`): the system's bodies that have ground and the 183 canon worlds, each a dropdown (the owner, 2026-12-22: "Always prefer dropdown menu"), the canon ones filtered as one types; a seed typed as `--world` takes it, with a place as `--at`; the world where the game was (`resume.txt`, read). The old world is drawn till the new one is ready; "busy" said where there is no room. The Nature Viewer follows: its species and its grass read again, its patches counted again, its own view made anew on the new world. `--open=<world>` does the same once the first world is shown, for a shot.

## What is modular

A tab: its file and its line in `tabs.rs`. A layer of the frame, the lamp, docking, a world opened in place: phases A3 and A4 of the plan, each its own files.

## What must hold

- Every tab has its Helpbook page, named once: `every_tab_has_its_helpbook_page`; the Editor's own tabs are its group: `the_editor_s_own_tabs_are_its_group`.
- Every key hinted in the view is told in its Helpbook page: `every_key_hinted_is_in_the_helpbook`.
- The view opens flying, draws the world, F6 puts one on foot, a click catches the mouse and Esc frees it: `the_view_draws_the_world_flying_then_on_foot`.
- The Nature Viewer grows the game's own tree, to the mesh: `the_tree_viewer_grows_what_the_game_grows`; every number it tries is its species' own, once: `every_number_tried_is_its_own`.
- A key's place reaches egui by its name: `the_keys_reach_egui_by_their_place_s_name`.
- The Nature Viewer's patches are the world's own thickest woods near its gate, apart: `the_tree_viewer_s_patches_are_the_world_s_thickest_woods`.
- A tab renamed is found by the names it had, as a layout or a state kept then names it: `a_renamed_tab_is_found_by_its_old_name`.
- The grass in the view: a kind alone on every cover, or its rows as tried over its own; nothing asked, the world's own block whole: `the_view_shows_a_kind_alone_or_as_tried`.
- Every grass number tried is the kind's own, once, within its bar's range: `every_grass_number_tried_is_its_own`.
- Sent where a kind grows, far from the gate, the viewer's view stands there, as far off as asked, looking at its spot, over the ground: `a_viewer_sent_where_a_kind_grows_stands_there`.
- A viewer's view turns round its spot, as far off as asked, over the ground, turned by the mouse held: `a_viewer_s_view_turns_round_its_spot`.
- Its rows stand as the web's tree maker lines them, no crown in another: `the_rows_stand_apart_twelve_in_two`.
- Our frame's edges size the window and its middle does not, a cut corner by both its sides: `our_frame_s_edges_size_the_window_and_its_middle_does_not`, `our_frame_s_cut_corner_sizes_by_both_its_sides`.
- A tab taken out is laid out in its window and put back as it was, never made again, its window's place kept; never the View: `a_tab_taken_out_keeps_what_it_holds`.
- A tool's thread asking egui to repaint draws every window out again: `a_tab_taken_out_redraws_when_its_thread_asks`.
- The card lost with a window out: every tab made again from what it kept, the one out still out: `ae_meets_a_lost_card`.
- A window sized otherwise gives all of it to the View, the tabs beside it as wide and as high: `a_window_sized_otherwise_grows_the_view_alone`.
- A viewer's patch stays where it was framed, its eye slid away: `a_viewer_s_patch_stays_where_it_was_framed`.
- A viewer's view shows its patch alone: past it, and in its sky, the backdrop; its spot drawn; the whole world, its own sky; its land 30 m and 1.4 times its trees' reach: `a_viewer_s_view_shows_its_patch_alone`.
- What of the world's own grows in a viewer's patch is what is ticked: none ticked, none of its trees (near, by their pictures, as dots), things or grass; all ticked, fewer dots than the whole world's: `a_viewer_s_patch_grows_what_is_ticked`.
- The interface's size is read again as written, within its bounds, taken only as the mouse is let go: `the_interface_s_size_is_kept_within_its_bounds`.
- The day bar tells an hour as the game's clock does: `the_day_bar_tells_the_hour_as_the_clock_does`.
- An arrangement kept is read again the same; one not whole gives the first; a tab shown comes in once, in the column at the right: `a_layout_kept_is_read_again_the_same`.
- The Worlds tab lists its system's bodies that have ground, each once, and reads a place as `--at` takes it: `the_worlds_tab_lists_a_system_s_grounds_and_reads_a_place`.

## Why so

A program of its own, so that the game never knows the editor, its tools or their libraries; `desk` used as a library, so what it shows is the game's own world, passes, light, sound and controls, never a copy. Law 3: its frames lay out egui, so they ask for memory, as the game's screens do; the world's frame door asks for none. Law 9: tabs are an `enum` and a `match`.

## Cost

A copy of the game on the card: the world's own, its view's pictures (some 108 bytes a pixel) and the overlays' (4 a pixel). The Nature Viewer's view, once opened, a second copy of the world and its pictures; the hidden view costs no time, only its memory. Its patches: some 25 tiles of woods made once on the pool (15 ms each).

## State

A1 built (2026-12-22): the program, its view of the game's world with the game's overlays, heard as the game, flying first and F6 on foot, the controllers while it has the focus, a lost card met; the fixed layout, the Light and layers tab (hour, day), the Helpbook and the "?", the status strip; the dev runner's `-Program ascended`. A2 (2026-12-22): the Tree viewer's tab (the Nature Viewer since; its grass's page the same day, a kind's facts, pictures, seen shares, numbers tried and where it grows), its tries and its facts, growing what the game grows; its own view of the world (W15), at a patch of the world's woods, its trees in rows in a glade or the patch alone, turned round. A3 (2026-12-22): the Worlds tab, any world opened in place; the tabs docked, the frame tiles one of them; our own window's frame; a tab taken out into a window of its own. After A3, the owner's asks of 2026-12-22: the Nature Viewer's pages reworked, its view its patch alone, larger, with boxes to tick; the editor one size whatever its window, its Settings menu and the interface's size; the day bar under the view. Not yet: a tab dragged past the window's edge to take it out, or from one window onto another; the address book in the Worlds tab. Not yet: the person stood by them, the sun's maps centred on the spot, before and now, the year's bar and chart, a patch's measures, the reasons a check failed and the triangles' limit (in `forms`, the tree session's files); AE's own place kept across the runner's restarts (each starts as told); A3 onwards.

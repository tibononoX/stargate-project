# The Ascended Editor, part 03: tabs, the families, Saved, the tools

Part of [ASCENDED_EDITOR_PLAN](../ASCENDED_EDITOR_PLAN.md). How a tab is made and added, so that each plant family and each tool comes in its own files, the frame
tiles first among the tools; and "Saved", a thing at a time (W3). The owner's "windows" are AE's tabs: a tab is what is docked, taken out and put back (part 02 §7);
the menus say "windows". Read at `66fba77c` and on the frame tiles' branch (`5fec8252`); nothing built. ~: unsure.

## 1. A tab, made and added

**Where the code lives**

```
rust/ascended/
  build.rs                  8 MB of stack for the main thread
  src/main.rs, lib.rs       its options; the host's loop
  src/host/                 the card, the windows and their viewports, the input, the painter, a lost card, the state file
  src/view.rs               the world's view: the frame door, the lend, the input over it, Orbit, what tabs stand in it
  src/tab.rs, tabs.rs       Tab, Host, Group, Model, Stand: the door every tab uses; the registry, `tabs!`, a line a tab
  src/dock.rs               the layout: fixed in A1 and A2, docked from A3; the only file that names the docking library
  src/editor/, helpbook.rs  the Editor's tabs: View, Worlds, Light and layers; the Helpbook (W5), made from each tab's page
  src/saved.rs, family.rs   Saved, a thing at a time; the families' shared frame (both with grass, A5)
  src/families/trees/       the Nature Viewer (A2); its grass's page families/grass.rs
  src/families/<family>.rs  grass, cacti, bamboo, mushrooms, stones, bushes, small, vines: each with its slice
  src/tools/                frames.rs, the frame tiles' adapter, some 30 lines (their code stays in rust/frames/); <tool>/, a tool that lives only in AE
  tests/tabs.rs             what every tab keeps (§2), over `Which::ALL`; tests/<family>.rs, each family's own
```

**The door** (`ascended/src/tab.rs`; dispatch is static, never `dyn`):

```rust
pub enum Group { Editor, Families, Tools }
pub trait Tab: Sized {
    const NAME: &'static str;               // its tab's title, its line in the Windows menu, its Helpbook page's title
    const GROUP: Group;
    const HELP: ui::help::Page;             // its Helpbook page: what it is for in two lines, its parts, its keys
    fn opened(host: &mut Host<'_>, kept: Option<&serde_json::Value>) -> Self;   // made from what it kept; asks the pool, waits for nothing
    fn ui(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>);                    // each frame it is seen, over `ui.max_rect()`, docked or out
    fn kept(&self) -> Option<serde_json::Value> { None }                        // for next time, in AE's state file (out of git)
    fn dropped(&mut self, _file: &std::path::Path) -> bool { false }            // a file dropped on AE, offered to the tab in front first
    fn unsaved(&self) -> usize { 0 }                                            // its things changed and not Saved, shown amber
}
pub struct Host<'a> {
    pub owner: Owner,                       // the open tab calling: two Nature Viewers side by side are two owners
    pub pool: &'a base::jobs::Pool,
    pub world: Option<&'a Opened>,          // the planet opened: its `Which`, seed, numbers; none while none is
    pub view: &'a mut View,                 // the one view: stand models and the person at a spot, look at it, what was clicked there
    pub models: &'a mut Models,             // its models on the card, by owner, freed as it shuts
    pub saved: &'a mut Saved,
    pub toast: &'a mut Option<ui::Toast>,
    pub keyed: bool,                        // it is in front: the keys are its own
    pub ctx: &'a egui::Context,             // its pictures; its threads' wake (`request_repaint`)
    pub root: &'a std::path::Path,          // rust/, as `desk::files::root()` finds it
}
```

- **A model** is plain values a tab makes on the pool and the host puts on the card: `Model::Tree { packed, numbers }` (a tree slot: `Scene::tree`, `tree_told`;
  stood among the world's own by the forest, part 02 §2), `Model::Thing { .. }` (`Things::put`; stood later the same way, through `lying.rs`), `Model::Grass { .. }`
  (the world's block, the cards' pictures). **A stand** puts a model at a spot: `Stand { model, at: [east, north] in metres from the spot, turn, age, phase }`, the
  land's height added by the host, listed and culled with the game's own. The person is no model: `view` stands the scene's one by the spot while one flies (part 02 §2).
- **The help's types are `ui`'s** (`ui/src/help.rs`, new), so that a tool's crate gives its page without knowing `ascended`; made by whichever session needs them
  first, said to the other; plain values (a `const` holds a page), no figure typed in them (a row's are its table's, §2); the page's title is the tab's `NAME`:

```rust
pub struct Page { pub about: &'static str, pub parts: &'static [Part], pub keys: &'static [Key] }  // about: what it is for, two lines at most
pub struct Part { pub name: &'static str, pub does: &'static str }               // a part of the tab; the "?" by it shows `does` while hovered
pub struct Key { pub key: &'static str, pub verb: Verb, pub does: &'static str }  // `key` as "Shift + Left"; hinted in the tab's bottom right
pub enum Verb { Press, Hold, Turn }                                            // the word `look::hint` writes before the key
```

- **A tab added is one line** in the registry, and its `pub mod` line:

```rust
tabs! {                                     // ascended/src/tabs.rs
    View = editor::View,  Worlds = editor::Worlds,  Light = editor::Light,  Helpbook = helpbook::Helpbook,
    Trees = families::trees::Trees,
    FrameTiles = tools::frames::Frames,
}
```

  It makes `enum Which` (a plain value: the layout, the Windows menu by group and the Helpbook keep it; `ALL`, `name`, `group`, `help`) and `enum Open`, whose methods
  (`opened`, `which`, `ui`, `kept`, `dropped`, `unsaved`) are each a `match` (law 9; `numbers!` in `sim/src/vortex.rs` is the same kind). Nothing else is edited.
- **The layout** (`dock.rs`): in A1 and A2 fixed, the View and a column at its right holding the tab chosen over the Helpbook, a tab that wants room (the frame
  tiles) in the View's place till shut; from A3 docked (egui_tiles' `Behavior` or our own). A tab's title is `which().name()`; its body calls `open.ui(ui, host)`,
  `host.keyed` true for the tab in front; shut, it keeps `kept()` and frees its models; no scroll bars nor background of the library's: it draws its ground itself.

## 2. What every tab keeps

| | Rule | Held by |
|---|---|---|
| 1 | **Its own files**: a family `families/<family>.rs` (a folder when large), a tool `tools/<tool>.rs`; what is shared goes in `family.rs` or `ui`, never in another tab's file | the docs' check: a page a file |
| 2 | **No work in a frame**: `ui` lays out, takes answers, asks; growing, meshing, files go by the pool (`UnderTheFeet` for what is seen, `Ahead` the rest), asked once a bar has rested 180 ms ~, a new ask dropping the old; never `join`, `recv`, `block_on`, a lock held, a file read | `a_tab_draws_a_frame_without_waiting` (a pool that never runs) |
| 3 | **Memory only while open**: all it made dropped as it shuts (its asks cancelled, its pictures, models and stands); no global that changes; shutting waits for nothing | `a_tab_shut_leaves_nothing` |
| 4 | **Help**: its Helpbook page; a "?" where a row needs more than its name, its figures from its row's table, never typed | `every_tab_has_its_helpbook_page`, `figures_come_from_the_code` |
| 5 | **Keys** only while `keyed`; its hints in its bottom right corner, from its page's keys | `every_key_hinted_is_in_the_helpbook` |
| 6 | **The look**: UI_STYLE by `ui::look` and its kit; no stock egui widget; real figures, "–" when unknown | read |
| 7 | **Any rect**: only inside `ui.max_rect()`, no frame or title of its own; under its least size, one column that scrolls | `tests/tabs.rs`: each at 320 by 600 and 1600 by 900 points |
| 8 | **The game only through the host**: no `draw`, `wgpu`, scene or device of its own, so what it shows is culled and made again as the game's | read |
| 9 | **Saved** only through `host.saved`, the Rule rows of the thing in front; never a try; never a tree's (W12, W16) | `a_try_is_never_saved`, `the_tree_viewer_saves_nothing` |
| 10 | **The Rust game only** (W4, W8): what it shows is what the game makes from the same numbers | `the_<family>_tab_makes_what_the_game_makes` |
| 11 | **Limits**: 800 lines a file, 100 a function, 8 arguments, 8 systems used by a file: cut, never raised | the docs' check |
| 12 | **Its page** under `rust/docs/systems`: `the-ascended-editor.md` (host, view, dock, registry, Helpbook, Saved), `the-tree-viewer.md`, `ae-families.md` (cut near 120 lines), each tool its own | the docs' check |

## 3. The families

**A family's page** (a tab of its own till W16, 2026-12-22: all in the Nature Viewer since, its rows and Saved under it): its members down one side, with their figures; shown in AE's view, in the world's light: one, its ages, twelve of one (its seed under each; one
clicked, it alone), one of each member, later where the world grows it; its rows (tries over one member, rules of the family) as bars with their "?", a changed one
amber with "Back to its own" or "Back to saved"; the time of year, the age; the facts measured from what was made (triangles against the limit, size, why a try
failed); its seed ‹ ›, "Another", locks; undo by egui's own `Undoer` (in its core: 100 steps) ~; Saved, a thing at a time (§4).

**Their shared frame**, cut out of the Nature Viewer when grass, the second family, comes (A5): a `Family` trait (`NAME`, `HELP`, how it reaches the scene, `AGES`,
`ROWS`: key, name, help, lowest, highest, step, unit, try or rule, and a number, a whole number or a choice; `members`, `numbers`, `make` on the pool, `facts`, `model`,
`thing`, its Saved name) and one tab for all, `Of<F: Family>` (`Recipes` under each page since W16, no trait). Each maker gives its numbers by name (`NAMES`, `values`, `from_values`, as `numbers!`): rows tested so.

| Family | With the plant maker's slice | Its members | Its shows, ages, year | Saved, a thing at a time | First in `forms` |
|---|---|---|---|---|---|
| **Trees** | none: A2 (part 01) | a world's species by role (28 `ASKS`), any seed's | 7 ages; twelve trees; twelve species; a patch later | **none from the viewer** (W12); which of the Rust trees' rules may be saved later, and by what, the owner names | the free draw, the reasons, names, `said_of`, places, the season's word |
| **Grass** | 1 | a world's own kinds, made anew from its seed as its places call for, 16 at most (the owner's rework, 2026-12-22: not today's nine rows) | a patch, blades near and cards far; its kinds side by side; its cards' sheet | a kind (its ranges); an Earth row (`GRASSES`); the bar ends at the owner's cap, 0.9 m where one walks | `card_pictures` takes its grasses as a value (it reads `GRASSES` today) |
| **Cacti** | 2 | five column forms in slot 12; barrels, globes, chollas, pads as things | the columns' ages; a cholla's four plants and five ways of growing; flowers and fruit through the year | a column form; a low kind | its ribbed maker, new in the slice |
| **Bamboo** | 3 | five forms in slot 18: thicket, giant, thorned, grove, mountain | a clump, twelve clumps, a grove; 7 ages; a flowering world | a form | its maker, new in the slice |
| **Mushrooms** | 4 | agaric, bolete, funnel, parasol, ink cap, puffball; wood tufts and brackets on stumps ~ | a group, a ring; from the egg to upturned; autumn alone | a kind; the cap's bar ends at 25 cm (O9) | two thing kinds, new |
| **Stones** | 5 | a world's own rocks and stones, big rocks among them, 16 kinds at most, made from its seed (the rework: not today's ten by ground) | twelve of a kind; how it sits; what grows on it | a kind; a bedrock's style | `pieces_of` takes its style as a value (it calls `style_of` inside) |
| **Bushes** | after 5, when asked (O12's order) | a world's own, 8 kinds at most, made from its seed (the rework: not today's five) | twelve once seeded | a kind | a seeded maker; `flora/kinds.rs` is written from the web's text, so their numbers go first to a table of their own |
| **Small plants** | after 5, when asked | a world's own ferns, flowers, rosettes, cushions, herbs, 24 kinds at most, made from its seed | as bushes | a kind | as bushes |
| **Vines, lianas** | after 5, when asked | lianas, moss beards, perched rosettes, brackets, on a host tree; ivy later | a host with its parts; twelve hosts | a part kind; its host only viewed (W12) | no maker in Rust yet |

**Each family's slice brings**: its numbers by name, its ranges in one table of its maker's file (PLANT_MAKER_PLAN, part 12: those rows are AE's file, the maker's numbers its own); `families/<family>.rs`; its line in
`tabs.rs`; its rows on `ae-families.md`; `the_<family>_tab_makes_what_the_game_makes`, `the_<family>_rows_are_its_maker_s_numbers`; what the host adds for its way
(slots past the world's for trees and columns, thing kinds for low plants and stones, the world's block for grass); `rust/saved/<family>/`, empty till a thing is
Saved. A family whose slice ends before AE has its Nature Viewer comes in right after it, from its one table.

**Later kinds**, each its own plan when it comes: biomes (what one holds: its covers, its families and their shares, on a patch of its own); the gate (its measures
are the owner's, never a seed's: shown and measured, saved only at the owner's word); a world's own numbers, as its rules read them from its block (part 04, AP).

## 4. Saved, a thing at a time (W3)

- **One file a thing**, `rust/saved/<family>/<thing>.json` (`rust/saved/grass/meadow.json`), in git, committed with the rest, never reset; written by AE alone, on that
  thing's "Saved" (the index's Q2), under `files::root()`, beside then renamed over (no copy reads half a file); two sessions saving two things never meet in git.
- **What**: the Rule rows of the thing in front, whole (a number saved equal to the code's stays the owner's when the code's moves), keys sorted, each figure snapped
  to its row's step. Never a try (one member drawn by its seed); never a tree's (W12, W16).
- **How the game reads it**: built in (`desk/build.rs` lists the files there are, `rerun-if-changed`: none needed empty); laid over the code's numbers key by key as a
  world is made (the same key and kind, finite, else the code's); given to the makers as values (law 1). In a `watch` build read again as it changes (`Watch` looks at
  `rust/saved/` too) and what it feeds made again: the grass in its place; for any other thing that world grows, the world made again aside and gone over to
  where one stands (`desk/src/remade.rs`, 2026-12-23); the two places that put the code's tables back, `Watch::take` and a lost card, lay the saved over again.
- **Each maker takes its numbers as a value first**: grass's `card_pictures(first, end)` and the rocks' `pieces_of` read their constants today. **Never into a made
  file**: `forms/src/flora/kinds.rs` (by `tools/today/answers/plants.ts`) and `draw/shaders/made/grassy.wgsl` (by `tools/today/modules.mjs`) are written over: their
  numbers go first to a table of their own, in the family's slice. Grass after slice 1 reads its rows from the world's block (O6): a grass Saved, no program made again ~.
- **No new crate**: numbers by name (`numbers!`, `params!`); the file by `serde_json`, in the workspace (`desk` takes it from its tests' dependencies into its own).
- **A saved number sets the Rust game apart from what it was**: said on the family's page; the tests that hold the game to today's take the code's numbers
  (`whole_worlds_are_drawn_as_today` with nothing saved; `rust/docs/recipes/leaving-todays-game.md`). `web/src/defaults/` is neither read nor written (W4).
- **Tests**: `the_saved_lie_over_the_code_s`, `every_saved_file_is_a_thing_the_game_has` (a field renamed fails here, never drops a number),
  `a_thing_saved_is_read_again_the_same`, `every_saved_number_is_within_its_row`, `the_game_makes_what_ae_shows`, `the_saved_reach_the_card` (after a lost card too).

## 5. The tools

**The frame tiles** (`claude/frame-tiles-473bb7`, at `5fec8252`, not merged): `rust/frames/`, a crate and program of its own (MAP: `packet`, `draw`, `ui`; page
`frame-tiles.md`), its door made for AE's Tools: `frames::FrameTiles` (`new(ctx, tools, video)`, `open`, `set_resources`, `ui(&mut self, ui)`), over `ui.max_rect()`,
waking egui by `request_repaint`; its resources' folder kept in a settings file of its own (`resources::remember`). Its adapter, on its own page:

```rust
pub struct Frames(frames::FrameTiles);      // ascended/src/tools/frames.rs, owned by frame-tiles.md
impl Tab for Frames {
    const NAME: &'static str = "Frame tiles";
    const GROUP: Group = Group::Tools;
    const HELP: ui::help::Page = frames::HELP;
    fn opened(host: &mut Host<'_>, _: Option<&serde_json::Value>) -> Frames { /* new(host.ctx, Tools::default(), None), then set_budget */ }
    fn ui(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>) { self.0.ui(ui, host.keyed) }
    fn dropped(&mut self, file: &std::path::Path) -> bool { frames::is_video(file) && { self.0.open(file.to_path_buf()); true } }
}
```

**The contract**, what the frame tiles session builds in its own files so that it plugs in:

1. `rust/frames/` stays a crate, `frames.exe` a program of its own, with its MAP row and page; AE's row names `frames`.
2. AE uses only `FrameTiles::{new, open, ui, set_budget}`, `frames::probe::Tools` (its default), `frames::HELP` and `frames::is_video`; `set_resources` stays its runner's.
3. `ui(&mut self, ui, keyed: bool)`: its keys read only when `keyed` (its runner passes true); no frame or title of its own: the tab's is "Frame tiles". **Any
   rect** (rule 7): its column of 17 units, its tiles and its bottom strip (`app.rs` `ui`) fall to one column that scrolls under its least size.
4. Its threads stay its own (they wait on processes: not the pool's work); each message wakes egui (`request_repaint`), which asks for the viewport whose pass is
   running, or the main one (egui 0.38.1, `context.rs:2147-2149`): so AE draws all its windows at any ask, and a tab taken out redraws as its frames come. **Its
   files on them too** (rule 2): today `new` reads the settings file, tags.json and index.json (`app.rs:118`, `Shelf::new`, `resources.rs:108-121`) and lists the
   resources' folder when seen (`Gallery::new`, `scan`); a click writes (`shelf.add`, `app.rs:285`; `remember`, :345) or reads again (`shelf.read()`, :161, :329,
   `side.rs:259`): each to a thread, its answer back as a `Msg`, so `new` returns at once and no frame waits on the disk.
5. Dropping it waits for nothing: no `Drop` joins a thread or waits on a process. Three do today: `Decoder`'s (`decode.rs:84-86`), `gallery::Reader`'s two threads
   (`gallery.rs:60-69`, each maybe in a synchronous ffmpeg `.output()`, :101), `Scan`'s ffmpeg once killed (`scan.rs:80-83`: waited for on a thread of its own).
6. `pub const HELP: ui::help::Page` (its fields in §1, made by whichever session needs it first); its large view's hints drawn from its keys; its "?" may stay.
7. `set_budget(pixels)`: all its pictures on the card held under what AE gives (the tiles 64 million alone, some 256 MB, and the resources' 400 thumbnails, some
   130 MB); some 16 million ~ beside a world; all freed as it is dropped.
8. AE gives egui's whole input (every key, modifiers, the middle button, the wheel by pixels, text); a file dropped reaches `Tab::dropped`; `is_video` by its list.
9. **Its own settings** in its settings file (`%APPDATA%\Stargate\frame-tiles.json`): ffmpeg's and the frames' folders, the spacing, the tile size, the last video
   and its frame, each written keeping the others' keys (as `remember`), read as it opens (4); shared by its runner and AE, which keeps nothing of it (no `kept`).
10. A lost card: AE calls `new` again, on the new egui context (its pictures were the old one's), which opens again what it remembers.
11. **Without winit in `ui`** (it "knows nothing of the card nor the window", `ui/src/lib.rs:3`): `chrome.rs` becomes `ui::chrome`, its edges `ui`'s own `Edge`
    (the eight of `ResizeDirection`), its cursors egui's; `key_of` and the modifiers `ui::input`, keys by name (as `controls::named` gives them). Each program keeps
    some 40 lines of winit glue: a key's name, `Edge` to `ResizeDirection`, egui's cursor to winit's (`chrome.rs:7, 87, 113`, `main.rs:287`). `side.rs`'s copied rows
    give way to `ui`'s kit once it is public.
12. Tests: its own (`cargo test -p frames`); AE's `tests/tabs.rs` opens it with no video, draws it at both sizes (rule 7), shuts it: nothing left, nothing waits.
13. Nothing leaves the computer; no frame or picture of the show in the repository: its resources are in `D:\Stargate\ShowRefs`, or the folder the owner chose.
14. Who does what: 3 to 7 and 9 the frame tiles session, at any time; `ui::help` (§1) and 11 the session that needs them first (`ui::input` is in AE's A1, `ui::chrome`
    in its A3), said to the other; 8 and 10 AE's; the adapter the session that comes second.

**What Tools may hold later**, each its own files and page: benches (`--time`, `--tour`, `--pops`, the profiler: AE is a copy, so it times alone); pictures (`--shot`
at a set eye and hour, two compared); faults (`--from-report`); walks (`--keep`, `--play`); shader costs (`--weigh`); a sound tester; number editors, each thing
Saved alone. Some of the game's options become switches of AE's view: `--bare`, `--crowns`, `--old-look`, `--rings`, `--sunmap`, `--lights`, `--clear`, `--edges`.

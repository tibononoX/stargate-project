# The Ascended Editor, part 02: the program, its windows, its view

Part of [ASCENDED_EDITOR_PLAN](../ASCENDED_EDITOR_PLAN.md). A program of its own that runs the Rust game inside (W2, W7), opens a planet as a cell is opened, flies
first (W13), shows the game's picture lit and heard as the game's, its overlays on it, with layers and a lamp (W6), in windows that snap and are taken out (W9), with
a Helpbook (W5). How it is run (the dev runner, its options, its files, the launcher) is in part 04. Read at `66fba77c`, on `rust-conversion` (`c3138be6`, `52be13d6`,
`5e65aea6`, `bbed9989`), the frame tiles' branch (`5fec8252`) and egui 0.38.1; read again on `5400a5bb` (9a, the
culling fix, the collision fixes, frame tiles merged): its lines mended, the design holds. ~: unsure.

## 1. A program of its own that runs the game

- **`rust/ascended/`, a crate and program of its own** (`ascended.exe`), in the workspace's members, in no player's build, never served nor installed (W7). A crate
  because the game's program must not know the editor, its tools or their libraries (the recipe, `rust/docs/recipes/a-system.md`: a crate "only when what it holds
  must not know something others do"), as `frames` is on its own branch (not merged yet).
- **It runs the game, never a copy of it**: `desk` is used as a library (its modules are all public, `desk/src/lib.rs`), as desk's own tests already do
  (`desk/tests/jumper.rs:16-22`): the same `Flown`, `Scene`, passes, programs, controls and sound. When `sim` and `game` take `Flown` over, AE follows them.
- **Its row in MAP's table**: "`ascended` | the Ascended Editor: a program of its own that runs the game inside, its windows, tabs and tools; never shipped | `base`,
  `rules`, `forms`, `world`, `packet`, `sim`, `draw`, `ui`, `desk`, `frames`". MAP is at its 120 lines: rows joined, or MAP cut, with it.
- **Its own `build.rs`** for 8 MB of stack on the main thread (desk's applies to desk's programs alone; the game's release build overflowed 1 MB); `[lints]
  workspace = true`; no `unsafe`: the clipboard and the dialogs by PowerShell, as `frames` (law 10). Libraries used by several crates have their versions in
  `[workspace.dependencies]`: egui (`ui`, `frames`, AE), winit and pollster (`desk`, `frames`, AE).

## 2. What `desk` gives, and the doors to add

**Used as it is**: the card (`desk::card::Card`: D3D12, Vulkan by `--vulkan`); `rust/`, its files and the programs' cache (`files::root()`, `open::trust`: the game's
`rust/cache/dxil` shared, 0.3 s warm against 5.7 s cold); a world from its seed (`Flown::new`, `look_from_high`, `settled`); flying, walking, sitting (`Flown::held`,
`Fly`, `walk`, `sit`, `respawn`); a frame (`Flown::beat`, `Flown::sent`, `skyward::Skyward`, `Scene::draw`); shaders and land rules taken in live (`watch::Watch`,
desk's default feature); what is heard (`heard::Heard`); the controllers (`pads::Pads`); the painter (`draw::screens::Screens`); the pool, the caches, the beat; the
figures (`whereabouts::here_of`, `Watch`, `memory::Memory`); the keys (`controls`, `Fly`, `Caught`, winit 0.30 as AE's); crash reports (`Reports::start`, in a folder
of AE's own: `running.txt` is one a folder); the address book and the worlds (`dialling`, `booked::book_of`, `Screened::booked`, `rules::canon::CANON`).

**To add**, in the game's crates, with no change to how the game plays (its tests hold it); each with the phase that needs it (part 04):

| Door | Where | Lines ~ |
|---|---|---|
| **The world's frame** (A1), the window's beat and draw as one, the screen optional, in the window's order: a lost card met first (the door says so; its holder, the window or AE, makes another card and calls `Flown::again`, as `Running::again` does); the shaders and the view's numbers taken in (`Watch::look`, else `scene.programs.take()`), so AE takes a shader live as the game does; what is heard stepped (`Heard::beat`); `since`; the keys held, `held.wide` of the view's width; the controllers as the holder gives them (`held.pads`); `held`; `reports.at`; `grounds.tell`; `beat`; `grounds.beat` of the view's width; `draw`; `sent`. The game's window uses it too, so a step the game adds is AE's at once | `desk/src/played.rs` ~, out of `window.rs` (607 lines, then some 420: `Running::beat`, 224-253, and `draw`, 256-350) | 220, most moved |
| **The game's overlays for any view** (A1; mended 2026-12-22, read on `5400a5bb`): none to move: `Screened`'s fields AE needs are public (`ui`, `input`), so AE keeps a `Screened` of its own and draws it over the View's picture (`Res::View` is a render target), its `ui::Input` filled from the view's rectangle; the one door a `Screened` that reads the game's `settings.json` and never writes it | `desk/src/screened.rs` | 10 |
| **The white** (A1) drawn into the View without a screen: the tunnel is drawn there already (`trip_drawn` onto `Res::View`, each beat from `Tunnelled::beat`); only its white (`trip_whitened`) runs at the screen's pass, `show` (`frame.rs:92-94`), so with no screen it never shows | `draw/src/frame.rs` | 10 |
| **A picture lent to the painter** (A1) by id: the View as `TextureId::User(1)` (picture 3), Nearest | `draw/src/screens.rs` `lend` | 20 |
| The settings' effect on the world apart from the window's full screen (A1) | `desk/src/screened.rs` `apply` | 25 moved |
| The cursor caught at a given middle (A1); the weather held clear from outside, `Flown.when` readable (A4) | `caught.rs`, `flown.rs` | 10 |
| `ui`'s kit public (A1): `pages::{row, row_lit, choices, bar}`; `shapes`, as `ace88f47`; where one is and the toast's drawing (`menu::where_one_is`, `toast::drawn`, in modules private today: `lib.rs:10, 16`); a row given its name's width (17 units and a bar of 14 today, some 37 with its figure: too wide for a narrow column), the bar on `f64` with a figure typed; `ui::help` (part 03 §1), `look::hint`'s verb, a toast's own words (`Toast.text` is `&'static str`) | `ui` | 160 |
| **egui's whole input** (A1): every key, modifiers, the middle button, the wheel by pixels, text, a file dropped, from keys by name, no winit type in `ui` (part 03 §5, 11); `frames` moves onto it once merged | `ui/src/input.rs`, new | 150 |
| **Trees stood from outside** (A2, part 01 §4): `Flown` given AE's stands and a clearing round a spot. `Trees::stand` replaces the whole near list at each call, called once a beat, from `Forest::beat` (`forest.rs:261` at `5400a5bb`), and the sun's near map draws the forest's own lists alone (`Forest::shade`): so the forest merges AE's into its `stood` and `runs` before that call, sorted by tree and level, asking the sight in the same loop (past the near reach at the middle level ~: they have no far pictures yet), and into its shade lists, `Suns.stood` changing as they change; the world's trees in the clearing left out of both. Kept past `most`, AE's trees change the line the culling test seeks there (`sight.rs:126`): the forest's row of `ASKS` is rewritten with this door. Later `Model::Thing` the same way, through `lying.rs`'s one `Things::lie` | `desk/src/forest.rs`, `flown.rs`, `sight.rs` | 60 |
| **The person stood from outside** (A2, part 01 §4): while one flies or orbits, the scene's one person (`Walking.person`, made with the world) made standing at a spot (`walker_at` with a still mover), drawn and casting his shadow, culled at his own feet by the line the person's row of `ASKS` seeks (`flown.rs:326`), `p.beat(card, scene, here, seen_him)` kept after the sight is risen. Never on foot or seated, where he is oneself (`here`, `flown.rs:319-324`); F6 takes him from the spot | `desk/src/personed.rs`, `flown.rs` | 30 |
| The trees' pool for AE's slots (A2; `numbers_of` public), `LIMITS` | `desk/src/pool.rs`, `forms` | 20 |
| **A world opened in place** (A3, §3): `Flown::open(which, at)`, stepped in `Flown::beat` beside the trip, over `rust-conversion`'s `over_to` (`c3138be6`: `Others.left`, `Making::keep`) | a new desk file | 60 |
| A world of another system given its own night sky (A3, §3) | `Made::enter`, `desk/src/made.rs` | 10 |
| The card keeps its `Instance` (A3), for a surface a window (`card.rs:35` drops it) | `desk/src/card.rs` | 10 |
| Our window's frame (A3, once `frames` is merged): `chrome.rs` into `ui`, its edges `ui`'s own type, its cursors egui's (part 03 §5, 11) | `ui/src/chrome.rs` | 150 moved |
| Layers, the lamp, the shadows' switch (a flag of `Flown`), the maps' middle (A4, §6; the middle with A2) | `draw/src/layers.rs`, `world/src/moment/`, `desk/src/flown.rs` | 250 |

Some 1,200 lines, half moved (A1 620, A2 110, A3 230, A4 260). Without the first two AE would copy 150 of `window.rs` and `screened.rs`, apart as the game moves.

## 3. A planet opened like a cell (W2; A3)

- Till A3, the world AE runs is the one it was started on (`--world`, or where it was), or one reached through the gate, as in the game.
- **In place, as the gate's trip opens one**: the world asked of `Made` (`Made::ahead`; room for as many besides one's own as the ship's choice holds, `OTHERS`: four
  on `rust-conversion` since `52be13d6`, two at `66fba77c`; "busy" said beyond), its sky and land made on a job, its scene and programs aside (`Making`), then taken
  (`over_to`): the old world is drawn till the new one is ready, and no frame waits. The eye at the start place (12 m south of the gate, 60 m up, 5° down) or at a
  latitude and longitude, flying; the jumper parked again by the new gate.
- **The Worlds window** lists what can be opened: the 183 canon worlds (`rules::canon::CANON`: name, seed, address); the gate's address book (`booked::book_of`); the
  bodies of the system one is in that have ground (`rules::bodies::system_bodies`, `world::worlds::Facts`); a seed typed, "seed,body" as `--world` takes it, and a
  place as `--at`; where the game was last (`rust/resume.txt`). Later ~: a body of the view's sky clicked; the game's star map as a window (the index's Q4).
- **The night sky** (seen in the code, not in the game): `over_to` carries the old world's stars over (`switching.rs:130, 151-153`) and `Made` asks a seed's stars once
  (`made.rs:26, 74-81`), so a world of another system keeps the first one's sky; the gate's trips too, as read. A new seed asks its stars in `Made::enter` (some
  0.5 s on the pool). For BUGS.md.
- **What a world takes**: 33 MB and 0.35 MB a square on the processor; on the card the frame's pictures, the near ground's rings 250 MB, the sun's maps 64 + 16 MB;
  two scenes while one is opened. Its first frames have no land light until the sky's table is read back (`light.rs:100`): the old picture is shown meanwhile ~.
- **A planet edited** (W2, "for future features"): a later phase, its own plan (part 04, AP).

## 4. Flying first, the character on a switch (W13)

- AE opens flying, even when it resumes: `Flown::new` leaves `walks` off, and AE never calls the game's `resume::asked`. The game's free camera: W A S D, Space up, Ctrl
  down, Shift five times as fast; half the eye's height a second; the wheel 1.2 times a notch; never under the ground.
- **F6**, the game's key, puts the character down where the eye is (`Flown::walk`) and back to flying: on foot the game's keys and cameras, the jumper by F beside
  it (Y held to leave), `respawn` by the gate. His model is read once as a world is made (0.6 s).
- **Orbit** round a spot, for a tab's "Look at it" (part 01 §4); Esc back to flying. Every key told behind the "?" of the view's bottom right corner (§8).

## 5. The view: the game's own passes into a picture

1. **A frame** of AE, while it is seen: egui's layout first (it gives the view's rectangle and whether the pointer is on it); then the world's frame door with no
   screen, its beat's part with it (a lost card met, shaders taken in, what is heard): every pass but `show` runs (`needed(FRAME, [View])`), `keep` too, so the edges
   smoothed over several frames stay so (while the tunnel covers, none: the tunnel and its white are in the View); then the painter, the View shown in the view's
   tab; a submit a window; `sent`; each window presented.
2. **The picture**: `Scene::picture()`, Rgba8Unorm, its colours ready to show, its first row the lowest: lent as `TextureId::User(1)`, drawn upside down, Nearest, on
   whole pixels; each window cleared to the ground's colour first (the painter loads what is there); lent again after each resize and lost card; till its first
   picture, the view says what it waits for.
3. **The game's overlays on it**, as the game lays them over its frame: a `ui::Here` filled by the overlays' door (§2), drawn over the View tab by `ui`'s parts: the
   address book (`ui::book::shown`: open by itself while the camera is over the dial, `desk/src/dhd_hand.rs:96-100`; the keys its own while its search is typed; Esc
   clears that, then shuts it; its pick lights the DHD, `Screened::booked`); the aim and the compass on foot (`book::reticle`, `ground::compass`); the seated hints
   with AE's own (§8); where one is and the toast (`whereabouts::here_of`, `menu::where_one_is`, `toast::drawn`). Not the game's menus (pause, options, the star map,
   F3's panel): AE's windows stand for them, the star map later as one (the index's Q4).
4. **Its size**: some 108 bytes a pixel, about 100 MB at 1280 by 720 and 225 MB at 1920 by 1080. Snapped to 8 pixels; the scene resized once the size has held still
   0.3 s ~, the last picture stretched meanwhile; the first world made at a size given, then resized. The view's width, not the window's, to `held.wide` and `grounds.beat`.
5. **Input, only over the view**: flying, the right button held looks round (the mouse caught while it is held, its moves to `held.mouse`); on foot, a click
   catches the mouse and Esc frees it ~ (Esc goes to the address book first, then ends Orbit); the keys go to the game's `Fly` unless a text field wants them; the
   wheel sets the speed; leaving the view lets every key go (`let_go`); the DHD's pointer measured over the view's rectangle. **The controllers** (gilrs reads them
   whatever window has the focus, `pads.rs`): read only while a window of AE has it, given to play as the game's window gives them (`held.pads`, `window.rs:281-287`),
   none while a text field has the keys; bound in the game's Controls page (AE reads the game's `settings.json`, never writes it ~).
6. **The world not run while no window of AE has the focus**, or the view is hidden ~ (a switch keeps it live): the world's clock waits (`since` is held to 0.25 s),
   what is heard is silent (9), egui runs only when a repaint is asked (`ControlFlow::Wait`; then every window, §7), so an AE left behind asks nothing of the card.
   Seen, it keeps to the frame limit of the game's settings.
7. **A lost card** (law 7): a new `Card`, a surface a window, `Flown::again`, the painter, a new egui context (its viewports not embedded, §7), each tab made again
   from what it keeps, the View lent again.
8. **One live view a world.** A second eye on the same world needs a second `Scene`, its trees put in again and its own land: its cost measured first (the world drawn
   beside costs 0.9 ms of the card against 2.5: `66fba77c`), later ~.
9. **What is heard**: as in the game (`heard::Heard`, stepped by the door: where the ear is and looks, the air, the land round it, the gate's machine, the jumper,
   one's steps, each through its medium). Silent while the world is not run (6: `Heard::set` with the whole at 0 ~, so no loop hangs on) and by a switch of the
   View's; none at all with `--quiet`, the game's own option (`told.rs`).

## 6. Its light true to the game (A1), layers and a lamp (A4) (W6)

**True to the game**: the world's own `Over::at` and `Light::give`, its sky, air and the eye's opening, the planets in its sky (`Skyward`); nothing baked. The hour and
the day of its year are set in the Light and layers window, the clock held or running at the game's paces.

**Layers**: a mask by family over the frame's programs, tested where each draws (`Scene::drawn`), all on at first. The passes are still begun and ended, so their
pictures are cleared or kept as the list says; a whole pass is left out only where no later pass reads it (`list.rs` `life`). No memory asked, no program made again.

| Layer | Programs | Layer | Programs |
|---|---|---|---|
| Land | pack, coarse, mark, colour | Grass near | blades, and the tufts' work |
| Gate | gate, gateLines | Grass far | cards, and the meadow's work |
| DHD | dhd | Trees near | trees_early with trees (alone, the first draws black cut-outs) |
| Person | person | Trees far | afar, dots |
| Jumper | ship, shipGlass, shipGlow, its own sun picture | World beside | others |
| Rocks and stones | things | Sky | sky |
| Plants | plant | Wormhole | sheetdeep with sheet, lay |
| Far things | specks | Sun in the eye | rays, shafts |

By the frame's numbers, no program left out: **northern lights** (`u_auroraOn` 0, in the frame's block and the sky's: read by the sky and by `over`, the lights seen
from above), **weather** (`When.forced` clear), **shadows of what stands** (a flag of `Flown`, read where each beat sets `Suns.on`: `on = !bare && shadows`,
`flown.rs:275`, which would at once undo a switch made in `world/src/moment/`; and `u_shaded` 0), **the hills' shadow** (`u_landShaded` 0). Today `Suns::give` only
ever writes `u_shaded` 1 and returns when off, so turned off mid-run the shadows would freeze: the switch writes 0 (latent in the game, whose `--bare` is set at start
alone). Not yet hidden: the air's light and haze, the woods painted from afar, the grass painted under the cards (a number each in a block). No clouds: none are drawn
(the owner, 2026-12-11). `air` (the far air later passes read), `sort`, `sunseen`, `smooth`, `keep` and `show` belong to no layer, as `sight.rs` names them among
what is not on the land. A hidden layer still casts its shadow while shadows are on ~.

**The lamp**, a development light: `world::moment::Lamp { way, colour, strength, sky, from_eye, shadows }` in `Light`, laid over the land's light in `Light::give` before
it is told to the frame. Only the frame's numbers move: no shader's text, no program made again, no world's number in a shader (CLAUDE.md); switched at once.
- Strength 1 is the world's sun by day ~; its height 5° to 90° (the shaders take light from above the horizon); its colour; the sky's light the world's or the lamp's.
- Its shadows: its way drives the hills' shadow, the sun's maps and their `see` (the casts of the gate, DHD, person and jumper), held while it is still; or none.
- From the eye, it turns with the camera, as today's web tool's light did: best without shadows, else the maps are drawn again at each turn.
- What stays the world's: the sky, its sun's disc, glare and rays, the air's light, the eye's opening, what the land reads of the sky's picture (`skyLight_`) ~. Its
  exposure against the eye's opening is to be tried ~.

**The sun's maps** follow the eye: the near one 90 m and a tenth round it while flying (30 m, 9 m ahead, on foot), the far one at least 170 m. In Orbit their middle
is the spot and the near one as wide as what is shown (`Suns` given a middle, with A2) ~.

## 7. Windows that snap, are arranged and taken out (W9; A3)

- **At first (A1, A2) a fixed layout**: the View, and a column at its right holding the tab chosen over the Helpbook; a tab that wants room (the frame tiles) in the
  View's place till it is shut (part 03 §1). Nothing waits for the docking library (the index's Q1).
- **Docked** (A3): each window of AE holds its tabs side by side, in rows or a grid, or together under tabs; a tab dragged shows where it will land, a cyan target in
  the gate room's look, and snaps there; the edges between are dragged. The arrangement kept in AE's state file, in our own words.
- **Taken out** (its drags built 2026-12-27): by a tab's menu, or dragged past the window's edge (the window keeps the mouse while its button is held, so where it was let go is known), a tab
  opens in a window of its own there, kept above AE's and shut with it (`with_owner_window`); Windows snaps it to the screen's edges and Win+arrows as its own ~
  (to try with our frame). Shut, its tabs go back. A window out dropped from
  its handle onto the editor's lands where that shows, hit-tested by AE; one window out holds one tab, so two are never put together: later ~, if asked.
- **One egui context for all of AE's windows** ~: each window one of egui's viewports, declared each pass with an empty callback, its pass run by AE itself, one after
  another on one thread (egui 0.38.1 never calls a deferred viewport's callback itself: `context.rs`, read, not tried). **Not embedded**: `ctx.set_embed_viewports(false)`
  at start and on each new context after a lost card; by default (`context.rs:825`) `show_viewport_deferred` draws the callback in an egui Window of the caller and
  declares no window (4652-4655). No lock, no global. So a tab moved keeps its state and its pictures, and what is pointed at in one window is told in the Helpbook in
  another. One painter, a submit a window (its lists go by `write_buffer`). If it fails: a context and a painter a window, a tab moved made again from what it keeps.
- **Every window drawn at any repaint asked**: a thread's `request_repaint` asks for the viewport whose pass is running, or the main one when none is
  (`context.rs:2147-2149`), so a tool's tab taken out would not redraw as its threads ask.
- **One scale for all**: the unit from the main window's screen ~, not each window's size (`look::pixels_per_point` takes a window's own: a small one's unit falls
  to its floor, 6 px). A tab narrower than its least size becomes one column that scrolls, as UI_STYLE's narrow window.
- **Their frame**: Windows' own in A1 and A2 (the owner, 2026-12-22: "Windows' frame until A3"); from A3 ours from edge to edge, the frame tiles' code (`chrome.rs`, moved into `ui`; the owner, of that window,
  2026-12-22: "the same style as" the launcher, "without default windows window", `b36d4adc`). Its cut corners are see-through on frames' own card
  (`Dx12SwapchainKind::DxgiFromVisual`, premultiplied alpha); desk's card has neither (`card.rs:28-35`), and needs none: since 2026-12-23 AE's corners are cut off the
  window itself, by Windows' own regions (`desk/src/shaped.rs`, given once a size; the owner: "AE window's cornerss are black").
- **The library**: the routes are weighed in the index's Q1 (egui_tiles 0.19.0 proposed, its tab, drop preview and edges drawn by us through `Behavior`: `tab_ui`,
  `paint_drag_preview`, `resize_stroke`). None makes windows of the system: egui_dock's issue 202 open since 2023, its PR 203 shut on 2026-11-20; egui_tiles' issue 30
  since 2023, its PR 31 shut on 2026-10-16. egui-wgpu and eframe want wgpu 30 (the game has 31): neither fits.

## 8. Its look, the Helpbook, the "?", the hints

- **The gate room's computer** (UI_STYLE) by `ui::look`: its colours, Michroma and Chakra Petch, its frame, headings after a lime square, buttons, tabs; no stock egui
  Slider, Checkbox, ComboBox or CollapsingHeader. A status strip of tiles along the main window's bottom: the world, the hour, the eye's height, the card's time a frame,
  memory on the card; real figures, "–" when one is not known, those that change of one width (the fonts have no tabular figures: each digit set in a cell 0.636 em
  wide, Chakra Petch 500's widest digit, 0.644 at 600); its tiles and rows with a state as the example page (`docs/ui-style/terminal.html`).
- **Where one is** (the world, its hour, the height, how one moves) in the status strip along the bottom (the owner, 2026-12-22, after A1: "Keep the bottom
  strip"); the toast ("Opening World 3000…", then gone) at the strip's right ~. No red alert planned: it is for what needs the owner.
- **Whose copy it is, and why** (the owner, 2026-12-24: "Have the AE window tell which session is running it and why"): in the heading of a copy a session opened, by its three
  buttons, in the words of the game's own window; cut where there is no room, whole as it is pointed at; a tab's window out too. The owner's own says nothing. Built that day.
- **Opened and shut as a screen is switched on** (UI_STYLE, "What moves"): a window or a tab opened draws a line across, opens up and down (0.3 s), then its words; shut
  the other way (0.17 s); at once where less motion is asked (the game's own setting).
- **The Helpbook** (W5), a window like the others, docked or taken out: "Pointed at", what the pointer is on in any window (the game's told box, `look::tell`); a page a
  tab (what it is for in two lines, its parts, its keys: `ui::help::Page`, part 03 §1); for a family, its numbers' table, live (name, what it does, range, step, unit,
  the code's, the saved, in hand); the view's page (the layers, the lamp, the maps' reach from `world::moment::suns`' constants, made public). Short entries, never a
  block of text.
- **The "?"** (`look::help`) where a row or a part needs more than its name: its text while hovered, as its Helpbook entry, its figures from the code (part 03 §2).
- **Key hints** behind a "?" in the view's bottom right corner, shown while it is pointed at (the owner, 2026-12-24: "In the AE, hide the control tips under a ? display on
  hover"; always shown until then), flat (UI_STYLE): flying, looking, F6, F, and the game's own with them (seated, the address book's Esc); each tab its
  own in its bottom right, from its Helpbook page's keys; `look::hint` takes its verb ("Press", "Hold", "Turn").

## 9. The laws

1: no global that changes; a tab is given what it needs. 3: AE always lays out egui, so its frames ask for memory (the screens' exception, said on its page); the
world's frame door stays what `a_beat_of_a_whole_world_asks_for_no_memory` holds (`desk/tests/memory.rs:78`), run through the door. 7: §5.7. 8: `Cache` and `Pool`;
a tool's threads waiting on a process are its own, said on its page. 9: tabs an `enum` and a `match`; egui_tiles' few calls through a table, said. 10: none in AE.
11: a page a file; 800 lines a file, 100 a function. **What is not seen is not drawn**: the view is the game's, culled by its sight; AE's trees go through the forest's
own loop and the person stood by through his own line, where the sight is asked; the culling test's forest row is rewritten with that door (part 01 §9).

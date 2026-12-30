# The Ascended Editor: a program of its own that runs the Rust game, to see and set all it makes

**Asked**, the owner, 2026-12-21, as another session relayed it: "have it port to rust the tree viewer as well, we need to start making some kind of 'Creation Kit'
like interface for me to edit and visualize everything in one place". Its name is the owner's: the **Ascended Editor** (AE); Bethesda's Creation Kit is named only as
an outside example. Into it, as each comes: the frame tiles tool (another session's), the trees, then each family of the plant maker ([PLANT_MAKER_PLAN](PLANT_MAKER_PLAN.md)).
The owner's answers to the first draft (a screen of the game's own program, now gone: what held of it is in these parts) changed it whole.

| Part | What it holds | Lines |
|---|---|---|
| This page | What the owner chose, where we stand, the design and the phases in short, what is still open, what comes with it | |
| [01](ascended-editor-plan/01-the-tree-viewer.md) | **The Nature Viewer** (the Tree viewer till 2026-12-22): the web's Tree maker as a list only, control by control; what Rust has and `forms` lacks; its own view of the world (W15), a patch of its woods, its trees stood in a glade by the forest, the person by them, the view turned round them, their shadows and year; growing on the pool; before and now; day one, later, never; its tests; its grass's page (§10) | 152 |
| [02](ascended-editor-plan/02-the-program.md) | **The program**: a crate of its own running the game through `desk`; the doors to add, each with its phase; a planet opened like a cell; flying first, F6 on foot; the view by the game's passes, the game's overlays on it (the address book, the aim, the compass, the seated hints), the controllers; what is heard; its light, the layers, the lamp; a fixed layout, then windows docked, snapped and taken out; its look, the Helpbook, the "?", the hints; the laws | 199 |
| [03](ascended-editor-plan/03-tabs.md) | **Tabs**: how a tab is made and added, the help's types; the rules each keeps; the families, each with its slice; Saved, a thing at a time; later kinds; the tools: the frame tiles' place and their contract, what else may come | 201 |
| [04](ascended-editor-plan/04-the-phases.md) | **The phases**: how each is checked and AE is run; A1 the program and its view, A2 the Nature Viewer right after it, A3 worlds and windows, A4 layers and the lamp, A5 to A12 the families, AT the frame tiles, AP a planet edited; each with what done means, its tests, how it is checked, its risks and cost; the work in the same files | 188 |
| [05](ascended-editor-plan/05-the-planet-viewer.md) | **The Planet Viewer** (the owner, 2026-12-22): a planet step by step as the Rust map makes it, flat or a globe, what is under the pointer; its phases AV1 to AV3 | 56 |
| [06](ascended-editor-plan/06-the-model-viewer.md) | **The Model Viewer** (the owner, 2026-12-22): the game's gate, DHD, jumper, man, rocks and small plants one at a time, turned round by hand, their states; what the web's page had and what waits | 34 |
| [07](ascended-editor-plan/07-driven-while-open.md) | **Driven while open** (the owner, 2026-12-23): the editor and the game given orders in one open copy, by files (AD1); a page for Claude's browser (AD2) dropped | 50 |
| [08](ascended-editor-plan/08-driving-by-goals.md) | **Driven by goals, not keys** (the owner, 2026-12-23): where the time goes when a session drives a copy, how others do it, one order for one thing a player does (walk to it, use it, sit, dial, fly), answers that say what F would do; its phases DG1 to DG3 done (the jumper boarded, powered and lifted off by one command in 16 s, where it took 190; a world dialled and gone through by one, 34 s for 89), DG4 (fly) waiting for the owner's OK | 124 |
| [09](ascended-editor-plan/09-the-texture-viewer.md) | **The Texture Viewer** (the owner, 2026-12-23): each kind of ground under a good light, today's beside propositions, before any goes in the game; its phase AT1, all there but the owner's look | 35 |
| [10](ascended-editor-plan/10-the-audio-tuner.md) | **The audio tuner** (asked by the owner on 2026-12-23 with the research on the game's sound; agreed that day; AS1 and AS2 all there but the owner's ear): any cover, hour and weather heard, a layer alone, where each sound comes from drawn on a map, its loudness and spectrum measured, Saved a thing at a time; the game's sound alone, no comparison (the owner, 2026-12-25); its phases AS1 and AS2 | 63 |
| [11](ascended-editor-plan/11-the-wormhole-viewer.md) | **The Wormhole Viewer** (the owner, 2026-12-25): going in, the tunnel and coming out on one bar to drag, the eye anywhere at the water, its numbers live; its phases AW1 to AW3 done | 50 |
| [12](ascended-editor-plan/12-the-spaceship-editor.md) | **The Spaceship editor** (the owner, 2026-12-27 and 28): each ship's flight, its shape, its seats, how it is seen from outside, its sound by a few simple controls; its phases SE1 to SE3, agreed 2026-12-29, SE1 and SE2 built | 73 |
| [13](ascended-editor-plan/13-driving-better.md) | **Driving by orders, its shortcomings mended** (the owner, 2026-12-29): what goes wrong today, counted, and seven steps, DG5 to DG11: one wrong order loses only its own picture, one line a picture, one command to build and compare, places found by what they are, checks in words, flying by one order, shorter waits; all seven agreed by the owner that day; All seven built, 2026-12-30 | 136 |

## What the owner chose (2026-12-21)

The first draft's questions, answered in the session's chat, word for word; under each, how this plan reads it, where it needed reading.

- **W1** (its name): "Ascended Editor"
  - AE in the docs; `ascended` in the code (`rust/ascended/`, `ascended.exe`).
- **W2** (where it lives): "Program of its own but it needs to run the game inside, really kind of like the CK able to load cells to edit it ect, I want to be able
  to open a planet from the viewer, and edit it for example (for future features etc)"
  - A crate and program of its own that runs the game's own world, passes, controls and sound (`desk` used as a library); a planet opened in place, as the Creation
    Kit opens a cell. "The viewer": AE's view and its list of worlds (Q4). A planet edited: a later phase with a plan of its own (AP).
- **W3** (what may be saved): "Save as new default should be renamed as "Saved" and be specific to the thing it's saving only"
  - Never a whole editor or family: each thing (a grass kind, a cactus form, a stone kind) saved alone, one file a thing, read by the game over its code's numbers;
    the control named "Saved" (Q2). The trees: nothing (W12).
- **W4** (the web game): "Web game is to be diregarded completely for this, it's only for the Rust game"
  - Nothing in AE is held to, compared with or written for the web game; its Tree maker is only a list of what to offer; `web/src/defaults/` neither read nor written.
- **W5** (help): "Help should be in a dedicated window aka Helpbook about the tool, or display while hovering a ? when relevant"
  - The Helpbook, a window of AE like the others; and a "?" whose text shows while it is hovered, where a row or a part needs more than its name: the Helpbook's text.
- **W6** (the view's light): "View's light should be true to the game, and also give the possibility to toggle layers, or have an artificial light that bypasses the
  real one for dev purposes"
  - The world lit as the game lights it; layers (sets of the frame's programs) turned off and on; a lamp in place of the sun's light on the land and what stands,
    the sky left the world's.
- **W7** (admins only): "The tool should be made as a standalone app anyway, not put online, so only me can have it for noww, disregard access levels etc"
  - No accounts, access levels or feature gates; never served, shipped nor installed. Whether its code goes in the game's repository or is kept apart: Q5.
- **W8** (a real world's trees): "as said everything should be based on the Rust version from now on"
  - A world's trees as the Rust game grows them, by role; never the web's lands by cover.
- **W9** (docking): "I don't understand you, but if you mean "Having windows you can snap and organize or externalize from the app" then yes"
  - Tabs that snap side by side or together, arranged and resized, and taken out into windows of their own (A3): a library for the docking (Q1); the windows taken
    out are AE's own work, as no library makes them. Till then a fixed layout, so nothing waits for Q1.
- **W10** (the hub): "No place on the hub for the dev tool"
- **W11** (today's Tree maker): "Tree maker can be rebuild in rust for the new rust version, right now (we're expanding it already in a parellel session)"
  - The Nature Viewer is A2, right after A1 (AE's window, its view, tabs in a fixed layout, the Helpbook, the "?"), waiting for neither Q1 nor the Worlds tab (A3); in
    files apart from the session expanding the trees, which has AE in its own build once A1 and A2 are merged into `rust-conversion` (part 04, A2).
- **W12** (the trees' rules saved): "only rust ones, bu tthe tree viewer should only be a viewer, can't edit the trees per say, just visualize the change makes to them
  (without saving anything)"
  - The trees' page saves nothing (the whole Nature Viewer till W16): changes shown, nothing kept where the game reads. Which of the Rust trees' rules may be saved later, and by what, the owner
    names: never the viewer. Whether the viewer may try a tree's numbers: Q3.
- **W13** (asked: "where one is" over the editor): "starts in freecam, character mode optional in it to debug stuff"
  - Answered for the camera: AE opens flying, the game's free camera, even when it resumes; F6 puts the character down to try walking, the jumper, the gate. Where
    one is, asked again after A1 (the owner, 2026-12-22): "Keep the bottom strip": the world, the hour, the height, how one moves, in the status strip.
- **W14** (CLAUDE.md): "Yes, we'll need to review our Claude.MD for the rust game specifically"
  - A task of its own; what this plan changes there is under "What comes with it".
- **W15** (2026-12-22, A2's trees first stood in the world's view): "The tree viewer should be in its own render winder, showing a patch of forest with options to
  view trees, like the current webgl does"
  - The Nature Viewer has a view of its own (part 01 §4): a second copy of the world AE runs, its eye turned round a patch of the world's own woods near its gate (the
    Rust game stands its woods on the world's map, so the patch is the game's own); the web's five ways to show trees; tabs over the view choose the world's or its.
- **W16** (2026-12-22, once the Grass, Column cacti and Low cacti tabs stood beside the Nature Viewer's pages): "What's the difference between the pages and the tab
  for vegetation? Aren't they redundant?", then, to one place for both: "Yes, one place"
  - One tab, the Nature Viewer, a page for each family: what the world has, then the numbers of the form chosen and their Saved. The trees stay only looked at (W12); the
    grass keeps the one set of bars that can be saved. A new family is a page, never a tab.

Relayed the same day: the frame tiles tool is to be part of AE, its place left in it, each session in its own files; the plant families come into AE each in the
slice that builds it in the game, the trees first.

## Where it stands (2026-12-23)

Built: the program, its view and its tabs (A1 to A4), the families' pages (A5 to A12), the frame tiles, the Planet Viewer, the Model Viewer, the Texture Viewer, the Audio Tuner (AS1, AS2), driven while open and by goals (DG1 to DG3). Left:

- a world opened from the address book (A3);
- the owner seeing a thing Saved in its world (A5 to A12);
- the gate's iris, the woman and the keyboard, when the game has them (AM1);
- the owner's look at the eleven kinds in the Texture Viewer (AT1), with nine propositions beside earth, sand and rock (T2, `rust-game`, 2026-12-24); snow's and the others' (T3) nobody has yet;
- the owner's ear on the game's sound in [the Audio Tuner](ascended-editor-plan/10-the-audio-tuner.md) (AS1, AS2): the wind's eleven voices, water, what hides a sound, the night's callers;
- DG4 (fly), the owner's to say (where the jumper's ramp hangs too high on steep ground, the game is to mend it, ticket 99); a planet edited (AP), when the owner asks.

## Where we stood before (2026-12-21)

- **No editor in Rust, but its pieces**: `desk`'s modules are all public, and its own tests make a world, fly it, walk it, seat one in the jumper and draw it with no
  screen into `Scene::picture()`; egui in the gate room's look (`ui::look`), drawn by `draw::screens`; the pool, the caches; the makers (`forms`).
- **The frame tiles** (`claude/frame-tiles-473bb7`, at `5fec8252`, not merged): a crate and program of its own, one door for any egui window, made for AE's Tools;
  its resources' folder already kept in a settings file of its own, where it is to keep all its settings (part 03 §5).
- **Lacking** (part 02 §2): the world's frame, beat and draw, as a door of its own (mixed with the game's screens in `window.rs`); the game's overlays for a view not
  the window's; the tunnel's white without a screen; a world opened in place from outside; trees and the person stood from outside; a card with more than one window;
  a picture lent to the painter; layers; a lamp; egui's whole input; one scale for several windows. Some 1,200 lines, half moved.
- **Found on the way** by reading, for BUGS.md (not this plan's file): a world opened in place keeps the first one's night sky (`desk/src/switching.rs:130, 151-153`; the
  gate's trips too); turned off mid-run, the shadows would freeze (`Suns::give` never writes `u_shaded` 0: latent while `--bare` is set at start alone); the star
  map's pointing hand never shows (egui's cursor is never read: `ui/src/lib.rs`, `run_ui`).

## The design in short

**A program of its own that runs the game**: `rust/ascended/`, a crate the game never knows, using `desk` as a library, so its world, passes, light, sound and controls
are the game's own. It opens flying (the game's free camera); F6 puts the character down. **The view** is the game's scene drawn with no screen into its picture,
lent to the painter and shown in a tab, lit and heard as in the game, the game's overlays on it (the address book, the aim, the compass, the seated hints); its
layers (sets of the frame's programs) go off and on; a lamp takes the sun's place by the frame's numbers alone, never in a shader's text. A planet is opened in place
from a list of worlds, as the gate's trip opens one: no frame waits. **Windows**: a fixed layout first (the View and a column), then tabs docked, snapped and taken
out into windows of their own; one egui context and one painter for all, in the gate room's look. **Tabs** are one `enum`, a line a tab: the Editor's (View, Worlds,
Light and layers, Helpbook), the families' (the Nature Viewer, then each plant family with its slice), the Tools' (the frame tiles first). **Help**: the Helpbook, a
window like the others, and a "?" shown while hovered. **Saved** writes one thing alone (`rust/saved/<family>/<thing>.json`); the Nature Viewer saves nothing.

## The phases in short

| | What | Done when |
|---|---|---|
| A1 | The program: the doors its view needs; AE's window and its view, the game's picture with its overlays, heard as the game, flying first, F6 on foot, the controllers; tabs in a fixed layout, the Helpbook and the "?" | AE's view is the game's picture; on foot the DHD is dialled and the gate crossed in it |
| A2 | The Tree viewer (part 01; the Nature Viewer since 2026-12-22, its grass's page built the same day), right after A1 (W11: "right now") | a world's trees in AE are the game's, and nothing it does is saved |
| A3 | Worlds opened in place; tabs docked by the library chosen (Q1); our frame; windows taken out | any world opens in place; tabs snap, are kept, taken out and put back |
| A4 | Layers and the lamp | each layer goes and comes; the lamp lights from any way (**done** 2026-12-22) |
| A5 to A12 | Grass, cacti, bamboo, mushrooms, stones; bushes, small plants, vines and lianas: each with the plant maker's slice that builds it; Saved with grass | each in AE as the game makes it; a thing Saved is the game's |
| AT | The frame tiles in Tools, by their session (part 03 §5), any time after A1: **done** 2026-12-22, with A3 | opened, used and shut in AE as alone |
| AV1 to AV3 | The Planet Viewer (part 05): its view and its steps from the world's own map (AV1, done 2026-12-22); its rivers, marks and finer levels (AV2, done 2026-12-22); its numbers by hand and its stages' own states (AV3, done 2026-12-22) | each step shows the world as the game made it |
| AD1 | **Done** 2026-12-23. Driven while open (part 07): the editor and the game given orders and asked what they show, by files (AD2, by a page: dropped) | a session walks, dials, flies and turns through the pages in one open copy |
| DG1 to DG4 | Driven by goals (part 08): DG1 to DG3 **done** 2026-12-23; DG4, flying by one order, the owner's to say | a jumper boarded, a world dialled and gone through, each by one command |
| AT1 | The Texture Viewer (part 09), **done** 2026-12-24: the grounds chosen from its pictures are in the game | the owner has looked at the eleven kinds |
| AS1 | The Audio Tuner (part 10): the game's sound anywhere, a layer alone, its map; **built** 2026-12-23, the owner's ear still to come | the owner has heard today's sound of every cover at four hours, and each layer alone |
| AS2 | The Audio Tuner: the walk, its measures, Saved, a minute to a file; **built** 2026-12-24, less the comparison, taken out on the 25th as the owner asked; the owner's ear still to come | a figure moved is heard at once |
| AS3 | The Audio Tuner's map beside the world, live, or in a window of its own (part 10); **done** 2026-12-25, asked by the owner that day | one flies, and sees on the map what one hears |
| AW1 to AW3 | The Wormhole Viewer (part 11): the tunnel on a bar, then in and out, then day and night on one sheet; asked 2026-12-25, all three **done** that day | the owner judges the wormhole with no trip in the game |
| SE1 to SE3 | The Spaceship editor (part 12): seen, and its sound; its flight and its outside view, tried and saved; compared; asked 2026-12-27, agreed 2026-12-29 ("Build it"), SE1 and SE2 built | the owner changes a ship's sound and how it flies, and the game has it |
| AP | A planet edited (W2, later): a plan of its own | |

Each shown to the owner and agreed before the next, then merged into `rust-conversion`; each checked in AE itself by the dev runner
(`.\tools\dev.ps1 -Program ascended --who="<the session's title>"`).

## For the owner to choose

| | Question | Proposed, or the answer |
|---|---|---|
| Q1 | The docking library (W9), needed from A3 | **Answered** (the owner, 2026-12-22): egui_tiles 0.19.0, a crate inside `rust/` so allowed; without its default features; its `&mut dyn Behavior` the one exception to law 9, said on AE's page |
| Q2 | W3's "Saved": a button's name or a state; where it writes | **Both**: one control a thing, named "Saved": lit amber with its square while what is in hand differs from what is saved, clicked to save it, then steady green; the toast "Saved: meadow grass". Its file `rust/saved/<family>/<thing>.json`, in git. Or a button "Save" whose thing then shows "Saved" |
| Q3 | W12: may the Tree viewer try a tree's numbers? | **Answered** (the owner, 2026-12-22): yes, live, never saved (B): a tree's numbers, a world's and a place's moved to see what they do, forgotten at "Back to its own" |
| Q4 | W2's "open a planet from the viewer": which viewer? | **AE's own**: its Worlds window (the canon worlds, the address book, the system's bodies, a seed typed) from A3, then a body of its view's sky clicked, then the game's star map as a window of AE ~. The web's star system and planet viewers are left aside (W4) |
| Q5 | W7: where AE's code is kept | **Answered** (the owner, 2026-12-22): in this public repository, `rust/ascended/` |

## What comes with it

- **Done** (2026-12-22): AE's row in KNOWLEDGE (now an index and parts: [knowledge/03](knowledge/03-our-game.md)); the three bugs above in
  [BUGS](BUGS.md), found by reading. **Not yet**: the plant maker's O12 (its plan is not committed yet, so its links here wait for it), "its ranges Saved by
  family" to become "each thing Saved by itself" (W3): the plant maker's file.
- **In `rust/docs`, with A1**: AE's pages (`the-ascended-editor.md`, then `the-tree-viewer.md`, `ae-families.md`), MAP's crate row and its lines under "I want to change"
  and "To run" (MAP is at its 120 lines), WORDS.md's tab, layer and lamp, and which "tile" is meant (frame tiles, egui_tiles' tiles).
- **For the review of CLAUDE.md for the Rust game (W14)**: AE counts as a copy for "one game at a time"; "the numbers the owner saved win" and "In the same change"
  name `web/src/defaults/` alone (a line for `rust/saved/`); a row "a tab of AE: its Helpbook page", as a web tool has its hub line; "Tools are for admins" is the
  web's (W7); the Rust game is tried by the dev runner, not the web's packaged copy.

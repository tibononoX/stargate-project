# The Spaceship editor

## Job

A tool of the Ascended Editor (the owner, 2026-12-27: "Have @[Tool - Ascended Editor] make us a Spaceship editor in the AE"; its plan [12](../../../docs/ascended-editor-plan/12-the-spaceship-editor.md)): one ship of the game at a time, turned round by hand, a page at a time: its specs, how it sounds, how it flies, its seats and its pilot's eye, how it is seen from outside. What a page tells of is drawn over the ship.
**Not its job**: what a ship is ([another ship](../recipes/a-ship.md): its `Spec`, in `sim`) or how it flies ([play](play.md)); drawing it ([the jumper](the-jumper.md)); its view, which is [the Model Viewer](the-model-viewer.md)'s.

## Owns

- `ascended/src/ships/mod.rs`
- `ascended/src/ships/sheet.rs`
- `ascended/src/ships/flown.rs`
- `ascended/src/ships/over.rs`
- `ascended/src/ships/heard.rs`
- `ascended/src/ships/bars.rs`
- `ascended/src/ships/tried.rs`
- `ascended/src/tools/ships.rs`
- `ascended/src/tools/ships/numbers.rs`
- `ascended/src/tools/ships/sound.rs`
- `ascended/tests/ships.rs`

**Door**: in the editor, Windows › Tools › Spaceship editor, and "Spaceship" over the View. In the crate: `ascended::tools::ships` (`Ships`, `Ships::look`), `ascended::ships` (`Page`, `title`, `eye_of`, `from_its_eye`), `ascended::ships::sheet` (`sheet`, `speeds_up`, `Row`, `Told`, `plain`), `ascended::ships::flown` (`goes`, `Goes`, `Flying`), `ascended::ships::over` (`Drawn`), `ascended::ships::heard` (`Heard`: `unplayed`, `begins`, `set`, `set_all`, `save`, `frame`, `beat`, `hearing`; `Plays`, `PARTS`, `does`, `told`, `voiced`), `ascended::ships::bars` (`Bar`, `FLIGHT`, `OUTSIDE`, `NONE`), `ascended::ships::tried` (`Tried`: `begins`, `of`, `saved_of`, `set`, `set_all`, `save`, `boards`, `frame`), `ascended::saved::{write_ship, write_numbers}`, `Views::ship_heard`, `ship_page` and `ship_tried`, `Views::want_ship`, `Views::over_ship`, `Orbit::seen` (a place near by as the eye last put sees it), `families::rows::{pair, heads}` (two figures of a thing side by side), `families::rows::{moved, Moves}` (a number's row whose figure, clicked, puts it back).

Door sum: `907b0b1b`

## In and out

In: every ship's `Spec` (`sim::craft::ALL`), its size as its model is made (`models::facts::Counted`). A ship's sound: its figures and their ends (`sound::craft::voice`), one heard alone (`sound::craft::tried`), both [the jumper heard](the-jumper-heard.md)'s; those saved, `sound::own`. Its figures: `sim::craft::numbers` (`FIGURES`, `Numbers::wrong`), those saved by `desk::saved::ships_on_disk`. Out: what is drawn over the ship; `rust/saved/ship-voices/<ship>.json` and `rust/saved/ships/<ship>.json`, on "Save it for the game" alone; the numbers the ships of the World's view go by (`Flown::go_by`), one put in one's seat there (`desk::driven::sat_at_once`); what the editor keeps of it (which ship, which page).

## How it is built

**Its sheet** (`sheet.rs`; the owner, 2026-12-29: "listing stuff like I sent on the screen (Tel'Tak specs), a summup of its speeds, rotation rate, accelleration etc"): rows of words by parts, read off the ship's own file as it is asked, no figure written here. What only the show's ship has is told dim: each ship's file has it (`Spec::known`).

**How it goes** (`flown.rs`): how long to 100 m/s, to its full speed (95 % of its most), how far to a stop are nobody's numbers: the ship is flown, on the pool, once, by the game's own `sim::ship::flown` over flat ground, at full throttle till it gains no more, then with none. Without its keeping off the ground and its least speed, or it would not go level, or not stop.

**Drawn over it** (`over.rs`): lines, dots and words in the frame its model is made in, put on the chart by where it stands (`models::shown::Stands`) and seen by the eye the orbit last put (`Orbit::seen`), over the view's picture (`editor/seen.rs`). None from its pilot's eye: they would be before that eye.

**Heard** (`heard.rs`, `tools/ships/sound.rs`; the owner, 2026-12-28: "Include a sound editor in the spaceship editor, to edit the sound of each ships too (with simple enough controls)"): a hearing of its own (`desk::aloud`), in an open place without wind, the ships' layer alone, where the ship is played by the game's own rules. The world and the Audio Tuner are silent meanwhile (`Views::grounds`). A bar is heard once it is let go of. Saved, only what differs from the code's is written; nothing does: the ship's file is taken away.

**Its figures moved** (`bars.rs`, `tried.rs`, `tools/ships/numbers.rs`): `Views` keeps each ship's in hand and those saved. A bar let go of, the ships of the World's view go by them at once, in flight too, if the ship holds together by them (`Numbers::wrong`); else it is said and they go on by the last that did. A world opened anew is told them again. The bars stay beside the World's view while one of these two pages is open: "Fly it" puts one in the pilot's seat there. Saved: only what differs from the ship's own file.

**From its pilot's eye**: `Shown::look_from`, a view made from `Spec::eyes`, as high as the game's own.

## What is modular

- **A ship**: nothing: all of it is asked of its `Spec`.
- **A page**: its line in `Page`, what it tells in `tools/ships.rs`, what it draws in `Drawn::of`, the view it opens on (`Page::view`).
- **A bar of its sound**: `CONTROLS`, in `sound`, gives its name and its ends; here its place in `PARTS` and its words in `does`. Another thing to hear it do: `State`, in `sound`.
- **A bar of its flight or its outside view**: its figure in `FIGURES`, in `sim`; here its line in `bars.rs`: its name, what it changes, its ends, its step; or in `NONE`, if it changes nothing in the game.
- **A row**: in its part of `sheet.rs`.

## What must hold

- Every ship has its sheet whole, its own numbers in it: `a_ship_s_sheet_is_its_own_numbers`.
- How it goes is what flying it gives: `a_ship_goes_as_the_game_flies_it`.
- A page sees its ship from where it tells most: `a_page_sees_its_ship_from_where_it_tells_most`.
- A ship is heard alone, doing what is asked, and nothing of it once silenced or over: `a_ship_is_heard_alone_doing_what_is_asked`.
- A bar is heard once let go of; saved, what differs is written and read back the same: `a_ship_s_sound_is_tried_then_saved`.
- Each bar is on its page once: `every_bar_of_a_ship_s_sound_is_on_its_page`.
- Every figure a ship may have saved has its bar, each ship's own within its ends: `every_figure_of_a_ship_has_its_bar`.
- Moved, a figure is in hand till it is saved; what no ship holds together by is not: `a_ship_s_numbers_are_moved_then_saved`.
- What is drawn over the ship is where the ship is seen: `every_model_is_drawn_alone_before_its_backdrop` (its `drawn_over_its_ship`).
- Its view is the Model Viewer's, kept while either tab is open: `a_view_hears_nothing_till_its_world_is_in`.

## Why so

One view for the two tabs: a third copy of the world on the card would show the same ship. The times are flown, not reckoned: a change of the flight's rules changes them by itself.

## Cost

No more than the Model Viewer's view. A ship is flown on paper once, on the pool.

## State

Built (2026-12-29): its sound, its flight and its outside view are tried and saved. Its seats, its eye and its size are told, moved nowhere yet (SE3 of its plan, if it is wanted).

# The Model Viewer

## Job

A tool of the Ascended Editor (the owner, 2026-12-22: "Port the 3D viewer model into the new AE"; its plan [06](../../../docs/ascended-editor-plan/06-the-model-viewer.md)): the game's own models one at a time (the gate, its DHD, the jumper, the Tel'tak, the man, the woman, a rock or a small plant), in a view of its own, turned round by hand, seen from named sides, each in the states asked, before nothing or by the gate, lit by a lamp or its world.
**Not its job**: making or drawing a model (the game's own: [the gate](the-gate-drawn.md), [the DHD](the-dhd-drawn.md), [the jumper](the-jumper.md), [the Tel'tak](the-teltak.md), [the person](the-person.md), [things](things-drawn.md)); trees, grass and cacti (the Nature Viewer, [the editor](the-ascended-editor.md)); saving or changing anything of the game.

## Owns

- `ascended/src/models/mod.rs`
- `ascended/src/models/shown.rs`
- `ascended/src/models/teltak.rs`
- `ascended/src/models/facts.rs`
- `ascended/src/tools/models.rs`
- `ascended/tests/models.rs`

**Door**: in the editor, Windows › Tools › Model Viewer: its tab, and "Models" over the View. In the crates: `desk::posed::Posed` in `Flown::posed` (none in the game), `Flown::ship_level`, `Flown::dhd_foot`; `ascended::models` (`Model`, `Model::walks`: a person, put there, `Seen`: a view, with its own height in degrees where `high` says one, `Asks`, `kinds`), `ascended::models::shown` (`Shown`, `Ship`, `Gate`, `Stands`, `BEFORE`, `LIGHTS`, `wide_for`), `ascended::models::facts` (`Counted`, `Things`, `of`, `thousands`), `ascended::tools::models` (`kept_of`, `shown_as`), `ascended::orbit::Alone`, `View::lit`, `View::backdrop`, `Views::want_models`, `Views::round` (that view while it is shown for one tab or the other), `Shown::look_from` (seen from elsewhere than its list has it).

Door sum: `2041a56a`

## In and out

In: the gate's world of the system the editor's view is on; the models the game made; the mouse and the keys over the View. Out: its view's picture; what it keeps in the editor's state (its model, its view, its kind, what is before it, its light).

## How it is built

**Its view**: a third `View` of the editor's, made beside the window as the Nature Viewer's is ([its loading](ae-loading.md)), of the gate's world whatever body the editor is on, since what it shows stands by the gate. The game's passes draw it: nothing here draws a model again. Alone, every layer but the model's own is hidden (`Shown::lit`, laid over the Light and layers tab's by `View::lit`), none of the world's plants or things are kept, and wherever nothing was drawn `bounded.rs` lays the backdrop.

**Lent** (2026-12-29): [the Spaceship editor](the-spaceship-editor.md) shows its ship in this same view, never a second one: `Views::models_for` says whose tab is open, and it is let go of once neither is; as it changes hands, the one it is shown for frames its eye anew (`Views::round`).

**Its states** (`desk/src/posed.rs`; the game asks none, `Flown::posed`, and each reader then falls back on play's own): the jumper's whole `Look` in place of what its boarding has, its headlight, its level of detail; the gate's ring, chevrons, lock and footing (alone, the whole ring on a floor; by its world, buried as in the game); the DHD's lights; the man or the woman stood at a spot. While posed, the eye is not kept over the ground. `Shown::beat` tells them each frame, the jumper's four parts on their way by `sim::ship::way_on` in the game's own times.

**The Tel'tak** (`Posed::craft`, `desk::shipped::Craft`; the game asks the jumper alone) stands where the jumper does, drawn by its passes; its pods' share is its wings out, its ramp's its hatch open, its weapons' its hold's door open, its landing gear and its console's hood have a share each of their own (`Look::gear`, `Look::hood`), in its own times, its hatch waiting for that gear alone (`models/teltak.rs`, `goes`; its lamps told stronger there, for an eye used to the day); another ship asked, all of the last one's levels go.

**The eye** (`orbit::Alone`): round the model's own middle, within its reach, from under it too where there is no ground; what slides it over the ground slides it up and down. `Stands` says where each model's frame is and how it is turned, so that its views are told in its own frame, its front to +z, as the web's are. The lens is the web's (`wide_for`), which its views were set by. Inside the jumper it opens to the cabin's own lamps, as the game's does, the editor's lamp lit or not (`world/src/moment/light.rs`).

## What is modular

- **A view**: a line of its model's list in `models/mod.rs`, with what it asks out; `high`, if it is seen from where somebody's eye is in the game: how high that view is, degrees, in place of the longer lens.
- **A model**: its line in `Model`, its views, its reach, its layers; where it stands (`Shown::stands`); its facts.
- **A state**: its field in `Posed`, told where the game reads its own.

## What must hold

- Each model is drawn alone, whole in its first view, the backdrop all round it, and there in each view that asks a part out: `every_model_is_drawn_alone_before_its_backdrop`.
- How it is shown is kept and read again the same, within its bounds: `how_a_model_is_shown_is_kept`.
- The jumper's parts go in their own time, and a view puts out the part it shows: `the_jumper_s_parts_go_where_a_view_asks`.

## Why so

The game's own passes, so what is seen is what the game draws, light and levels of detail too. The web's page drew each model by a small program of its own; here one more copy of the world costs the card's memory but no second way to draw a thing.

## Cost

Another copy of the world on the card while its tab is open, as the Nature Viewer's; no time while another view is shown. The jumper's four levels are made once on the pool to be counted.

## State

Built (2026-12-22). Of the web's page, not here: the SGC's keyboard (the Rust game has none yet), the gate's iris (made by `forms::gate`, not drawn yet), the gate's textures panel.

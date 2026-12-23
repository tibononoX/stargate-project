# The Ascended Editor's loading

## Job

The editor's worlds made beside its window, as the game's is: the window answers all the while, the loading screen is over the view that waits, and nothing is taken by that view till its world is in (the owner, 2026-12-23, of the game's new loading: "Will that new loading be used by AE as well?").
**Not its job**: making a world and what it takes ([a world's load](a-worlds-load.md)); the loading screen itself ([the screens](screens.md)); a world opened in place in a view, which the game's own door makes beside too ([the editor's page](the-ascended-editor.md), "A world being opened").

## Owns

- `ascended/src/coming.rs`
- `ascended/tests/coming.rs`

**Door**: `ascended::coming` (`With`: its `first`, the first world begun; its `view`, the view of a world made; `viewers`, each frame). What it works with is on [the editor's page](the-ascended-editor.md) (`Views::follow`, `Views::shut`, `Views::loading`, `Views::hears`, `Over`, `Bare`) and on [the window's](window-and-devices.md) (`Maker`).

Door sum: `63c9e246`

## In and out

In: the world told, or the one the editor's view is on; the pool, the card; what a tab asks (`Views::want_trees`, `Views::want_models`). Out: the first view, a viewer's view, the step each is at and how far into it.

## How it is built

**On threads of their own**: the first world, and the Nature Viewer's and the Model Viewer's own copies as their tabs are first opened, each by the game's own maker (`desk::window::Maker`). A frame begins what was asked for and takes in what is made; it never waits. A viewer's copy asked for of another world while one is being made is begun again; its tab shut, it is let go of; the card lost, all of them are begun again on the new one. Once made, a world's land, trees and light come in behind the same screen (`Flown::settle_anew`), whether its view is shown, has the focus or not.

**Before the first there is no view**: the loading screen is drawn in the View's tab, its bar filled as the game's, the shaders' step too. The Helpbook and the frame tiles are whole (`Tab::bare`); a tab that needs a world says that it waits, and what it kept stays kept.

**Nothing of a view is taken while its loading screen is up** (the owner, 2026-12-23: "make sure the game cannot be interacted with WHILE loading"): the mouse, the wheel, the keys and the pads reach a view through one gate (`Views::hears`, in `aim.rs`), shut meanwhile, what was held let go of (`Views::hushed`); the day bar tells the hour and takes nothing. The menus, the tabs, the seed and the window go on working.

**Closed**, the editor waits for no job in hand, as the game: its pool is not let go of (`ascended/src/main.rs`), what it keeps is written before.

## What is modular

- **A viewer with a view of its own**: its line in `Shown::OWN`, its three fields in `Views::own`, the world it is a copy of (`Views::copied`).
- **A tab that needs no world**: `Tab::bare` and `Tab::ui_bare`.

## What must hold

- Before a world the View holds its loading screen, the tabs that need none are whole, the others wait, what they kept still kept: `before_a_world_the_tabs_that_need_none_work`.
- A world is made beside the thread that draws, its steps told in order; its view hears nothing till all of it is in, nor does the world behind a viewer's loading screen; it comes in unseen and without the focus too: `a_view_hears_nothing_till_its_world_is_in`.

## Why so

Made by the window's own thread, a world left Windows unanswered for as long as its shaders took: the window was greyed and told as not responding. The game's maker is used, not one like it, so that both load alike. The tabs are drawn over a world or over none (`Over`) rather than over a made-up one: what a tab may do before a world is said by the tab.

## Cost

No test holds it; the window asked every 0.1 s, 2026-12-23. With every shader to build and the Nature Viewer docked, its longest answer took 0.36 s, both worlds in at 33 s; before, not once for 44 s, told as hung from the fifth on, then not for 3.6 s more for the viewer's copy. The Model Viewer first opened, the shaders kept: 0.41 s; a world opened in place: 0.49 s. Closed 3 and 8 s into a load: gone in 0.3 s.

## State

Built 2026-12-23. Not tried: a card lost while a world is being made.

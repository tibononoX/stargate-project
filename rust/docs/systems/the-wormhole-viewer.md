# The Wormhole Viewer

## Job

A tool of the Ascended Editor (the owner, 2026-12-25: "add a wormhole viewer in the AE to speed up the process"; its plan [11](../../../docs/ascended-editor-plan/11-the-wormhole-viewer.md)): the way through the wormhole as the game draws it, on a bar: played, held, slower, a piece of it over and over, or taken to any moment; between which worlds, how long the world there takes, by which numbers.
**Not its job**: how the tunnel is drawn or how a trip goes (the game's: [the tunnel](the-tunnel.md)); saving a number of the game; going in through the water and out of it, its sound (its plan's next phases).

## Owns

- `ascended/src/wormhole/mod.rs`
- `ascended/src/wormhole/clock.rs`
- `ascended/src/wormhole/numbers.rs`
- `ascended/src/wormhole/bar.rs`
- `ascended/src/wormhole/map.rs`
- `ascended/src/wormhole/asked.rs`
- `ascended/src/tools/wormhole.rs`
- `ascended/tests/wormhole.rs`

**Door**: in the editor, Windows › Tools › Wormhole Viewer: its tab, and "Wormhole" over the View; by orders, `wormhole` ([a copy driven](a-copy-driven.md)). In the crates: `Views::want_wormhole`, `Views::trip`, `Wormhole` (`ask`, `said`, `settled`, `trip_at`, `frame`), `View::rides_as`, `View::ridden`; the game's `Tunnelled::trip`, `Tunnelled::goes_to`, `WormholeParams::values`.

Door sum: `34364519`

## In and out

In: two canon worlds with a place in the galaxy (`rules::canon`, `rules::galaxy`), how long the world there takes, less motion, the numbers tried; the World's view as it was left; the mouse on its bar, the keys. Out: the tunnel in the World's own picture, lent to the painter as ever; what it keeps in the editor's state (its worlds, its moment, its numbers by their names where they are not the game's).

## How it is built

**The trip is the game's** (`mod.rs`): the way the address draws through the galaxy, the two addresses' seed and the numbers make a `sim::trip::Trip`, the same each time, and `desk::tunnelled` draws it by the game's own passes. **A moment** (`clock.rs`) is reached by the trip made again and stepped there a sixtieth of a second at a time, nothing drawn on the way; played, it is gone on with, and made again only where it is taken back, or on by more than a fifth of a second, or where something asked is another.

**In the World's picture** (`Rides`): while the tunnel covers it that world waits, neither beaten nor heard, and only the view's picture is put on the screen; in the last white it is beaten again under it. What is drawn out into lines as one steps in is that view as it was left, kept each time the trip is come to, or its world is another; in the game it is [the place behind the water](through-the-water.md), its next phase's. Nothing of the game's own screens is drawn over it.

**Its bar** (`bar.rs`), in the day bar's place: what comes when is marked as the trip's own rules tell it once gone through to its end (`Moments`). **Its map** (`map.rs`): the galaxy from above, as near as the way needs.

## What is modular

- **A number**: its line in `WormholeParams`, and its row in `GROUPS` (`numbers.rs`: its name, its ends, its step, its unit); each number has one: `each_number_has_its_row`.
- **A pace**: its line in `PACES` (`clock.rs`). **A word of its order**: `told` (`asked.rs`).

## What must hold

- It is the game's own trip, number for number, at its start and at any moment: `it_is_the_games_own_trip`; a moment gone to is the one played to: `a_moment_gone_to_is_the_one_played_to`.
- Its marks come in their order, whatever the world there takes: `its_moments_come_in_order`.
- It is seen, not only drawn, the View of another size since the world was last drawn (that world makes no picture anew while it waits); told to be there only once it is: `the_tunnel_is_seen_in_the_worlds_picture`.
- Its tab is no wider than its column, or the figures beside the bars are cut: `its_tab_is_no_wider_than_its_column`.

## Why so

A trip in the game takes a dialling and a walk each time, and what is looked at lasts a second. A second drawing of the tunnel would drift from the game's.

## Cost

Nothing in the game or in a player's build. In the editor: nothing until it is opened, then what the tunnel costs, in the world's stead.

## State

AW1 done, 2026-12-25: seen in an open copy on world 3000, eight moments from Earth to Chulak held one after the other, the same moment twice the same picture; played (60 frames a second), looped, taken by the mouse and the keys, a number tried, the way back, a world 20 s to come, then the World again. Not compared with a trip made in the game itself: that they are one is by the test above. A trip that leaves Earth begins near the galaxy's middle, the game's too (ticket 161). Next: in and out through the water (AW2).

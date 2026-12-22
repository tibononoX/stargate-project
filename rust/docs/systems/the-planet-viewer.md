# The Planet Viewer

## Job

A tool of the Ascended Editor (the owner, 2026-12-22: "a modernized, up to date with Rust version planet viewer (to see the different layers and map generating a planet, all the steps basically)"; its plan [05](../../../docs/ascended-editor-plan/05-the-planet-viewer.md)): the world opened, its map step by step in the order the Rust map makes it, from its cells and plates to its covers, flat or a globe, in the editor's View; its step's key, the numbers that made it, what is under the pointer.
**Not its job**: making a map (the game's own, [a planet's map](a-planets-map.md)); saving or changing anything of the game; the web's planet viewer (W4).

## Owns

- `ascended/src/planet/mod.rs`
- `ascended/src/planet/drawn.rs`
- `ascended/src/planet/viewed.rs`
- `ascended/src/tools/planet.rs`
- `ascended/tests/planet.rs`

**Door**: in the editor, Windows › Tools › Planet Viewer: its tab, and "Planet" over the View. In the crate: `ascended::planet` (`Step`, `Step::ALL`, `Step::name`, `Step::how`, `Step::key`, `Key`, `painted`, `told`, `way_at`, `scaled`, `covered`, `WIDE`, `HIGH`), `ascended::planet::drawn` (`Look`, `mesh`, `drawn_at`, `under`, `turned`, `flat`, `globe`, `NEAR`), `ascended::planet::viewed` (`Viewed`, `Viewed::beat`, `Viewed::ui`, `Viewed::told`, `Viewed::home`, `Viewed::painting`), `ascended::tools::planet` (`Planet`).

Door sum: `5eebb149`

## In and out

In: the map the game made for the world the editor's view is on (`Placed::mapped`: its `GlobeMap` and its `MapPlan`), made again by nothing; the mouse over the View. Out: its pictures on the card (egui's textures, four bytes a pixel, 1024 by 512 a step), what it keeps in the editor's state (its step, flat or a globe, its sections open).

## How it is built

**Its steps** (`planet/mod.rs`), in the order of `world::map::globe_plan`: its cells (the cube's six faces, 96 by 96 cells each), its plates (`Ground::round`), where they meet (`MapPlan::place_at`: `meet`, `edge`), its continents (`crust`), its land before its sea (`Ground::shape`'s `raw` against its sea's level), its sea, its mountains, its warmth, its rain (the map's `cells`), its lakes and rivers (its `water`), its covers (`covers_of`). The first five are worked out again from its plates at each pixel, as the map's own first stages did; the others are read from what the map kept, cell by cell (`cell_of`). Where a stage's own state is gone by the end (its land before it was worn by its sea, its climate's steps), what survives of it, till AV3.

**A step's picture** (`painted`): 1024 by 512 pixels over its longitudes, from 180° west, and its latitudes, from its north pole, as `--at` reads them (`way_on_planet`): painted on the pool when first asked, kept while the world is the same, the last one shown meanwhile (`viewed.rs`). Its sea dimmed where a step is of the land.

**Drawn** (`drawn.rs`) by egui's meshes, no shader of its own: flat, twice as wide as high, scrolled round its longitudes by the mouse held (two pieces, split where they go round); a globe, a sphere of 64 by 128 squares carrying the picture, its far side left out, turned by the mouse held as its surface follows it, nearer by the wheel (1 to 8 times). What is under the pointer is found back from where it is drawn (`under`, `drawn_at`): its place, its cell, and what each step left there, the step's own first, its covers made once on the pool.

## What is modular

- **A step**: its line in `Step` and `Step::ALL`, its name, its "?" (`how`), its key, its colour in `painted` and its line in `told`.
- **A number of the world's**: a line of `tools::planet::numbers`.

## What must hold

- Every step is painted, each a picture of its own, none of one colour, in a few seconds at most; its sea as much of it as its numbers say: `every_step_of_a_planet_is_painted`.
- A place is found back under the point where it is drawn, flat or on the globe, near or whole: `a_place_is_found_back_where_it_is_drawn`.
- What is told under the pointer is its cell's own, the step's line first: `what_is_under_the_pointer_is_its_cell_s`.

## Why so

The world's own map, never one made again: what it shows is the game's to the cell, and costs no time but the painting. egui's meshes, as the editor's own drawing: no pass of the scene's, no shader to keep. The steps' order and names are the web viewer's where the Rust map has the same steps (W4: nothing held to it).

## Cost

A step painted in some 0.05 s from the map's lists, 1.2 to 1.8 s for those worked out again from its plates (world 3000, a Ryzen 7 5800X3D, the editor's dev build); 2 MB of the card a step kept. The globe: some 8,000 triangles, drawn by egui.

## State

AV1 built (2026-12-22): its eleven steps, flat or a globe, the gate marked, its key, its numbers, what is under the pointer. AV2 (its rivers as lines, its past climates' marks, finer levels near) and AV3 (its numbers by hand, the map made again) in its plan.

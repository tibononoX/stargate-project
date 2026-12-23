# The Planet Viewer

## Job

A tool of the Ascended Editor (the owner, 2026-12-22: "a modernized, up to date with Rust version planet viewer (to see the different layers and map generating a planet, all the steps basically)"; its plan [05](../../../docs/ascended-editor-plan/05-the-planet-viewer.md)): the world opened, its map step by step in the order the Rust map makes it, from its cells and plates to its covers, flat or a globe, in the editor's View; its step's key, the numbers that made it, what is under the pointer.
**Not its job**: making a map (the game's own, [a planet's map](a-planets-map.md)); saving or changing anything of the game; the web's planet viewer (W4).

## Owns

- `ascended/src/planet/mod.rs`
- `ascended/src/planet/drawn.rs`
- `ascended/src/planet/fiery.rs`
- `ascended/src/planet/painted.rs`
- `ascended/src/planet/levels.rs`
- `ascended/src/planet/lit.rs`
- `ascended/src/planet/near.rs`
- `ascended/src/planet/pages.rs`
- `ascended/src/planet/tried.rs`
- `ascended/src/planet/underfoot.rs`
- `ascended/src/planet/viewed.rs`
- `ascended/src/tools/planet.rs`
- `ascended/tests/planet.rs`

**Door**: in the editor, Windows › Tools › Planet Viewer: its tab, and "Planet" over the View. In the crate: `ascended::planet::fiery` (`drawn`, `under`, `ground`, `kind_of`, `KEY` and its colours), `ascended::planet` (`Step`, `Step::ALL`, `Step::name`, `Step::how`, `Step::key`, `Step::seasonal`, `Step::finer`, `Step::staged`, `Step::levelled`, `Key`, `Here`, `coloured`, `way_at`, `scaled`, `covered`, `WIDE`, `HIGH`), `ascended::planet::painted` (`painted`, `told`, `stages`: its map made again stage by stage, `world::map::globe_steps`, `When`, `at_moment`, `here_of`, `plated`, `rivers`, `covers`, `most_flow`), `ascended::planet::near` (`near`, `Asked`, `Made`, `Kept`, `level_for`, `pixel_km`, `key_of`, `read`, `size_of`, `MOST`, `KEPT`), `ascended::planet::levels` (`coloured`, `whole`, `shares`, `high`, `told`, `also`), `ascended::planet::underfoot` (`Square`: `read`, `light`, `wet`, `painted`, `told`; `Seen`, `SIDE`, `ACROSS`), `ascended::planet::lit` (`coloured`, `whole`, `taken`, `raised`, `Star`, `STAR`, `HEIGHTS`), `ascended::planet::drawn` (`Look`, `mesh`, `drawn_at`, `under`, `turned`, `flat`, `globe`, `degrees`, `NEAR`), `ascended::planet::viewed` (`Viewed`, `Viewed::beat`, `Viewed::ui`, `Viewed::told`, `Viewed::home`, `Viewed::painting`, `Viewed::level`, `Viewed::moment`, `RIVERS_FROM`), `ascended::planet::tried` (`Tried`, `Tried::of`, `Tried::facts`, `Tried::made`, `Tried::bounded`, `REGIMES`, `AGE`, `RADIUS`, `DAY`, `ECCENTRICITY`), `Viewed::try_numbers`, `Viewed::own_map`, `Viewed::making`, `Viewed::own_facts`, `ascended::tools::planet` (`Planet`, `shown_of`, `shown_as`).

Door sum: `4155f882`

## In and out

In: the map the game made for the world the editor's view is on (`Placed::mapped`: its `GlobeMap`, its `MapPlan`, its `Planes`), made again by nothing; its finer tiles, made from them as the game makes them (`tiles::make`); the world's south's lag (`Tones::later`); the mouse over the View. Out: its pictures on the card (egui's textures, four bytes a pixel, 1024 by 512 a step and a moment, 24 kept at most; its near picture, 1024 wide at most), what it keeps in the editor's state (its step, flat or a globe, how near, its rivers' lines, its moment, its sections open).

## How it is built

**Its steps** (`planet/mod.rs`, `painted.rs`), in the order of `world::map::globe_plan`: its cells (the cube's six faces, 96 by 96 cells each), its plates (`Ground::round`), where they meet (`MapPlan::place_at`: `meet`, `edge`), its continents (`crust`), its land before its sea (`Ground::shape`'s `raw` against its sea's level), its warmth by latitude (its stages' own: each cell's year at its sea before its climate, `Warmths`), its sea, its land as its sea left it (its stages' own: worn, before its climate, its water and its marks), its shelves (`shelves`: its shelf to its brink, its slope, its deep floor), its mountains, its warmth, its rain (the map's `cells`), its lakes and rivers (its `water`), its valleys (`Valleys`: their sides' slope, a glacier's), its rivers' shapes (`Shapes`: straight, meandering, braided, in several channels; its lake districts), its marks (`Marks`), its last ice age (its sea's fall from `History`, its glaciers' valleys), its covers (`covers_of`); then its map level by level (below). The first five are worked out again from its plates at each pixel, as the map's own first stages did; the others are read from what the map kept, cell by cell (`cell_of`). Where a stage's own state is gone by the end, its map is made again stage by stage the first time such a step is shown (`stages`: `globe_steps`, the world's own map to the bit, 0.4 s at 96 cells): its warmth by latitude, its land as its sea left it, and under the pointer its cell's land before its sea (its volcanoes and craters with it), its warmest season by latitude. Warmth and rain at a moment of its year (`at_moment`): the game's own year of a place (`numbers::trees::place_of`, summed as `forms::year::through` does) from its cell's mean, its warmest moment, its rain's season and its driest moment; the south's `Tones::later` later.

**A step's picture** (`painted`): 1024 by 512 pixels over its longitudes, from 180° west, and its latitudes, from its north pole, as `--at` reads them (`way_on_planet`): painted on the pool when first asked, kept while the world is the same, the last one shown meanwhile (`viewed.rs`). Its sea dimmed where a step is of the land. **Its rivers as lines** (`rivers`): from each cell's middle to the next one down (or the sea's cell it meets) where 300 m³/s and more flow, wider and brighter as more do, while the map's own cells are shown.

**Nearer** (`near.rs`, AV2): once the view has rested 0.25 s as it is, a picture of what is in it, its pixels' ways found back (`under`), at the first level whose cells are no wider than a pixel and a half (`level_for`, 1 to 4: 30, 7.4, 1.9, 0.5 km a cell on world 3000), coarser till it reads at most 96 of the map's finer tiles, none past that (the map's cells shown); the tiles made on the pool as the game makes them (`tiles::make`, some 25 ms each), read between their cells as `tiles::finest` reads them, 160 kept for the next. `Viewed::held` keeps it at one level whatever the view ("Its level"). Its plates' steps worked out again at each pixel; the others coloured by the same rule as the map's cells (`coloured`, `Here`), the tile's own height, warmth, rain, mountains, lakes and rivers (painted over every step while its rivers are ticked). Drawn over the step's whole picture while the view stays as it was made for.

**Its map level by level** (`levels.rs`; rust-plan/13, step 1; the owner, 2026-12-22: "Make sure the planet viewer will be updated to visualize those new changes"), each cell as it is, not smoothed: what a level adds, m, to the land of the one before read between its cells (about nothing around each of those, since a cell is the mean of its sixteen; against the cell alone a slope showed as stripes, up and down in each; the first level against the map's cells, which it is not held to); its coast, land, sea under 25 m, shelves to 200 m and deeper, as a level has them, and how much of the view each is at every level to the one shown, side by side in the tab (`shares`). Under the pointer, the cell's height at each level whose tiles are at hand, and what it adds to its parent's. Whole, the map's own cells: against themselves four times coarser, and their coast.

**Its volcanoes and craters** (`fiery.rs`; the owner, 2026-12-22: "Wait, we don't simulate volcanoes anymore??": the map makes them, 1,043 big ones, 47 craters and 2,082 live fires on world 3000, but no step showed them; the web's viewer drew them over its relief): a step of their own right after its land before its sea, which they raise (its height dimmed, the cells that may hold small vents tinted, seamounts faintly), and drawn over that step too: each big volcano ringed as wide as its foot by its state, a hot spot's chain dashed from its youngest, the live ones filled, craters young pale and old blue; under the pointer the nearest whose foot it is in, its kind, state, size and crater. **By hand** (`tried.rs`, AV3): its seed, its star's age, its size (its mass, gravity and escape with it at its density), its turn, its orbit's eccentricity and its crust's regime set on a copy of the world's `Facts`; its map made from them as the game makes a world's (`Mapped::new`), on the pool, shown in place of the world's own (every picture, tile and line let go of) till "The world's own"; its gate not marked on it. Nothing of the game changes, nothing is saved. Its sea's share is not among them: the map works it out from its air (`globe_land`), with no door to set it.

**Drawn** (`drawn.rs`) by egui's meshes, no shader of its own: flat, twice as wide as high, scrolled round its longitudes by the mouse held (two pieces, split where they go round); a globe, a sphere of 64 by 128 squares carrying the picture, its far side left out, turned by the mouse held as its surface follows it, nearer by the wheel (1 to 8 times). What is under the pointer is found back from where it is drawn (`under`, `drawn_at`): its place, its cell, and what each step left there, the step's own first, its covers made once on the pool.

**Its relief by a low star** (`lit.rs`; rust-plan/13, step 4: the land from high up lit and shaded by its own shape), after its map level by level: each place by how its
ground faces a star set by hand (how high, on which side: "Its star"), dark where another ground within 80 cells towards it stands in the way, its sea told apart; nearer,
from the level shown. A coarse level's cells are too wide to hold its slopes: its heights are raised there, by the square root of how much wider they are than the finest's,
told under the pointer. Not shown: the game's own shadow map and its mesh (`desk --time` tells the mesh's pieces).

**Its land from afar** (`pages.rs`; rust-plan/13, step 2), four steps, "From afar: …": how fine the page of each place is (`FINE`), what lies there, what stands there,
how much of the ground its woods hide. Read back from the card as the world's view holds them (`Scene::afar_read`, at 32 points a page), when the step is shown and as
pages come in ("Pages made"): a planet not seen from afar yet has few or none, drawn dark. Not shown: the reference and how far the view is from it, place by
place (`desk --reference` tells them); the heights' spread, which no page keeps ([the land baked for afar](the-land-baked-for-afar.md)).

**Its ground underfoot** (`underfoot.rs`; rust-plan/13, step 6): a place clicked on the planet, a square of its ground 0.5 to 5 km wide, 240 points a side, each read by the rule one walks on
(`world::worlds::Ground`), its map's squares made as the game makes them, on the pool; shown in the tab three ways: by a low star (its gullies, ledges and fans), by what made it (soil, loose stones,
a hard layer's cliff, what fell from it), by how wet its water keeps it. Its figures under it: its relief, its slopes, how much is stony, cliff, wet, water. The world's own map alone. Not shown: the
ground's paint and its textures, which are the card's (`--shot`), nor the ragged edge of what is wet.

## What is modular

- **A step**: its line in `Step` and `Step::ALL`, its name, its "?" (`how`), its key, its colour in `painted` and its line in `told`.
- **A number of the world's**: a line of `tools::planet::numbers`.
- **A way of seeing its ground underfoot**: `Seen`, its key and its colour in `Square::painted`.

## What must hold

- Every step is painted, each a picture of its own, none of one colour, in a few seconds at most; its sea as much of it as its numbers say: `every_step_of_a_planet_is_painted`.
- A place is found back under the point where it is drawn, flat or on the globe, near or whole: `a_place_is_found_back_where_it_is_drawn`.
- What is told under the pointer is its cell's own, the step's line first: `what_is_under_the_pointer_is_its_cell_s`.
- At a moment of its year a cell is warmer in its summer than its winter, its south half a year later, its year's mean the map's: `a_moment_of_its_year_is_its_season_s`.
- By a low star some of its relief faces it, some is in others' shade, and not the same places with the star on the other side: `its_relief_is_lit_by_its_star`.
- Its ground underfoot is the ground one walks on, stony where steep and not where gentle, each way of seeing it a picture of its own: `its_ground_underfoot_is_the_ground_one_walks_on`.
- Its rivers' lines go from land to its next cell down, where 300 m³/s and more flow (100 in the test): `its_rivers_run_downhill_where_much_flows`.
- Near, it is drawn from its map's finer tiles at the level asked, at most `MOST` of them, as much sea as at its first level: `near_it_is_drawn_from_its_finer_tiles`.
- Its levels are one land there too: over world 3000's shelf, as much of the view land, shallows and shelves at a level as at the next (within 5 % of it), a third level's cells their parent's height on the mean: `its_levels_are_one_land`.
- A page is told back as it was kept, its colours undone: `a_page_is_told_back_as_it_was_kept`.
- How it is shown is kept and read again the same, within its bounds: `how_the_planet_is_shown_is_kept`.
- A map made by hand from the world's own numbers is the world's to the bit; its size sets its radius and gravity, another seed another land, a dead crust no plates, every number within its bounds: `a_map_made_by_hand_is_the_game_s_with_its_numbers`.

## Why so

The world's own map, never one made again: what it shows is the game's to the cell, and costs no time but the painting. egui's meshes, as the editor's own drawing: no pass of the scene's, no shader to keep. The steps' order and names are the web viewer's where the Rust map has the same steps (W4: nothing held to it).

## Cost

A step painted in some 0.05 s from the map's lists, 0.9 to 1.5 s for those worked out again from its plates (world 3000, a Ryzen 7 5800X3D, the editor's dev build); 2 MB of the card a step kept. A near picture: some 25 ms a tile made, 12 tiles and the picture in 0.35 s; its coast at three levels, 49 tiles whose coarser ones were made for them, in 4.1 s; some 350 KB a tile kept, 56 MB at most. The globe: some 8,000 triangles, drawn by egui.

## State

AV1 built (2026-12-22): its steps, flat or a globe, the gate marked, its key, its numbers, what is under the pointer. AV2 built the same day: its shelves, valleys, rivers' shapes, marks and last ice age; its rivers as lines; warmth and rain at a moment of its year; nearer, its map's finer tiles. AV3's first half built the same day: its numbers by hand, its map made again. Its second half the same day: the stages' own states, from `world::map::globe_steps` (the door agreed with rust-conversion). Its map level by level the same day, by rust-conversion, with rust-plan/13's step 1.

# 05. The Planet Viewer

**Asked**, the owner, 2026-12-22: "Add a modernized, up to date with Rust version planet viewer (to see the different layers and map generating a planet, all
the steps basically)". The web's 3D planet viewer (`/tools/planet3d`, [PLANET_VIEWER_PLAN](../PLANET_VIEWER_PLAN.md)) is the list of what to offer, as the Tree
maker was for the Nature Viewer (W4: nothing held to it): its steps, flat or a globe, what is under the pointer, the numbers that made it.

## What it is

- **Its view**: a third choice over the View, "Planet", beside "World" and the Nature Viewer: the planet whole, flat (its longitudes across) or a globe turned
  by the mouse held, nearer by the wheel; the gate marked. No second world: the map the game made for the world opened (`Mapped`: its `GlobeMap`, its
  `MapPlan`), the Worlds tab's (A3), so it is the game's to the cell.
- **Its tab**, in Tools: which step, flat or globe, the step's key (its colours and what they mean), the world's numbers that made it; under the pointer, the
  place and its cell's numbers. How each step is made behind its "?" (never a block of text), from the code that makes it.
- **Its steps**, in the order the Rust map makes them (`world::map::globe_plan`: `Grid`, `Crust`, `Raw`, `Warmths`, `Sea`, `Top`, `Told`), each painted from what
  that step left in the map; where a step's own state is gone by the end, from its map made again stage by stage (`world::map::globe_steps`, AV3).

| Step | What it shows | From |
|---|---|---|
| Its cells | its six faces of 96 by 96 cells, some 120 km each | `GlobeMap::size`, `ways::cell_of` |
| Its plates | each plate its own colour, its crust's kind | `MapPlan::ground` (`Ground::round`) |
| Where they meet | where plates push together or part, how hard | `Ground::shape` (`meet`, `push`) |
| Its continents | its continental crust | `Ground::crust` |
| Its land before its sea | its height from its plates, its volcanoes and craters, before its sea wore it; its volcanoes and craters drawn over it | `Ground::shape` (`raw`) |
| Its volcanoes and craters (2026-12-22, the owner: "Wait, we don't simulate volcanoes anymore??") | its big volcanoes ringed by their state, hot spots' chains, the live ones filled, its big craters young or old; the cells that may hold small vents or seamounts | `MapPlan::volcanoes`, `craters`, `volcanic`; `GlobeMap::fires` |
| Its warmth by latitude (AV3) | each cell's year at its sea before its climate, °C; its summer under the pointer | `Stages::years`, `summers` |
| Its sea | its height over its sea and its sea's depth, once worn to it | `GlobeMap::cells` (0) |
| Its land as its sea left it (AV3) | its height over its sea once worn, before its climate, its water and its marks | `Stages::worn` |
| Its mountains | how mountainous each cell is | `GlobeMap::cells` (3) |
| Its warmth | its year's warmth, °C | `GlobeMap::cells` (1) |
| Its rain | its rain, m a year | `GlobeMap::cells` (2) |
| Its water | its lakes and its rivers by their flow, salt water apart | `GlobeMap::water` |
| Its shelves (AV2) | its shelf to its brink, its slope, its deep floor | `MapPlan::shelves` |
| Its valleys (AV2) | its valleys' sides by their slope, those its glaciers carved | `MapPlan::valleys` |
| Its rivers' shapes (AV2) | straight, meandering, braided, in several channels; its lake districts | `MapPlan::shapes` |
| Its marks (AV2) | terraces, raised beaches, old shorelines, loess, inselbergs, canyons, gorges, scablands | `MapPlan::marks` |
| Its last ice age (AV2) | the land its sea's fall left dry, its glaciers' valleys | `MapPlan::history`, `valleys` |
| Its covers | what grows or lies on each cell (forest, grass, desert, ice...) | `world::numbers::covers::covers_of` |

Its gate marked over every step (where it stands: `Placed::gate`).

## Phases

| | What | Done when |
|---|---|---|
| AV1 | The view and its tab; the eleven steps above from the world's own map; flat and globe; what is under the pointer; the step's key and numbers | each step shows the world opened, as the game made it, flat or turned. **Done** (2026-12-22): [its system page](../../rust/docs/systems/the-planet-viewer.md) |
| AV2 | Its rivers as lines, its valleys, its rivers' shapes, its past climates' marks, its ice ages, its shelves; its finer levels as it is drawn nearer (the map's tiles); a season bar for warmth and rain at a moment | each shown, finer where near. **Done** (2026-12-22): five steps more (sixteen), its rivers' lines, a moment of its year, its map's finer tiles near |
| AV3 | Its numbers set by hand and the map made again on the pool (a seed typed, any body of its system); the steps' own states (its land before it was worn), by doors in `world::map` to ask of their owners first | a map made by hand is shown step by step, the game's untouched. **First half done** (2026-12-22): its seed, star's age, size, turn, orbit's eccentricity and crust's regime by hand, its map made again; a seed typed, any body of its system: the view's seed corner and the Worlds tab. **Second half done** (2026-12-22): its warmth by latitude, its land as its sea left it, its land before its sea under the pointer, from `world::map::globe_steps` (agreed with rust-conversion), the world's own map to the bit (`every_step_of_a_planet_is_painted`) |

With [one flow from space](../rust-plan/13-one-flow-from-space.md), as each of its steps lands (the owner, 2026-12-22): its coast by level and what a level adds (step 1);
its land from afar, four steps: how fine each place's page is, what lies there, what stands there, its woods' cover (step 2);
its relief by a low star (step 4); its ground underfoot, a square round the place clicked: its gullies and ledges, what made it, how wet it is (step 6).

AV1 shown to the owner and agreed before AV2. Nothing it does is saved, nor changes the game.

## How it is built

- `ascended/src/tools/planet.rs`: the tab; `ascended/src/planet/`: its pictures (painted on the pool, a step at a time, 1024 by 512 over its longitudes and
  latitudes, kept while the world is the same) and its globe (a sphere of some 2,000 corners carrying the picture, turned and drawn by egui, its far side left out).
- What is under the pointer: the way there, its cell (`ways::cell_of`), its numbers read from the lists, as the step's key names them.
- The View tab draws it when "Planet" is chosen; its hints behind the "?" of the bottom right corner (the mouse held turns, the wheel nearer).

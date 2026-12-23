# The words

What these docs mean by them. Where a word has two senses, each page says which.

| Word | Meaning |
|---|---|
| **air, living, airless** | A world's kind for its programs: `living` has air, `airless` none (a bare moon). Told in `view.txt`, and in `programs.txt` |
| **beat** | One step of what moves. Today one a frame; from phase 5 on, 120 a second whatever the frames |
| **card** | The graphics card. **On the card**: in its memory |
| **corners, pixels** | A drawing program's two parts: the vertex shader's entry, the fragment shader's |
| **covers** | What covers the ground, some thirty (grassland, forest floor, snow, bare rock...): a place has a share of each. **Crowns**: trees seen from afar as one mass. **Turf**: the grass near by |
| **door** | What others may use of a system: its public functions and types. Its **sum** changes with it. `4fd0bfc1`: nothing public in Rust |
| **frame** | One picture's making; or what a place is told in. **The map's frame**: the planet's own, its poles along y, as its map and its lattices have it. **The gate's**: turned so that up at the gate is y, z towards who faces it; heights there are over the gate's ground. `Globe::to_map` and `from_map` go between. Frames that move: [positions](systems/positions-and-frames.md) (`FrameId`) |
| **Ground, Placed** | Each a name in several modules: `worlds::Ground`, who reads the ground under one's feet, `plates::Ground`, a planet's crust, `place::Ground`, a place in cells; `worlds::Placed`, a world whose gate is placed, `map::place::Placed`, that place |
| **given** | What a view gave: all numbers and pictures the card is to have, on the processor's side |
| **kept surface**, **page** | A quarter of a piece's finer relief, worked out once and read till it is let go |
| **kind** | Which sort: of world, of tile, of frame. A program **by kind** is made once for each |
| **kit** | What a whole world has or lacks (`World_`'s `kit_`: no water, no plants, its ice caps, its heights) |
| **chart** | The flat sheet near land is told on, laid anew as one goes ([a moment](systems/a-moment.md)) |
| **lattice** | A grid of random values over the whole planet, one a size of hill or crater |
| **mark** | A number beside each pixel's depth (the stencil): what is there ([land](systems/land.md)). In `Times` alone, a moment |
| **module** | A shader's file, joined to others by name |
| **piece**, **quarter** | A square of land, 32 by 32 steps, as large as its distance allows; what is drawn of it, 16 by 16 |
| **place** | Where something is on a planet; in [the list's page](made/frame.md), a piece of memory |
| **relief** | The land's height under what the map holds (`world/rules/relief.wgsl`); **finer relief**: what a piece's own points do not hold (`finer.wgsl`) |
| **samples made one** | Four colours a pixel, at its edges, averaged (MSAA's resolve) |
| **square** | A piece of the planet's map at a finer level, 64 cells a side: a `TileKey` |
| **tile** | 8 x 8 pixels of the window, in the land's passes; 64 by 64 cells of the lattice trees and stones stand on (`patch::trees::Tile`); in the older names, a square (`TileNumbers`, `tile.wgsl`) |
| **trial** | Phase 0: the same land drawn in Rust to see whether it pays |
| **view** | One place and one eye, taken from today's game (`rust/worlds/<view>/`); `Res::View`: the picture whole, before the screen |

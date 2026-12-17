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
| **frame** | One picture's making; or, in [positions](systems/positions-and-frames.md) alone, what a place is told in (`FrameId`) |
| **given** | What a view gave: all numbers and pictures the card is to have, on the processor's side |
| **kept surface** | Phase 3's way: the land's relief and colours worked out once for a piece of ground, then read |
| **kind** | Which sort: of world, of tile, of frame. A program **by kind** is made once for each |
| **kit** | What a whole world has or lacks (`World_`'s `kit_`: no water, no plants, its ice caps, its heights) |
| **lattice** | A grid of random values over the whole planet, one a size of hill or crater |
| **mark** | A number beside each pixel's depth (the stencil): what is there ([land](systems/land.md)). In `Times` alone, a moment |
| **module** | A shader's file, joined to others by name |
| **piece** | A square of land, 16 by 16 cells, as large as its distance allows: what is drawn |
| **place** | Where something is on a planet; in [the list's page](made/frame.md), a piece of memory |
| **relief** | The land's height under what the map holds (`world/rules/relief.wgsl`); the pass of that name makes its normal at each pixel. `made/relief`: what only the drawing adds |
| **samples made one** | Four colours a pixel, at its edges, averaged (MSAA's resolve) |
| **tile** | 8 x 8 pixels of the window, in the land's passes; a square of the planet's map, everywhere else |
| **trial** | Phase 0: the same land drawn in Rust to see whether it pays |
| **view** | One place and one eye, taken from today's game (`rust/worlds/<view>/`); `Res::View`: the picture whole, before the screen |

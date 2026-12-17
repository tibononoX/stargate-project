# Land

## Job

The land on the screen, each pixel coloured once: its pieces packed, its edges found, its relief, its colours by what a place needs, its edges again by their own triangles, all laid into four samples.
**Not its job**: its heights ([relief](relief.md)), its pieces' choice (phase 3), the air before it ([sky and air](sky-and-air.md)).

## Owns

- `draw/src/eye.rs`
- `draw/shaders/piece.wgsl`
- `draw/shaders/packed.wgsl`
- `draw/shaders/landed.wgsl`
- `draw/shaders/tiles.wgsl`
- `draw/shaders/fires.wgsl`
- `draw/shaders/no_fire.wgsl`
- `draw/shaders/planet.wgsl`
- `draw/shaders/no_planet.wgsl`
- `draw/shaders/no_plants.wgsl`
- `draw/shaders/pass/pack.wgsl`
- `draw/shaders/pass/pack_corners.wgsl`
- `draw/shaders/pass/classify.wgsl`
- `draw/shaders/pass/relief.wgsl`
- `draw/shaders/pass/sort.wgsl`
- `draw/shaders/pass/mark.wgsl`
- `draw/shaders/pass/colour.wgsl`
- `draw/shaders/pass/near.wgsl`
- `draw/shaders/pass/far.wgsl`
- `draw/shaders/pass/land_corners.wgsl`
- `draw/shaders/pass/copy.wgsl`
- `draw/shaders/pass/copy_corners.wgsl`
- `draw/shaders/pass/window.wgsl`
- `draw/shaders/pass/show.wgsl`

Its ground, covers, waters and fires are modules of `draw/shaders/made/`: today's game's, turned into WGSL ([today's shaders](todays-shaders.md)), until phase 3 makes them its own.

**Door**: `eye` (`of`, `see`, `way`, `go`, `air_reach`, `axes`); the passes pack to copy of [the list](../made/frame.md).

Door sum: `24a36579`

## In and out

In: the land's pieces, its maps, the frame's numbers. Out: the land in the four samples, the sky's place left empty.

## How it is built

1. `pack`: the pieces drawn once, into what their colour needs. 2. `classify`: each square of four pixels that crosses an edge is marked 2. 3. `relief`: the normal, once a pixel.
4. `sort`: tiles of eight pixels, each told whether any of it is far or sea, and which volcanoes reach it. 5. `mark`: each kind of tile into the marks. 6. `colour`: a program a kind.
7. `edges`: the squares marked 2, by their own triangles. 8. `copy`: into four samples. After the sky, `show` turns it over: rows are kept from the lowest, as today's game has them.

**The marks**, a byte a pixel beside its depth:

| Written by | Value | Read by |
|---|---|---|
| `pack`, which begins at 0 | 1: land | `relief` (colours where 1), `sort` |
| `classify` | 2: its square of four crosses an edge | `edges` (2): `near` draws the near pieces there, `far` the others |
| `mark`, where 1 | 1 + 4 x (its tile's kind + 1). A kind's bits: 1, far or sea in it; 2, a volcano in reach | `colour`, a program a kind |

A square at the sky's edge is marked whole; no land is drawn on its sky. `FourDepth` has none in use.

## What is modular

A kind of tile: a bit in `sort.wgsl`, its rows in `programs.txt`, `KINDS`. A ground's number: [a number](../recipes/a-number.md).

## What must hold

- What is ahead is in the middle of the window: `what_is_ahead_is_in_the_middle`.

The picture is held to today's by eye and by figure, with `compare.mjs` ([benches and pictures](benches-and-pictures.md)): its views are too large to keep here.

## Why so

- By tiles in place of one program for all: a third quicker than today's land from 1 to 2.5 km up. Edges by kind too: slower ([programs](programs-and-shaders.md)).
- Marks in the stencil, not a compute pass: the same speed, and no subgroup needed.

## Cost

[The frame list](frame-list.md). At 1 km up: pack 1.9 ms, relief 1.0, colour 2.1, edges 2.1. From high, the relief is the most: 4.9 at 37 km, 8.1 over a moon.

## State

Works: the trial's five views within 0.009 of 255 of today's on average by Direct3D 12, 0.066 by Vulkan. No shadow of the near ground, no trees, no things.

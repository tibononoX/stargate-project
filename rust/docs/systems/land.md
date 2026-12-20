# Land

## Job

The land on the screen, each pixel coloured once: its pieces packed with their relief, its edges found, its colours by what a place needs, its edges again by their own triangles. One sample a pixel: [smooth edges](smooth-edges.md) come after.
**Not its job**: its heights ([relief](relief.md)), which pieces ([theirs](the-lands-pieces.md)), where they come from ([the land on the card](the-land-on-the-card.md)), the air before it ([sky and air](sky-and-air.md)).

## Owns

- `draw/shaders/piece.wgsl`
- `draw/shaders/packed.wgsl`
- `draw/shaders/packs.wgsl`
- `draw/shaders/landed.wgsl`
- `draw/shaders/tiles.wgsl`
- `draw/shaders/no_fire.wgsl`
- `draw/shaders/planet.wgsl`
- `draw/shaders/no_planet.wgsl`
- `draw/shaders/no_plants.wgsl`
- `draw/shaders/pass/pack.wgsl`
- `draw/shaders/pass/pack_corners.wgsl`
- `draw/shaders/pass/classify.wgsl`
- `draw/shaders/pass/coarse.wgsl`
- `draw/shaders/pass/sort.wgsl`
- `draw/shaders/pass/mark.wgsl`
- `draw/shaders/pass/colour.wgsl`
- `draw/shaders/pass/near.wgsl`
- `draw/shaders/pass/far.wgsl`
- `draw/shaders/pass/land_corners.wgsl`
- `draw/shaders/pass/window.wgsl`
- `draw/shaders/pass/show.wgsl`

Its ground, covers, waters and fires are modules of `draw/shaders/made/`: today's game's, turned into WGSL ([today's shaders](todays-shaders.md)) till phase 10 may make them its own.

**Door**: the passes pack to edges of [the list](../made/frame.md).

Door sum: `4fd0bfc1`

## In and out

In: the land's pieces and their pages, its maps, the frame's numbers. Out: the land in `Colour`, the sky's place left empty.

## How it is built

1. `pack`: the pieces drawn once, into what their colour needs, their finer slopes read from their pages; `coarse` works out the coarsest pieces', marked 129. 2. `classify`: each square of four pixels that crosses an edge is marked 2.
3. `sort`: tiles of eight pixels, each told whether any of it is far or sea, which volcanoes reach it, and whether any of it is near (within `u_nearTo`: there the ground has its textures and their depth). 4. `mark`: each kind of tile into the marks. 5. `colour`: a program a kind.
6. `edges`: the squares marked 2, by their own triangles (`near` where they are near, `far` elsewhere): how fast the ground's place changes from a pixel to the next cannot be told from the packed picture across an edge. After the sky and the smoothing, `show` turns it over: rows are kept from the lowest, as today's game has them.

**The marks**, a byte a pixel beside its depth:

| Written by | Value | Read by |
|---|---|---|
| `pack`, which begins at 0 | 1: land; 129: of the coarsest pieces | `coarse` (its bit 128), `sort` (its two lowest bits) |
| `classify` | 2: its square of four crosses an edge | `edges` (2): `near` draws the near pieces there, `far` the others |
| `mark`, where 1 | 1 + 4 x (its tile's kind + 1). A kind's bits: 1, far or sea in it; 2, a volcano in reach; 4, near land | `colour`, a program a kind: the four near kinds are today's near program fed from the packed picture (`made/near_packed`) |

A square at the sky's edge is marked whole; no land is drawn on its sky.

## What is modular

A kind of tile: a bit in `sort.wgsl`, its rows in `programs.txt`, `KINDS`. A ground's number: [a number](../recipes/a-number.md).

**The depth**: so near as 5 cm, over how far it is, in 32 bits; 0 where nothing is (`piece.wgsl` `placed`). One range, from the cockpit to other planets.

## What must hold

- The land, the sky and the light of ten views, from a seed, a place and an hour alone, are today's: `whole_worlds_are_drawn_as_today` (on a machine that has them).

The picture is held to today's by eye and by figure, with `compare.mjs` ([benches and pictures](benches-and-pictures.md)): its views are too large to keep here.

## Why so

- **The near land is coloured from the packed picture too**, since 2026-12-20 (plan, part 08, 3): by its own triangles it took 9.3 ms standing, of which 7.3 were neither its textures nor their depth. Now, 2560 x 1440, Direct3D 12: standing 9.1 ms where it was 11.0, 300 m up 7.95 where it was 12.2; 1 km up as before. The same pictures: 0.01 to 0.05 of 255 from those before on three worlds, 0.33 % of pixels over 3 at most (the rivers drawn over the near ground come from the packed picture now, a hair coarser).

- By tiles in place of one program for all: a third quicker than today's land from 1 to 2.5 km up. Edges by kind too: slower ([programs](programs-and-shaders.md)).
- The nearest the greatest in depth: a 32-bit number is finest near 0, so far land has as much of it as near. Today draws its land twice, in two ranges.
- Marks in the stencil, not a compute pass: the same speed, and no subgroup needed.

## Cost

[The frame list](frame-list.md).

## State

Works: fifteen views, their land made here, within 0.02 of 255 of today's on average by Direct3D 12 (a cold world 0.04, a moon 0.12), 0.06 by Vulkan (0.16). No trees, no things, nor their shadows (phase 4).

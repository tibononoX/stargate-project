# Land

## Job

The land on the screen, each pixel coloured once: its pieces packed with their relief, its colours by what a place needs. One sample a pixel: [smooth edges](smooth-edges.md) come after.
**Not its job**: its heights ([relief](relief.md)), which pieces ([theirs](the-lands-pieces.md)), where they come from ([the land on the card](the-land-on-the-card.md)), the air before it ([sky and air](sky-and-air.md)).

## Owns

- `draw/shaders/piece.wgsl`
- `draw/shaders/packed.wgsl`
- `draw/shaders/packs.wgsl`
- `draw/shaders/packs_paged.wgsl`
- `draw/shaders/tiles.wgsl`
- `draw/shaders/feet.wgsl`
- `draw/shaders/no_feet.wgsl`
- `draw/shaders/no_fire.wgsl`
- `draw/shaders/no_lake.wgsl`
- `draw/shaders/planet.wgsl`
- `draw/shaders/no_planet.wgsl`
- `draw/shaders/no_plants.wgsl`
- `draw/shaders/open_sea.wgsl`
- `draw/shaders/pass/pack.wgsl`
- `draw/shaders/pass/pack_corners.wgsl`
- `draw/shaders/pass/coarse.wgsl`
- `draw/shaders/pass/sort.wgsl`
- `draw/shaders/pass/mark.wgsl`
- `draw/shaders/pass/colour.wgsl`
- `draw/shaders/pass/window.wgsl`
- `draw/shaders/pass/show.wgsl`

Its ground, covers, waters and fires are modules of `draw/shaders/made/`: today's game's, turned into WGSL ([today's shaders](todays-shaders.md)) till phase 10 may make them its own.

**Door**: the passes pack to colour of [the list](../made/frame.md).

Door sum: `4fd0bfc1`

## In and out

In: the land's pieces and their pages, its maps, the frame's numbers. Out: the land in `Colour`, the sky's place left empty.

## How it is built

1. `pack`: the pieces drawn once, into what their colour needs, their finer slopes read from their pages; `coarse` works out the coarsest pieces', marked 129. A corner hands its pixels eight rows of four, no more (`packed.wgsl` `handed_`, `taken_`; fourteen till 2026-12-26: 0.6 to 0.9 ms of the 3.5 to 5.8 it took from 60 to 3,000 km up at 2560 x 1440, 0.1 on foot). What its corners read costs nothing that can be measured; from high up two fifths of it is its pixels, a tenth to a quarter of that its rivers.
   Four layers, 64 bytes a pixel, and **never more**: most of what it takes is their writing, and past 64 each byte costs many times as much (a fifth of 4 bytes, kept until 2026-12-23, read by nobody: 0.4 to 1.4 ms of 1.4 to 3.7).
2. `sort`: tiles of eight pixels, each told whether any of it is far (wherever a page baked for afar holds any of it, so that they come in by pixels and not by tiles: ticket 87) or sea, which volcanoes reach it, and whether any of it is near (within `u_nearTo`: there the ground has its textures and their depth). 3. `mark`: each kind of tile into the marks. 4. `colour`: a program a kind, once all that stands on the land is drawn (the gate, the jumper, stones, grass, trees), so none is worked out under them.
After the sky and the smoothing, `show` turns it over: rows are kept from the lowest, as today's game has them.

**The marks**, a byte a pixel beside its depth:

| Written by | Value | Read by |
|---|---|---|
| `pack`, which begins at 0 | 1: land; 129: of the coarsest pieces | `coarse` (its bit 128), `sort` (its two lowest bits: the first land pixel of each square of four tells its tile, and the lowest of the four whether there is sea in it) |
| `mark`, where 1 | 1 + 4 x (its tile's kind + 1). A kind's bits: 1, far or sea in it; 2, a volcano in reach; 4, near land | `colour`, a program a kind: the four near kinds are today's near program fed from the packed picture, its ground read from the rings it is kept in (`made/near_kept`: [a world on the card](a-world-on-the-card.md)). The last, 8, alone: nothing but open sea in it, or nothing but what the pages baked for afar hold whole. 9 and 10: 4 and 5 where none of the tile is at one's feet; 11: 5 where a glacier's bare ice is near, its clear ice seen into |
| what stands on the land, where it is the nearest | 0; the gate 2 | `colour`: no land there; the gate's lines, which keep to it and to the land beside it |


**Past one's feet** (`feet.wgsl`, `no_feet.wgsl`), since 2026-12-24: the near ground's relief in depth and the sun's near maps reach 294 m at most (1.25 times `u_nearGround`'s second; its rings are read farther since 2026-12-26, in both programs),
and a program that holds them is slower on land that uses none of them. `sort` tells the near tiles that lie wholly past them (`FEET`, a little wider); their program is the same text with `atFeet()` false: 1.2 ms of 11.1 less
from 400 m up, 0.4 of 8.2 from 200 m, the same picture to the bit. Until its own are made, the near kind's draws for them.

**What a program holds costs, run or not** (2026-12-24): what is still to be read at its end is kept for each pixel all the way, and past so much of it the card works on fewer pixels at once: a step, not a slope.
The near kinds' program held all of the far planet's rules (`litGround`), even for tiles told to have none (`no_planet`), as it never asked the module `planet` for them; it does now (laid in by `tools/today/lean.mjs`,
kept so by a test of `draw`): 5.6 to 4.2 ms on foot, 10.0 to 6.7 from 400 m up. On that step, leaving out one thing alone may give nothing and two together a third: cut the largest first, and time each cut both
alone and with the others (`tools/today/tries.mjs`). A value carried down to the end is dear there: three numbers more took 3 ms.
And its air from high up is read from the far air's picture (`airToSeen`), as the far kinds' is, not summed at each pixel: 8.0 to 5.4 ms from 600 m up.

**Open sea** (`open_sea.wgsl`) is a kind of its own since 2026-12-23: no land shows there, near or far, so none is worked out; its colour is [the sea's](the-sea-seen.md), through the air as
the land's is. `sort` calls a tile so when each pixel asked is water over 3 m deep, away from shores, lamps, and what a page from afar would hold; anything else in it, and it is drawn as before.
**Shallows too, near** (2027-01-01): to 500 m from the eye all water over a metre deep, or a quarter of one where its water is not drawn apart from its bed (`seaFrom_`, farPages.wgsl, which the pixels beside a tile go by too), every pixel of the tile asked, for the land's own points tell its depth there. No farther: past it the planet's relief has land here and there under that water, and tiles cut it in squares.
So is **what [the pages baked for afar](the-land-baked-for-afar.md) hold whole**, since the same day: from orbit each pixel worked out all of its near land, hidden under its page. `sort` asks the page for
each pixel it asks and for the tile's corner beside it (`pagesHold`), so that no edge of what a page holds crosses a tile unseen; the light and the air go by the land's height there as they did.

**What hides its ground whole** (2026-12-23): where bare rock or snow covers it all (`ground.wgsl` `bareAll_`: its lines of rock and of snow told first, its cover rock or ice, its season's snow
with no crowns over it), its meadow and its crowns' colours are not asked for; under snow, nor its rock's bands (`hid_`). Its covers' tones are still: near, rock is part scree, tinted by the soil.

**Only the covers a place has** (2026-12-24): what its grass and its crowns are seen as from afar (`grassSeen.wgsl` `grassed`, `made/crowns` `crownsHere`) is summed over the covers there are there, one after another, one
or two at nearly every place. Written out for each of the fourteen and the eleven, the card held its places for all of them: 0.4 ms of 9 from 12 km up, 0.3 of 6.3 over wooded slopes.

## What is modular

A kind of tile: a bit in `sort.wgsl`, its rows in `programs.txt`, `KINDS`. A ground's number: [a number](../recipes/a-number.md).

**The depth**: so near as 5 cm, over how far it is, in 32 bits; 0 where nothing is (`piece.wgsl` `placed`). One range, from the cockpit to other planets.

## What must hold

- A land comes whole at each place one goes to, however far apart: `a_land_comes_whole_at_each_place_far_apart`.

## Why so

- **The near land is coloured from the packed picture too**, since 2026-12-20 (plan, part 08, 3): by its own triangles it took 9.3 ms standing, of which 7.3 were neither its textures nor their depth. Now, 2560 x 1440, Direct3D 12: standing 9.1 ms where it was 11.0, 300 m up 7.95 where it was 12.2; 1 km up as before. The same pictures: 0.01 to 0.05 of 255 from those before on three worlds, 0.33 % of pixels over 3 at most (the rivers drawn over the near ground come from the packed picture now, a hair coarser).
- **No square is drawn apart for its edges any more**, since 2026-12-20: with one sample a pixel nothing needs it but what a shader asks of a pixel's neighbours (how soft a border between covers is, how fine a texture is read), which across an edge is softer than it should be, for a pixel. `classify`, `edges` and the two programs that drew the land by its own triangles are gone. 1 km up 5.1 ms where it was 7.3; standing 8.7 (9.1), 300 m 7.6 (8.0), 37 km 8.35 (8.6). The pictures: 0.0001 to 0.02 of 255 from those before; 0.05 % of pixels over 12 at most, along near skylines; smoothed over several frames, not to be told by eye at four times their size.

- By tiles in place of one program for all: a third quicker than today's land from 1 to 2.5 km up.
- The nearest the greatest in depth: a 32-bit number is finest near 0, so far land has as much of it as near. Today draws its land twice, in two ranges.
- Marks in the stencil, not a compute pass: the same speed, and no subgroup needed.

## Cost

[The frame list](frame-list.md).

## State

Works: fifteen views, their land made here, within 0.02 of 255 of today's on average by Direct3D 12 (a cold world 0.04, a moon 0.12), 0.06 by Vulkan (0.16). No trees, no things, nor their shadows (phase 4).

# Rivers and lakes, 1: how they are made now

Part of [rivers and lakes](../24-rivers-and-lakes.md). Read in the Rust code on 2026-12-26, from the planet's map down to a pixel; every line here was read in the file it names, none was taken from the older docs. Paths are under `rust/`. A map's cell is some 104 km wide on world 3000 (96 a side of the cube's face); its tiles' four levels have cells of 26 km, 6.5 km, 1.6 km and 407 m.

## In short

A river is **a line with a bed that falls** (worked out on the processor, once a world and once a tile), told to each cell of the map's finest tiles as three numbers a river: how far off its middle is, how wide it is, how high its bed is there. The land near is then pulled down to that bed, and **the water is the land's own height on that line**, less the bank. A lake of the map is a level over the cells of a hollow; a small lake is a disc of its own. Water and land are one sheet of triangles, and the water's edge is found between that sheet's points.

## 1. The map: where water runs (`world/src/map/water.rs`, 14 ms a world)

| Step | Function | What it does |
|---|---|---|
| Runoff | `Run::runoff` | Rain less what the air takes back (`evaporated`, Budyko's curve), only where the summer thaws |
| Which way | `Run::flood` | In from the oceans, each cell reached from the lowest beside it (Barnes' priority flood): every cell gets `down`, the cell its water goes to, and `filled`, the height its hollow is full to. **No water runs uphill here** |
| Meeting | `Run::gather` | Off the hollows each cell turns to one of the lower cells beside it, the steepest most often (`ASIDE`), so that streams meet |
| How much | `Run::flows`, `Run::drains` | Flow (m³/s) and drained land (km²) added down the tree |
| Lakes | `Run::hollows`, `Run::settle` | The cells filled more than 0.5 m over their ground are one hollow each, its level its rim. `settle_one`: under ice, none; fed enough (`SPILLED`), **full and spilling** (`spills`: its rivers' rock builds a plain from its shallows); else **closed** (`closes`: shrunk to the cells its inflow can keep wet, salt; almost none: a salt flat) |

## 2. The map: each river's bed (`world/src/map/valleys.rs`, `valleys_of`, `cut`)

From every mouth up. A cell's bed is `min(ground, max(base + slope × length, ground - deep))`: `base` the bed of the cell below (a lake's level, the sea's), `slope = ks × A^-0.45` (`ks_of`: 30 on plains to 480 in young mountains; A the land drained, m²), `deep` half the relief its mountains allow (`relief_of`), a canyon's own where one is marked. So **a bed never lies under the next one down, unless the ground itself does**. A river's width is `7.2 × Q^0.5` m (`width_of`), its valley's floor ten widths where it runs gently (`floor_of`). Its number (`stem`) is kept down the greatest of those that meet; `phase` counts its bends from its mouth. Its pattern (straight, meandering, braided, several channels) and its mouth (delta, estuary) and fans are `map/shapes.rs` (`pattern`, `mouth`, `fan`).

## 3. A tile: from cells to curves and finer streams (`world/src/tiles/`)

- **Curves** (`chords.rs`, `Cutter::chords`, `Bent::cut`): through each cell a river is a curve from the middle of the cell above, round the cell's own wandering middle (`wanders`: up to 0.3 of a cell aside), to the way out, cut in four straight pieces (`Chord`). Each piece has its bed at both ends: the mean with the cell above, the cell's own, the mean with the cell below (`bed_into`). Beds are straight between.
- **Streams** (`twigs.rs`): two levels under the map's rivers (`TRIBUTARIES`), 26 and 6.5 km apart. A cell's sixteen children each send their water to the neighbour nearer their parent's rivers (`Children::fall`), none crosses another (`meet`). `Twigs::lay` gives each its bed from the one it runs into, upward: `bed_under` in a world's own land (never under its base, falling by `FALLS` of its steady slope at least), its width from the runoff over what it drains. A river that begins where a stream arrives is that stream going on (`feed`).
- **Lists** (`lists.rs`, `Lists::rivers`): the pieces round each cell, four texels a piece, for the rule.

## 4. A tile's rule: valleys cut, rivers told (`world/rules/tile.wgsl`, `tileRivers.wgsl`)

- `groundAt`: the plates' land, raised by `summitOver` (in a world's own land, its summits over its mean), then `carvedAt`: read a little aside (`aside`: noises 30, 8 and 2.5 km long, up to 6, 2 and 0.6 km off, so that no valley runs straight), each piece near gives the lowest the land may be there (`valleys`: its bed, then its floor, then its side's slope). **The land is lowered to that, never raised**: `if (v_low >= g_h) { return; }`.
- `filledAt`, `lakeAt` (`cube.wgsl`): a map's lake is its cells' share between the four cells round a place; the land is pulled down to its floor by that share, its level falls away under the land where the share ends, and the land is held 2 m over it there (the sill).
- `besideOf`, `riverKept`: for the three rivers nearest a cell, **how far off its middle (signed, m), its width and how much of a river it is yet (it grows over 3.5 km from its source, `HEAD`), its bed there to an eighth of a metre, its number**; meanders are added to the distance by its phase.
- `waterOf`: what share of the cell a river covers (`channel`), for the far views.
- A lake district's lakes (the ice's, the frozen ground's) are laid on the processor after the land (`tiles/lakes.rs`, `Lakes::find`, `Lake::on`): each stands or not by its middle, takes one level, fills its hollows and holds the land round it.

## 5. The land near: banks, bed, water (`world/rules/made/pieces.wgsl`, `made/rivers.wgsl`)

`landAt` works out one point of a piece of land.

1. `mapThere` reads the finest tile there, between its cells; `waterThere` (`made/inputs.wgsl`) mixes each river's numbers over the nine cells round it, up to four rivers. Once more a little aside (`bendsAt`, `made/riverBends.wgsl`: six sizes from 2.1 km to 13 m) for the rivers alone: their small bends.
2. `banksAt`: within a river's bed and bank, the map's height is **lowered** to the river's bed line (`min(0, bed - height)`, times how much of a river it is); it comes back over 450 m to 1.9 km. The hills are stilled there (`rises`: back over 800 m and two widths, the finest bumps over 120 m).
3. The relief is laid: `h = banks.x + shored(over, midHere × banks.y, hills.x, hills.y)`, then lava, bumps, frost, craters, glaciers.
4. `waterOn`: the bed is cut into `h` where the river is wide enough for the mesh (`held`: from 1.1 to 2.8 of its points' spacing), as deep as `deepOf` (`0.5 + 0.035 × W` m, 12 at most), banks `bankOf` high. **The water's top is `surface = h - bank`**: the land's own height there. A lake's level wins where it stands higher.
5. `landAt` gives back `max(h, surface)`: **the mesh is the water's top where there is water**, the ground elsewhere. Each point keeps how deep its water is, or how high it stands over it down to 60 m (`waterPacked`, in a square root's steps).

## 6. A pixel: what is drawn

- **A river too narrow for the mesh** is drawn by each pixel from the two rivers its piece's points keep (`riversOver`, `riverLook`: how deep, what share of the pixel its water hides, its bare gravel), on the land as it lies.
- **The edge of still water** is where the depth mixed between a piece's kept points (65 by 65 a piece, twice its mesh's) passes nought (`waterIn_`, `made/inputs.wgsl`); `groundByWater` (`made/nearWaterPaint.wgsl`) paints the wet band, the gravel, the salt, and leaves still water out of faces steeper than some 20 to 37 degrees.
- **Colour** (`waterOver`): a lake as the sea by its depth, a river darker (0.06, 0.16, 0.24), the bed seen through the first metre, brown or black in bogs; ice by the season, snow on it.
- **Light** (`world/rules/sea.wgsl` `seaWaved`): the sea's own waves under 0.45 of its wind, the sky given back. **Nothing moves along a river**: no current, no foam, no falls ([the sea seen](../../../rust/docs/systems/the-sea-seen.md): "not made"; "the water is to be made anew", the owner, 2026-12-25).

## 7. What each distance shows

| From | What draws it |
|---|---|
| On foot to some km | The pieces: bed cut where wide enough, else by the pixel; the nearest two rivers a point |
| Higher | The same rule read into pages for afar (`draw/shaders/pass/baked.wgsl`, `riverCovers_`): a river as the share of a pixel it covers |
| Orbit | The tiles' own share of a cell (`waterOf`), the map's lakes, a district's lakes as a share (`world/rules/fromHigh.wgsl`) |

Sound and walking read the same numbers: `worlds/ground.rs` `Here` (the ground, how deep the water, the nearest river's distance and width).

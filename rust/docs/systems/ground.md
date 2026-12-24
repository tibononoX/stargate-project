# The ground

## Job

The land at a place: how high it stands, the water on it, its climate there, what covers it. What is stood on, landed on, heard underfoot.
**Not its job**: the land as it is drawn, piece by piece (phase 3); the relief's own forms ([relief](relief.md)).

## Owns

- `world/rules/ground.wgsl`
- `world/rules/grassSeen.wgsl`
- `world/rules/soils.wgsl`
- `world/rules/littered.wgsl`
- `world/rules/ice.wgsl`
- `world/tests/soils.rs`
- `world/src/patch/mod.rs`
- `world/src/patch/read.rs`
- `world/src/patch/fires.rs`
- `world/src/patch/held.rs`

**Door**: for whoever stands or lands, `worlds::Ground` ([worlds](worlds.md)): it holds what must be there first. Under it, `world::ground::{one, eight}::State`: `groundHere(e)` leaves `ground_`; `groundCovers(e, wide)` leaves `covered_`, its covers as the grass on it reads them ([grass](grass.md)); `heightAt(e, px)` and `bedAt(e)` the height alone. What it is made of, for its rules and its paint: `raggedAt`, `stonyBy`, `crumbled`, `coverEnds`, `endsWide`, `seepAt` (`soils.wgsl`); its small stones and its moss: `littered`, `litterOver`, `litterLaid`, `mossed` (`littered.wgsl`). What they are given: `patch::Globe` (its `tinted` the sky's, F4), `patch::trees::{tile_at, give}`, `patch::held::Reader`.

Door sum: `54c2ed6b`

## In and out

In: a place as a tile of the trees' lattice and so many cells from its middle; the world's numbers, its map, the map's finest squares round it. Out: m over the tile's level (`level_`: add it in 64 bits); the water's depth (under 0: how far under the ground), its salt, its gravel; °C, m a year; the cover's number (`numbers::covers::COVERS` in that order; `Here` has it by name), how it slopes, how stony it is.

## How it is built

- All is told from a middle near by, in 64 bits (`Globe::land_from`), then worked out in small steps in 32: the ground holds to under a millimetre anywhere on the planet.
- `land_from` is for any patch: a tile of trees now, a piece of the land drawn next.
- What grass makes of the open ground's colour where no blade nor card is drawn (`grassed`, in `grassSeen.wgsl`: the far land and the ground past the grass's cards) is a rule of ours since 2026-12-22, today's moved as it was out of `made/turf`, for [the grass](grass.md)'s maker to make anew.
- **What lies on it too small to be a thing** (`littered.wgsl`, rust-plan/06, 9c x): its small stones, 1 to 12 cm across their half (a stone of 0.3 m and more is a thing of its own: [things drawn](things-drawn.md)), two sizes, one at most to a cell and wholly in it, so that one cell is read for each; few on any ground, more on gravel, under bare rock and where a slope is too stony for soil, none on snow, ice, sand or mud. They stand out by the ground's relief in depth, as the lips of soil do, up to 3.5 cm, sunk and flat, never by its mesh. Its moss, in cushions some 0.7 m wide in patches of 3, where the climate is damp (over 0.7 m of rain a year), on humus and litter most. Told once a pixel (`littered`), none once a pixel is over 6 cm wide; the moss keeps its mean from afar.
- **How ice looks** (`ice.wgsl`, [rust-plan/20, 15](../../../docs/rust-plan/20-the-ground/15-ice.md); it was one flat white): `iceSeen_` is asked wherever a cover or the snow line lays ice, near and far. Over the
  snow line, snow in soft drifts; on a glacier's tongue, bare blue-grey ice in summer, dust in streaks down it, bands of stones along it, crevasses across the way it falls. How bare it is and how far across its tongue
  comes with the land's points, in the place of the water that is not there (`glaciers.wgsl` `iceTold_`, read by `iceRead` in each near pass). The globe asks `iceFar_`: how bare alone, each part gone to its mean.
- What it is made of goes by what made it (`soils.wgsl`; rust-plan/13, N3 and N6): each cover's border follows the land's own bumps of 47, 13 and 3 m, the wetter
  cover further along the hollows (they were smooth lines, the land in round patches); loose stones lie where a slope is too steep for soil and not yet rock, none
  where it lies flat, the same from afar; the patches of humus, gravel and crust crumble at their edges; up close, in the paint alone, a cover's border is broken up from 1.1 m down to 13 cm and is some half a metre wide, both mixed leaf by leaf (`coverEnds`, `endsWide`; ticket 105: an island of grass in a wood was a smooth disc); within 1.8 m over its water the ground is wet and silted.
- `Reader` holds eight of the map's squares, copied beside one another, for one who reads alone: a thread of the pool, the feet. Where a cover begins is judged by the big forms, not by the bumps underfoot.

## What is modular

What more is asked of a place: a field of `Ground_`, filled from what the rules have worked out by then.

## What must hold

- Steep slopes are stony, gentle ones not, and none in the old look: `steep_slopes_are_stony_and_gentle_ones_are_not`.
- The ground is today's at 48 places of each kept world: `a_world_s_ground_is_today_s`.

## Why so

The rule is the drawn land's own (`landAt`): no second writing of it, so the feet and the picture cannot part.

## Cost

2026-12-17, one thread: 15 to 24 us a place with its water, its climate and its covers, one at a time.

## State

Works. With today's own squares, heights under 6 mm from today's; with the Rust's, under 10 cm. Two covers of some 270 differ, both on world 161: there today's processor leaves craters out of the slope that chooses a cover, and today's card counts them. Ours is the card's, which is what is seen.
On a world without water the land is drawn, and stood on, no lower than its old sea's level, as today. Walking on the drawn land's own triangles comes with the pieces (phase 3).

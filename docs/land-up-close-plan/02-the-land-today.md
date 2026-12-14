# The land up close: the land today

Part of [the land up close plan](../LAND_UP_CLOSE_PLAN.md). How Play in 3D's land is made today (2026-12-11, read in the code, after the planet
terrain plan), and what 3.12 and 5.4 find wrong with it. Seed 3000: radius 7,589 km, highest peak 6,316 m, `ridgesOf` 1.26; how mountainous its
land cells are: median 0.09, one in ten over 0.35; 3,901 glacial cells; its map made in 1.2 s.

## Its heights, scale by scale

| Scale | What makes it | Size | Where |
|---|---|---|---|
| The map's first level (globeMap.ts `build`) | Data: plates' wedges, continents, volcanoes, the sea, the glaciers' buzzsaw, rivers, valleys, deep time | 96 cells a face, some 119 km | A worker, 1.2 s |
| Its finer levels 1 to 4 (`tileOf` ⇔ tileGlsl.ts `TILE_FS` ⇔ tileLists.ts) | The same rules at each sample; land raised by `reliefOf(mount)/2`; valleys cut (`valleyAt`), streams only at levels 1 and 2 (some 30 and 7 km cells) | 29.6, 7.4, 1.85, 0.46 km; tiles of 64 cells, 128 held | The card (1 ms a tile and 1.5 to 9 ms of lists) or the processor (55 to 90 ms) |
| The rolling land (`midAt`) and how cut it is (`ruggedAt`) | Noise: ±650 m at 80 to 8.7 km; a 350 km noise and the height; less of it, and of the hills below, towards the sea's level since 2026-12-12 (relief.ts `shored`) | | place.ts ⇔ globeGlsl.ts |
| The trial's own relief (relief.ts) | Noise: fine bumps, hills, uplands and massifs (ridged, 2,500 m × belts), on the planet's sphere | Lattices from 3 m to 9 km | land.ts ⇔ `RELIEF_GLSL` |
| A patch (terrainGlsl.ts `landAt` ⇔ terrain.ts ⇔ land.ts `heightAt` and `groundAt`, the land walked on) | The map read at level min(4, depth/2) + `midAt` + `reliefOf` + bumps; its slopes at twice its resolution | Down to 2.4 m at depth 16 | The card, 16 patches a beat |

Below some 0.5 km everything is relief.ts's noise: the 0.5 to 2 km forms 3.12 asks for fall between the finest tiles and the noise. Finer tiles
(a level 5) have no room: `tileId` packs a face's tiles in 1,024 a side and level 5 needs 1,536, and the tiles' index would grow to some 70 MB.

**What a place knows**: its height, mean warmth (lapsed to the tile's height), rain (with the windward climb), how mountainous (channel 3), and
from the first level alone its season's swing and rain season (`u_climate`, the card) or its Köppen class (the processor). Lost or missing:
`valleyAt` measures each sample's distance to its stream, the stream's bed, floor and side, and throws them away; nothing knows its distance to a
ridge, its rock, strike or dip (2.10 not started), its aspect (the normal is there, unused), its hollowness, the wind on the card.

**The tests that pin it**: terrainStored (seven small worlds' maps and tiles; a change re-stored with `-u`, every player's world moving, seed
3000's gate placed again); cameraPlace (the gate within 1°, `OWN_AT` found again by web/scripts/ownSearch.ts after any change to relief.ts);
cameraLod (a tile's mean within 400 m of the first level's), terrainValleys (tiles' edges equal; means within `reliefOf(1)/3`), terrainGround,
terrainPatch, chartMoves; tileLists.test (`TILE_FS` compile cost: one output a draw, its noises counted: Firefox compiles it in 3 to 9 s).

**What it costs** (phase 8, the owner's card, 1600 × 900): 2.7 ms at the gate, 3.3 in the hills, 3.3 at 1,500 m, 7.0 at 30 km (3.0 without
the per-pixel relief); the worst frames, every piece made again, 4.8 to 5.5 ms. The ground plan's room for "biomes: more plants, kinds of ground,
relief" is 1.5 ms a frame.

## Its ground and its plants

- **One climate near the eye**: within 210 to 400 km of the chart's middle (`HOME`) the land is coloured by `u_here`, the climate there, set
  again at each recentre (past 3 km from the gate, then every 1.5 km): within it only height changes anything, and the lines may step when it is
  set again. Beyond, and from space, the planet's own climate per pixel (the colour's `groundAt`, globeGlsl.ts), moved by noises of its own (±1.5 °C,
  ±45 % of rain, `country`) that the trees' climate (globe.ts `climateAt`) has not, crossfaded by smoothsteps: 5.4's "band of in-between
  tones". The gate's country seen from space is a disc.
- **One palette**: the gate biome's 2D `landCover`, in summer, tinted everywhere; snow a fixed white. `biomeAt` (12 quick biomes on hard
  thresholds) names the gate's biome (place.ts `gameBiome`) and colours the star system's viewer; nothing in Play in 3D is drawn from it.
- **Its lines**: the tree line a fade over some 460 m of height (summer 7 to 10 °C, not the growing season's 6.4); the rock line crisp at a 4 °C
  summer, ragged by noise; bare rock where steep, by a rule that takes almost any slope 2.5 km up; snow crisp at a −1 °C summer, perennial only.
  None of them on the ground within 130 m: no snow or rock underfoot.
- **Nothing uses** aspect, wetness, hollows, rivers' ribbons, coasts' zones, patches of ages or fire. Every pattern is a noise blind to valleys
  and ridges. One material a spot only in `nearGround`'s strewn shapes; `farLand` and `groundAt` blend.
- **Trees**: four species (oak, beech, birch, spruce, three of each), chosen by a 60 m noise, not by climate; density by the woods share × climate,
  thinning at random toward the tree line, never shrinking; no clusters but the woods' own noise; "never on one another" kept within a 40 m piece
  only. Full trees to 30 m, a middle level to 70, impostors to 2.1 km, then painted tops: the near woods' brown floor against the far woods'
  green tops from the air (GROUND_PLAN). (All of it redone on 2026-12-12: part 12.)

## What 3.12 and 5.4 find wrong with it

1. **The near relief is blind to its valleys**: `landAt` adds `midAt` and the massifs everywhere, so massifs stand on valley floors, poke
   through lakes, and a drawn river climbs and falls along its course (a colour, not a height). 3.12's rule 1 and "every place drains" broken.
   The massifs' noise is all above zero (a mean of some 0.58 × 2,500 m × belts, up to 1.8 km on seed 3000), the hills' a little (some +64 m);
   the uplands' is even about zero. Masking the massifs changes real heights.
2. **Slopes spread evenly, far past the material's angle**: measured on relief.ts alone, from 0.1 % over 25° on a plain to 65 % over 45° where
   the belts are 2 (up to 82°). No talus, no cliffs by rock, no rock grain. Crests are ridged noise everywhere alike; nothing sharpens a ridge.
3. **No 0.5 to 2 km forms**: no cirques, arêtes, horns, cols, hanging valleys, moraines, scree cones, couloirs, cornices, avalanche paths; rocks
   placed by a 26 m noise, never by cliff or gully. Fans exist only at ranges' feet (shapes.ts `FAN`, a kilometre and more), not where side
   valleys open.
4. **Biomes crossfaded, in a disc of one climate**; no suitability, no mosaic, no patches, no sharp edges where nature's are sharp.
5. **Plants that only thin at random**: no size by suitability, no tree islands, no krummholz, no dry-land bands, species blind to climate.
6. **No measures**: no slope histogram, prominence, drainage, transition widths, cover histograms; Play in 3D fixed to seed 3000, no way to go
   to a place by latitude and longitude, no timer of its own on the card.

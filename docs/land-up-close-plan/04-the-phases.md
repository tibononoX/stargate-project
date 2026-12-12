# The land up close: the phases

Part of [the land up close plan](../LAND_UP_CLOSE_PLAN.md). One at a time, each with the owner's OK and its share of the 1.5 ms (03-the-design.md);
each ends on the shots (01-the-targets.md), magnified against the "never" list from phase 3 on, its figures and gpucheck's gaps, and a "Done"
written here as the planet terrain plan's are. The decisions D1 to D14 are in 05-decisions-and-risks.md; figures the research does not give are
the owner's (D10).

0. **The measures and the shots.** Every later phase judged on the same views and numbers, taken before anything moves.
   Builds: in Play in 3D (admins), `?seed=` (read from the address before the modules that bake the planet's radius into their shaders load, and
   kept out of the tests' way) and `?at=latitude,longitude`; `?shot` (waits until its tiles and patches are made); `?timing` (the card's own timer:
   the whole draw, as the planet terrain's phase 8 timed it, and the land's draws apart, in the debug figures); `?show=cover` (`?tint` is taken).
   shotPlaces.ts finding the shots' kinds of place on a world's map; scripts/bench/landShots.ps1 (headless Edge on the owner's card: each place on
   the ground, 1 km up, 10 km up and 50 km off, at fixed hour, day, weather and season) into bench-results/land/ (kept out of git); scripts/bench/
   gpucheck.ps1; a contact sheet setting two runs side by side, in the hub. Gauges in web/test: the slopes' histogram per material; the relief's
   spread in 100 m windows; steepest descent from a thousand places; rivers' profiles; prominence and isolation over real ranges on the land walked
   on, with Earth's by kind of range as a table beside them; cover shares; the share of boundaries within 10° of east-west and their straightness.
   shaderCost.test reading camera/'s shaders too (`*Glsl.ts`, glTiles' `u_zero` excepted); Firefox's compile times timed in Floorp. The salts
   written into the terrain rules.
   Checked: the gauges right on made-up land (a 33° cone's slopes peak at 33°, two peaks give their known prominences); the land today's
   histogram (02-the-land-today.md) found again; two runs giving the same shots; each kind of place found on seed 3000 and the stored worlds, or
   said missing; phase 8's 2.7, 3.3, 3.3 and 7.0 ms found again within 10 %.
   Waits on: D1, D5.
   **Done** (2026-12-11): planet.ts reads `?seed=` (the World section's own field opens another); `?at=latitude,longitude` (globe.ts
   `chartOfLatLon`, `latLonAt`; "On the planet" in the debug figures), flying heights after a jump over the land there; `?timing` (cardTimer.ts:
   the whole draw on even frames, the land's draws on odd ones, and how long the programs took to be ready); `?shot` (`landShot`: ready once
   nothing of the land is waiting for 30 beats; `landShot.go` to jump without reloading). shotPlaces.ts finds 15 of the 16 kinds on worlds 3000, 7
   and 114 (web/scripts/landPlaces.ts); none has a hollow among hills a first-level cell can show: phase 1's hollows will. gauges.ts (slopes,
   spread, descent and pits, prominence and isolation), checked on made-up land (test/landGauges.test.ts); web/scripts/landStats.ts measures Play
   in 3D's land with them, its finer levels made on the processor. scripts/bench/landShots.mjs shoots a built copy (web/vite.land.config.ts, port
   5184: the dev server's reloads never touch a run) into bench-results/land/ with its contact sheet, index.html (not a site tool: a page beside
   the shots). shaderCost.test reads camera/'s shaders too. The salts 2090 to 2099 written into the terrain rules, salts.ts and its test.
   The land today, world 3000 (landStats; 2 km squares every 4 m, 300 descents over 4 km, peaks over 24 km every 100 m):
   **Reviewed** (2026-12-11): the baseline's air shots were all over the gate's own country (a jump while flying kept its craft where it was:
   fixed in CameraTrial.tsx), so its air figures compare with nothing; the shots now fly to their places, at a fixed moment (`now`), each place
   at its own morning, in clear weather, from the built copy. Run phase5-fixed (world 3000, 1600 × 900): the land 4 to 9 ms 1 km up, 9.4 to 20 ms
   10 km up over a range, 7.8 to 16.6 ms from 50 km off; on the ground, where both runs have it, 0.4 to 2.1 ms more than phase 0 (the tree line
   3.35 → 5.50 ms). The forest-tundra and the inland water are still never made (as in phase 0).

   | Place | Slopes' peak | Over 35° / 45° | Steepest | Spread, gentle / steep | Descents in pits over 3 m | Isolation ÷ prominence |
   |---|---|---|---|---|---|---|
   | The gate | 7.5° | 0 / 0 % | 32° | 1.7 / 1.5 m | 24 % | 48 |
   | Glaciated range | 22.5° | 7 / 0.7 % | 56° | 2.7 / 2.3 m | 48 % | 12 |
   | Dry range | 37.5° | 51 / 22 % | 67° | 4.4 / 4.6 m | 80 % | 6.3 |
   | Wet range | 52.5° | 68 / 46 % | 74° | 3.4 / 4.7 m | 72 % | 7.3 |
   | Cold dry range | 52.5° | 75 / 55 % | 74° | 6.5 / 4.9 m | 68 % | 6.8 |
   | Tree line | 47.5° | 74 / 50 % | 72° | 5.9 / 5.2 m | 75 % | 6.5 |

   So: slopes far past any material's angle, roughness blind to slope, and most of the land not draining. Earth's prominence and isolation by
   kind of range are not yet gathered (no source found that gives their distributions: Kirmse and de Ferranti 2017 computed them for every
   peak, their data to be read): D12 waits on them. Not measured: Firefox's compile times (`?timing` shows when the programs were ready: open
   it in Floorp).

1. **What the tiles know; one climate a place.** The land coloured by its own place's climate everywhere, from space to the boots: no disc of
   the gate's country, no step at a recentre, the colour and the trees on one climate, snow and rock underfoot where they are seen from afar.
   No height moves.
   Builds: SHAPE (a third tile draw, `compareShapes`), its hollow by a flood per tile; the patch atlas's spare half (T0, rain, SHAPE), the piece's
   size in glTerrain.ts and the Graphics "?" from it; `HOME`, `u_here` and the colour `groundAt`'s own noises no longer colour the land (kept, if
   kept, in the climate both read: globe.ts `climateAt`); `nearGround` choosing the same material as `farLand`; `?show=shape`; the far shader's
   samplers counted. The stored copy gains SHAPE (re-stored with `-u`; no height in it moves).
   Checked: `compareShapes` and the atlas read back; the colour at a place the same whatever the chart's middle (chartMoves) and at every preset;
   painted woods and standing trees on the same side of every line; the shots at 30 km and on foot at a snow line; its 0.1 ms.
   Waits on: D4, D6.
   **Done** (2026-12-11): the patch maker's pass 0 writes each vertex's climate beside its heights (terrainGlsl.ts: its warmth brought to the
   sea's level and its rain, as halves; the atlas RGBA32UI, glTerrain.ts `PIECE_BYTES` some 37 kB a piece, the Graphics "?" from it), the terrain's
   vertices pass it on (`v_climate`), and the far land's woods, bare rock and snow go by it at each pixel's own height (glTrial.ts `ownClimate`,
   `linesAt`): no climate of the gate's country any more, nor a step when the chart moves. The planet's own colour (globeGlsl.ts `groundAt`) and the
   3D planet viewer's (system/surface.ts) lost their own noises over warmth and rain: the trees' climate (globe.ts climateAt) is theirs. The ground
   at one's feet takes the far land's lines (`nearGround`: grit and stones over rock, snow), and the grass none there (turf.ts). Its palette is still
   the gate biome's: phase 3's. Left to phase 2, where it is first used: the tiles' shape (SHAPE); its hollows with it. Checked: the land's tests
   (134), the gate as it was, world 3000's glaciated range on foot and from above; not yet timed against phase 0 (the next shots).

2. **Relief from water, at its material's angle.** Rivers in their valleys, smooth valley floors, sharp crests, every place draining, slopes
   gathering just under their material's angle instead of spreading to 80°. The first move of the worlds.
   Builds: `midAt` in the map's frame, read into the tiles before their cut, `midShift` gone, the gate's flatness judged on the tiles; the massifs'
   and hills' means kept in the patch, the rest masked by valley-ness and sharpened by ridge-ness; relief.ts's octaves held to `ANGLE` by their
   own slopes, `FINER_GLSL`'s normals from them; roughness by height and slope; the rock and snow lines' slope rule tuned again on the new land;
   the 3D planet viewer's texts about the rolling land read again (made.ts `how`).
   Checked: each material's histogram peaking just under its own angle, the steepest few kept to rock (the shares the owner's); the relief's
   spread rising with height and slope, lowest where soil lies; steepest descent from a thousand places reaching a stream or a lake with no pit
   deeper than the fine bumps; along 50 rivers on seeds 3000, 7 and 42 the ground never rising downstream, no lake pierced; crests sharper than
   floors; prominence and isolation measured again against Earth's; terrainValleys, cameraLod, terrainPatch, terrainGround, chartMoves;
   terrainStored re-stored, every world's gate placed again, a new `OWN_AT`, cameraPlace; `compareTerrain`; the ranges' shots; its 0.4 ms.
   Waits on: D2, D10, D14.
   **Done** (2026-12-11), in part:
   - **Slopes held** (relief.ts `heldRelief`, `heldFine`; GLSL reliefOf, fineOf; land.ts `ownAt`): the relief's value noise with its own slopes
     (exact: checked against finite differences); each size's rise about its mean times 1 / (1 + 10 × the coarser sizes' own slopes², summed)
     (`HOLD`; their summed slope's way turns at once over a crest and held so, it stepped into cliffs). Its means kept (1,508 m a massif, measured).
     The gate's flatness worked out on a grid of how mountainous and cut its land is (land.ts `steepest`): its relief is no sum of its parts any
     more. ownSearch.ts searches the held relief; the gate's spot (`OWN_AT`) kept: it passes every test, and placement wants gates only where
     the land is under 1°. No world moved: the map and its tiles are as they were.
   - **Valley floors smoothed** (relief.ts `SHAPE`, `shapeFrom`, `floored`; GLSL shapeOf in the patch maker; globe.ts `shapeAt`): where a place
     lies among its map's own land 900 m round it, six ways (its height under their mean: a floor from 30 m, wholly from 230; over it, a ridge;
     closed all round, a hollow's depth); on a floor its relief's sizes under a kilometre keep 15 % of their rise. Kept for each vertex in the
     patch atlas's last word (a byte each) for phase 4; the per-pixel relief smoothed by it too. Not the massifs' broad swells: times so much
     rise, the card's 32-bit ring put metres between its land and the processor's (2.7 m at depth 14 measured, 16 cm now); they go into the
     tiles before their valleys are cut, with the rolling land (`midAt`), at phase 7's cutover.
   - **Bare rock by slope retuned** (relief.ts `STEEP_ROCK`): steeper than some 36°, a little less steep higher up; before, any slope 2.5 km up.
   Measured (landStats, world 3000; phase 0's figures before the arrows):

   | Place | Slopes' peak | Over 45° | Steepest | Descents in pits over 3 m |
   |---|---|---|---|---|
   | Glaciated range | 22.5 → 17.5° | 0.7 → 0 % | 56 → 45° | 48 → 39 % |
   | Dry range | 37.5 → 17.5° | 22 → 0 % | 67 → 45° | 80 → 69 % |
   | Wet range | 52.5 → 22.5° | 46 → 12 % | 74 → 76° | 72 → 44 % |
   | Cold dry range | 52.5 → 22.5° | 55 → 0 % | 74 → 43° | 68 → 52 % |
   | Tree line | 47.5 → 37.5° | 50 → 18 % | 72 → 57° | 75 → 42 % |

   **Reviewed** (2026-12-11, a review of phases 0 to 5 by four readers, each checked by a sceptic): the sizes now held in their order, each by the
   larger ones only (the 860 m crests had been held by the 620 m hills' slopes, the 340 m by the 210 m'); the ring round a place a true hexagon
   (two of its six ways had folded onto the place within some thousand km of the gate: no hollows there, floors weaker); the leaf's `whole` from
   all seven of its reads; the 3D planet viewer's relief held as the sky's is (relief.ts `reliefAt`); bare rock's height over the sea everywhere
   (globeGlsl.ts `steepOver`, `u_sea`: it was over the gate's ground in Play in 3D). After them (landStats, world 3000): glaciated 17.5°, 0 %
   over 45°, 45 % pits; dry 17.5°, 0 %, 66 %; wet 27.5°, 12 %, 46 %; cold dry 32.5°, 0 %, 49 %; tree line 37.5°, 17 %, 46 %. Card against
   processor (`compareTerrain`): 1 cm at depth 16, 11 cm at depth 14; 4.9 m and 10.2 m at depths 12 and 10, their worst a few tens of metres
   from the eye, where the card draws depth 16 pieces.
   **Fixed** (2026-12-11): the ridges whose skyline stepped in regular teeth, a mesh spacing apart (the tree line from 1 km up; the glaciated
   range's stairs from 10 km up are the map's, below). The exact land there, read by the processor, has a smooth skyline: the teeth were its crests' sharp lines sampled by
   the grid, a vertex on the line and the next off it wherever one runs along a diagonal. The hold made them show, its crests long and clean,
   nothing finer on them. Each crest is now rounded over some 1.3 spacings of the piece that draws it, never over more than a tenth of its own
   size, or it lost much of its height where its noise is still whole (relief.ts `CREASE`, the processor and the card alike), measured along
   its noise's slope at the point itself (a warped crest's through the warp, as the hold reads it); its height only: rounding its slope too let
   the finer sizes back onto the crests' tops, larger teeth. Teeth some three times smaller up close, twice where pieces are 200 m apart
   (test/landRelief.test.ts), about a pixel in the shots; ridge tops lower by some two thirds of a spacing times their slope (1.2 m on average
   at 50 m spacings, 7.5 m at 200 m), growing back as one comes near. A review (each finding checked by a sceptic) had the width read through
   the warp, the walked-on test made able to fail, and the figures here measured, not reckoned. Card against processor at the tree line, 1 km
   up, before the warp was taken in, worst (mean), before and after: depth 13, 0.23 (0.04) and 12 m (0.2); 12, 2.7 (0.07) and 36 m (0.9); 11, 2.8 (0.3)
   and 67 m (2.6); 10, 4.7 (0.6) and 145 m (6.3). The land walked on (depth 16, no fading) is unchanged. `compareTerrain` now reads the pieces
   nearest the eye (after a jump it read those still held round the gate, thousands of km off, against a chart stretched there).
   **Fixed** the same day, found while testing it: the land stepped. The uplands' two crests were held by the slope of their sum, whose way
   turns at one's crest and not at the other's, so the hold jumped there and the land with it: 23 steps in 100 km of lines across full massifs
   on full uplands, by up to 20 m (25 m over 600 km of others). Each crest is held by its own slope now, as the hold's rule says (relief.ts `heldRelief`, GLSL `reliefOf`;
   test/landRelief.test.ts finds none, and found the 23). Over the same ground the two differ by 0.2 m at the median. But the gate's own ground
   is judged on this relief: world 3000's gate moved 2.4° (latitude -11.83 to -12.39, facing another way), and with it the relief round every
   range, laid from the gate (D2: worlds may move). landStats then, other ground, not the fix (glaciated, dry, wet, cold dry, tree line): slopes'
   peak 27.5, 37.5, 32.5, 22.5, 22.5°; over 45° 0, 2.4, 11.4, 0, 11.5 %; steepest 44, 52, 71, 46, 58°; pits 50, 63, 66, 64, 87 %.
   **Open**: steep flanks also step, along straight lines a few hundred metres apart (the tree line's left peak from 1 km up; the glaciated
   range's long ridge from 10 km up, in stairs). Not the crests (rounding them three times as much changes nothing there; blending the map's
   points by a smoothstep instead reshapes those stairs and nothing else; to phase 7, the owner's decision): the map's finest level is read between its points in straight
   lines (terrainGlsl.ts `mapOf`, `mapExact`; lod.ts the same), so a valley's side folds along its cells' edges, and the grid samples the folds
   as it did the crests. A smooth read of the map's heights (bicubic, on both: four times the reads where pieces are made, every valley a
   little softer) is the owner's call, with phase 7's height cutover.

   The wet range's 76° are the tiles' own valley walls, not the relief (most of them heaps under hanging streams, gone since 2026-12-12: part 06, phase 7). Card against processor: 16 cm at depth 14 (4 cm without the floors),
   the coarser depths as before (what their spacing fades). Not done, to phase 7 with the height cutover: the rolling land and the massifs'
   swells into the tiles before their valleys are cut (rivers still ride over them), ridges sharpened by ridge-ness, roughness rising with
   height (its spread is still the same on gentle and steep ground), every place draining.

3. **One ground a spot, in every season.** Biomes meeting as 5.4 says: widths from the gradient, crisp choices, no band of in-between tones;
   each biome's own tones in all its seasons; the tree line where the growing season's warmth is 6.4 °C.
   Builds: cover.ts `coverAt` ⇔ `COVER_GLSL` (margins, choice, materials, `compareCover`), slope and aspect read at a fixed scale; the ground cover's
   sigmoid set ahead of the canopy's; `TONES` by biome and season, picked by the day; the tree line at the growing season's 6.4 °C (its warmth
   from T0, the lapse and the year's swing: over the part of the year above freezing, a sine's mean, m + A · sin t₀ / t₀ with
   cos t₀ = (0.9 °C − m) / A), higher by hundreds of metres on great masses of mountains (by the land's mean height within some tens of km:
   the figures the owner's), `biomeAt`'s forest edge moved with it; globeGlsl.ts `groundAt`, `farLand`, `nearGround` and placement through it;
   footsteps by `coverAt`'s material (the sound rule); the backlog's "each world's own biomes far from the gate" leaves the backlog.
   Checked: the margins' signs and `biomeAt` the same on every map cell's mean climate, without local shifts; within the gate's apron the most
   suitable; over 1 km², each biome's share its normalised suitability ± 5 %; the growing season's warmth at the tree line 6.4 ± 0.7 °C over every
   range of seed 3000 and the stored worlds; every transition's width against its tolerance over its gradient; the boundaries' gauge (none along
   latitude); `compareCover`; the same at every preset; the shots at 30 km, 1 km, and on foot at a tree line and a snow line, in each season;
   footsteps; its 0.3 ms with phase 4's; Firefox's compile time.
   Waits on: D3, D5, D7.
   **Done** (2026-12-11), in part: cover.ts `coverWeights` ⇔ GLSL coverWeights: `biomeAt`'s land thresholds, each moved by the choosing field
   (look.ts `choice`, three sizes, its salt `SALTS.choice`) within its tolerance (1.5 °C, 20 % of the rain over the dry edge): one cover a spot, its
   border a pixel wide on the card (so from afar, where a pixel holds both, their mixture), crisp on the processor. Woods where the growing
   season's warmth (`growingWarmth`) reaches 6.4 °C and the rain 1.88 times the dry edge, higher on great masses (the mass effect: 300 m of
   summer warmth, some 535 m of tree line). Each cover's tones (its plants, canopy, soil) the 2D game's biome's in each of its seasons (shared
   landCover; forest, taiga, tundra and savanna by their seasonal variants), between them by where the year is (shared yearPhase), the south half
   a year on, the two halves blended within some 3° of the equator: `u_tones`, 60 colours (the far land's shader has no texture unit left: 16
   used). In the cold season, snow where the season's warmth is under freezing, ragged by the field, half as much seen on a canopy. The far land
   (glTrial.ts `coversHere`, farLand) and the ground at one's feet (nearGround) in their cover's tones; trees and far trees stand where the cover
   is woods (land.ts `woodedAt`: a savanna's a quarter), so the painted woods and the trees agree. `biomeAt` unchanged: the 2D game's biomes and
   the gates' stay; it and the cover agree but at the tree line (test/landCover.test.ts: 90 % of climates away from it). Checked
   (landCover.test): crisp, one cover a spot; a border twice as wide where the climate changes half as fast (exactly its tolerance over the
   gradient); the tree line at 6.4 ± 0.7 °C of growing season; the south's tones the north's half a year on. Not done: the planet seen from
   space (globeGlsl.ts `groundAt`, the 3D planet viewer's surface.ts) keeps its own look by the same climate; the mass effect on the card
   (no belts there yet: 0 both sides); footsteps by cover. Seen: world 3000's gate's country green by its own climate (the salt flat's beige
   gone). Known before this phase: some far jumps draw no land (world 3000's forest-tundra, in phase 0's shots too).
   **Reviewed** (2026-12-11): the climate's year read aside on the card as the trees read it (at the far land's vertices, terrainGlsl.ts `v_k`:
   it had been read straight, 2 % of the land choosing other covers for its paint and its trees); a world without seasons (its axis tilted under
   3°, shared `seasonAt`) holds its summer; tundra's and taiga's winters without the 2D game's snow ('lakes', 'thaw'): snow lies by the
   temperature alone; the seasons lag the sun by the calendar's 0.12 of a year (shared `LAG`); the season's snow at one's feet and on the
   grass's blades too (turf.ts `u_drop`); the old ring mesh (`?terrain=old`) its old look, its trees the old rule (land.ts `oldLand`).
   **Its cost, over its share**: the covers take 0.69 ms a frame at the gate 1 km up in the browser pane (1078 × 653: 2.93 → 3.62 ms; 0.83
   before they were made cheaper: plain floats for the weights, one cover's tones where a spot is one cover, one hemisphere's, the stone shared,
   the field's finest size dropped where a pixel is wider than it). Their share (phases 3 and 4) was 0.3 ms at 1600 × 900, some 0.15 ms there:
   some four and a half times over. The field alone is 0.16 ms. The cut proposed: the climate's parts worked out at the vertices, the field
   made once a piece into the atlas (its own and its parent's, as the heights are), the pixel left only the borders and the tones. The owner
   decides before phase 6 (the plan's rule: a phase over its share is cut down before the next one starts).
   **Measured side by side** (2026-12-11, the owner asked to see it before choosing; scripts/bench/landShots.mjs `covers`, Play in 3D's
   ?landtrials, bench-results/land/covers-cut): 52 views at 1600 by 900 on the owner's RTX 4060 Ti, each program timed twice in turn on the same
   land and frames. The land a frame, on average: 11.18 ms as it is; 11.20 with the field worked out at the vertices each frame (far off,
   more vertices than pixels: no gain); 11.32 with two covers a border too (none); 10.79 with no field at all, the most the cut could save,
   the field kept with the heights once a piece: 0.39 ms (0.2 to 0.7 a view). Seen: from 10 km up the covers' borders lose their raggedness
   and the smallest patches go, round and smooth. Ten views take more than a frame of 60 a second (16.7 ms), every one of them 10 km up
   (the land 15 to 26 ms there, 19.7 on average), cut or not: the covers are not what keeps it from 60 a second.

Phases 4 to 8: [06-phases-4-to-8.md](06-phases-4-to-8.md).

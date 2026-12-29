# The map's tiles

## Job

The map's finer levels, a tile of 64 by 64 cells at a time, four levels down to some half a kilometre a cell (a small moon fewer: `finest`): what each tile is worked out from, then its land and its water.
**Not its job**: the map itself ([a planet's map](a-planets-map.md)); what roughens its ridges and the hills between these cells ([relief](relief.md)); which tiles are wanted, and keeping them (who asks).

## Owns

- `world/src/tiles/*`
- `world/rules/tile.wgsl`
- `world/rules/tileNumbers.wgsl`
- `world/rules/tilePlates.wgsl`
- `world/rules/tileRivers.wgsl`
- `world/rules/tileShapes.wgsl`
- `world/rules/cube.wgsl`
- `world/rules/noise.wgsl`
- `world/tests/tiles.rs`
- `world/tests/tile_lists.rs`
- `world/tests/levels.rs`
- `world/tests/lakes.rs`
- `world/tests/tile_parts.rs`
- `world/tests/edges.rs`
- `world/tests/rivers.rs`
- `world/tests/shores.rs`

**Door**: `Planes::new` once a world (its `levels`' `kept`: where its coarse tiles' heights are kept from one start to the next, [a world's load](a-worlds-load.md)); `make` a tile (`held`: its levels one land; by its own rule alone without), or `set_up` for its numbers and lists alone; `TileKey`, `Lists`, `TileNumbers`; `finest::Underfoot`, the finest level's ground as the gate's place asks it, `finest::Afar`, a level's own ground at a place, and how it leans there (`leans`), for who looks far over it; `finest`, how many levels a world has; `courses::courses` (`Course`, `Of`): the lines its great rivers and its ranges run along, for the names laid on them ([places](the-jumpers-hud-places.md)).

Door sum: `8544d629`

## In and out

In: a world's map and plan, its `Planes`, a key (level 1 to 4, face, along, down). `Lists` and `TileNumbers` are the caller's, one of each a thread, filled again. Out, 66 by 66 cells, one more all round than the tile's: `land`, height (m over the sea), warmth (°C), rain (m a year), mountains; `water`, its surface (m),
how much of it a river covers, its salt, its gravel, then the same room again for each of the three rivers beside a cell: how far off (m), how wide, its bed, which it is (past its mouth: as high as the one it runs into, and gone where that one turns away, `tileRivers.wgsl` `pastIt_`). Under each bed, six bits of room: the first's, how far the land's relief is let be by the map's lakes, a 63rd at a time; the second's, its lake district's share of lake (to 0.126, a 63rd of it at a time), the third's its kind (1 the ice's, 2 the frozen ground's): what the near land draws its smallest lakes by (9b, q, `meres.wgsl`). And `lies`: the way up the land's slope there (three numbers, the map's frame, rise over run; out of the ground, which a slope never is, how high the place stands over its stream's bed, km) and what share of its side's climb that is (0 on the bed, 1 from half way up): what the relief goes by (`overBeds.wgsl`), on the card a layer more a square. And `runs`: how far the water of each of the three rivers has still to go and how it falls, a number a river (`tileRivers.wgsl` `runsKept`), on the card another layer; read by the processor alone so far ([worlds](worlds.md), `Ground::runs`).

## How it is built

1. `Planes`: the map's six planes as the rule reads them, where each cell's river wanders, all its small volcanoes: worked out once, changed by nobody, read by any number of threads.
   Its rivers' beds among them (`beds.rs`, 2026-12-26, rust-plan/24, RW1). A map's river has a height a cell, 104 km wide, mixed evenly from one to the next: where a range or a coast ends within one, the land it really crosses lies hundreds of metres under that, and
   its water stood on a dike there or hung over the sea. So each river's four pieces through a cell are asked for their land at eight places each, as the tiles' own rule has it before any valley is cut (`bareAt`), and its bed comes down until it lies 4 m under it all along, still
   falling the whole way, never under the lake or the mouth it ends in. Of two on their way to one mouth, the one stands over the other by a twentieth of what lies between them at the most (`side_by_side`, 2026-12-27). A tile held to today's keeps the map's own beds.
   A river that ends in a lake goes on to the middle of the lake's cell, under its water, as one does past its mouth into the sea (`Cutter::chords`, 2026-12-26, RW2): lakes stand off their cells' edges, and it ended halfway, on dry land. What lowers the land once its
   valleys are cut (old shorelines, a megaflood's channels) fades out towards the bed of the stream whose valley a place is in (`letCut_` in `rules/tile.wgsl`): anything new cut after `carvedAt` goes by it too. A great lake's shore does not (`shoredAt`, 2026-12-27): it lowers all the land by it alike, its streams' too, since `v_foot` jumps where another stream is the nearest.
2. `set_up`: which of the map's cells, and of its streams' cells, the tile's own may fall in once led aside; for each of those the pieces of river round it; the volcanoes, fans and mouths that reach the tile. All in one list, four numbers at a time, its beginnings in `Tile_`.
3. Streams (`Twigs`): two levels under the map's rivers. A cell's sixteen children each send their water to the one beside it nearer their parent's rivers; none crosses another river; one that meets a river's source goes on as it.
   **A world's own mountains are what its streams leave** (rust-plan/18, A5): the land stands over the nearest stream's bed by how far it is, up to the slope its rock holds and no steeper, up to the summit its map tells of (`map/valleys.rs`: `summit_over`, `bed_under`, `wall_of`), so a ridge is where the sides of two streams meet: the divide between them. By two sizes of stream, 26 and 6.5 km apart; a third, 1.6 km apart, stood in teeth. A stream begins some half of its relief under its summits (`BEGINS`: less, and the valleys' sides are too gentle to be seen from above), and always falls to the one it runs into (`FALLS`: level with it, it lay in basins one after another). A stream near its parent's edge joins a nearer river over that edge (`OVER`), or every divide had followed the cells' rows. A valley's foot is round over a cell and a half and more, by its floor's width.
   **They go along the mountains** (rust-plan/18, A6): a length across a range counts for up to 1.8 of itself to a stream that looks for its way or its river, one along it for a fifth (`GRAIN`, `far`; which way it lies: `MapPlan::grain`, [the map](a-planets-map.md)). So long valleys and ridges lie with their range and bend with it; the map's own rivers, 104 km apart, do not, and cross it through gaps. A stream wanders up to 0.42 of a cell off its cell's middle there (`WANDERS`; 0.3 where a tile is held to today's): by less, valleys lay along the cells' rows.
   **None over its land, none over another** (2026-12-26, RW1): a stream's bed lies 4 m under its land at four places along it, that land as the valleys of the rivers round it leave it (`Children::lets`, `beside.rs` `left_by`); one whose land lies over 20 m under what it would run into has no
   water, nor those that run into it (`HUNG`: 6 % fewer streams on world 3000). None runs further than its cell is told by the squares round it: it goes by its neighbours to a river near enough (`Children::shortened`, `Spot::tells`). One may still end up to 1.45 cells from its own cell's middle (`TOLD`), so a cell's list holds, besides those of the nine round it, those of the sixteen two off that end within half a cell of it (`lists.rs` `around`, `BY`): told by the nine alone, a valley ended in a scarp 200 m high where the last cell that knew it did (ticket 203). One that a lower one of its level crosses, told by the cell beside it, or a greater one, runs into it there, and begins again some 400 m beyond; one that hangs over another's valley, by over 3 m, runs down that valley's side in a gully and over its floor into it (`hung_over`), and begins again past it (`Twigs::part`: each part above has a number of its own, by which those that run into that very part name it, `number_at`).
   **How far its water has still to go** (`Chord::far`, 2026-12-26, RW3): from a piece's lower end along the line of its river, then of the one that runs into, to the sea, or to the middle of a lake with no way out, through the lakes on the way. A map's rivers' are told once a world (`beds.rs` `to_go`), a stream's from the nearest place on the one it joins (`Twigs::lay`). Along the line on the map: the bends one walks are up to a tenth longer.
   **Past a corner sharper than a right angle all lies on its outer side** (`Chord::turns`, `outer`, 2026-12-27): each piece tells it for both its ends. By the pieces' own lines gone on, cells side
   by side out there had the river on either hand, hundreds of metres off, and the near land drew one between them. One that runs into another there, from out there, goes on under it for a cell or so (`Chord::whole`): straight on it never crossed it, and ran on into the grass.
   Each stream's number says where its cell lies among twelve by twelve (`Spot::number`, under `STREAMS_NUMBERS`; the map's rivers' above): by a hash two near one another had the same now and then, and each was told the other's bed.
4. The rule, `world/rules/tile.wgsl`, eight cells at once: the plates again with finer noises, the sea, the volcanoes, the valleys cut in, lakes, deltas, benches; then the rivers beside. A small moon's cells: its shape alone (`rockAt`), its heights over its lowest place.
5. A world's own new land (`Facts::ranges`; not one held to today's) is one land at every level (`levels.rs`; rust-plan/13, step 1; the owner, 2026-12-22: "There is still that weird issue where coastlines changes A LOT from further away"): each cell is the mean of its sixteen of the next level.
   - The second level is the root, the coarsest whose lists hold all its world's streams (`lay`'s `next`: a tile's lists with what the next level first shows). A cell is what its rule says at its middle, but where the land bends within it (a shelf's brink, a coast, a gorge: `BENDS`), whose middle is not its mean: there it is the mean of the third level's sixteen in it, each read finer in its turn where it bends.
   - The first level is the mean of the second's, all of them worked out, once a world and only where it is drawn.
   - The third and the fourth are worked out in the same way, then given what their parent has over their own mean (`hold`): first where they are steep, a quarter of a cell's step at most (`TAKES`), the rest laid over them smoothly, a parabola across each parent that meets the next one's (`SHARES`). A lake's cells take none at any level, nor at the finest the cells by a river's bed, less and less up to two and a half cells off it: those stand where the map has them. In mountains a parent, which knows none of their valleys, is only held near its cells' mean (`near`: 350 m at a sixth of mountains, not at all from a third on; never by a coast, which is where both have it: a mountain of 1,300 m by the sea whose parent told 107 was held to it, ticket 178): held closer, a valley's floor, which falls some metres a km, was moved by a hundred and held hollows all along it; held to 350 m in the highest too, what was over was taken by the few cells a gorge left free, which stood in blocks along it. No cell ends over 500 m past its own height and those of the nine parents round it (`AWAY`): under 300 m of sea a metre too far is a hundred, and a few cells lay 364 km deep, a sea in them under a cliff. The finest cells' folds are rounded over a cell there (`rounded`): a sharp ridge that runs slantwise over the cells stood in teeth. At an edge of the cube's faces nothing is taken, so the two faces' lands meet as their rule has them.
   - How high a cell stands over its stream's bed (`lies`) rises from the lowest round it by eight tenths of the way there at most, and no higher than those round it are known (2 km or more: `eased`, ticket 181, 2026-12-26). Each is told by the one stream that keeps it lowest: by a small one's source on a gorge's side, one cell told 263 m between two of 2,532 and 1,885, and since the mountains' side valleys are as deep as that lets them be, it stood there uncut among them, a square with cliffs all round.
   - What a cell is too wide to show stands in it as its mean (`Tile_::meant`): a loess's gullies, scablands' channels, inselbergs, a stepped slope's treads, a volcano's crater.
   - A mean counts a metre under 300 m of sea as a hundredth (`told`): the sea looks the same from there down, and a trench by the metre dragged the shelf beside it under.
   - The land's warmth and rain are worked out again at the height it ends with (`landHeld`); its water is its own rule's.
   - The heights of the coarser levels' tiles are kept (`Levels`: all 216 of the first, 256 each of the second and the third, some 11 MB at most a world), for the tiles under them. A tile asked for by several threads is made by one, the others wait; a level waits only for a coarser one.
6. A world's own lake districts' lakes (`lakes.rs`, ticket 42, 2026-12-24) are laid on a square once its land is finished, on the third and the finest level, the two whose cells can show them. Each cell asked for its own before (`districtLake`, which today's land keeps): two side by side could answer otherwise, and a lake was cut straight along the map's cells, in walls of water.
   - A lake stands or not by its middle alone, whichever square asks: its district's share there (`OFTEN` times as many are tried as the share asks), no wider one near whose land would reach it (`find`), its ground neither steep nor by a sea or another lake (`level_of`), told by the finest level's rule at 24 places; its water a quarter up of what lies within its shore.
   - Its water stands no higher than any river runs that crosses the land it holds, or goes by it within 2.2 of the finest cells (`BY_IT`: the near land reads a river's bed over nine cells, and one that ran by a lake 113 m over it was lifted by 12 m, world 14, 2026-12-27) (`lines_by`, 2026-12-26, rust-plan/24, RW1), and a river's bed in it is told up to its water at the most: it was told up to its bank, and the river climbed out over it.
   - Then laid, the smallest first (`Lake::on`): its floor or its islands within its shore; round it the land held (`held`; 2.8 cells of it at the least), its hollows filled, its rises no steeper than `SLOPE`, both on a bank as gentle as its floor for the first cell past its shore (`BANK`, `Lake::bank`: else the shore keeps to the cells' edges, in square corners), its shore's and its islands' bends no narrower than 2.5 of the finest cells (`BENDS`), no river's bed beside it under what its land is filled to (else its valley stands full of the lake's water, cut off at its end: `its_shores_are_smooth_and_no_river_drains_it`), going over into its own; its water told a cell and a half past its shore, never over lower land, then under it, soon to under the sea (`SINKS`): the land's hills go by how high it stands over water told (`overWater`). They are let be slowly from there on (`HILLS`), not before: let be while that water still sank, they came back all at once, in a wall round each lake.
   - A square's lists go on past it as far as those lakes' middles lie (`margin`). The levels' heights kept for those under them have no lake.
7. The finest squares trees and things read (`near.rs`, `Mapped::square`): each made once and shared by whichever threads read it, 32 kept a world. One is some 24 km wide on a planet, a tile of trees 358 m; until 2026-12-23 each tile made its own, twice, 17 ms of its 50.
   Until the first of them are in, a planet's far colour is read from the map alone, whose cells are some 100 km wide: by curves through sixteen of them (`smoothMap_` of `globe.wgsl`,
   2026-12-27, ticket 142), no more straight from one to the next, which drew its coasts as a staircase. The land's heights are never read so. Nor is
   the globe baked for the star map (`straight_`), whose coasts are softened by a way of their own.
8. How many levels (`finest`): all four for any world of 300 km and more; a small moon's map holds its shape, which finer levels would only tell again, so it has those whose squares are wider than what a tile of what lies reads round it (3.3 km), four of them read at most: none for one of 12 km, two for one of 125 km.

## What is modular

What a tile's cells read more: a plane in `Planes::new` and its number in `tileNumbers.wgsl`, or a list in `set_up` with its beginning in `Tile_`. How deep the streams go: `TRIBUTARIES`.

## What must hold

- The rule by itself, by one and by eight, the same bits, 96 tiles over the four levels of eight worlds: `a_tile_is_the_same_by_one_and_by_eight`.
- A level averaged is its parent, to 2 cm, over 24 tiles a level of four worlds: at the second and the third level all of them but 2 of 49,152 parents (1.3 m at most), at the finest all but 182 of 24,576, by rivers (27 m at most); in mountains near it, no further than `near` has it, nineteen in twenty of the highest under 600 m at the third level, under 100 m at the finest: `a_level_averaged_is_its_parent`.
- No cell of 52 tiles, those of ticket 178 among them, lies deeper than 12 km: `no_cell_is_deeper_than_a_sea`.
- No river climbs, walked on the land as it is drawn near, ten places of world 3000: `no_river_climbs` (by many more places and any world: `world/examples/rivers`, [benches](benches-and-pictures.md)). Hardly a stream goes over another, under one piece in a thousand: `no_stream_goes_over_another`. Every river that ends in a lake runs on to its middle, at its level: `every_river_reaches_its_lake`; how far each says its water has to go shrinks all the way down, by the length and the fall one walks, and the inside of its bends is where they turn: `a_river_tells_how_it_runs`; round one with no way out the land lies up to its streams, and is a number everywhere: `no_stream_is_left_over_its_ground`.
- A great lake's shore is its land's (`shoredAt`, 2026-12-27, rust-plan/24, RW6): its water by over a metre over what is beside it at no more than one edge of its shore in 200, on worlds 3000 and 201: `a_lake_s_shore_is_its_land_s`. The river out of it begins level with it: `a_lake_s_river_begins_in_its_water`.
- A district's lakes are whole: its water over dry land beside it, or over another's, by over a metre at no more than one cell of its water in 500 (20 of some 57,000 on worlds 3000, 201 and 12); the square beside tells the cells they share the same to the bit; as many as its share, give or take a half: `a_district_s_lakes_are_whole_and_flat`; their land goes over into its own: `its_land_goes_over_into_its_own`.
- No wall stands round a lake: over 19 km of world 3000's district, as one stands on it, under 40 steps of 120 m in 50,560 are over 40 % steep, and under 6 over 60 % (148 and 29 till 2026-12-24); in its midwinter each place over 1 m deep holds up what comes down on its ice and not what is under it, in its midsummer only those too cold to thaw: `no_wall_stands_round_a_lake_and_its_ice_holds_one_up`.
- A square tells how its land lies as its heights have it, no cell much higher over its stream's bed than the next: `a_square_tells_how_its_land_lies`.
- A tile told from its kept heights is the tile first made, to the bit, and so is one made by a world that kept none: `a_tile_kept_is_the_tile_made`.
- A finest square is made once, whoever asks: `a_square_is_made_once_whoever_asks`.
- Every level's squares meet along their edges, their borders their neighbours' own to the bit, over world 3000's shelf: `the_squares_meet_along_their_edges`.
- Across the cube's edges a border is off its neighbour's own by no more than half as much again as by its rule alone (0.4 m rms at the finest level, where a cell is 6 off the next), or than three tenths of what a cell is off the next: `a_level_goes_on_across_the_cube_s_edges`.

## Why so

- Nothing is kept from one tile to the next but what is known once for the world: with the small volcanoes found beforehand, a tile's streams cost less to make again than to share under a lock.
- The small shields of a lid that floods over are drawn again by each tile: close on a million places, and they ask nothing of the map.
- The lists in 64 bits, then told in 32: which way a stream runs hangs on a hair, which the rule's 32 bits would tip.

## Cost

2026-12-17, seed 3000 at 96 cells a face, one core, a tile, lists and rule, by `how_long_a_tile_takes` (a timing: `--ignored --nocapture`): level 1 0.3 and 4.7 ms, level 2 1.0 and 3.2, level 3 1.4 and 2.9, level 4 0.7 and 3.0. Its `Planes` 26 ms with the pool.
Its levels as one land (2026-12-22, `how_far_a_level_is_moved`, worlds 3000 and 66): a tile whose parents are kept, 4 to 9 ms at the third and the finest level (3 to 5 by its rule alone), 28 to 44 at the second; one of the first, its second level's worked out for it, 56 to 170, once a world. World 3000 opened in 22.0 s for 21.2 before, and as many pops on the way down.
Its rivers' beds asked of its land (2026-12-26, rust-plan/24): a tile as before (lists 0.4 to 1.6 ms, rule 3.1 to 5.2), its `Planes` some half a second more on five threads.
No memory asked from the second time round over 300 tiles of all levels: counted by hand, held by no test (this crate may hold no `unsafe`).

## State

Works. As one land since 2026-12-22, its finest level stands off its own rule by 6 to 18 m rms (half its cells under 0.4 m; the most in high mountains, some 300 m). The rule lies 1.7 mm from today's on average; six cells of 331,000 lie over a metre off, 5.3 m at most: why was not looked for.

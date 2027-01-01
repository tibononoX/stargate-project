# The land baked for afar

## Job

The land seen from far enough drawn as the land drawn nearer shows it, its mean: each square of the map's coarser levels baked once into a page, read from afar at
the pixel's size (9b y; the owner, 2026-12-22, of the land from 2,800 km against 754: "The 754km one should be what the 2800km displays", "Build the bake").
**Not its job**: the far land's own rules ([relief](relief.md) `fromHigh.wgsl`, globe's `groundAt`, which it bakes: on land nothing else draws by them, since rust-plan/13's step 2); what no page holds, drawn by the near land's rules from the ground to orbit; the star map's ball (`globed.rs`).

## Owns

- `world/src/pieces/afar.rs`
- `draw/src/afar.rs`
- `desk/src/far_land.rs`
- `draw/shaders/pass/baked.wgsl`
- `world/rules/farPages.wgsl`
- `desk/tests/pages.rs`

Its reader is the far land's: `farPages.wgsl` `bakedGround`, `farShare` (how much of the near land's pixel is drawn over: its sea, its page as far as one holds it), `farGround` (`litGround`
asks for it in the place of `groundAt`), all laid by `tools/today/lean.mjs`; and `open_sea.wgsl`, which draws by them alone the tiles they hold whole, no near land worked out under them ([the land](land.md)).

**Door**: `pieces::afar::Afar` (`beat`, `anew`, `waits`, `pages`; `able`, told by the scene; `hurried`: more baked in a beat, nobody seeing it, `BAKES` pages at most; `reads`: how many times a beat that is seen may work out the land, `A_BEAT` or fewer; `off`: none shown nor baked, nothing asked, its pixel told as none (the reference drawing, `desk/src/reference.rs`); `bakes`, `laid`, `asks`, `table`, `rows`, `told`, `coming_in`, `all`, `most`), `fades`, `Leaf`, `Bake`, `Laid`, `SIDE`, `PAGES`, `ACROSS`, `READS`, `TABLE`, `ASKS`; `pieces::afar::there` (the finest page there that holds a place, for whoever shows them); `draw::afar::Afar` (`made`, `made_blank`, `beat`, `took`), `tell`, `Took`, `By`, `KEPT`; `Scene::afar`, `Scene::afar_able`, `Scene::afar_there`, `Scene::afar_given`, `Scene::afar_took`, `Scene::afar_read` (its pages read back, for the Planet Viewer); `Worlds::afar`; `Seen::pixel`.

Door sum: `c472db41`

## In and out

In: each beat, the eye in the map's frame, its sides and how wide its pixels are (`Land::beat`), the squares held, whether the card can bake. Out: the
pages to bake this beat and where, the finer laid into the coarser, the squares asked for the next beat (the least wanted of all, `Squares::afar`), the
table the shaders read the pages by (each place's page, how far each page has come in, the pixel's width), its rows that changed: `u_baked`,
`u_bakedMore`, `u_bakedWoods`, `u_bakedOf`.

## How it is built

- Six levels of pages, each 128 points a side with its half sizes: 6, 24, 48, 96, 192 and 384 along a face (`ACROSS`), a point of the finest some 0.24 km wide on
  world 3000. Baked from the map's first level, its second, its third for the next three, its finest for the last (`FROM`), or the finest that world has.
- A page is one of the land's own pieces (`Leaf::node`: as many along a face as its depth's pieces) and is given what a piece is (`pieces::round::give`), the map read
  as its own level has it over the whole planet: so each place is worked out by the pieces' own rule (`landAt`), its coasts, its lakes, its salt, its banks and
  its rivers as wide as they are, and coloured as the far land is (`groundAt`). Its rock or soil goes by the land's slope over one square of its piece's mesh
  (four of its points, at every level those of a finest page: measured over each level's own, bare rock came and went as the level changed), as the near land's does; the small
  craters no level of the map draws are in it (`craterUnder_`, `craterFresh_`: without them an airless world's dark floors were pale); its covers by its climate moved by valley, ridge and sunny side, as theirs do (`shiftedBy`). Under its sea
  the depths are the far rules' (`reliefAt`, `overAt`), which the near land's own pixels show.
- A page is wanted where some of it is seen at from 1 to 2 times its points' size (the finest's from 0.5, the coarsest's past 0.7), the pixel as the reader
  has it, within the eye's sides and its horizon, the coarsest first, then the nearest; 512 pages held, the one wanted
  longest ago given to another. So a place has one level's page, but where a page reaches past the next level's. Over the last 0.3 (log 2) of a level's
  sizes its page gives way to the coarser by degrees, which is wanted from there on; its own again where no coarser one is there (`bakedGround`, `BAKED_GIVES_`): read whole wherever there was one, a finer page ended with its square.
  How near a place is goes by the sphere's own ground, as the reader has it, and whether it is seen by its own piece's heights (`Bounds::of`); when more are wanted than there is room
  for, the finest are left out first, the farthest of them (`in_room`), for a coarser page stands in for a finer and nothing for it (ticket 304, 2027-01-01). Till then the whole world's highest land was
  taken for every place's: on a moon of 370 km that stands 35 km over its sea, 2,400 were wanted from 25 km up, the finest pushed out those between, and a crater's wall stood in straight-edged
  patches, read from a page here and worked out as the near land beside it
- Baked once the squares its map is read in are held (read aside by up to some 38 km on world 3000, `asideOf`: found by following it at 5 by 5 places of the page,
  `Leaf::from`; 24 squares at the most), in a room of their own (`Squares::baked`, 128 of them, `draw::squares::OnCard`), so that the land's own squares are never
  pushed out by them, put on the card four a beat at most while no page waits for them, none baked till all are there (`Scene::afar_able`; a moon's 128, held since it was
  first seen, all at once as its pages came: a frame of 126 ms till 2026-12-25); a band of its rows at a time, as much a beat as one page of the three finest levels' (`A_BEAT`, `Leaf::reads`), shown and come in once
  whole. Each point the mean of 2 by 2 places on the three finest levels', 4 by 4 on the others'.
  What it reflects is averaged (`reflects`), and undone when it is read.
- A point keeps three colours of four bytes (`Page_`, farPages.wgsl; rust-plan/13, step 2): what lies there, its ground, its snow, its water, what of it is
  seen (`u_baked`; how much is water); what stands there, its woods' crowns, in their own trees' colours as the near land has them (`farCrowns`: worked out by
  the bake alone), and how much they hide (`u_bakedMore`), lit by the star's light over the wood, not under it (`openOver_`: the floor's shade was put on them twice); its woods' numbers: how thick, how much of them firs, how much of the floor is the woods'
  (`u_bakedWoods`). Read, the ground is lit as ground and the crowns as crowns (`pageLit`, crowns.wgsl `crownLight`), so its woods look the same from any height
  and at any hour; before, a page lit its woods by the pixel's own near land, and drew them browner than they are.
- Its heights' spread is not kept, though the plan has it: a page is baked again from the rules at each small turn of the season, so its snow line, its woods' line,
  its sea's share and its shelf come out as exact means, which a spread only comes near; what would read it better than the bake is a tide, and nothing has one yet.
- On the card: baked into a page of its own, copied into its place, halved down to one point; each finer page then laid into the one a level coarser (its half size
  as wide as its part of it), all along the chain, four a beat at the most, so the coarsest holds the finest map where that has been baked.
- Read: the finest page there whose points are at most some 1.7 times the pixel, as it comes in (0.6 s) over the coarser, the near land's rules for what is
  left. The finest pages come in where a pixel is from 1 to 1.4 times as wide as their points (some 0.24 km on world 3000), none nearer: stretched over
  smaller pixels they drew the land soft from 250 to 400 km up, its small woods gone. The pixel's size its own:
  how far the eye is, how wide a pixel is in the middle of the view, how slant the sphere is seen there, as the far land's `px` is on smooth ground;
  never the mesh's, which steps as the mesh's detail does, and stepped the pages read with it (snow on far islands changing at set heights).
- Its pages kept with the land's own on the card (`Ground`): made the first time one is baked, anew with each world's land; a point each in their
  place till then (`stand_ins`, put where the land's pages are, `Pages::new`, `Ground::new`).
- Its table told by its rows that changed; how far pages have come in, each beat while any is coming.
- Baked again as the season turns, each shown as it was meanwhile; one that nobody wants any more is let go once the coarser one it lies in is of the new season (`Afar::outlived`): the finest there is is
  the one read, and those baked round a gate as its world was opened stayed a green cross in its winter, seen from space (ticket 273).
- A world drawn beside one's own (`desk/src/beside.rs`) has its own too (the owner, 2026-12-24, shown a planet from its moon with and without: "Yes, give it"), so it looks as from its own orbit: its
  pages made on a job's thread as soon as one is wanted or the jumper is about to go over to it, blanked there (`made_blank`), after what it lacks to be whole if that is being made (`desk/src/far_land.rs`, `Ahead::far_land`, `draw::afar::Afar::made`, `Scene::afar_given`), its squares asked for with its own (`Made::beat`), one world baking a beat, one's own first.
  A world without air has them only as one nears it (`Ahead::wants_far`): from 1,500 and 3,000 km a moon costs the same with and without. On the card (2026-12-24, world 3000 from its
  moon, 9,000 km off): 4.24 to 2.17 ms a frame at 1600x900, 9.26 to 4.67 at 2560x1440, its colours 3.08 to 0.99 and 7.00 to 2.36.
  As one flies over to it they stay with its scene; the world left takes its own with it to the scene that draws it from then on (`Scene::pieces_from`), its table told whole (`Afar::all`), none baked again.
- What the bakes read of a scene (`Bound`) is bound again whenever the scene's own groups are (`Scene::regroup`): bound once, it kept what the scene had let go of.
- With `--old-look`, or on a world held to today's game, none is baked or read: its far land is today's.

## What is modular

Its levels, sizes and reads: the constants of `world/src/pieces/afar.rs` (`ACROSS`, `READS`, `SIDE`, `PAGES`), read by `bakedGround` as numbers of its own
(384 and how many times coarser each level is, the table's rows), held to them by `the_far_land_reads_the_table_as_it_is`. What a page keeps: a format
more in `draw/src/programs.rs` (`BAKED`, which the bake's pages take), its name in `draw/src/afar.rs` (`NAMES`), `Page_` and `pass/baked.wgsl`.

## What must hold

- A world drawn beside holds its own, and the world left at a switch keeps them all: `a_world_beside_is_the_same_in_its_part_of_the_window`, `a_small_moon_s_land_is_drawn_beside_and_taken_over_unchanged`.
- They come in by pixels, not by the tiles the land's window is sorted in: `the_pages_come_in_by_pixels_not_by_tiles` (ticket 87).
- Each place has a row of its own; a page is a piece of the land's; the squares it asks for hold every place its map is read in; the shader reads the table where it is:
  `each_place_has_its_own_row`, `a_page_is_a_piece`, `a_page_s_squares_hold_all_its_map_is_read_in`, `the_far_land_reads_the_table_as_it_is`.

## Why so

From 2,800 km the land drew far less than a pixel can hold. Measured: the finer levels asked for from four times as high changed little and made small pops at
some 2,400 km; reading the map through its cells kept an inlet but brought back the saw of steps 9b k mended; the same land drawn four times finer and
shrunk matched the 754 km view. Drawing finely and averaging is what holds, and baked once it costs no frame more than its bake.

## Cost

Some 134 MB of the card's once a page is baked (512 pages, twelve bytes a point, with their half sizes; six bytes and 67 MB before step 2), and 54 for the squares they are baked from; 211 MB more measured for a world drawn beside (its map's squares come in with them), against 0 to 28 without. On the owner's card (RTX 4060 Ti,
2026-12-22) a beat's bakes take some 1 to 2.5 ms while pages come in, 4.7 to 5.3 at most on world 3000 (717 ms over 386 beats on the pop flight at 1280 by 720,
195 pages wanted at most), 10.9 at most on world 66 with other work on the card; nothing once they are baked. Reading 8 by 8 places a point took three times longer
than as many readings of other pages: too few points at once. Timed on the card a beat at a time (`Took`: a mark before the land's own work of the beat, one before the bakes, one after), told at the end of
a pop flight; a beat's over 8 ms told in the log, with what it baked.

## State

Works on world 3000 and 66: no pop from 3,000 km to standing and back over world 3000's shelf nor on world 66 (rust-plan/13, step 3). The owner, shown its bay from 2,800 km baked against the same from 754 km shrunk to its pixels: "that baked version is already
much more convincing"; of its reefs' turquoise, which the 754 km view shows paler: "turquoise is expected and good as it actually appears at finer
levels". The pop flight down to the bay and back, against the same without the pages (2560 by 1440): under 300 km the same pops, none of the
pages'; over 300 km 14 frames where there were none: the land's light at its mesh's steps on its now sharp snow (by 5 to 14 of 255; 3 to 8 at 960 by
540; BUGS.md), and at 2,580 km a far island's tip, never drawn from there before, coming in with its page (its 0.6 s on the clock, over the flight's
first frames, slow while it loads, so four frames); those by the old hand-over to the land drawn live (656 and 521 km) gone with the fourth level.
Not yet: the land's light, the relief's slopes, baked too; a season's pages shown at once, not come in.

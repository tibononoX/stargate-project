# Trees drawn

## Job

A world's trees on the card and in the picture: each tree of its pool (a kind at an age) at two levels, those standing in view drawn by their corners on the land's colour, lit and painted by today's own shaders.
**Not its job**: growing and meshing a tree ([a tree grown](a-tree-grown.md), [meshed](a-tree-meshed.md)); where trees stand ([where things stand](where-things-stand.md)); where the sun's maps are and when they are drawn again ([a moment](a-moment.md): `world::moment::suns`).

## Owns

- `draw/src/trees.rs`
- `draw/shaders/trees.wgsl`
- `draw/shaders/pass/trees.wgsl`
- `draw/shaders/pass/trees_corners.wgsl`
- `draw/shaders/pass/trees_early.wgsl`
- `draw/src/pictured.rs`
- `draw/shaders/afar.wgsl`
- `draw/shaders/pass/afar.wgsl`
- `draw/shaders/pass/afar_corners.wgsl`
- `draw/shaders/dots.wgsl`
- `draw/shaders/pass/dots.wgsl`
- `draw/shaders/pass/dots_corners.wgsl`
- `draw/shaders/groups.wgsl`
- `draw/shaders/pass/grouper.wgsl`
- `draw/shaders/pass/grouper_corners.wgsl`
- `draw/src/suns.rs`
- `draw/shaders/shades.wgsl`
- `draw/shaders/pass/shady.wgsl`
- `draw/shaders/pass/shady_corners.wgsl`
- `draw/shaders/pass/shadow.wgsl`
- `draw/shaders/pass/shadow_corners.wgsl`
- `draw/shaders/bake.wgsl`
- `draw/shaders/means.wgsl`
- `draw/shaders/pass/bake.wgsl`
- `draw/shaders/pass/bake_corners.wgsl`
- `draw/shaders/pass/bake_twigs_corners.wgsl`
- `draw/shaders/pass/mean2.wgsl`
- `draw/shaders/pass/mean4.wgsl`

**Door**: `Scene::tree` (one of the pool: its two levels, its own numbers), `Scene::tree_told` (its numbers anew), `Scene.trees` (`Trees`): `stand` (those standing this frame, by runs), `has`, `count`; `Stood`, `Run`, `LIST`, `MOST`, `RUNS` (every list of runs made this large once: a frame asks for no memory), `PLANTS_AT` (where the plants among the things have their numbers in the list), `CORNER`. Their pictures (`pictured.rs`): `Scene::tree_pictured` (one of the pool's, into its layer; or its larger ones), `Scene::trees_pictures`, `Scene::trees_afar` (what those drawn by their pictures are told: `made::Afar`), `Scene::trees_dots` (`made::Dots`), `Scene::trees_grouped` (the far groups' pictures made); `Trees::tile_put`, `tile_moved`, `tile_gone`, `tiles_show` (the far trees by the tile: each tile's kept on the card, those shown this frame), `MOVE` (each tile's buffer starts with its move onto the chart now, read by a second slot of no stride), `afar_stand` (those of them drawn by their pictures this frame, a patch of 90 m at a time: only the patches seen), `dots` (how many are told); `frame_at`, `FRAMES`, `PX`, `SIZES`, `NEAR_PX`, `NEAR_LAYERS`, `FORMAT`, `NAMES`, `AFAR`, `FINE`, `FAR_NAMES`, `DOTS`, `SMALL`. Their shadows (`suns.rs`): `Scene::trees_shade_near`, `Scene::trees_shade_far` (a sun's map drawn again: its trees, then what lies among them, `suns::Strewn`: [things drawn](things-drawn.md)), `suns::Suns` (`took`: each map's last time on the card, `Scene::suns_took`, F8's print), `suns::NAMES`; `pictured::frame_of` (a picture's way and frame among so many a side: the things' pictures use it too).

Door sum: `db4a550f`

## In and out

In: a tree as the game keeps it (`forms::mesh::packed`: 20 bytes a corner, which makes each triangle), its own numbers (`made::Tree`: its box, its leaf's and its bark's twelve each, its colours, its year's tones and shares for the north and the south), the trees standing (`Stood`: foot and size; turn, light, share of the dither; lying, half of the planet, slope; which of the pool), sorted by tree and level. Out: two passes of the frame, between the land's colour and the sky: `early`, their depth alone (their cut-outs and their share of the dither as they will be lit), then `trees`, lit where their own depth is the nearest (depth equal, not written): each pixel lit once, however many leaves lie behind it.

## How it is built

The shaders are today's (`made/flora`, `made/pass_trees*`: [today's shaders](todays-shaders.md)); `trees.wgsl` binds the pool's numbers as a list (`treesOf`) and each corner's and each standing tree's parts; a standing tree says which of the pool it is, and both stages read `tr` from the list by it. One draw a tree and level, its instances a stretch of one buffer. A corner is placed from the eye, as the land's are (`pass/trees_corners.wgsl`): today's forest took its places from the chart's middle.

Who puts them there is a world flown over ([its page](a-world-flown-over.md): `desk/src/pool.rs`, `desk/src/forest.rs`): its species by kind (`Mapped::trees`), two kinds that share one grown once; each at its seven ages asked of the pool's threads, the oldest first (`forms::mesh::tree::made(..).packed()`), put on the card as it comes. Each beat: the tiles near held ([where things stand](where-things-stand.md), `Woods`: one new tile a beat, all at once while a picture waits); each tree standing, from its ball's middle: left out past its middle level's reach or out of the view's four sides; its level by its size on the screen (`far = off * zoom / (size * seen_big)`, `zoom` 900 over a metre's pixels a metre away: in full under 15, faded into its middle level to 21, that to 54, faded out to 66 where its picture will take over); sorted by tree and level into runs. Its year's look (`Whole::look`, the north's and the south's) told again as the season moves.

A tree's pictures from all sides (`pictured.rs`, as today's `bakeImpostor`): the full tree drawn flat from 12 by 12 ways over the ground (`frame_at`), its ball filling each, by today's own program for it (`made/pass_bake*`, its pass 2; a side's numbers in a list, `bakesOf`, the draw's own number saying which), into two pictures: its colour and cover, and its surface (its way in the picture's frame, its depth in its ball, the light left in its crown). Its wood and leaves first; then its twigs as far as can be, drawn only where the depth is still as it was begun, each adding what it covers. Drawn four times finer each way, then each point the mean of sixteen (`mean4`) into the tree's layer, 32 points a side of a picture, and each half size from the one before (`mean2`). The pictures' rows are today's turned over: a tree's foot is in the first rows, as where today's are read. One tree's a call, as the pool comes onto the card (`desk/src/pool.rs`).

Past its middle level a tree is drawn by its pictures (the pass `afar`, after the trees by their corners; today's `forest-impostor`, `made/pass_afar*`, `made/afar`): a square turned to the eye, as wide as its ball, each pixel read off the three pictures round the eye's way, at the depth its picture has there (the pixel's own depth, written), lit as a near tree's. Its square is told at the depth of the nearest any pixel of it may be, the same all over it, and each pixel's own is never nearer (`@early_depth_test(less_equal)`, `pass/afar_corners.wgsl` `nearest`): so the card leaves out, before painting them, the pixels behind what is already drawn, the land first, which a pixel writing its own depth would otherwise forbid (2026-12-21, 2560 x 1440: over a crest the pass went from 4.1 ms to 0.06, by the gate from 3.9 to 0.85, the pictures the same to the bit; its square is kept off the nearest depth itself, where the card would cut it off). A card that cannot is told the text without it, and paints them all (`programs.rs` `EARLY`). Today's text reads a tree off the card's own lists; here the processor lists it, those of the patches seen each beat (`Stood` again: its foot and size; its turn, light, chance and thickness; its ground's way up, then its half of the planet and its wood's cover; which of the pool; one buffer, `Trees::afar_stand`, the card leaving out each tree that is not for this pass), so `tools/today/modules.mjs` gives the text those whole and leaves out what is no longer asked for (`given`). What each of the pool is told is one block (`Afar`, `fa`: its ball, its layer, its top, its stretch; each kind's mean tone and leaves now; how big trees are seen, how far they are drawn). They are read off the **larger pictures** (64 points a side of a picture, the tree stretched to fill them: `Packed::squash`), which only 32 of the pool have at a time: those standing nearest among the trees past their middle level, one more made a beat, the layer wanted least lately given up (`desk/src/pool.rs` `want`); one that has none is not drawn by its pictures that beat. The fade from the middle level and the end where trees end are the card's (`u_zoom`, `u_reach`).

Farther still a tree is a **dot** (the pass `dots`; today's `forest-dot`, `made/pass_dots*`, `made/dots`): today's is a point as wide as its tree on the screen; a point has no size here, so it is a square of our own, four corners, all at its middle's depth, as wide as today's point (`v_px`, the wrapper), where a pixel is on it handed down (`v_on`). All a dot can know is worked out once at its corners (its picture's cell, its light in the shade and in the sun, the air before it, the eye's curve at its crown's mean light) and handed to its pixels in eight whole numbers; its pixels read its **small pictures** (32 points a side, every tree of the pool's). Past where a dot is some 7 px from the next, trees thin out, each by its own chance, and those left stand for their neighbours, each drawn as a picture of a **group** of its wood's trees (4, 16 or 64; today's `forestGroups.ts`, here `desk/src/groups.rs`): 480 pictures (ten crown covers, led by a broadleaf or a conifer, three sizes, four heights of the eye, two variants) on 14 pages after the trees' own layers, made once the pool's pictures are there (`grouper`: each tree of a group off its own small picture seen the group's way, the nearest over the others, its kind kept in each pixel so that each keeps its own year). Both by degrees, not at a step (plan part 11, step 3, C4; `leftNow`, `groupNow`, given to today's text by `modules.mjs`): a tree past its chance's reach shrinks away over half an octave of how many it stands for, a tree going from one level of groups to the next is drawn at both over a band of its picks, each square as much smaller as it covers less (by its side's root, about its middle: no dither, which crawled as the eye moved), and those left stand for as many more as the shrinking keeps back, so the wood's cover and colour hold. Each tile's trees are listed by their chance (`afield.rs` `Chances`): only its first, those whose chance may still reach at the tile's nearest, are drawn as dots; the upper level's squares are a second draw of corners 4 to 7. World 3000's pop flight, 2026-12-21: 300 m to 3 km, 104 frames with a pop before, none after; the dots' pass 0.85 ms from 800 m up (1.42 before). A far tree's foot is lowered by the planet's round, so far off (`fallen_`): on its chart it stands as high as its ground is over the sea.

The **far trees by the tile** (`desk/src/afield.rs`): every tile of trees within their reach of the eye (by the Graphics setting since 2026-12-22, the owner: Low 3 km, Medium 5, High 6.5, Ultra 8; they were drawn to 6.5 km at every quality, the setting reaching only the painted crowns; the tiles kept on the card as many as its square asks, 1,600 to 2,424; 6.5 km: some 1,300 tiles of 358 m, 2.8 million trees round world 3000's gate) is made on the jobs' threads (35 to 55 ms each, each hand of the jobs with woods of its own, and room kept from tile to tile: asking takes no memory), its trees laid on the chart, and kept on the card; a beat lists tiles, never trees: those seen (`desk/src/sight.rs`: in view and not behind the land or thick woods, each tile as high as its tallest tree) are drawn as dots, those of them within the pictures' reach by their pictures too, only their patches of 90 m that are seen (a tile keeps its trees sorted by the patch), and each of the pool's nearest tile says which want their larger pictures. Each tile also tells what of it hides what is behind: each patch its ground at its lowest (`world::woods::Woods::lows`, the ground itself every 8 cells, lowered by half its steepest step), 8 m higher where at least 70 trees stand in it, as today's `solid`. Another chart (the owner, 2026-12-21: "the whole tree tile reappears sometimes", twice in a minute's flight): each tile keeps the chart it was laid on and is moved onto the one now, a turn and a step (`Chart::moved`), on the card (its first 16 bytes; `afar.wgsl` `movedOn_`) and for the sight; none made again. Its trees' own turn, some millionths of a radian, is left as it was.

The **woods' colour from afar** (`desk/src/crowns.rs`, today's `canopy.ts` `crownsOf` and `coverCrowns`): once the pool's pictures and the groups' are made, each living tree's small pictures are read back smaller still (8 points a side of a picture, waited for: at loading), and summed: the firs' and the broadleaves' mean colour and light from four heights of the eye, how their faces turn, each kind's own and how much of a picture it covers. Each season's beat, each crown cover's colour is worked out from its kinds' by how often each stands there, as its year has it now, and the land is told (`world::moment::Crowns`): the land painted as woods far off, and a dot's own tone (`u_kindTones`). World 3000's, 2026-12-20: firs 0.215 0.244 0.153, broadleaves 0.277 0.322 0.173; today's game's 0.214 0.243 0.152 and 0.274 0.320 0.172.

Their **shadows** (`suns.rs`; today's `glTrial.ts` `shade`): two squares of depths as the light sees them, which every shader that lights a place reads (`openAt`: the near one where the place is in it, the far one round it; `u_sunsee`, `u_sunsee2`, `u_shaded`). The near one, 4,096 points a side, 30 m round a point ahead of who walks (90 round a flying eye), holds the trees standing there, each drawn by its corners at its middle level (`shady`, today's `forest-mesh-depth`); the far one, 2,048 points, 170 m round the eye or half as far again as the near one, the tiles of trees in it, each tree by its small pictures turned to the sun (`shadow`, today's `forest-impostor-depth`; its square told at the depth of the nearest of its pixels as the light sees it, each pixel never nearer, `@early_depth_test(greater_equal)`, `pass/shadow_corners.wgsl` `nearest`, so that those behind what is already in the map are left out before they are painted: 2026-12-21, 2.22 ms to 2.04 a drawing of the far map, the shadows the same to the bit). Each is drawn again only when it is old (`world::moment::suns`: the eye gone past its spare, the light turned, trees come), never both at one beat but the first. The third map of today's, one's own shadow, is told so that nothing is in it: there is no one yet. On the card 64 MB and 16 MB.

## What is modular

A level more: a slot of `Trees.made` and a `Run`'s word. Another thing drawn by corners with numbers of its own: as this, a list and a wrapper.

## What must hold

- With no tree put, the frame is the land's as before: `whole_worlds_are_drawn_as_today` (in `desk`: `Flown.bare`, since the far trees show in its views).
- A beat of the forest asks for no memory: `a_beat_of_a_whole_world_asks_for_no_memory` (in `desk`).

## Why so

The pool's numbers in a list read by an index a tree carries, not a block bound at each draw: no binding changes between draws, and the same shader reads it in both stages.

## Cost

2026-12-20, 2560 by 1440, Direct3D 12, at world 3000's gate, some 120 trees in view, most at their middle level: `early` 2.25 ms, `trees` 1.34 ms (lit in one pass, every leaf: 11.6 ms). A world's pool is some 20 species at 7 ages, 76 ms each on one thread: waited for before a picture is taken; a tile of trees some 15 ms the beat it comes near.

## State

2026-12-20: world 3000's wood stands at its gate as in today's game, tree for tree (`node tools/today/whole.mjs ground`, then `node tools/today/compare.mjs ground out/ground-whole.rgba trees.rgba`: `out/ground-side.png`). Past their middle level they are drawn by their pictures, then as dots and groups, to where trees end (6.5 km): from 1 km up the wood is today's (`node tools/today/whole.mjs 1km`, compared with its `trees.rgba`: 3.3 of 255 on average, with no shadow yet). Their shadows are drawn (the ground view, with the sun's map as wide as today's had it: 11.3 of 255 from today's, 16.5 without them; what is left is the gate, the things and their shadows, not drawn yet). The small blossoming trees stand in flower a short while in spring, in their world's colour, near and far (today's `treeYear.ts` `FLOWERS`; no other tree of today's has flowers or fruit drawn). Not yet (plan, part 06): tiles across a cube face's edge; their feet on the far land as it is drawn; a young tree on dead ones, a lying one's slope from end to end; the two kinds by hand (bamboo, column cactus).

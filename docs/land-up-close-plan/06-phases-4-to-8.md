# The land up close: phases 4 to 8

Part of [the land up close plan](../LAND_UP_CLOSE_PLAN.md), after [04-the-phases.md](04-the-phases.md) (phases 0 to 3, and how each is run).

4. **The land decides where.** The mosaic laid on the land's shape, as it is on the ground and from the air.
   Builds: `windsAt` ⇔ its GLSL twin (the eased winds: `windFrom` steps at its bands' edges, along lines of latitude). `coverAt`'s local shifts:
   aspect (the cell's sunlight on its slope, 4.7's pass 1: the equator-facing slope warmer and drier everywhere; the pole side woodier where water
   limits, the sunny side where warmth limits; swapping with the seasons where they do; fading under some 400 mm of rain); valleys wetter and
   deeper-soiled, ridges and steep ground drier and thinner; wind exposure, and sheltered lee sides; frost pockets (SHAPE's hollow: closed and
   concave) one step colder; ribbons along rivers in dry land, their floodplain's width, their edge abrupt; the inland water's edge zoned within a
   metre or two of height (open water, floating plants, reeds, sedges, wet meadow or wet woodland); the coast's zones (the beach, embryo dunes, the
   foredune, the grey dune, slacks, scrub, forest; a salt marsh by height in the tide's range; mangroves on warm coasts), dunes as colour until the
   terrain rules' 3.4 shapes them; the covers no class names (bog, shrubland, lichen woodland, dune grass, salt marsh, mangrove, reeds, cloud
   forest on wet tropical slopes); the three feedback pairs by heavy-tailed sharp-edged patches (salt 2091): savanna and forest (forest only over
   some 650 mm of rain, the most tree cover below it rising with rain; forest in fire's shadows: along rivers, on outcrops, on hills' wet sides),
   forest and bog, grassland and shrubland; the mosaic of ages (burns, windthrows, landslides on steep wet slopes); the dry lands' bands some 10 to
   50 m wide along the contours on gentle slopes, then spots 5 to 20 m across, as rain falls (salt 2092), from the tile's smooth slope only, kept
   only if they pass the magnified look (gaps and labyrinths to the backlog: D9).
   Checked: on a dry range and a cold one, shares by aspect, both ways round; floors against ridges; frost only on closed concave floors; where
   fire rules, tree cover in two humps, under 50 % and over 60 to 75 %, few places between; no forest under some 650 mm; the patches' sizes
   heavy-tailed; ribbons as wide as their floors; the coast's and the water's zones in order (within 2 m of height inland); the bands' direction
   along the contour, their widths and the spots' sizes in the research's ranges, their order by rain; the shots, magnified.
   Waits on: D5, D9. Overlaps the terrain plan's phase 9 (water at one's feet): its zones are built here, its water there.
   **Done** (2026-12-11), in part: cover.ts `shiftedBy` ⇔ GLSL shiftedBy, `SHIFTS`: a spot's summer warmth and rain moved by where it lies
   (phase 2's floor, ridge and hollow: floors a third wetter, ridges a quarter drier, a closed hollow 30 m deep 2 °C colder: a frost pocket) and
   by how its slope faces (towards the equator warmer and drier, 3 °C and 40 % of its rain times the sine of its slope: some 1.5 °C and a fifth
   at 30°; none within some 3° of the equator), the same on the card (glTrial.ts `sunnyOf`, from the mesh's own normal) and for the trees
   (land.ts `woodedAt`, the slope over 10 m; globe.ts `points.north`). Dry lands come out woodier on the pole's side, cold lands on the sun's.
   Not done: the wind's exposure and lee sides (phase 6's wind), river ribbons, the coast's and water's zones, the covers no class names (bog,
   shrubland...), fire's and ages' patches, the dry lands' bands; the aspect's seasons' swap. (The covers, the zones, the ribbons and fire's patches
   are planned in docs/BIOMES_PLAN.md, 2026-12-12; its part 06 says what stays here.) Checked: compiled and drawn; the land's tests.
   Reviewed (2026-12-11): the way north worked out at the far land's vertices (terrainGlsl.ts `v_north`), its sine of latitude with it; the
   aspect fades in from some 3° of the equator, wholly from 17°.

5. **Trees that thin, shrink and gather.** Toward their limits fewer, smaller, in islands; both sides' trees mixing across a transition; the
   same trees near and far.
   Builds: density and size from the suitability margin (how small at the line, the owner's); islands near the limits (salt 2091); each species
   by its own suitability at its spot, so both sides' trees mix over a band; the tree line's two forms: abrupt where avalanches, rock or a frost
   pocket cut it, diffuse where the climate alone limits it, higher up sheltered gullies, lower down avalanche paths and in frost pockets; edges
   built (tall herbs, a mantle of shrubs, branches low on the open side), the forest's inside changing for some 30 to 240 m in from its edge;
   stands of phase 4's ages (young ones lighter, denser, lower; old ones darker, taller, gappy); one size function for full trees, impostors and
   painted tops, the painted woods matching the standing trees cell by cell (the near woods' brown floor against the far woods' green tops mended);
   litter only under trees; "never on one another" across the 40 m pieces' edges.
   Checked: trees' mean height falling steadily over the last few hundred metres under the line; trees clustered near it, even inside the forest
   (the distances the owner's); both sides' species found together over a band, neither ending on one line; the ground cover's switch outside the
   canopy's; one size function near and far; ms a piece; the tree line's shots, on foot and from 1 km.
   Waits on: D5, D6, D8.
   **Done** (2026-12-11), in part: cover.ts `forestMargin` ⇔ GLSL grownIn, `THIN`: how far within its woods' limits a spot is (the lesser of
   its growing season's warmth over the tree line and its rain over the woods' dry edge, in their tolerances, the field moving it as it moves
   the choice). Trees fewer towards it (to a fifth: never none, the field leaving islands) and smaller (to 0.35 of their size), near and far
   (land.ts `woodedAt`, `TREE`; far.ts), the painted canopy thinning the same (glTrial.ts `coversHere`); their kind their cover's (the taiga's
   firs, the jungle's and the savanna's broadleaves, the woods' both). Checked (landCover.test): over 1,300 m of a wet slope's rise to its
   tree line, trees' share and mean size never growing, the share halved at the last. Not done: islands' own clustering (only the field's),
   edges built (mantles, low branches), the forest's inside changing from its edge, stands' ages, litter only under trees, impostors and painted
   tops by the same size function (they keep theirs), "never on one another" across the 40 m pieces.
   Reviewed (2026-12-11): no trees, ferns or logs on the bare rock of slopes too steep for soil (land.ts `woodedAt` by the shaders' own
   rule, `steepOver`): 5 % of the dry range's trees had stood there.

6. **Snow, scree and avalanche paths.** The mountains' covers where wind, sun and falling rock put them.
   **Designed in full in [part 15](15-the-snow.md)** (2026-12-13): one closed-form year a pixel, every terrain term a shift of the snow line, one
   rule in place of today's seven; it corrects some of the figures below (the lee's share, the line along a range, phase 4's shifts on snow).
   Builds: snow by the wind (lee slopes some twice the snow of the windward ones beside them, windward crests bare, the ridge as a whole no more
   than flat ground; cornices on lee edges steeper than some 25°) and by the sun (shaded faces keeping it longer and lower; in summer patches in
   hollows, gullies and couloirs only); by season, gathering and going by the heat it gets (docs/LOOK_RULES.md); snow cover fed back into `coverAt`;
   scree's look and its rocks placed by cliff and gully, the biggest at a cone's foot; avalanche paths from 30 to 45° slopes holding snow above the
   trees, below cornices and couloirs, each a stripe of shrubs and grass through the forest to a fan of debris (avalanche.ts ⇔ its GLSL, salt 2090),
   read by `woodsAt`, the trees' rule (treePlaces.ts and its GLSL) and `thingsOf`; footsteps on scree and snow; snow on the trees themselves.
   Checked: at equal heights, the lee's snow against the windward's near its world's ratio (1.6 on the mean, 1.1 to 2.7: part 15); snow summed
   over a ridge as much as flat ground's at its height; the snow line level along a range, lower on its shaded side; paths counted, only where their rules hold; footsteps; the shots; its 0.2 ms.
   Waits on: D3, D5.
   Done first (2026-12-13): the rocks themselves, each world's by its bedrock, worn or as they broke by where they lie ([part 14](14-the-rocks.md)).

7. **Valleys at every scale; where ice was; each climate's forms.** The 0.5 to 2 km forms, behind `?land=next`, at one cutover: the second move.
   Builds: the finer streams' chords (level 3; level 4 if measured cheap), cut pointwise, their sides at their material's angle, ridges where two
   meet; drainage density and side angles by climate (3.12's table): the wet tropics' fluted walls, the dry ranges' sharp foot onto gentle rock
   slopes and fans, the cold dry ranges' frost-shattered crests and rubble, polished rock where ice was; at the finer streams' heads on the shaded
   side above the old snow line, cirques (floors under 20°, headwalls steeper than 31 to 36°, a lake where it holds), arêtes and horns where they
   meet, cols; U valleys with hanging side valleys; moraines along and across the old ice's edges, lakes behind them; rock glaciers and ramparts on
   cold dry slopes above the trees; couloirs between rock ribs; scree cones under cliffs at gullies' mouths and fans where side valleys open onto
   wider floors, as heights (salt 2090); the ice history on the card; SHAPE refined from the chords, so phases 3 to 6 need no change; D14 looked at
   again (a per-tile pass for valley fill and fans).
   *Fixed before it* (2026-12-12, the owner's picture of smooth cones a kilometre high: "Are those kind of mountain peaks realistic?"): a small stream's bed
   is laid out on the land as it stands before the great valley beside it is cut (2,826 m where that valley leaves 2,100), and the land was then filled up
   to any river's bed, meant for floodplains: it only ever heaped cones, in rows, under streams left hanging so, and the comb-like teeth of part 10's wet range.
   No filling any more (globeMap.ts `tileOf`, tileGlsl.ts). landStats, before and after: the wet range's steepest 71° to 53°, its land over 45° 11.4 % to 3.9 %;
   peaks of 300 m and more a 1,000 km² 50 to 12 there, 55 to 18 in the dry range, 43 to 16 at the tree line, 23 to 7 where ice was; the gate's land, the wet tropics'
   and the volcanoes' as they were. On 60 worlds 53 gates stay, 7 move by 5 to 18 km. What is left is broad and rounded: those small streams, hanging, cut
   nothing. Laid out on the land the great valleys leave, they would cut its sides into spurs: the first thing to build here.
   And the map read smoothly between its points (the owner's decision, 2026-12-11): its heights bicubic in terrainGlsl.ts `mapOf` and
   `mapExact` and on the processor (lod.ts), so that no valley's side folds along its cells' edges into stairs (phase 2's **Open**); every
   valley a little softer, four times the reads where pieces are made.
   Checked: steepest descent again; the histograms and crests' and floors' curvature; U cross-sections where ice lay, V elsewhere; side valleys'
   floors hanging over the main one at their junctions; cirques' floors and walls measured; horns' faces counted; counts per range against where ice
   lay (seed 3000's 3,901 glacial cells); prominence again; the patch tests, terrainStored, `OWN_AT`, cameraPlace; ms a tile's lists; the maker's
   compile time in Firefox; the shots at 1 to 20 km.
   Waits on: D2, D5, D11.

8. **Rock and its grain; the skeleton.** The rock of each province (TERRAIN_RULES 2.10, not started), its strike and dip; cliff bands at one height
   along a valley, cuestas, hogbacks and flatirons along the strike, valleys in the soft beds, cliffs cut by their cracks into faces and towers,
   granite in domes and rounded blocks; `ANGLE` and the rock's tones filled per rock; roughness by rock; prominence and isolation against Earth's,
   the uplift tuned offline only if they differ. Likely a plan of its own, with the atlas (TERRAIN_RULES step 3).
   Checked: cliff bands level along a valley; ridges along the strike; hogbacks where the beds dip 30 to 40°, cuestas where gently; valleys in the
   soft beds (the tolerances the owner's). Waits on: D12, D13.

# The programs

Made from the code by `tools docs`, never by hand.

Told in `draw/shaders/programs.txt`: a name, its world's kind, its tiles' kind. Lines as they are joined. A module named here may give one function alone: only what is reached comes.

| Program | Lines | Joined from |
|---|---|---|
| air | 430 | bound, lattice, made/airFar, made/blocks, made/globe, made/pass_air, pass/air, pass/window, world |
| pack | 1227 | bound, hash, kit, made/blocks, made/crowns, made/globe, made/ground, made/inputs, made/pass_pack, made/pass_pack_corners, made/pieces, made/rivers, made/turf, packed, packs, pass/pack, pass/pack_corners, piece, relief, world |
| coarse.living | 929 | bound, craters, hash, kit, lattice, made/blocks, made/crowns, made/globe, made/ground, made/inputs, made/pass_relief, made/pieces, pass/coarse, pass/window, relief, sums_card, tables, world |
| coarse.airless | 929 | bound, craters, hash, kit_airless, lattice, made/blocks, made/crowns, made/globe, made/ground, made/inputs, made/pass_relief, made/pieces, pass/coarse, pass/window, relief, sums_card, tables, world |
| many | 275 | bound, made/blocks, made/globe, made/pass_many, pass/many, pass/window |
| skylight | 391 | bound, made/airFar, made/blocks, made/globe, made/pass_skylight, pass/skylight, pass/window |
| skyview | 456 | bound, made/airFar, made/blocks, made/globe, made/pass_skyview, pass/skyview, pass/window, world |
| aurora | 384 | lattice, made/blocks, made/crowns, made/pass_aurora, made/pass_sky_corners, made/sky, pass/aurora, pass/sky_corners |
| over | 239 | bound, made/blocks, made/globe, made/pass_sky_corners, pass/over, pass/sky_corners |
| shade | 391 | bound, made/blocks, made/globe, made/ground, made/inputs, made/pass_copy_corners, made/pieces, pass/shade_corners, piece, world |
| paint | 489 | bound, made/blocks, made/crowns, made/globe, made/ground, made/groundPaint, made/inputs, made/pass_paint, pass/paint, pass/window, sums_card |
| halve | 208 | bound, made/blocks, pass/halve, pass/window |
| classify | 240 | bound, made/blocks, made/crowns, made/inputs, made/pass_classify, pass/classify, pass/window |
| pages.living | 1381 | bound, craters, finer, hash, lattice, made/blocks, made/crowns, made/globe, made/ground, made/inputs, made/pass_pack_corners, made/pieces, packed, pass/pages, pass/pages_corners, piece, relief, sums_card, tables, world |
| pages.airless | 1381 | bound, craters, finer, hash, lattice, made/blocks, made/crowns, made/globe, made/ground, made/inputs, made/pass_pack_corners, made/pieces, packed, pass/pages, pass/pages_corners, piece, relief, sums_card, tables, world |
| mark.0 | 11 | bound, pass/mark, tiles |
| mark.1 | 11 | bound, pass/mark, tiles |
| mark.2 | 11 | bound, pass/mark, tiles |
| mark.3 | 11 | bound, pass/mark, tiles |
| colour.living.0 | 2466 | bound, craters, hash, kit, lattice, made/air, made/airFar, made/airNear, made/blocks, made/cover, made/crowns, made/globe, made/ground, made/inputs, made/lamps, made/light, made/look, made/nearWaterPaint, made/pass_colour, made/pieces, made/sky, made/turf, made/wetGround, no_fire, no_planet, pass/colour, pass/window, sums_card, tables, tiles, world |
| colour.living.1 | 2985 | bound, craters, hash, kit, lattice, made/air, made/airFar, made/airNear, made/blocks, made/cover, made/crowns, made/globe, made/ground, made/inputs, made/lamps, made/light, made/look, made/nearWaterPaint, made/pass_colour, made/pieces, made/relief, made/sky, made/turf, made/wetGround, no_fire, pass/colour, pass/window, planet, relief, sums_card, tables, tiles, world |
| colour.living.2 | 2717 | bound, craters, fires, hash, kit, lattice, made/air, made/airFar, made/airNear, made/blocks, made/cover, made/crowns, made/fire, made/firePaint, made/globe, made/ground, made/inputs, made/lamps, made/light, made/look, made/nearWaterPaint, made/pass_colour, made/pieces, made/sky, made/turf, made/wetGround, no_planet, pass/colour, pass/window, sums_card, tables, tiles, world |
| colour.living.3 | 3245 | bound, craters, fires, hash, kit, lattice, made/air, made/airFar, made/airNear, made/blocks, made/cover, made/crowns, made/fire, made/firePaint, made/globe, made/ground, made/inputs, made/lamps, made/light, made/look, made/nearWaterPaint, made/pass_colour, made/pieces, made/relief, made/sky, made/turf, made/wetGround, pass/colour, pass/window, planet, relief, sums_card, tables, tiles, world |
| colour.airless.0 | 2282 | bound, craters, hash, kit_airless, lattice, made/air, made/blocks, made/cover, made/crowns, made/globe, made/ground, made/inputs, made/lamps, made/light, made/look, made/nearWaterPaint, made/pass_colour, made/pieces, made/sky, made/turf, made/wetGround, no_air, no_fire, no_planet, pass/colour, pass/window, sums_card, tables, tiles, world |
| colour.airless.1 | 2802 | bound, craters, hash, kit_airless, lattice, made/air, made/blocks, made/cover, made/crowns, made/globe, made/ground, made/inputs, made/lamps, made/light, made/look, made/nearWaterPaint, made/pass_colour, made/pieces, made/relief, made/sky, made/turf, made/wetGround, no_air, no_fire, pass/colour, pass/window, planet, relief, sums_card, tables, tiles, world |
| colour.airless.2 | 2533 | bound, craters, fires, hash, kit_airless, lattice, made/air, made/blocks, made/cover, made/crowns, made/fire, made/firePaint, made/globe, made/ground, made/inputs, made/lamps, made/light, made/look, made/nearWaterPaint, made/pass_colour, made/pieces, made/sky, made/turf, made/wetGround, no_air, no_planet, pass/colour, pass/window, sums_card, tables, tiles, world |
| colour.airless.3 | 3062 | bound, craters, fires, hash, kit_airless, lattice, made/air, made/blocks, made/cover, made/crowns, made/fire, made/firePaint, made/globe, made/ground, made/inputs, made/lamps, made/light, made/look, made/nearWaterPaint, made/pass_colour, made/pieces, made/relief, made/sky, made/turf, made/wetGround, no_air, pass/colour, pass/window, planet, relief, sums_card, tables, tiles, world |
| near.living | 4428 | bound, fires, hash, kit, landed, lattice, made/air, made/airFar, made/airNear, made/blocks, made/bulges, made/cover, made/crowns, made/fire, made/firePaint, made/globe, made/ground, made/groundPaint, made/inputs, made/lamps, made/light, made/look, made/nearWaterPaint, made/pass_far_corners, made/pass_near, made/pieces, made/plants, made/relief, made/rivers, made/sky, made/turf, made/wetGround, pass/land_corners, pass/near, piece, relief, sums_card, tables, world |
| near.airless | 4253 | bound, fires, hash, kit_airless, landed, lattice, made/air, made/blocks, made/bulges, made/cover, made/crowns, made/fire, made/firePaint, made/globe, made/ground, made/groundPaint, made/inputs, made/lamps, made/light, made/look, made/nearWaterPaint, made/pass_far_corners, made/pass_near, made/pieces, made/relief, made/rivers, made/sky, made/turf, made/wetGround, no_air, no_plants, pass/land_corners, pass/near, piece, relief, sums_card, tables, world |
| far.living | 4102 | bound, craters, fires, hash, kit, landed, lattice, made/air, made/airFar, made/airNear, made/blocks, made/cover, made/crowns, made/fire, made/firePaint, made/globe, made/ground, made/inputs, made/lamps, made/light, made/look, made/nearWaterPaint, made/pass_far, made/pass_far_corners, made/pieces, made/relief, made/rivers, made/sky, made/turf, made/wetGround, pass/far, pass/land_corners, piece, relief, sums_card, tables, world |
| far.airless | 3927 | bound, craters, fires, hash, kit_airless, landed, lattice, made/air, made/blocks, made/cover, made/crowns, made/fire, made/firePaint, made/globe, made/ground, made/inputs, made/lamps, made/light, made/look, made/nearWaterPaint, made/pass_far, made/pass_far_corners, made/pieces, made/relief, made/rivers, made/sky, made/turf, made/wetGround, no_air, pass/far, pass/land_corners, piece, relief, sums_card, tables, world |
| sky | 1161 | bound, hash, made/air, made/airFar, made/blocks, made/globe, made/inputs, made/pass_sky, made/pass_sky_corners, made/sky, pass/sky, pass/sky_corners, relief, world |
| smooth | 78 | bound, pass/smooth, pass/window, piece |
| keep | 9 | pass/keep, pass/window |
| show | 13 | pass/show, pass/window |
| sort | 278 | bound, made/blocks, pass/sort, world |
| heights.living | 1946 | bound, craters, hash, kit, lattice, made/blocks, made/cover, made/fire, made/foot, made/globe, made/inputs, made/pass_maker, made/pieces, made/relief, made/riverBends, made/rivers, made/sky, made/turf, pass/make, relief, sums_card, tables, world |
| heights.airless | 1946 | bound, craters, hash, kit_airless, lattice, made/blocks, made/cover, made/fire, made/foot, made/globe, made/inputs, made/pass_maker, made/pieces, made/relief, made/riverBends, made/rivers, made/sky, made/turf, pass/make, relief, sums_card, tables, world |
| fine.living | 1941 | bound, craters, hash, kit, lattice, made/blocks, made/cover, made/fire, made/foot, made/globe, made/inputs, made/pass_maker, made/pieces, made/relief, made/riverBends, made/rivers, made/sky, made/turf, pass/make, relief, sums_card, tables, world |
| fine.airless | 1941 | bound, craters, hash, kit_airless, lattice, made/blocks, made/cover, made/fire, made/foot, made/globe, made/inputs, made/pass_maker, made/pieces, made/relief, made/riverBends, made/rivers, made/sky, made/turf, pass/make, relief, sums_card, tables, world |
| slopes.living | 1946 | bound, craters, hash, kit, lattice, made/blocks, made/cover, made/fire, made/foot, made/globe, made/inputs, made/pass_maker, made/pieces, made/relief, made/riverBends, made/rivers, made/sky, made/turf, pass/make, relief, sums_card, tables, world |
| slopes.airless | 1946 | bound, craters, hash, kit_airless, lattice, made/blocks, made/cover, made/fire, made/foot, made/globe, made/inputs, made/pass_maker, made/pieces, made/relief, made/riverBends, made/rivers, made/sky, made/turf, pass/make, relief, sums_card, tables, world |

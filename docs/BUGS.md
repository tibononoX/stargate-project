# Bugs

What is wrong in the game, and whether it is mended. One line each; its cause, where known, is in the [backlog](BACKLOG.md).

- [ ] an empty box: not mended.
- [x] a ticked box: mended. Under "To confirm" till the owner has seen it right in the game, then under "Done".

**Keeping it** (the owner, 2026-12-16): a bug goes in the day it is seen, with where and when; it is ticked and moved in the commit that mends it; back
to "Not mended" if it is seen again. Only the owner's word moves one to "Done".

Three games, three lists: a bug goes under the game it was seen in, and under both when both have it.

# Stargate Galaxy, the Rust game

## Not mended

**Light and looks**
- [ ] Grass by the gate as flat pale triangles by day, all over the clearing · *video 3, 0:00 to 0:30*
- [ ] On an airless moon by day, the land within some 100 m to 1 km of the eye dark with a sharp edge, rocks seeming to float over it (Rust game, planet-3000-7-2 and planet-3000-3-moon-3, `desk --shot`) · *2026-12-21*
- [ ] A moon's gate placed near a pole, its land dark at every hour (Rust game, planet-3000-7-2 and planet-3000-3-moon-3) · *2026-12-21*
- [ ] Reed beds, cattails, papyrus and mangrove roots drawn by nothing while 36 to 28 px across: their models listed only to 36 px (`lying.rs` `far`), their specks shown only under 28 (`givenWay` has no row for beds; today's `thingsGlsl.ts` l.141 the same); by reading, not seen (the Rust game; today's the same, listed there) · *2026-12-22*
- [ ] No lip of soil round the rocks sunk in the Rust game's ground, where today's has one (land 16, `mounds.ts`): the near ground's parallax reads its nearest 96 from a block, `Mounds_`, that the game never fills (`Given::empty`, draw/src/given.rs l.94; filled only from today's written views, l.116); by reading, not seen (Rust game) · *2026-12-22*
- [ ] The Rust game: the warm shelves' banks, reefs and sea grass change shape on the way down over world 3000 (1.16 N, 41.20 W; the owner's video of 2026-12-22, 11-45-51: "underwater lines" shrinking from some 840 km, back at 700, growing at 250, their final shape at 57): measured straight down at 2560 by 1440, from 1,100 km down to 25, the shelf the map's second level (some 7 km) gives grows into a bank some 10 km wider when its third level (some 1.7 km) comes in, from some 350 km down within some 250 km of the point under one; read with the second level alone, the shelf stays as it was all the way down. Banks lie where the map has the sea some 60 to 120 m deep, reefs along 6 to 16 m, and the two levels put those depths kilometres apart. The pale band the haze laid over the shallows, which moved with the map's reads, is gone with the haze. Now a coarser level's sea floor on a shelf is its finest level's mean over each cell (`world/src/tiles/shelves.rs`): there the second level lies 0.7 m off it, 12.7 m before; a cell of 7 km read smoothly still blurs a rim 2 to 5 km wide, which the third draws sharper. Not mended (the owner's video of 2026-12-22, 13-48-48: "a bit better, but two main issues are still here"): over 0.71 N, 41.05 W a shelf under 25 m deep some 30 to 50 km wide, which every level of the map holds alike, is drawn some 80 km wide and turquoise below some 300 km and a thin rim, the rest as land, above: coloured by its levels (F4), the first drawn live from the second level, the second from the bake's finest pages, which read the same levels; why the bake draws it so much thinner is not found yet · *2026-12-22, videos 11-45-51 and 13-48-48*
- [ ] The Rust game: from some 1,100 km up, ragged white patches along a coast some 1,000 km south of world 3000's gate country (0.71 N, 41.05 W), over the sea by the shore; seen in the owner's video of 2026-12-22, 13-48-48, from 0:31, and straight down at 1,100 and 2,000 km. Drawn from the bake's coarser pages; what they are (snow, ice, salt or flats) not looked into yet · *video 13-48-48, 0:31*
- [x] The Rust game: through the jumper's windshield the land is seen as the glass's mirror of the sky and the ground, its trees, far trees and sky not: the glass, drawn on both sides, was seen from within as a whole mirror (its face from behind, `max(dot(n, v), 0)` none), in the things' pass, before the trees, `afar`, `dots` and the sky, and keeps no depth, so those drawn after replace it (`draw/src/list.rs`, since 91e0b71a); mended: its back culled as today's (the card's front, its triangles turning the other way round here), it and its glows drawn after the sky (`desk` `windshield`) · *the owner, 2026-12-22: "The view of outside should be identical to external view"*

**The owner's play-through** (video 4)
- [ ] Sat in a seat of the jumper it is not flown from, the hints bottom right offer its power key, which does nothing there · *video 4, 0:23 to 0:31*

**Against today's** (its tests, run with `--release -- --test-threads=1`; the same on f78374c1, before 9b's ranges)
- [ ] Its pieces of land at the 1km view not today's: the sea at -1,437 m where today's is at -1,559 (world `pieces`) · *2026-12-21*
- [ ] The moon view's card told otherwise than today's: its sea and lowest land, how far its levels reach, where its map is read (world `moment`) · *2026-12-21*
- [ ] Covers not today's at over 1 % of places (world 161, 107, 41: lava plains, high ground, ice), and more stands at a seed alone than today's (world `worlds`) · *2026-12-21*
- [ ] The moon view drawn 113 of 255 apart from today's picture, nearly every pixel (planet-3000-3-moon-3, desk `whole`) · *2026-12-21*
- [ ] The suns view drawn 48 of 255 apart from today's picture, every pixel (world 69 at 9 h, 900 m up, desk `whole`) · *2026-12-21*
- [ ] Five more failing on rust-conversion at 7960c615 (found by the Earth check's session, 2026-12-22, not looked into here): `one_comes_down_on_a_body_where_today_s_does` (world `bodies`), `the_numbers_of_a_world_are_today_s` (world `numbers`: a block of 976 bytes where today's is 992), `a_place_is_drawn_as_today_s` and `a_gate_s_place_is_drawn_by_its_seed_alone` (world `place`), `a_sky_at_any_hour_is_today_s` (world `sky_hours`) · *2026-12-22*
- [x] From a moon, its planet never among the worlds near when it is the gate's: no way back to the gate's world by its own frame (`sim::near` was told it had no land) · *2026-12-21, mended the same day*
- [x] A small moon's own reach (six of the world's radii) shorter than the one at which it took the jumper (its Hill sphere, by the sky's radius): its planet took it back at once, over and over, once the planet was near · *2026-12-21, mended the same day*
- [x] Seed 107's smallest moon 180 km in its planet's sky, 162 km as its own world: one moon, two sizes · *2026-12-21; no fault, closed with a test, the owner's word, 2026-12-22: its land is 177.5 km from its middle on the mean, its craters' hollows in it; 162 km is its map's sphere at its lowest place (world/tests/rock.rs `a_small_moon_is_one_size_in_a_sky_and_as_its_own_world`)*
- [x] The Rust game, the look from high up: the season's snow near (and what lies by it) took the far land's raggedness the other way round from the far land's snow, so the two lines differed by about 1.2 °C where they meet (up to some 5); and the grass's tufts kept today's snow and rock lines without it, so they grew on rock the ground showed, or stopped short of it, by up to some 500 m of height · *found by reading in the phase 9 mapping, 2026-12-22, mended the same day*
- [x] The Rust game: a third world near was never made ahead, its choice asking each frame of a store that held two (`desk/src/made.rs` `OTHERS` 2 against `sim::near::HELD_MOST` 4); and a world drawn beside was drawn out of the view too, a whole scene's frame for nothing, its scene holding the near ground's rings it never paints (some 320 MB) · *found by reading in the phase 9 mapping, 2026-12-22, mended the same day*
- [x] The Rust game: the Graphics setting "trees (how far)" reaches only the painted crowns (`u_treesTo`); the trees themselves are drawn to 6.5 km at every quality (`desk/src/forest.rs` `REACH`, against `screened.rs`) · *found by reading in the phase 9 mapping, 2026-12-22; the owner: they follow it, Low 3 km, Medium 5, Ultra 8 (plan 06, 9b r); mended the same day*
- [x] The Rust game's culling guard test (`desk/src/sight.rs` `every_renderer_asks_the_sight`) failing: five of the lines it looks for had moved (the far tiles kept through a re-centre, `by` and `now`), and four passes new in the frame were never named (`sunseen`, `others`, `rays`, `shafts`) · *found by reading by the plant generator's session, 2026-12-22, mended the same day*
- [x] A planet's night side lit past its day's edge from far off: a wide grey band from its moon, lit patches from 200,000 km (the far air's picture too coarse for a small planet) · *the owner, 2026-12-21, mended the same day*
- [x] The Rust game: walking by the jumper asked for memory each time what one meets was gathered again (desk memory `a_beat_at_the_jumper_asks_for_no_memory`: 26 times walking aboard, 20 walking out): the trees' trunks (bd7c8892, merged 2026-12-22) were made anew as round posts each time, each its outline. Kept now as the stumps' are (`Met::post`) · *found by the test, 2026-12-22, mended the same day*
- [ ] The Rust game: a planet with air seen as a thin crescent from its moon is lit otherwise as the sky's ball than by its own scene drawn beside: the ball's crescent wider, an orange band inside it and a dull red glow on its night side, the scene's thin and pale with its air's rim (seed 107's planet from its smallest moon, 320 x 180: the lit pixels 1.15 of 255 apart on the mean, up to 102). A ball goes to its scene and back only out of the view meanwhile (phase 9a); an airless moon's ball and land agree (1.0 on the mean, 8 at most, as it comes in beside) · *2026-12-22*
- [ ] Seed 107's smallest moon's flight (desk jumper `a_small_moon_s_land_is_drawn_beside_and_taken_over_unchanged`) drew the moon beside in 0 beats before the switch while three other sessions' builds and flights ran: its scene not made in time, the switch then a pop; alone, 711 beats. Seen twice (2026-12-21, 2026-12-22) · *2026-12-22*
- [ ] The Rust game, world 3000 at -45.952,-43.094 by night: at some 1,480 km the whole night side's glow changes at once from brown to purple (`--pops=30 --at=...`, 144 parts by up to 400 of 255 going up) · *found by a helper's pop flight, 2026-12-22, not looked into*
- [ ] The Rust game, over the gate's clearing at 9 to 32 m: 259 frames of pops, 2,598 parts (`--pops=30`), no pictures kept · *found by a helper's pop flight, 2026-12-22, not looked into*
- [ ] The Rust game, world 3000 at -45.952,-43.094 from 75 km: one lake frozen on one side of a straight diagonal line and open on the other (lake ice by each piece's depth?) · *found by a helper's pop flight, 2026-12-22*
- [x] The Rust game: the world left at a switch is drawn beside from a scene opened anew (`Making::keep`) while its land still says its pieces were made (`Land`'s cache, kept as it was): they are not on the new scene's card, so it draws them from lists never written (heights and slopes of nought); far off it shows little (desk jumper `a_small_moon_s_land_is_drawn_beside_and_taken_over_unchanged`: its ball after it by 0.27 of 255) · *found by reading, a helper of 9a, 2026-12-22, not mended; its pages are forgotten since (`Land::hold_pages`)* · *mended 2026-12-22: its pieces' lists copied from the scene that drew it (`Scene::pieces_from`, at `Making::keep`)*
- [ ] The Rust game: the first beat a world is drawn beside, its sky's hour not told yet (`heavens.axes` all nought), the eye over it is put at its middle, its way unknown (`beside::seen_there`: seed 107's small moon at -161,852 m, its middle one at -479,000 m), and that frame is drawn and laid in so · *found by a helper of 9a measuring, 2026-12-22, not mended; `Land::pages_soon` leaves such an eye out*
- [x] The Rust game: the switch to a small moon 0.74 of 255 off the frame before, where the frames before are 0.07 (desk jumper `a_small_moon_s_land_is_drawn_beside_and_taken_over_unchanged`, failing on rust-conversion at 71de78ad): the jumper's HUD (merged 529d5c9e) drawn on a bare world's frames, its figures read from the new world from the switch · *2026-12-22, mended the same day: no HUD on a bare world's frames, as no jumper (desk `hud.rs`); 0.02 again*
- [ ] The Rust game: the small moon's flight once had the world left drawn beside in 114 of the 143 frames it was in view (desk jumper `a_small_moon_s_land_is_drawn_beside_and_taken_over_unchanged`), the next two runs 115 of 115: when it is ready varies, not looked into · *2026-12-22*
- [x] The Rust game asks for memory as one boards the jumper by the gate, 20 to 26 times (desk `memory` `a_beat_at_the_jumper_asks_for_no_memory`): each tree's trunk near whoever walks is a new list (`sim::met::round_solid`'s outline, by `Forest::trunks`, since bd7c8892) · *2026-12-22, seen by the jumper's HUD session* · *mended the same day on rust-conversion, 71de78ad: a post kept and found by its own box, `sim::met::post_around`*
- [x] The Rust game asks for memory hovering at the jumper's controls, its HUD's hologram laid (desk memory `a_frame_at_the_jumper_s_controls_asks_for_no_memory`, its hover part new with the HUD's phase 3, failing on rust-conversion at 12f47027): a list of 24-byte items grown once, then another reserved; the release backtrace names `Forest::beat` and `RawVec<[f64; 3]>`, but next to frames that cannot be its callers (a buffer's drop, a string's Debug): the linker folds alike code, so neither is sure; to be read with line tables (`CARGO_PROFILE_RELEASE_DEBUG=line-tables-only`). The same run, alone but with other sessions building, a whole world's beat failed before it counted (`settled`: "8 pieces still wait", its 60 s out), as the relief helper saw twice under load; mended: the trees' runs, 24 bytes each (`draw::trees::Run`), a new most of them in view grew the forest's list and the card's after it (`Forest::beat`, `Trees::stand`); every list of runs now made as large as it may be once, one of the pool's at each of its two levels (`trees::RUNS`), not the HUD's. Not seen failing again; it passed alone at 12f47027 and after the merge too, so it came and went with what arrived as it hovered · *2026-12-22, mended by the jumper's HUD session*
- [ ] The Rust game: world 3000's ground baked from afar has more hard steps than its test allows (desk globe `the_ground_from_afar_is_baked`, failing on rust-conversion at a268a0b1): 1,144 of its 23,498 sharp pairs of texels, 49 in 1,000, where 40 is the most (33 when 9b, h was done); not looked into, perhaps the sea's floor by its depth (9b, t) or the ground's tone tied to the land (9b, u), merged since · *2026-12-22*
- [ ] The Rust game: the card is no longer told the land as today's game told it (world moment `the_card_is_told_the_land_as_today`, failing on rust-conversion at ad2c70c3): 16 numbers off, the land's and the sea's heights (`u_land`, `u_sea`: -1,559.52 m here, -1,559.24 today, in 1km, space, night and fly-5km) and the small moon's (`u_sea` -28,295 against -28,236, its `u_toMap` turned); not looked into, perhaps a merge that moved the worlds' land · *2026-12-22*
- [ ] The Rust game: world 3000's big lakes in its lake district (53 N, 38 W), straight down from 10 km, end along long straight lines with saw teeth, and the land beside them drops in straight cliffs along the same lines, as if cut along the edges of pieces or of the map's squares; the same before and after 9b q's smallest lakes (seen by its helper, rust-9b-lakes at 154f21b1) · *2026-12-22*
- [ ] The Rust game: `the_pieces_seen_are_today_s` (world/tests/pieces.rs) fails on rust-conversion at 76cd4c28, with the views of `rust/worlds/` there: from 1 km the first quarter is another piece than today's (its depth 13 where today's is 14), so the pieces chosen are no longer today's; without that folder it is skipped, and passes (seen while testing 9b y) · *2026-12-22*
- [ ] The Rust game: `whole_worlds_are_drawn_as_today` (desk whole) fails on rust-conversion at 76cd4c28, in today's look (`--old-look`), with the views of `rust/worlds/` there: every view but one off today's picture, the dusk's by 1.23 of 255 on average and a fifth of its points by over 3, where 0.2 and 0.2 % are allowed (seen while testing 9b y, whose land baked for afar is not drawn in that look) · *2026-12-22*
- [ ] The Rust game: `a_world_s_ground_is_today_s` and `what_stands_by_a_seed_alone_is_today_s` (world/tests/worlds.rs) fail on rust-conversion at 76cd4c28, with today's answers there (`rust/answers/`): world 3000's cover is another at some 10 of its 384 places (desert told sand sea, meadows desert, the Mediterranean evergreen forest), and of its big things 10,542 of today's 37,060 are missing, 3,187 added; without the answers they are skipped, and pass (seen while testing 9b y) · *2026-12-22*
- [ ] The Rust game: straight down over world 3000's bay (22.7 N, 40.9 W), the snow on its far islands and coasts changes its light at the same heights going down and coming up (some 2,440, 2,150 and 1,440 km, by 3 to 8 of 255 over 3 or 4 frames at 960 by 540, by 5 to 14 at 2560 by 1440; none without the pages): the land's light comes from its mesh's slopes, which step as the mesh's detail does, and the snow, sharp now that the land is baked for afar (9b y), shows it where it was soft before; its colour itself holds (seen with the pages tinted) · *2026-12-22*
- [x] The Rust game: walking by the jumper asked for memory again, 12 times a beat (desk memory `a_beat_at_the_jumper_asks_for_no_memory`; seen by 9a's helper at 4e729bff, and on rust-conversion at 20aa14e5): a trunk's post, kept under its circle's box, was never found again once its eight sides went round the circle (`round_post`, from the collision work merged in a2a6fefd), so it was made anew each beat; the stumps' the same · *2026-12-22, mended the same day: kept and found by the post's own box, `sim::met::post_around`*
- [ ] The Rust game: the test that runs at world 3000's ancient tree nearest the gate (desk trees `he_stops_at_an_ancient_trunk_as_it_is_drawn`) fails on rust-conversion at 20aa14e5: he is stopped 7.3 m from its middle, 51 m from where he starts, where its trunk and he make 1.45 m; the trees by the gate moved with the climate's fixes (merged 1fb5a3c0), so likely another trunk or a stone is now in his way, not looked into · *2026-12-22*
- [ ] The Rust game's tests that open world 3000 by the gate (desk `hud`) fail to settle it within a minute while other sessions compile (`settled: "0 pieces still wait"`, twice; the run before, 42 s of its 60): what waits is not said · *2026-12-22, seen by the jumper's HUD session*
- [ ] The Rust game: `--full` does not open the window full screen: it is set (`desk/src/window.rs`, `o.told.full`), then the saved graphics settings are applied right after (`Screened::apply`), and their full screen off puts it back at 1600 x 900; F11 does it · *found by the plant maker timing, 2026-12-22, not mended*

**Found by reading** (by the Ascended Editor's research, 2026-12-22; not seen in play, not run)
- [ ] The shadows of what stands, switched off mid-run, would freeze: `Suns::give` returns when off and only ever writes `u_shaded` 1 (world/src/moment/suns.rs:125-134); latent while `--bare` is set at start alone · *2026-12-22, found by reading*
- [ ] The star map's pointing hand never shows: egui's cursor (`set_cursor_icon`, ui/src/map/galaxy.rs:218, system.rs:312) is never read by the window · *2026-12-22, found by reading*

## To confirm

Mended; the owner has yet to see them right in the game.

- [x] The Rust game: a beat over woods asked for memory (desk memory `a_beat_of_a_whole_world_asks_for_no_memory`, failing since b6baee6d): the lists by which fallen trees are laid, the squares read for them, and each beat the list of the tiles kept, all made anew (`lain.rs`, `Forest::laid`, `Woods::squares`); their room is kept now · *2026-12-22, mended the same day*
- [x] The Rust game: since the bamboo (2fb34d88) no tree got its picture, on any world, wherever the jumper's numbers were not on the card, and nothing said so: the trees were waited for and never came (seen on world 35, desk `trees`). A value of the bamboo's paint had the name of one of the jumper's functions (`rubbed`), and a shader is cut to what it names by its words; renamed, held by draw `only_the_jumper_reads_its_numbers`, and what a world still waits for is told by its trees' numbers · *2026-12-22, mended the same day*
- [x] The Rust game: from some 2 km down a haze came over the sea, grey at 2 km and nearly white at 1 km over world 3000's shelf (the owner's video of 2026-12-22, 11-45-51, 0:55: "it's too strong an I think we should remove it completely from the planet for now, no haze until weather is being worked on"): the weather's fog, the low haze over warm wet land and the gate country's low mist. Now, with the look from high up, the land and the sea are seen through the air's gas alone, near and far; the sky keeps its own (`world::sky::HAZE_ON_LAND`) · *video 11-45-51, 0:55, mended 2026-12-22*
- [x] The Rust game's Ascended Editor, the Nature Viewer: its trees stood in rows never followed the seasons ("the new year slider it added isn't changing the tree's look"): told their look once, at full leaf, and never again, and given the north's seasons wherever they stood (on world 3000, by its gate in the south, half a year off). Dressed now as the game's own are (`desk::pool::dress`), again as the date moves, in their half of the planet (rust/ascended/src/stood.rs). The world's own woods, in the game and in "A patch of forest", followed them already (`Pool::looks`) · *the owner's words, 2026-12-22, mended the same day*
- [x] The Ascended Editor's Nature Viewer, "A patch of forest": all backdrop, nothing of the patch drawn. Framing a patch moved the eye's spot but left where it was framed where the view first stood, up to a kilometre off, and the land was cut round that (since 6bb56698, rust/ascended/src/families/trees.rs) · *2026-12-22, mended the same day*
- [x] The Rust game: an eye put far off by `--at` hung some 1.8 km over its ground (world 66 at -48.40, -8.22): its height was told over the gate's ground, and the window's title said the height asked while that ground was not yet read; it lands within some 2 s now, 1.70 m over the land as drawn (desk `landing`) · *the owner, 2026-12-22*
- [x] The Rust game: black views where the ground is lower than the gate's (world 3000 at 41.8° N, 128.0° E, a wood 294 m under it, from 2 m all of it, sky too; world 66's deserts, 1.3 to 1.8 km under): with no mist, its sum was nothing times endless under the gate's ground, no number, and the land's light with it (`mist_at_eye`); seen since the land's haze was left out · *2026-12-22*
- [x] The Rust game: the ground round the eye black where the land lies far under or over the gate's (world 6's sand sea at 27.06, -91.59, 865 m over it, world 66's, in a small window; in a window 2,560 wide, past some 4 km): which tiles are near was measured from the planet's ball, not from its land (`sort.wgsl`) · *found by the plant maker, 2026-12-22*
- [x] The Rust game: the air under the horizon read ten times too bright from more than 100 m under the gate's ground, its ways going on through the planet (`globeUnder_`) · *found by the plant maker, 2026-12-22*
- [x] The Rust game: trees on plank roots seemed to stand in a second, spiky trunk (world 3000's gate): their walls stood round the model's middle, not their trunk's, and met beside it, two of them a pointed cone, thin boards up to 7.5 m high; now round the trunk, lower, wedges ("their trunk's base is doubled and spiky, it was already the case before") · *2026-12-22, mended the same day*
- [x] The Rust game: some standing trees near fallen ones with their roots tilted up off one side, a fallen one's slope put on them (the fallen trees' slopes kept by their cell rounded, which two trees can share: 178 of the 13,911 round world 3000's gate) · *2026-12-22, mended the same day*
- [x] The Rust game would not open a world to fly over at 025cfd34 ("shared: u_bakedOf is not there", 2 s in): the land baked for afar put its stand-ins in only where it found none of its pictures, and a view given empty has a point for every picture bound, its pages' too, though not its table; now by its table (`Pages::new`). A plain view opened, so the tests run did not see it · *2026-12-22, mended the same day*
- [x] The Rust game: the grass's seed heads their kind's colour near, white on its far cards ("grass tips colored close to the camera but white afar, make sure impostors follows the grass type, colors, sizes etc correctly"): the cards' pictures painted a head as straw made brighter · *the owner's words, 2026-12-22, mended the same day: a picture's second channel holds how much of a texel is heads, coloured by its kind's heads' colour as near (`card_pixels.wgsl`), and far off its straw and heads by their shares (`grassFarStraw`); docs/plant-maker-plan/15*
- [x] The Rust game: on foot from the start at a place far from the gate (`--walk --at=...`), the player falls through the land before its ground there has come, and is drawn from under it (world 66 at -44.047,72.469: 294 m under; world 3000's gate too, by the owner; world 113 at 64.793,-162.246: 233.8 m under, "You're still under the ground"); flying is held over the ground (`beats.rs`), walking is not · *found by the plant maker timing, the owner's words, 2026-12-22, mended the same day: a walker over a metre under the land is stood on it again (`desk/src/walking.rs` `UNDER_LAND`), 1.7 m up there since*
- [x] The Rust game: grass far from the gate grew by the gate's climate: its summer, how much colder it is now and its half of the year are read once a world, at the gate (world/src/moment/meadow.rs:22-37, under.rs:59-60), so where one lands far off it may stand in snow or be gone from green ground (Rust game) · *2026-12-22, found by reading (the plant maker's); mended the same day: read again where the grass's chart is laid (`the_grass_reads_its_own_place_s_climate`)*
- [x] The Rust game: through the gate to another system's world (or one opened in place), the night sky stayed the first world's: its stars carried over, a seed's stars asked once; now the new system's asked as one goes over, the old shown till they come · *2026-12-22, found by reading, mended 2026-12-22*
- [x] The Rust game: a VIRPIL stick's axes, shown moving in the devices' list, never bound on the Controls page: an axis was taken only once moved more than half its whole way from where it rested, more than a stick goes from its middle to an end; now a quarter of its way, the one moved furthest, a hat from its middle · *the owner's words, 2026-12-22, mended 2026-12-22*
- [x] The Rust game: one walked into the bigger trees, inside their trunks: an ancient tree's or a relic's post was half as thick as its trunk is drawn (today's numbers), and every post's eight sides stood inside its bark; now as thick as its model's trunk, its sides round it · *video 5, 0:09, 0:16, mended 2026-12-22*
- [x] The Rust game: in the jumper's seats it is not flown from, the view turned only while Left Alt was held or after a tap; now the mouse looks round there always, its key the pilots' alone · *video 4, 0:23 to 0:31, mended 2026-12-22*
- [x] The Rust game: the jumper's cabin white at night, its lamps far too bright: they were drawn full, not dimmed by the dark outside, and the eye not metered by the cabin; now both as today's · *video 4, 0:08 to 0:33, mended 2026-12-22*
- [x] The Rust game: sat in the jumper's pilot's seat, the view far too low: 0.83 m over its floor, some 0.5 m under his eyes; now from his posed eyes, 1.33 m over it, as today's · *video 3, 0:52, mended 2026-12-21*
- [x] The Rust game: in the jumper, its floor slippery and the player going through it: his body's feet were put on the land some 0.65 m under its cabin's floor, which the rules' walker stood on; now on its floors · *video 3, 0:33 to 0:47, mended 2026-12-21*
- [x] The Rust game: one walked through the gate, its DHD and the trees: the walker met only rocks and stumps; now the ring's feet, the DHD and the trunks as today's has them, and every such post as tall over its own ground (today's stood 99 m over the gate's ground) · *video 3, 0:04, 0:10, 0:13, mended 2026-12-21*

# Play in 3D, the WebGL game

## Not mended

- [ ] Trees on plank roots seem to stand in a second, spiky trunk: their walls of bark read face-on as a pointed cone beside it (`trees/grownMesh.ts` planks; the same in the Rust game) · *2026-12-22*

**Detail changing in sight** (planned: [DETAIL_PLAN](DETAIL_PLAN.md))
- [ ] The tree line drops on far ridges, and does not follow the trees' real height · *video 1, 3:09*
- [ ] Woods from the air: slim, sparse trees near, and past some 700 m full round crowns, the far trees drawn by groups (world 3000, -41.594, 120.724, 260 m up) · *2026-12-17, since the species of each world*
- [ ] Ponds some 1.5 km wide gone between 25 and 80 km up (a taiga, world 3000, -45.952, -43.094) · *2026-12-16*

**Speed**
- [ ] 40 frames a second in flight, 20 at the worst, the limit being 60 · *video 1, 2:05, 2:22, 3:52*
- [ ] "Preparing the 3D view" for 40 s with its bar already full · *video 1, 0:03*

**Light and looks**
- [ ] Faint straight rays in the sky beside the moon · *video 1, 3:25*
- [ ] Grass by the gate as flat pale triangles in the moonlight · *video 1, 0:46, 0:59*
- [ ] Some trees pale and bright on black ground · *video 1, 2:31*
- [ ] A bluish patch some 200 m wide on the woods round the player, seen from straight above (world 3000, -10.129, -72.659, 450 and 900 m up) · *2026-12-16*
- [ ] Someone standing in the gate's shadow is still lit by the sun · *2026-12-11*
- [ ] Reed beds, cattails, papyrus and mangrove roots drawn by nothing while 36 to 28 px across: their models listed only to 36 px (`lying.rs` `far`), their specks shown only under 28 (`givenWay` has no row for beds; today's `thingsGlsl.ts` l.141 the same); by reading, not seen (today's game; the Rust game the same, listed there) · *2026-12-22*

**From space and high up** (seen 2026-12-13 and 14, to be looked at again: the light has changed since)
- [ ] A soft yellowish disc on the land right under one, from 1,500 km up (world 3000, -38.256, -98.498); in its light or its air, not in its ground's colour · *2026-12-16*
- [ ] At 220 km the land's relief ends at a line; a black square at the view's edge; pitch black seas · *video 2*
- [ ] From 100 to 20 km the relief is worm-like ridges all of one size · *video 2*
- [ ] From 100 to 20 km shadows are black blurred blobs with stripes · *video 2*
- [ ] 34 to 45 frames a second from 100 km down to 600 m · *video 2*
- [ ] An airless world's land is flat and without relief from 10 km up (world 126) · *2026-12-13*

## To confirm

Mended; the owner has yet to see them right in the game.

- [x] The ground gone, pale between the trees, as the jumper comes down low from space (K'Tau, -14.008, 58.507): under 1,000 m its land stayed the last picture made of it from higher up, since 4a85b2ec (2026-12-16) makes one from 700 m up · *the owner, 2026-12-17, mended the same day*
- [x] The jumper's lamps come on bright, then dim · *video 1, 1:01, mended 2026-12-16*
- [x] Powering up changes how the outside is seen · *video 1, 1:11, mended 2026-12-16*
- [x] Bands of colour in the sky · *video 1, 1:35, mended 2026-12-16*
- [x] The pilot seen only when zoomed in · *video 1, 2:06, mended 2026-12-16; not tried high up*
- [x] "MATCHING GROUND SPIN" while braking low over the land · *video 1, 2:25, 3:11, mended 2026-12-16; not tried in flight*
- [x] The night darkens while hovering with the headlight on · *video 1, 4:05, mended 2026-12-16; not tried at that place*
- [x] Cliffs in waves and teeth, their shape jumping: tears in the land, where a river was forgotten · *video 1, 4:02, mended 2026-12-16*
- [x] A jagged wall across a frozen river (world 3000, -2.797, -42.757) · *mended 2026-12-16*
- [x] Two rivers crossing over one another, and not blending where they meet · *picture, mended 2026-12-16*
- [x] A river's bed dry for a stretch, between a stream and the river it becomes (world 3000, -10.129, -72.659) · *picture, mended 2026-12-16*
- [x] Rivers pop: a thin pale band from afar, a wide bed nearer · *video 1, 2:18, mended 2026-12-16*
- [x] Brooks fade out for a stretch where the finest land ends · *2026-12-16, mended the same day*
- [x] The ground's colours and patches are lost on the way up to space · *mended 2026-12-16*
- [x] Grass does not colour the ground past where it is drawn, as the trees do · *mended 2026-12-16*
- [x] A net of wavy snow lines over high country from 1,000 km up · *2026-12-16, mended the same day*
- [x] The ground of thin woods too bright up close, darker past 200 m · *2026-12-16, mended the same day*
- [x] Trees growing in the rivers, and trees along them that are not the biome's · *picture, mended 2026-12-16*
- [x] Arms of a river running aside into the woods and stopping · *sketch, mended 2026-12-16*
- [x] A straight edge in the land's shade from 5 km to 500 m · *video 2, mended 2026-12-14*
- [x] The coolest red dwarfs far too big and bright · *2026-12-06, mended 2026-12-16*

## Done

- [x] The land goes spiky and the ground is drawn wrong as the jumper takes off and starts to fly: the cockpit's lit HUD left its picture on the texture unit (30) the land's maker reads its rivers by since bf895611 (2026-12-16), and the card refused to make each beat's first piece of land, which kept another's heights (WebGL alone: the land's rules are right) · *the owner, 2026-12-17, mended the same day, seen right by the owner the same day*

# The 2D game

## Not mended

None listed.

## The videos

1. The night flight over the rivers, world 3000, 2026-12-16: `debugRun-rivers-ground-night-16-12-26.mkv`.
2. From space to the ground, P3W-451, 2026-12-14.
3. The Rust game on foot by the gate, the jumper walked in and sat in, world 3000, 2026-12-21: `2026-12-21_22-55-39.mkv`.
4. The Rust game at night by the gate, the jumper walked in and sat in at the back, world 3000, 2026-12-22: `2026-12-22_00-23-23.mkv`.
5. The Rust game at night by the gate, walked into its bigger trees, world 3000, 2026-12-22: `2026-12-22_00-21-00.mkv`.

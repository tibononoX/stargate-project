# 01. The maker now, and how each family replaces today's

Part of [PLANT_MAKER_PLAN](../PLANT_MAKER_PLAN.md). The Rust game read at 66fba77c (2026-12-21), at rust-conversion's 4e729bff, and for the
rework at eb507bd3 (2026-12-22): line numbers are eb507bd3's, the same at 4e729bff but in `flown.rs` (l.143 there for l.147), `ground.wgsl`
(l.316 for l.317) and `numbers/mod.rs` (5 fewer). Paths are from `rust/`. Nothing was built or run for this part. ~: unsure.

## The rework

The owner, 2026-12-22: "It's a full rework" (the index, "Asked"). Read so: what grows and lies on a world is made anew from its seed, climate and
ground, family by family, as many kinds as its places call for under a cap and a cost its budget says (part 08); today's lists are neither the
target nor the limit, the web game no reference. **Each family, in its slice, replaces what today's game had for it, whole**: its kinds, the made
rules and passes that placed and drew them (by modules of our own), the tests that held them to today's (let go by leaving-todays-game.md, the
family's own in their place). No groundwork moves today's first: a slice changes its family's, and carries as it is what it must of the rest.

**What stays today's**: the trees and their passes, but kinds 12 and 18's models (parts 03, 04) and the climbers in their meshing (part 11);
where trees stand (the made `pass_grown`'s trees, `pass_roof`, `pass_under`, `treeStands`, the trees' rules of `treePlacesGlsl`); the land and its
ground's paint (phase 9's), but `grassed`, `stoneOf_`, `lichenOf_` (below); four things no plant (`stump`, `mound`, `drift`, `tipMound`: 9, 23, 28,
32); whatever no slice has reached yet.

## Three ways in

What grows or lies on a world reaches the screen by one of three ways, rocks by a fourth (system pages: rust/docs/systems/a-worlds-species.md,
a-tree-grown.md, a-tree-meshed.md, trees-drawn.md, plants-made.md, things-drawn.md, grass.md, rocks-made.md, where-things-stand.md).

| Way | What goes by it now | Made by | Kept and drawn near | Far off | Asks the sight in |
|---|---|---|---|---|---|
| **T, a tree kind** | 31 kinds, every slot (`kinds.rs` `KINDS`): 28 with species, the snag, the two made by hand | a species from the world's seed: `forms/src/species.rs` (`Genes` l.113, `Build` l.147, `Whole` l.167, `whole_of` l.254); grown in `forms/src/grow/`, meshed in `forms/src/mesh/` | `desk/src/pool.rs`: each species at seven ages; `draw/src/trees.rs`, two levels | pictures from 12 × 12 ways (`draw/src/pictured.rs`), dots by the tile (`desk/src/afield.rs`), groups (`desk/src/groups.rs`), the woods' colour (`desk/src/crowns.rs`) | `forest.rs`, `afield.rs` |
| **P, a thing** | 43 kinds: a bush, rocks, a stump, a fern, stones, the tuft, 32 plants (`forms/src/things.rs`) | the flora's makers (`forms/src/flora/`: `makers.rs`, `more.rs`, `parts.rs`), each plant's numbers in `kinds.rs`, written from today's text by `tools/today/answers/plants.ts` | `desk/src/sprigs.rs`, made with the rocks by `quarry.rs`; `desk/src/lying.rs` lists what lies near | specks: 8 × 8 pictures of 32 px (`draw/src/specks.rs`, `desk/src/specked.rs`) | `lying.rs`, `specked.rs` |
| **G, the grass** | 9 grasses, rows shared by 14 grassy covers (part 02) | `forms/src/grass.rs` (`GRASSES` l.24; 288 cards of 128 × 64) | blades to 32 m (`world/src/turf.rs`, `desk/src/turfed.rs`, `draw/src/grass.rs`) | cards to 750 m (`desk/src/meadowed.rs`, `draw/src/meadow.rs`), then the ground's paint | `turfed.rs`, `meadowed.rs` |
| Rocks | 10 forms a world, 8 rocks and 2 stones, by its bedrock and seed | `forms/src/rocks/` (`style_of`, `mod.rs` l.84; `rocks_of`, `whole.rs` l.218) | as things | as specks | as things |

**Gone since** (2026-12-23, step p3-12 of "Finishing the game"): row P and the old rocks. Every thing on the ground is its world's own by now (parts
04, 05, 06, 09, 10, 19), so today's 32 plants, its grass tuft and its rocks' drawing left the Rust game with the seven programs' texts that drew them:
`flora/kinds.rs`, `flora/more.rs`, ten makers of `makers.rs`, `desk/src/sprigs.rs`. Five makers stay, which some small plants are still made by. The 43
numbers stay: the land's rules write them, and each names what its world has there. This page tells how it was before.

## Where a kind is chosen

- **Where a tree or a thing stands, and as which kind**: the made rules, `world/rules/made/pass_grown.wgsl` (660 lines: one `main_` of 655 for
  trees and things, `fr.u_what` telling which), `treePlacesGlsl.wgsl` (476), `thingsGlsl.wgsl`, `pass_lies.wgsl`, written from today's game by
  `tools/today/modules.mjs` and compiled into Rust for the processor too (`world/src/lib.rs` l.8-18, `made!`; `world/build.rs` `ASKED`), which
  places them (`world/src/patch/stand.rs`). A thing's kind is drawn by `mayBe` (`treePlacesGlsl.wgsl` l.46, called for things alone), swapped
  by cover in `ofCover` (l.109), kept by `keptAt` (l.155), sized by `sizeIn` (l.267); the wet ground's by `wetKind` (`wetGround.wgsl` l.40); a
  rock's or a stone's form in `main_` (l.394-405); 6 bits of its word hold it (l.409). A desert's tree is kind 12, the column cactus (l.513);
  `jungleOf` (`treePlacesGlsl.wgsl` l.365) gives 18, bamboo; kinds 12 and 18 never die (l.621).
- `Spot::kind` (`world/src/numbers/kinds.rs` l.81) is only the processor's copy of the trees' choice: `roles_of` uses it to know which kinds a
  world grows, in what climate (`trees.rs` l.138). A tree kind changed is changed on both sides.
- **A world's forms** (`own_forms.rs` `forms_of` l.15): a bit each from salt 4219, beech to **cactus (32, half the worlds)**; thickets from
  4220. Only the desert's cactus density is gated by it (`pass_grown.wgsl` l.172); the cactus's role is asked of every world with desert (`trees.rs`
  l.95, `kinds.rs` l.84). `blooms_of` (l.22) draws the flowers' colours from 4219 after them: a form added to `OFTEN` changes every world's flowers.
- **Which species fills a tree kind** (`world/src/numbers/trees.rs`): `ASKS` (l.23, 28 rows); `picked` (l.219) weighs the kinds that must differ
  against those already made, so **a new row goes at the end**; `fewer` (l.244) folds a world to 20 species; `BY_HAND`'s two (l.67) take their
  reach and thickness after it (l.210-215), kinds 12 and 18 counted nowhere, never ancient or dead (`NEVER_DEAD`, `kinds.rs` l.49).

## What each family finds, and what its slice replaces

| Family, slice | There now | Its slice replaces, whole |
|---|---|---|
| Grass, 1 | `GRASSES`, the same on every world, its cards drawn from fixed seeds (5153, 5154); the rows' numbers again in the made `grassy.wgsl` (9-long tables, `grassOf__tufts` l.34, what each is seen as far off, `SEEN0_` to `SEEN2_` l.162-166, `seenBy_` l.182) and in `grassed` (`turf.wgsl` l.42), which the far land reads (`globe.wgsl` l.460) and the ground past the cards (`ground.wgsl` l.317) | the rows by a world's own kinds and their pictures; `grassy` and its five passes; `grassed` |
| Cacti, 2 | slot 12 placed and gated, a reach of 0.9 m by hand (`BY_HAND`, `trees.rs` l.67), nothing drawn; no low cactus | the column's model (part 04); low kinds of its own, the first family of things: our things' programs and where things lie start here |
| Bamboo, 3 | slot 18, the monsoon forest's (`kinds.rs` l.145), 3.9 m by hand, nothing drawn | its model (part 03) |
| Mushrooms, 4 | `mushroom` (17): five fly agarics, domes, the maker's two other caps unused (`makers.rs` l.211-227) | 17 by a world's own kinds |
| Stones, 5 | rocks 1 to 8, stones 11 and 12: ten forms a world by its bedrock's style and its seed (`rocks/mod.rs` `FORMS` l.61, `style_of` l.84) | those by a world's own kinds of rock and stone, big rocks included; their pieces of `main_` |
| Bushes, 6 | `bush`, `berry`, `thorn`, `greyShrub`, `heather`, `gorse` (0, 18, 22, 24, 34, 35), the same on every world (part 09) | those six by a world's own kinds; `wetKind` (`wetGround.wgsl` l.40: it puts heather, 34, on bogs) |
| Small plants, 7 | `fern`, four flowers (`yellow`, `orange`, `white`, `spike`), `lichen`, `cushion`, `paddle`, `heart`, `bracken`, `glasswort`, `lily`, `reed`, `cattail`, `papyrus`, `iris`, `pencils`; the grass-like `tuft`, `tussock`, `cotton`, `feather`, `hummock` | those 22 by a world's own kinds, the grass-like from the world's grass genes (slice 1); `stoneOf_`, `lichenOf_` (`inputs.wgsl` l.590, l.586: the shares of `lichen` and `cushion`, read by `keptAt` alone) |
| Vines and lianas, 8 | nothing: today's were never brought over (part 11) | new, laid on the skeleton in the meshing |

## How a family replaces today's

**Its kinds** are made by a maker of its own (`forms/src/`, its genes' ranges in one table: part 08) from the world's seed, climate and grounds,
kept apart on one world as `picked` keeps the trees that must differ (`trees.rs` l.219-240). Today's list for it leaves the game: `GRASSES` and its
fixed seeds (slice 1), the rocks' styles and forms (5), the family's rows of `flora/kinds.rs` (2, 4, 6, 7). A list may stay in a test as a
yardstick (the nine grasses: an Earth-like world's meadow, steppe and tundra still believable), never as a target.

**Its rules and passes** go into modules of our own, held by the docs' check from then on (it leaves made files out: `tools/src/tree.rs` l.39).
The made files (`draw/shaders/made/`, `world/rules/made/`) are written by `tools/today/modules.mjs` from today's views (`rust/worlds/`, out of
git): never changed by hand, nor today's web code. By what today's is:

| Today's | Ours in its place | For |
|---|---|---|
| A made module only the family's passes use | written anew in `draw/shaders/`, named where it was: the `//! uses:` line of the pass's own wrapper (`pass/*.wgsl`, ours already) or `programs.txt` (`a=b`, `every` for all); the made one put in `TAKEN` (`modules.mjs` l.404), no longer written | grass, slice 1: `made/grassy` (234 lines) and the five passes reading it (`pass_tufts_corners`, `pass_blades_corners`, `pass_blades`, `pass_cards_corners`, `pass_cards`; their `main_` 41 to 104 lines), with the tufts' choice of kind by place |
| Programs several families share | programs of our own beside them: rows in `programs.txt`, in the frame's list (`draw/src/list.rs`, the things' pass l.98), the sun's maps' (`draw/src/suns.rs`) and the sight's `ASKS`; each reworked kind drawn by ours, today's drawing the kinds no slice has reached | the things: `things`, `plant`, `specks`, `painter`, `sprigged`, `plantshade`, `rockshade` with `made/strewn`, `painted`, `specked` (some 1,900 lines). Ours from the first family of things (slice 2); each after adds its kinds (bushes, 6, the depth-first run for cut-outs); the last moves the four that are no plant into ours as they are, and today's go |
| A whole function of a made rule of land | written under its name and arguments in a rule of `world/rules/` (a-rule-of-land.md: the card and the processor alike); `modules.mjs`, run where today's views are, leaves the made one out and names ours in the uses (l.19, l.306, l.378). Its file's name not one it skips (l.19: `tile`, `places`, `lies`, `ground`...) | where things lie: `mayBe`, `ofCover`, `keptAt` (111 lines, cut under 100), `sizeIn`, `roomOf` (`pass_lies.wgsl` l.37), from the first family of things, today's lines for the kinds no slice has reached copied as they are; `grassed` (1); `stoneOf_`, `lichenOf_` (7); `wetKind` (6) |
| A piece of a function the trees or the land keep | a call of ours there, by a line of `tools/today/lean.mjs`, the tool the main Rust session changes made rules with (phase 9b) | slice 5: a rock's and a stone's form (`pass_grown.wgsl` l.394-405), a stone kept off the wet ground's and the salt rim's plants (l.314, l.372); slices 3 and 8: what the trees' programs paint anew (a bamboo's nodes and leaves, a climber's ropes), in `flora.wgsl`'s painted functions (`painted_trees` l.154, `paintedFlora` l.877, their `_bake` copies), where today's materials (32, 35, 36) will not do. The ground's own paint (moss on humus, `inputs.wgsl` l.732-740; the lips round rocks, `moundOne`, `bulges.wgsl` l.82) is the land's: asked of the main Rust session |

**Its tests of today's** go by rust/docs/recipes/leaving-todays-game.md, narrowed to what is still today's, gone with the last of it; in their
place the family's own: plausible (sizes, shapes, where each grows, life only where it can be), the same from one seed twice and apart from two,
within its limits (kinds, triangles, memory, time to make), culled (`every_renderer_asks_the_sight` with its rows).

| Slice | Today's tests it lets go | Kept |
|---|---|---|
| 1 | `the_grass_s_pictures_are_today_s` (`forms/tests/grass.rs` l.12) | `a_patch_of_grass_has_its_ground`, `a_squares_covers_are_packed_as_today_s` (`world/tests/turf.rs` l.23, l.72): the ground's covers, which the grass reads |
| 2, 3 | `the_plants_of_a_world_are_today_s` (`world/tests/numbers.rs` l.78), for kinds 12 and 18 | every other tree kind's role, share and species |
| 2, 4 to 7 | each its kinds of `the_plants_among_the_things_are_today_s`, `the_things_kinds_are_today_s`, `the_plants_year_is_today_s` (`forms/tests/plants.rs` l.29, l.61, l.86), and of the big and small things of `trees_and_stones_stand_where_today_s_do` (`world/tests/places.rs` l.101), `what_stands_by_a_seed_alone_is_today_s` (`worlds.rs` l.194), `a_tile_is_given_what_today_s_is` (`patch.rs` l.34) | their trees, whole; `the_card_answers_as_the_processor` (`world/tests/card.rs` l.93) for every rule of ours, given the family's numbers (else it tries nothing: a-number.md) |
| 5 | `a_world_s_rocks_are_today_s` (`forms/tests/rocks.rs` l.31) | `the_rocks_grain_is_today_s` (l.93): the grain stays (part 06) |

## A world's kinds on the card: values, made with the world, one world's held

- **Values, never a number in a shader's text** (rust/docs/recipes/a-number.md: each world would be a program of its own). A family's kinds'
  numbers go at the end of `World_` (`world/rules/world.wgsl`), which every program and the processor's rules read: 992 B now, past 9b's
  `shallows_`; a block may hold 64 KB (wgpu's default, which `draw::limits` keeps: `draw/src/lib.rs` l.51). Arrays sized by the family's cap,
  filled to the world's count in `numbers::with` (`world/src/numbers/mod.rs` l.100), as the trees' rows are (`tree_rows` l.80). Those words are 0
  in today's views and answers, which `the_numbers_of_a_world_are_today_s` (the main Rust session's) is to leave out, as a-number.md says; no
  slice waits for it (it compares no number since `World_` grew: below). What one program reads as the year turns is in its own block, as
  `u_plantLooks` in the specks' (`sp`). Today's per-kind tables in the made text (`BALLS`, `SCALES`, `flora.wgsl` l.2571, l.2629; `SIZED`,
  `thingsGlsl.wgsl` l.3; `ROOMS`, `treePlacesGlsl.wgsl` l.467; the grass's) and rules by kind number (`thereNow`, `givenWay`, `flora.wgsl`
  l.2593, l.2606), the same on every world, stay for today's kinds alone.
- **Made with the world.** All that grows is made with the world's `Forest` (`desk/src/forest.rs` l.96: the pool, the things, the grass) when
  the world is first flown over (`flown.rs` l.147) or gone over to (`switching.rs` l.178), the one before let go: one world's set at a time. A
  family's kinds are numbers of the world's own, made with its block ahead (`desk/src/ahead.rs`: its sky, land and scene on a job's thread), so
  the block holds them from its first frame. Their models and pictures, the costly part, are made with the `Forest` at the switch, as the
  trees' pool is, on the jobs' threads (`Need::Ahead`, as the grass's pictures: `meadowed.rs` l.65). By ship the switch comes far from the
  ground, so they are ready before any can be seen (grass within 750 m, `meadowed.rs` l.18; things within 3 km and 250 m, `lying.rs` l.20;
  trees' dots to some 6.5 km); through a gate it comes at the tunnel's end (`tripping.rs` l.130): made as one steps out, as the trees are.
  **Made ahead** with the world's land, asked of the main Rust session (`ahead.rs`, `switching.rs`, `tripping.rs`; no phase of its plan has it
  at 8ca437a6), two worlds' sets would be held while one flies between them. The worlds drawn beside (up to three, `sim::near::SCENES_MOST`)
  hold their blocks alone: what grows is drawn only on the world flown over (`Flown.forest`, `flown.rs` l.78).
- **What a kind costs**, a world's (twice once two are held); part 08's budgets give each family its cap:

| A kind of | On the card | Made, one thread |
|---|---|---|
| Grass | 32 pictures of 128 × 64 with their smaller sizes: 1.4 MB (today's nine: 288 pictures, 12.6 MB) | some 16 ms (the 288 in 0.14 s: grass.md) |
| Thing | its specks, two pictures of 256 × 256 a layer, five sizes (`specks.rs` l.17-19, l.117): 0.7 MB; its model's corners | today's 32 plants 37 ms, a world's rocks 33 ms (their pages) |
| Tree | seven ages' pictures, 384 × 384, two pictures, six sizes (`pictured.rs` l.15-23): some 1.6 MB an age, 11 MB a species | 76 ms an age, some 0.5 s a species |
| Any | its numbers in the world's block: tens of bytes | |

## What is in Rust to build with

| Piece | Where | Good for |
|---|---|---|
| `Tuft::of`, `Conifer::of` | `forms/src/builds.rs` l.70, l.191 | builds from a place, a mark and a sort |
| `Colours::of`, `Leaf::of` | `pigment.rs` l.105, `leaf.rs` l.115 | a world's colours; a leaf's shape |
| `YearHere`, `LeafYear` | `year.rs` l.48-101, 96 steps | a year's look, flowering |
| `Bark::of_stem` | `bark.rs` l.128 | seeded rings 0.09 to 0.24 m apart, read by `flora.wgsl` l.522-527 as `u_barkC`: one even spacing a model; bamboo's uneven nodes told by its corners (part 03) |
| `sword` | `mesh/fronds.rs` l.160 | a stiff blade (agave, leaves as strips); private: `pub(crate)` where a family uses it |
| `tuft_at`, `Mark` | `age.rs` l.178, `place.rs` l.113 | a tuft's age (private); a place's mark |
| `limb`, `path`, `card`, `clump`, `buds`, `rosette`, `turned` | `forms/src/flora/parts.rs` l.15 to l.223 | tubes, cards, clumps, a solid turned from a profile (mushrooms) |
| The flora's materials | `flora/mod.rs` l.54-71: `RINGS` 32, `SPIKE` 41, `FUNGUS` 46 | none yet for a cactus's skin (35), a pad (36), a lance leaf |
| Corners of 12 floats | `flora/mod.rs` l.147 `STRIDE` | a grown tree's layout: a maker's mesh in `mesh::tree::Made`, `.packed()` (`packed.rs` l.97-126), is a pool model with no growing and no wood field; its `foot`, what stops a walker (b4d1fe2f), set by the maker |

Not in Rust: today's `bamboo`, `ribbed`, `cactus` and `pads` makers, which the new ones are not held to. The wood field (`mesh/wood.rs`), its
cell some 0.12 m for a column, cannot make ribs, nor count them in its uv as mat 35's spine dots need (`flora.wgsl` l.915-926): **a cactus needs
a ribbed tube of its own.**

## The limits

| Limit | Where | Now | What it means here |
|---|---|---|---|
| **Tree kinds: 31** | `Afar` `u_pool`, `u_spheres`, `u_squashes` [217] (`blocks.wgsl` l.247-250); `u_kindTones[31]`, `u_kindYears[124]`, `u_looks[62]`; `crowns.rs` `KINDS` 31 | **31 of 31 used** | a kind ≥ 31 gets no pictures, no dots (`pool.rs` skips pool numbers ≥ 217); one species a kind a world: cacti and bamboo vary within their one slot each |
| Per-kind rows | `World_` `treeOwn_[32]`, `treeElders_[16]` (`world.wgsl` l.33-34) | | a 33rd kind grows `World_` |
| Lower storey | 5 bits (`pass_grown.wgsl` l.647, read at `pass_roof.wgsl` l.26) | | a kind under the roof must be under 32 |
| Pool numbers | 9 bits (73 kinds × 7 ages); `PLANTS_AT` 448 (`draw/src/trees.rs` l.12) | | looser than the 31 |
| Far tiles' kinds | `Afield` `[u64; 4]` (`afield.rs` l.35) | | pool numbers from 256 (kind 36 at ages 4-6) fold, and never get their 64 px pictures |
| **Thing kinds: 64 a world** | 6 bits of a thing's word (`pass_grown.wgsl` l.409; `world/src/strewn.rs` l.58) | 43 today, the same on every world (`things.rs` `MANY` l.18), 21 free | a world's kinds of things share the 64: a family's take the numbers its today's kinds leave, then free ones; part 08's budgets split them. A number the made `main_` names keeps its meaning till the slice that replaces that piece (1 and 11, a rock and a stone; 23, a termite mound, l.157; 36, the salt rim's plant, l.373; 37, a lily, l.389): the world's kind there is its own |
| Grass kinds | none in a word (the card's own); pictures in one array | 288 layers | 2,048 layers (`draw/src/lib.rs` l.53): 64 kinds of 32 pictures; memory binds first |
| Covers | 5 bits | 32 of 32 | none can be added: a family's kinds go by place (climate, ground, wetness, wood), not by new covers |
| Size of one standing | 7 bits × 0.01 (`woods.rs` l.15) | | a tree at most 1.27 × its model; a thing's size a 7-bit share of its kind's range |
| Triangles a tree | `LIMITS`, `mesh/tree.rs` l.21 | full and middle, by age: young 3,600/1,300, half-grown 7,200/2,500, grown 12,000/4,000, old and ancient 15,000/5,000, dead 5,000/1,800, ancient dead 7,000/2,400 | a column or a clump held to them and to aims of its own (parts 03, 04) |
| Lying things | one a cell at most: the small things' cells 1.4 m (some 5,100 a hectare), the big ones' 5.6 m (some 320); `MOST` 8,192 (`lying.rs` l.18), a list's first room | | the beat walks every thing of the tiles held round the eye (4 to 9 small tiles of 90 m; big ones of 358 m) and lists those near and in sight; specks cost the card and the tiles' making, not the beat. Part 08's budgets |
| Code | the docs' check (`tools/src/docs/limits.rs`): a file over 800 lines, a function over 100 or with over 8 arguments, a file using over 8 other systems fail; a struct over 25 fields is only said (`Genes` has 23) | | a family's genes are a struct of their own, not in `Genes`; a made module taken over is held from then |

## Seeds already drawn

A new family's genes come from a stream of their own (`Stream::new(seed, salt)`): a salt already drawn with the same seed ties two things
together. As read at 66fba77c, the same at eb507bd3 (every `Stream::new(` outside the tests):

| Drawn with | Salts |
|---|---|
| A world's seed (`rules/`, `world/`, `sim/`, `sound/`, the rocks) | 3 to 9, 11, 30, 31, 35, 36, 61, 62, 65 to 68, 70, 72 to 78, 90, 98 to 101, 120, 121, 125, 130, 140, 160, 161, 170 + i, 306 + a try, 401, 800 + i, 840 + i, 880, 881, 889, 890 + i, 2001 to 2050, 2300 + k (the rocks' forms), 3100 + i, 3130, 3200 to 3799, 4101, 4110 + c, 4219 (a world's forms, then its autumn and bark, then its flowers' colours), 4220 (its thickets), 4800 to 5299, 0xb01e |
| A species' seed (`forms/`: grown, meshed) | 7, 12 to 29, 31 (`makeGrown`'s variation), 41 to 46, 51 to 53 |
| No salt of a world: fixed seeds, the same on every world | 5151 and 5152 (a patch's tufts and blades, `turfed.rs`), 5153 and 5154 (the grass's pictures, `grass.rs`), 5161 (the groups' trees, `groups.rs`), 77 (`things.rs`); 1, 7 and 17 elsewhere (the weather, a score, the gate) |

**The plant maker's block: salts 6000 to 6164**, none drawn today (nor up to 6199): the grass 6000 to 6019, the cacti 6020 to 6039, bamboo 6040
to 6059, mushrooms 6060 to 6079, stones 6080 to 6099, bushes 6100 to 6119, small plants 6120 to 6139, vines and lianas 6140 to 6159 ~, with a
world's seed or, for kinds 12 and 18 and the climbers on a tree, a species'. A salt is a rule's, never a kind's: kind k takes its own seed by
`seed_in` (`forms/src/species.rs` l.209), as each tree kind's candidates do (`trees.rs` l.221): a kind more needs no salt more. A test (slice 1)
fails where a salt of the block is drawn twice or outside the plant maker's files, or those files draw one outside it (some are shared on purpose
today: 4219; 90, 160, 2002, 2004).

## Culling now

The skyline round the eye (`sim/src/skyline.rs`, 512 ways, thick woods 8 m higher) is asked by every renderer through `desk/src/sight.rs` (`shows`
l.78, `shows_under` l.82). **A program of our own needs its row in `ASKS`** (l.118-128), or its name among what is not on the land (l.132): the
guard, `every_renderer_asks_the_sight` (l.138, passing since 5e65aea6), fails till it is said. Culling by the card's depth is not used, a reason
of the design (rust/docs/systems/a-world-flown-over.md, "What is not seen"). **Under a nearer leaf**: the trees are drawn depth first (`early`),
then lit where the depth is equal; the things are lit at once (`draw/src/list.rs` l.98-102): the bushes' slice brings our things' depth-first run.

## The frame's time now

2560 × 1440, world 3000 (b9d73259): the whole frame **8.75 ms** in a hilly view, **12.81 ms** by the gate, against 10. The far trees' pictures
some 4 ms; the trees' depth 2.25 and their light 1.34; things 0.17 as models, 0.41 with specks; things and grass 0.77 (the pages' figures).
**A family adds tenths of a millisecond at most, or takes the place of what it costs.** No page gives **the processor's beat** (P tells it by its
parts: `desk/src/forest.rs`, `lying.rs`) nor **the sun's maps**, whose passes carry no times on the card (`draw/src/suns.rs`; the frame's do,
`draw/src/frame.rs` l.170), drawn again as the light turns 0.03° or the eye goes 3 m on foot (`world/src/moment/suns.rs`): part 08 times both.

## Found on the way, not this plan's to mend

- Stale: rust/docs/systems/things-drawn.md says a thing behind hills is drawn (b9d73259 mended it); a-tree-meshed.md says "not yet called";
  `forms/src/things.rs`' head says 44 kinds, `MANY` is 43. The sight's guard, failing at 66fba77c by reading, was mended at 5e65aea6.
- Tests failing on rust-conversion: ten, in its BUGS.md (part 08's table; none run here). `the_numbers_of_a_world_are_today_s` compares no number:
  our block is 992 B, today's kept ones 976, and it stops at its first seed (`world/tests/numbers.rs` l.56); BUGS.md has the two the wrong way round.
- Reed beds, cattails, papyrus and mangrove roots drawn by nothing while 28 to 36 px across: models listed to 36 px (`lying.rs` `far`), specks
  shown under 28 (`givenWay`, `flora.wgsl` l.2606), as in today's game; by reading; in BUGS.md. Slice 7's kinds are drawn by ours.
- **No lips round the rocks**: the made `moundsNear` and `moundAt` (`bulges.wgsl` l.73-94) read a block, `Mounds_`, the Rust game leaves empty
  (`Given::empty`, `draw/src/given.rs` l.94; filled only from today's written views, l.116). By reading; in BUGS.md.

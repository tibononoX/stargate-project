# 12. The build plan: slices 3 to 8, what each family hands the Ascended Editor, the state

Part of [PLANT_MAKER_PLAN](../PLANT_MAKER_PLAN.md). The start, the order and why, what every slice keeps, the budgets and how a slice is timed
are in part [08](08-the-build-plan.md), with slices 1 and 2; the four ways a family replaces today's code, in part [01](01-the-maker-now.md). Each
slice below replaces what today's game had for its family, whole; it starts with the owner's OK and is marked done here when it is. Its budget
is its row of part 08's tables. Read at rust-conversion's 8ca437a6 (2026-12-22), paths from `rust/`; nothing built or run. ~: unsure.

## Slice 3: bamboo

- **Replaces**: `BY_HAND`'s bamboo row.
- **Made**: a maker of its own (part 03), reached by `Sort::Culms` and `Build::Culms`, kind 18's row at the end of `ASKS`; salts 6040 to 6059.
  One of five forms a world (thicket, giant, thorned, grove, mountain) by its role's place; culms of metamers, internodes by the skewed profile,
  nodes, sheaths, branches, leaves; a clump of 6 to 8 culms (a grove's single ones 1.5 to 2.2 m apart); one model a kind and age, within
  `LIMITS` and its form's aim (~3,200 to ~4,000 full); its `foot`.
- **Drawn**: as every tree (corners near and middle, pictures, dots, groups, the woods' colour); nodes painted where each corner's place along
  its culm falls in the form's profile (some 32 numbers at the end of `World_`), by a call of ours put in `paintedFlora` and `paintedFlora_bake`
  by a line of `lean.mjs`; leaves as cut-outs or strips, whichever measures cheaper.
- **Placed**: where the made rule gives 18 (monsoon forest); out of `fewer`'s count, its ancient and dead shares 0; the monsoon's stands move
  with its reach (said). Elsewhere later, if the owner asks (O4: part 03, "Not done here").
- **Culled**: with the trees; no new program; the guard passing.
- **Tested** (part 03): the model at each age the bamboo maker's, on 200 seeds; the longest internode at 0.35 to 0.5 of the count; nodes where
  the profile puts them, at both levels; a clump never one culm; a grove's culms never under 1.5 m apart; a walker stopped at a clump and at a
  grove's culm; none past its form's cold or on a bare world; the profile read back; the same seed, the same clump, two apart; pictures within
  1.6 MB and made within 76 ms an age.
- **Let go**: the copy of `the_plants_of_a_world_are_today_s` made again, apart in kind 18 alone; kind 18's stands in the three placement tests
  (`trees_and_stones_stand_where_today_s_do`, `what_stands_by_a_seed_alone_is_today_s`, `a_tile_is_given_what_today_s_is`), card and processor
  still alike.
- **Timed**: a monsoon forest of a world with bamboo; world 3000's places.
- **Done when**: three worlds' monsoon forests stand clumps of their world's form, the same near and far; within budget; a-worlds-species.md and
  a-tree-meshed.md said.
- **Risks**: the costliest model; leaves' cut-outs are the trees' largest cost (`early` 2.25 ms), so strips may win; a grove's post a culm
  changes `forest.rs`, phase 9's too.

## Slice 4: mushrooms

- **Replaces**: thing 17 (`mushroom`, five fly agarics) and its row of `forms/src/flora/kinds.rs`.
- **Made**: a maker of its own grown from `makers.rs` `mushrooms` (part 05): outlines morphed between a few silhouettes by the seed, bent by age;
  proportions by form; within 104 triangles a mushroom (64 at the middle level). A world's own kinds, four at most: one or two for its woods by
  their trees, one for its meadows, one that rots wood; salts 6060 to 6079.
- **Drawn**: by our things' programs (slice 2's), gills, pores, warts, the agaric's skirt and ruffs painted; models to 22 px, then specks till
  under a pixel.
- **Placed**: by our rules: by the trees where today's `keptAt` keeps 17; in meadows, rings growing 0.1 to 0.35 m a year; where dead wood
  lies ~; in season by each kind's numbers.
- **Culled**: by our programs; the guard passing.
- **Tested** (part 05): caps ≤ 25 cm and stems within their form's proportions, on 1,000 seeds; none out of season, on a bare world, sand, ice
  or salt; kinds apart in looks, four at most; the same seed, two apart; rings by their age; triangles counted on the mesh; made within 5 ms ~.
- **Let go**: kind 17's rows of the plants' three tests (`forms/tests/plants.rs`) and its stands in the three placement tests.
- **Timed**: an autumn wood of world 3000 and of two other seeds, at a `--now` in their autumn.
- **Done when**: three worlds' autumn woods and meadows show their own kinds; within budget; plants-made.md said.
- **Risks**: small; too many would read as a carpet (flora/07's counts).
- **Made** (2026-12-22): as written, but: today's row of `kinds.rs` and its tests kept till today's last plant goes (the editor's Model Viewer
  shows it); a kind's covers are told a bit each, so that "where dead wood lies" is any wood's floor; no shadow under them. Counted where the
  game's own lists stand them, world 3000, 12 places each: 25 a hectare in woods (0 to 53), 29 in meadows (0 to 51). 0.24 ms a kind. Seen in
  the engine: the seven forms close, and an autumn wood of world 3000. Not timed, nor seen on two other worlds, yet.

## Slice 5: rocks and stones

- **Replaces**: things 1 to 8, 11 and 12; `Form`, `FORMS`, `STONES`, `BALLS`, `style_of`, the forms of `pieces_of` and salts 2300 + a form
  (`forms/src/rocks/`); `quarry.rs`'s rocks by bedrock (`ROCK_TINT`), `paint_of` for rocks, `underfoot.rs`'s slab; the made `main_`'s pieces that
  pick a form and keep a stone off the wet ground's and the salt rim's plants (`pass_grown.wgsl` l.393-405, l.314, l.372), by lines of `lean.mjs`.
- **Made** (part 06): a world's rocks (three at most: its bedrock, and what its crust makes where its places call) × the ways present (in place,
  fallen, river, shore, ice, wind, frost, crater, field) × wear by climate and age: 16 kinds at most, 2 to 4 forms each, 40 a world. The rocks'
  maker given a kind's genes; heaps one model; columns of 3 to 8 sides; lumpy ones a hull of 32 points; each form its light, its shape for
  walking, a middle level (a quarter of the triangles ~) and a few-faced copy. Salts 6080 to 6099.
- **Drawn** (part 13): by our things' programs; models to 22 px, the middle level to ~100 px, one picture a kind to ~3 px (small stones to
  250 m), then their tone through our `grassed`. Shadows: big ones by their models near, by the few-faced copies far; small ones over 0.5 m in
  the near map by their middle level.
- **Placed** (part 13): our stones' rule picks the kind by its way, then by climate; k = the kind's × `rockyOf` (read as it is) × the stony
  pattern or a fresh crater's blocks; sizes on a 7-bit log scale over the floors (0.3 m small, 0.6 m big, rising at the caps of 4,000 and 250 a
  hectare: O10); each small stone wholly in its cell; frost's rings; lie and burial by kind.
- **Culled**: as every thing, our programs' rows in `ASKS`; the guard passing.
- **Tested** (part 13): shape class and roundness per form; counts within 10 % under the caps, the caps' with the floors raised, none under a
  floor or out of its cell, on 1,000 seeds; nothing living on a lifeless world's stones; none buried in a scree or a pavement; river stones
  leaning 15 to 35°; the same seed, two apart, no twins; 16 kinds, 3,300 triangles a form ~, made within 150 ms; the block read back; one
  stopped at a boulder, one stepping onto a low stone.
- **Let go**: `a_world_s_rocks_are_today_s`; things 1 to 8, 11 and 12 in the three placement tests. **Kept**: `the_rocks_grain_is_today_s`,
  the grain staying as it is.
- **Timed**: a stony desert at k 0.2 or more (the caps reached), a river's bank, a scree under cliffs, world 3000's places.
- **Done when**: three worlds' stones read their grounds; models, middle level, pictures and paint meet unseen; walked on as they look; within
  budget; rocks-made.md said (its stale "asked by nobody yet" mended).
- **Risks**: every world's rocks change; the beat walks every thing of the held tiles (some 29,000 small stones at the caps, as many big ~): if
  over, each tile's walked largest first; the ground's own stones and the lips round rocks are the land's, asked of the main Rust session, and
  may differ from ours where they meet till then (said).

## Slice 6: bushes

- **Replaces**: things 0, 18, 22, 24, 34 and 35 (`bush`, `berry`, `thorn`, `greyShrub`, `heather`, `gorse`) and their rows of `kinds.rs`;
  `wetKind` (it puts heather on bogs), its other lines copied as they are.
- **Made** (part 09; as it came to be: part 16): a world's own kinds by eight places, eight at most, kept apart, folded past the cap. Tall ones grown by `Build::Shrub`
  (`forms/src/grow/shrub.rs`, genes a struct `Shrub`), meshed by the trees' mesher to ~2,000 triangles full and ~700 middle, given to the
  things; low ones by the flora's makers given each kind's numbers; mats by a new runner maker, which slice 7 takes. Salts 6100 to 6119.
- **Drawn**: by our things' programs, the trees' materials read from each kind's row of the trees' list (`PLANTS_AT`, room for 64:
  `draw/src/trees.rs`); **the things' depth-first run**, the depth alone with the cut kept, then lit where it is equal, its rows in `ASKS`; a
  bush lit as one mass; past the specks, their colour through our `grassed`.
- **Placed**: our rules' bush lines replaced and our `wetKind`; numbers today's six first, then two free; stands move (said).
- **Culled**: with the things; the guard passing with our rows and the new run's.
- **Tested** (part 09): plausible on 1,000 seeds (sizes, stems, dead share, canes rooting, snow and flag, each only in its place, none on a
  lifeless world); the same seed, the Rust's own kinds of eight worlds kept, two seeds apart, no twins; eight kinds, their triangles and time; the
  block read back; specks meeting the paint; a wood's edge, taiga, savanna, desert and heath each a believable kind (the yardstick).
- **Let go**: their rows of the plants' three tests and their stands in the three placement tests. **Kept**: the trees' grown and meshed tests
  (`Crown` untouched).
- **Timed**: a wood's edge and a heath of world 3000; a savanna and a mediterranean of two other seeds ~.
- **Done when**: three worlds' bushes read as their places' (a wood's edge, a heath, a savanna's thorn, a desert's grey shrub); within budget;
  plants-made.md, things-drawn.md and a-tree-grown.md said.
- **Risks**: grown models lengthen a world's making (0.6 s of one thread at the cap: O15); the depth-first run doubles the corners' work where
  bushes are thick.

## Slice 7: small plants

- **Replaces**: the other 22 things (ferns, flowers, iris, lichen, cushion, paddle, heart, the wet ground's five, pencils, and the grass-like
  `tuft`, `tussock`, `cotton`, `feather`, `hummock`) and their rows of `kinds.rs`; `stoneOf_` and `lichenOf_` (the shares of `lichen` and
  `cushion`, read by `keptAt` alone); then today's things' programs, once the four things no plant move into ours as they are.
- **Made** (part 10): a world's own kinds by nine places, 24 at most; `flower` with `Head::Daisy`, `Bell`, `Thistle` and a compound umbel;
  `stalks`, `lilies`, `beads`, `pencils`, `palm`, `domes`, `rosette`; `tuft` for the grass-like, its numbers from the world's grass kinds;
  creepers by slice 6's runner maker; fern fronds as strips cut by an analytic pinnate outline, the stub gone; flowers' colours from each
  kind's own stream, weighted as eight floras. Salts 6120 to 6139.
- **Drawn**: a kind's model reach and its specks' hand-over one number, so nothing goes undrawn at any width (BUGS.md's reed beds: the commit
  ticks it); cut-outs in slice 6's run; big leaves as big things to 3 km; ferns cast within 50 m; their colour past the specks through `grassed`.
- **Placed**: our rules' small-plant lines; 36 and 37 the world's salt-rim and floating kinds; in season by each kind's numbers.
- **Culled**: with the things; the guard passing.
- **Tested** (part 10): plausible on 1,000 seeds; the Rust's own kinds of eight worlds kept, two seeds apart, no twins; 24 kinds at most;
  something drawn at every width; specks meeting the paint; the four things no plant as they were.
- **Let go**: their rows of the plants' three tests and their stands in the three placement tests; the tuft's model in
  `the_things_kinds_are_today_s`. **Kept**: `a_worlds_flowers_colours_are_today_s` and `blooms_of` whole: the blossoming trees read its fourth colour.
- **Timed**: a meadow at a `--now` in its June, a damp wood, a marsh, an alpine ridge.
- **Done when**: three worlds' meadows, wood floors, marshes and alpine ridges show their own kinds; today's things' programs gone; within
  budget; plants-made.md and things-drawn.md said.
- **Risks**: the most kinds of any slice; the fern's cut kept out of a shader's text; the four kept things moved without a change.

## Slice 8: vines and lianas

- **Replaces**: nothing (today's were never brought over). Climbers off by default (an optional `climbers` in `Matter`): the 888 meshed and
  2,891 grown trees of today's answers stay to the bit.
- **Made** (part 11): laid in `Meshing::mesh`, once a level, after `woody` and before the leaves (`forms/src/mesh/climbers.rs`), within
  `LIMITS`, twigs last; five kinds (`ropeLiana`, `ivyCoat`, `beard`, `perched` and `brackets`, `aerialRoots`), a world's own form of each from
  its seed, salts 6140 to 6159; each species takes them by its role's place; the crown's box and ball taken without them.
- **Drawn**: masses and ropes over 5 cm ~ in the pool's models (middle level, pictures, dots, groups, the woods' colour, both sun maps); the
  thinner ropes an overlay per model at its two near levels, drawn for each laden run (`Run.laden`), faded by their width before the middle level
  ends, never thinner than a pixel; their tones and year at the end of `World_`; their materials by a call of ours put in by `lean.mjs`.
- **Placed**: masses by the role's place; thinner ropes by each stand's own draw against its place's load; nothing between trees (O19).
- **Culled**: with the host (its ball, the skyline, its levels); ropes inside its ball; no new program; the guard passing.
- **Tested** (part 11): none on a bare world; masses only where the role's place takes them; twining angle; 92 % right-handed; within `LIMITS`,
  5 ms a model ~; ropes in the model over the cut, the overlay's faded by the middle level's end; laden runs with their overlay; the far
  tiles' `stood` the same to the byte; today's trees unchanged with climbers off; the same seed, two apart.
- **Timed**: a jungle's edge of a world with lianas; a mild wood with ivy ~; world 3000's places.
- **Done when**: three worlds' jungles and mild woods carry their own climbers, the same near and far; within budget; a-tree-meshed.md and
  trees-drawn.md said.
- **Risks**: `pool.rs`, `forest.rs` and `trees.rs` are phase 9's too, merged with care; leaves cut for room thin the crowns; every tree of a kind
  and age carries the same masses (O20); laden runs double the trees' draws at most.

## What each family hands the Ascended Editor

Its tab comes right after its slice, built by the Ascended Editor's own session ([its part 03](../ascended-editor-plan/03-tabs.md) §3: a
`Family`, its rows, `make` on the pool, `facts`, Saved a thing at a time). The family hands it its one table of ranges, its numbers by name
(`NAMES`, `values`, `from_values`, as `numbers!`), a kind made from a seed and a place, and its facts:

| Slice, tab | Members shown | Reaches AE's view as | Its numbers by name (one `const` table) | Saved, a thing at a time | Facts measured |
|---|---|---|---|---|---|
| 1 Grass | a world's kinds, any seed's | `Model::Grass` (the world's block, the cards' pictures) | family, habit, path, height, thickness, bunches, width, section, taper, twist, droop, heads, tint, cured, year | a habit's ranges ~ | pictures' memory, time to paint, seen shares, tallest against 0.9 m |
| 2 Cacti | the five column forms; a world's low kinds | `Model::Tree` (slot 12); `Model::Thing` | ribs, rib depth, spine cover and colour, arms, skin, flowers, lean, height by age | a column form; a low form | triangles against aim and `LIMITS`, ribs, arms, `foot` |
| 3 Bamboo | the five forms | `Model::Tree` (slot 18) | culms, spacing, height, internodes, node, sheath, branches, leaves, arch, colour | a form | triangles, the internode profile, time an age |
| 4 Mushrooms | a world's kinds | `Model::Thing` | form, cap, stem, underside, veil, colours, together, how many | a form; the cap's bar ends at 25 cm | triangles, cap |
| 5 Rocks and stones | a world's rocks, kinds and forms | `Model::Thing` | rock, shape, edges, pieces, relief, skin, life, sitting, size law | a way's ranges ~ | triangles, roundness, shape class, time |
| 6 Bushes | a world's kinds by place | `Model::Thing` | form, height, width, stems, stems' life, lean, shell, leaf, armed, flag, resprouting, clone, flowers, fruit, twigs | a form | triangles, stems, dead share, time |
| 7 Small plants | a world's kinds by place | `Model::Thing` | each family's: ferns, horsetails, flowers and herbs, wet ground's, big leaves, grass-like, cushions and creepers, salt and roots | a form | triangles, time |
| 8 Vines and lianas | the five kinds on a host | `Model::Tree`, the host only viewed (W12) | way, hand, girth, taper, section, load, cloak, coat, beard, feet, leaf | a kind's form | triangles taken from the host's, ropes |

That plan's part 03 §3 still names today's lists for grass (the nine rows, 288 layers), stones (ten kinds, six bedrocks) and bushes (one model
each): to be aligned with the rework by its session.

## Where every slice is timed

Written in slice 0 (2026-12-22), mended in slice 1 the same day: the same flags before and after each slice, with part 08's `-Fresh ... --clear
--who="Plant generator, timing"`, each run alone. **The eye flown, not walked**: on foot from the start the player falls through the land before
its ground there has come and is drawn from under it (docs/BUGS.md); flown, it is held at eye height over the ground once it is there, so each
place is flown at `-9999` m (`--from=<east>,<south>,-9999,<left>,6`: 1.7 m over it, 6° down). **Check before reading**: the window's title says
how high the eye is (`1.7 m up`) and its size (`2560 x 1440`); `--full` is undone by the saved settings as the window opens (docs/BUGS.md), F11
does it. The places: the middle of a stretch of a cover whose cells round it are all of it (5 × 5), found on the Rust's own map, at an hour of
daylight there; slice 0's woods (snow in December) and walked places are dropped.

| Place | Flags |
|---|---|
| World 3000 by the gate: a forest floor, no grass (the other passes, the far land) | `--world=3000 --from=0,12,-9999,0,6 --now=1765000000000 --hour=14` |
| A savanna, world 3000: dense green bunches | `--world=3000 --at=6.403,-38.142 --from=0,0,-9999,0,6 --now=1765000000000 --hour=19` |
| A savanna, world 12: sparse dry bunches, evening | `--world=12 --at=37.961,33.730 --from=0,0,-9999,0,6 --now=1765000000000 --hour=2` |
| A steppe, world 66: stony where one stands, its grassy hills far off | `--world=66 --at=-44.047,72.469 --from=0,0,-9999,0,6 --now=1765000000000 --hour=14` |

With `--suns-timed` the sun's maps are drawn every beat and F8 tells their last drawing's card times beside the frame's.

## State

All built (2026-12-22 and 23). Written 2026-12-21; bushes, small plants and climbers added on 2026-12-22 (parts 09 to 11), mended against the code, then
rewritten the same day for the owner's full rework: each family made anew and replacing today's whole, by modules of our own; slice 0 down to the
sun's maps' flag and the places; the questions the rework answers closed. The owner's OK and answers the same day; slice 0 built (the flag,
its card times, the places above). Slice 1, the grass, built the same day (rust/docs/systems/grass.md): timed at the places above, mended
that day after slice 0's walked eyes were found under the ground. Slice 2, the cacti, built the same day on the owner's OK, by
their "path B" ("why would we write something only to replace it after?"): the column of five forms through the pool (`flora::ribbed`); a
world's own low kinds (`flora::cacti`), placed by rules of ours (`treePlaces.wgsl`, `thingSizes.wgsl`, `lies.wgsl`, taken whole from the made
text) in the place of a share of the desert's grey shrubs and its empty tussock cells, drawn by programs of ours (`sown`, `sownFar`,
`sownShade`: rust/docs/systems/things-drawn.md), each form askable by name for the Nature Viewer. Seen in the game on worlds 6 and 66 where the
world's own lists stand them; not timed (the owner: "Skip the timings for these"); the big low cacti some 40 a hectare on
the mean beside 25 columns, counted where the game's own lists stand them (0 to 71 over 24 deserts of worlds 6 and 66; the "1 to 4" first written
here was a guess): over part 04's 10, within a stand's 44 to 156, so left as it is; its chollas made stouter the same day, seen as thick as their
coat of spines; spines on the low globes and pads painted only. Slice 3, the bamboo, built the same day (part 03). Slice 4, the mushrooms, the same day, on the
owner's go for the night, relayed (its "Made" above). Slice 5, the stones, that night (part 13, "As built"). Slice 6, the bushes, after it (part 16; made again on 2026-12-23), and slice 7, the small plants (part 17). Slice 8, the vines and lianas, on 2026-12-23 (part 18): the last.

# 09. Bushes and shrubs

Part of [PLANT_MAKER_PLAN](../PLANT_MAKER_PLAN.md). The bushes as the flora wants them: flora [07](../flora/07-woods-low-plants.md),
[09](../flora/09-desert-plants.md), [13](../flora/13-cold-and-dry-lands.md), [15](../flora/15-mild-coasts-low-plants.md); how many a hectare:
[biomes-plan/08](../biomes-plan/08-what-grows-in-each.md). This part: what a shrub is, the kinds a world's places call for, how the game makes them,
from a mat at the ankle to some 8 m. Herbs, ferns, cushions: part [10](10-small-plants.md); climbers: [11](11-vines-and-lianas.md); how a family
replaces today's: [01](01-the-maker-now.md). Sources: [flora/21](../flora/21-sources.md). Code read at rust-conversion's 6b00fd81 (2026-12-22);
paths from `rust/`. ~: unsure. **Built**: part [16](16-bushes-as-built.md), what differs too.

## What there is, and what slice 6 replaces

Six of the 43 thing kinds are bushes, **the same on every world**: one fixed seed and a dozen numbers each in `forms/src/flora/kinds.rs`, written
from today's text, held to the web game's to the bit (`the_plants_among_the_things_are_today_s`). Triangles made / drawn (today's stored answers;
the small ones drawn at their middle level, `FEWER` in `desk/src/sprigs.rs`), heights as drawn:

| Kind | Number | Maker | Triangles | High | Where the made rule puts it |
|---|---|---|---|---|---|
| `bush` | 0 | `bush`: 10 stems, 6 heaps of 40 cards | 544 / 544 | 0.26 to 1.14 m | any cover with soil that `ofCover` leaves it on: woods, meadows, taiga, tundra... |
| `thorn` | 22 | `twiggy` | 3,676 / 3,676 | 0.87 to 3.28 m | savanna, for the bush at k < 0.7 |
| `greyShrub` | 24 | `twiggy` | 1,618 / 1,618 | 0.56 to 1.87 m | desert and cold desert; mediterranean at k < 0.3 |
| `gorse` | 35 | `bush`, 12 stems | 660 / 660 | 0.69 to 2.08 m | heath, for the bush at k < 0.4 |
| `heather` | 34 | `tuft`, a patch | 1,920 / 852 | 0.18 to 0.45 m | heath (k < 0.6) and mediterranean (k < 0.3), for the tuft; bogs (`wetKind`) |
| `berry` | 18 | `tuft`, a patch | 1,440 / 642 | 0.13 to 0.34 m | its own chance in `mayBe`, kept by `shrubsOf_` of the cover |

Placed by the made rule (`treePlacesGlsl.wgsl` `mayBe` l.46, `ofCover` l.109, `keptAt` l.155; `inputs.wgsl` `shrubsOf_` l.582). **Slice 6
replaces all six, whole** (part 01): their rows of `kinds.rs`, their lines in the rules of where things lie, their drawing by today's programs, the
tests that hold them to today's. Two tree kinds are shrubs too, `DwarfPine` and `BushTree` (`world/src/numbers/kinds.rs` l.15, l.19): trees, kept as
they are. No bramble, dogwood, holly, broom, mallee or willow thicket in either game.

## What a shrub is

- **A shrub** [F201]: woody, several stems from or near the ground, under 6 to 10 m (8 m for ecologists). The biggest shoots at the foot make a bush,
  at the top a tree. Height classes: prostrate under 0.1 m, erect dwarf 0.1 to 0.4 m, tall 0.4 to 4 m.
- **Stems come and go** [F202]: in a scrub oak 80 to 90 % of the stems died within 10 years, sprouts from the foot taking their place; the count held,
  the stems stayed under 2 m. Old hazel stools become rings with a dead middle, as creosote [F39] and heather after some 25 years [F100]. A bush
  has grey dead stems among the living, and young straight ones at its foot.
- **Forms** (stems, lean and width ~, the examples sourced):

| Form | Stems | Lean from upright | Width ÷ height | After |
|---|---|---|---|---|
| Vase, a stool | 5 to 40 from one foot | 5 to 25° | 0.6 to 1 | hazel [F20], broom, protea [F206] |
| Mound | 10 to 60 | 20 to 45°, tips bowed | 1 to 1.6 | maquis [F99], chamise, holly in the open |
| Thicket | suckers or runners, a clone | 10 to 40° | 1.5 to 4, the clone wider | blackthorn, dogwood [F203] |
| Canes | canes living two years | 30 to 90°, tips back to the ground | 1.5 to 3 | bramble, rose [F203] |
| Mat | stems on or under the ground | 80 to 90° | 5 to 50 | dwarf willow, prostrate juniper [F208] [F103] |
| Thorn cushion | dense short shoots | a dome | 1 to 4 | hedgehog broom [F207] |
| One short trunk | 1 | 0 | 0.5 to 1 | holly, elder [F203] |
| Mallee | many, from a woody swelling at the foot | 10 to 30° | ~1 | eucalypt mallees, to some 10 m [F206] |
| Krummholz | a mat, 0 to a few flagged leaders | level | many times | spruce, fir at the tree line [F208] |

- **Canes and thickets** [F203]: a bramble's cane grows 4 to 10 m in its first year, arches to 4 m, 2 to 3 cm thick, prickles to 1.5 cm; it
  flowers the next year, then dies; its tip roots where it touches the ground. Red-osier dogwood 1.5 to 4 m high, 3 to 5 m wide by runners.
- **A shell of leaves** [F205]: 0.5 m of a dense crown's outer leaves cut 61 % of the light: leaves in an outer shell, bare grey stems within.
- **Thorns** [F204] [F141]: thorns are shoots (hawthorn's 12.5 mm [F7]), spines leaves, prickles the skin's; holly is spiny below the browsers'
  reach, smooth above. Dense branching is a cage round the inner leaves. In savanna *A. karroo* grows tall and **less** spiny, in arid land wide.
- **Fire** [F206]: woody swellings at the foot to 3 m wide; chaparral burns every 30 to over 150 years, nearly closed after 60, half the ground in
  its desert kind; a third of manzanitas resprout from a burl. Fynbos burns every 8 to 26 years; proteas come back from seed.
- **Dry summers** [F207]: garrigue open, in clusters with bare ground between; maquis denser. Broom nearly leafless, green ridged stems. Tree
  heath 1 to 4 m (7). Hedgehog broom a spiny dome 30 cm high.
- **Cold and wind** [F208]: dwarf willow 1 to 6 cm high; krummholz mats with flagged leaders above the snow; shrubs of 0.5 m hold 14 to 33 cm more
  snow. Bent by the wind: classes I (brushed, a mean of 3 to 4 m/s) to VII (carpeted, 10 m/s and more), a class each 1 m/s.
- **Fruit** [F209] [F203]: 45 % black, 24 % red, 86 % under 13 mm (Hong Kong); red more toward the poles, more colours in the tropics. Holly's
  berries 6 to 10 mm, sloes 10 to 12, rose hips 15 to 20.

## A world's bushes: as many kinds as its places call for

A world's bush kinds are made anew from its seed, by **the places it has** (its covers on its map, their climate and ground), not from a list:
today's six are no target. A kind is a form and its numbers, drawn by the world's seed within the form's ranges and set by its place (below).

| Place | Its covers | Forms a kind there may take | High |
|---|---|---|---|
| Mild woods, their edges, hedges and banks | woods, meadows, evergreen forest, temperate rainforest, swamp forest, green ribbons, warm old lava | stool (hazel, elder), thorn hedge (hawthorn, blackthorn), canes (bramble, rose), holly-like under oceanic woods | 1 to 8 m; canes 1 to 4 |
| Cold woods and tundra | taiga, tundra, tussock moor, bog | tall tundra thicket (willow, alder, birch, by streams), dwarf shrub (bilberry, crowberry), mat (dwarf willow, avens, bearberry); krummholz only in the band where trees end | 0.4 to 4 m; 0.1 to 0.4; 0.01 to 0.1 |
| Wet edges | marsh, bog, swamp forest, green ribbons | sucker thicket (red-osier dogwood, shrub willow) | 1.5 to 4 m |
| Open grass with a dry season | savanna; the steppe's hollows | thorn bush (a cage, cut flat at the browsers' reach, a leader above); a low stool in hollows | 1 to 5 m |
| Deserts | desert, cold desert | grey shrub (sagebrush, saltbush; creosote in rings), thorn cushion | 0.2 to 2 m |
| Summer-dry hills | mediterranean | burl scrub (chamise, maquis, manzanita), mallee, proteoid, green broom, tree heath, thorn cushion; lavender as a dwarf | 1 to 4 m; mallee to 10; dwarf 0.2 to 0.6 |
| Heath and moor | heath and moor | heather as a dwarf, gorse, green broom, tree heath | 0.2 to 0.6 m; 1 to 4 |
| Jungle floor and gaps | jungle | understorey shrub (*Piper*, *Psychotria*): large leaves, level, in one layer as shade's are ~ | 1 to 3 m ~ |

- **How many**: one kind a place the world has, a second where that place covers over a tenth of its living land ~; **at most 8 a world** (part
  08's budgets split the 64 thing numbers). Past 8, the rarest place's kind takes the likest kind of the world's, as `fewer` folds tree species
  past 20 (`world/src/numbers/trees.rs` l.244). A world's numbers for them are today's six's first, then free ones (part 01, "The limits").
- **Kept apart**: a kind's candidates from its own seed (`seed_in`, `forms/src/species.rs` l.209), the one farthest in look (height to width,
  stems, leaf, tone) from those made kept, as `picked` keeps the trees apart (`trees.rs` l.219-240; render-tricks/06, 14.13).
- **Today's six as a yardstick**, never a target: woods' edges, taiga, savanna, desert and heath each keep a believable kind (tested, below).

## Genes, and what draws them

| Gene | Range | Drawn by |
|---|---|---|
| Form | of its place's | the world's seed; the place's climate |
| Height | 0.01 (mats) to 8 m; under the snow's depth where it lies, else dead above or flagged | the form; the place; × g^(−1/3) as trees |
| Width ÷ height | 0.6 (vase) to 50 (mats) | the form |
| Stems | young 5 to 15, grown 15 to 40, old to 150 ~; canes 10 to 60 | the form; the plant's age |
| Stems' life | 5 to 15 years ~: a dead grey share of 5 to 25 % ~, young ones at the foot | the form; dryness |
| Lean, arch | 5 to 45° from upright; canes' tips to the ground | the form |
| Shell | leaves in the outer 0.15 to 0.4 of the crown in sun, one layer in shade ~ | the place's light |
| Leaf | broad and shed, broad and kept, small and hard, shed in drought, needle or scale, none; 0.5 to 12 cm; steep in dry sun, level in shade ~ | a cold winter (shed), a dry summer (hard or shed), fire and poor soil (hard, needles) |
| Armed | thorns, spines or prickles, 0.3 to 2.5 cm; a cage 0 to 1; spiny below the browsers' reach | dryness × rich soil [F141]; the form |
| Flag | the class of the place's mean wind | the place |
| Resprouting | a share 0.3 to 1; age by the stand's last fire | the cover's fires |
| Clone | runners' reach 3 to 30 m ~; tips rooting 0 to 0.5 | the form |
| Flowers, fruit | colour, size, season; fruit 5 to 20 mm, mostly black and red, red more on cold worlds, more colours on hot | the kind's own stream: flowers weighted as part 10's, fruit by [F209] |
| Winter twigs | red, yellow-green, orange-brown, grey | the form |

Their ranges in one table, a `const` in the maker's file; `kinds.rs`' bush rows go with today's six. In the Ascended Editor each form's ranges are
Saved by itself. Salts 6100 to 6119 with the world's seed, for the rules; each kind's seed by `seed_in`.

## Where, and only where life is

- **Placed by our rules of where things lie** (part 01: `mayBe`, `ofCover`, `keptAt`, `sizeIn`, `roomOf`, ours since slice 2), their bush lines
  replaced: a bush's chance on the big things' lattice (cells of 5.6 m, some 320 a hectare at most), a dwarf's on the small one (1.4 m, some
  5,100), kept by soil, wood and patches as today's; which of the world's kinds by its place, read from the world's block. `wetKind`
  (`wetGround.wgsl` l.40), which puts heather on bogs, is written ours here, its other lines copied as they are. The
  bush spot's swaps that are no bush keep their families: the jungle's big leaves, bracken (part 10), the beach's driftwood (kept).
- **How dense**: as biomes-plan/08 counts them; Specht's classes of cover by height [F201]; chaparral nearly closed [F206]; garrigue in clusters [F207].
- Never on a world without life (`isBare`), on bare covers, ice, sand seas or salt flats; cushions and mats only where it drains; canes never
  under a closed roof; krummholz only in the tree line's band. Stands move where the bushes go: said in the slice's commit.

## How it is made

- **Tall ones are grown** (the index, O15), by a new build of the trees' grower: `Build::Shrub`, its genes a struct `Shrub` of their own (`Genes`
  has 23 fields), in a new `forms/src/grow/shrub.rs`, an arm of `one::grown` (`grow/one.rs` l.20). The crown grower cannot: 1 to 4 stems, all from
  year 0 (`crown.rs` l.157), 3 bare joints at least (l.160), a lean of 32° at most (38° for side stems, l.164), stems felled under 0.3/stems of the
  living joints (l.422), low boughs dropped (`thinned`, l.382), joints never under 0.1 m (`species.rs` l.140). The shrub's: stems from the foot
  through the years, each its span; a dead share; canes rooting; joints from 0.03 m ~. `Crown` is untouched: the trees stay as they are.
- **Meshed by the trees' mesher** (wood, leaf cards, twigs) within limits of its own, some 2,000 triangles full and 700 at the middle level ~ (a
  young tree's are 3,600 and 1,300), and **given to the things** as its kind's model: the same 12-float corners (part 01). No tree slot, no pool
  number, no pictures of 12 × 12 ways: specks as every thing.
- **Low ones** (under some 0.8 m: dwarf shrubs, heaths, thorn cushions): the flora's makers given the kind's numbers (`tuft` as a patch, `domes`,
  `bush`, `twiggy`), not today's rows; a mat by a runner maker, new (on `parts.rs` `limb` and `card`), which part 10's creepers take.
- **Painted by our things' programs** (part 01, from slice 2) with the trees' materials (bark, leaf, twig), whose numbers they read where the plants'
  are read today: the kind's row of the trees' list after the trees' own (`PLANTS_AT` 448, room for 64: `draw/src/trees.rs` l.12), told as its
  year turns (`desk/src/sprigs.rs` `looks`); its ball, scale, sizes and place at the end of `World_`. No number of a world in a shader's text.
- **Made with the world's other kinds** (part 01): models and specks on the jobs' threads at the switch. Walked through, as every
  plant among the things (`desk/src/underfoot.rs` meets rocks and stumps alone): no `foot`.

## Drawn, culled

- **As things**: models near (to 22 px across, a carpeting dwarf to 48 ~, as `lying.rs` `far` has today's), then specks: big ones to 3 km, small to
  250 m (`lying.rs` `FAR`). Casting: what is big within the near map's reach; in the far map those over 0.9 m across (`lying.rs` `cast`).
- **Depth first**: things are lit at once (`draw/src/list.rs` l.98), trees depth first, then lit where the depth is equal (l.101-102). A bush is a
  heap of cut-outs: this slice brings **our things' depth-first run**, the depth alone with the cut kept, then lit where it is equal (the owner's
  rule: CLAUDE.md, "What must hold"); its programs' rows in the sight's `ASKS` (`desk/src/sight.rs` l.118). Slice 7's cut-outs use it too.
- **Past their specks**, the ground takes their colour ([LOOK_RULES](../LOOK_RULES.md) l.186): each kind's mean tone and each cover's share of it
  seen far off, at the end of `World_`, read by our `grassed` (slice 1's), so the paint where the specks end is the bushes' own.
- **Culled** with the things (`lying.rs`, `specked.rs`): `every_renderer_asks_the_sight` passing with our programs' rows and the new run's.

## Cost and cap

| A kind | Grown, tall | By a flora maker, low |
|---|---|---|
| Triangles, full / middle | ~2,000 / ~700 | as today's dwarfs: 1,440 to 1,920 / 642 to 852 |
| On the card | model ~0.2 MB ~; specks 0.7 MB | model under 0.1 MB ~ (its middle level); specks 0.7 MB |
| Made, one thread | ~76 ms ~ (a tree's age grown and meshed) | ~1 ms (today's 32 plants in 37 ms) |
| In the world's block | under 128 B ~ | the same |

**A world: at most 8 kinds**, some 7 MB of the card ~ (today's six, 4.2 MB of specks), twice once made ahead and two held; at most 0.6 s of one
thread, at the switch. Part 08's budget: things with the depth-first run at a wood's edge or on a heath ≤ + 0.3 ms ~; the processor's beat ≤ + 0.1 ms ~;
big things' depth in the sun's maps ≤ + 0.1 ms ~. Timed once, alone, `--who="Plant generator, timing"` (part 08).

## Tested

- **Plausible**, on 1,000 seeds: each kind within its form's ranges (none over 8 m, no mat over 0.1 m, no dwarf shrub over 0.4 m on a windy height);
  a stool's stems at least 5 from the foot; the dead share within 5 to 25 %; canes' tips on the ground where they root; nothing above the snow's
  depth but dead or flagged stems, the flag to the lee of the world's wind; each kind only in its place's covers; leaves shed where winters freeze;
  none on a lifeless world or a bare cover; the yardstick above on world 3000 and two other seeds ~.
- **By the seed**: the same seed twice, the same kinds; the Rust's own kinds of eight worlds kept (`today::Kept`, `STARGATE_KEEP=1`:
  leaving-todays-game.md), so a change shows and is said; two seeds' kinds apart; on one world no two kinds nearer in look than a least distance.
- **Limits**: at most 8 kinds a world, folded past it; each model within its triangles; its time to make; the kinds' numbers read back from the block.
- **Culled**, **far**: the sight's guard with the new run's rows; each kind's specks within a few percent of the paint where they end, on three worlds.
- **Today's let go** for kinds 0, 18, 22, 24, 34, 35 (leaving-todays-game.md): their part of `the_plants_among_the_things_are_today_s`,
  `the_things_kinds_are_today_s`, `the_plants_year_is_today_s` (`forms/tests/plants.rs` l.29, l.61, l.86), `trees_and_stones_stand_where_today_s_do`
  (`world/tests/places.rs` l.101), `what_stands_by_a_seed_alone_is_today_s` (`worlds.rs` l.194), `a_tile_is_given_what_today_s_is` (`patch.rs`
  l.34). **Kept**: the trees' `a_species_trees_are_grown_as_today_s` and `..._meshed_...` (`forms/tests/grown.rs` l.51, `meshed.rs` l.94);
  `the_card_answers_as_the_processor` (`world/tests/card.rs` l.93), given the bushes' numbers.

## Methods (not in render-tricks/06, full)

- **A bush lit as one mass**: DreamWorks' aggregate normals (Peterson and Lee, SIGGRAPH 2006, abstract read:
  [its page](https://history.siggraph.org/learning/simplified-tree-lighting-using-aggregate-normals-by-peterson-and-lee)), each leaf's normal
  blended with the crown's; SpeedTree's "Parent Puffiness" (read: [frond properties](https://docs.unity.com/en-us/speedtree-modeler/10/frond-generator-properties)).
  Taken: today a clump's normal is `0.8·out of the clump + 0.3·out of the crown` (`forms/src/flora/parts.rs` l.101); a bush's share of the
  crown 0.5 to 1, the leaf's own 0 to 0.25, and **all of it the mass's far off**, so the model meets its specks unseen.
- **The Witness** (read: [its artist's page](https://www.artofluis.com/3d-work/the-art-of-the-witness/clouds/)): normals taken from a simpler shape
  ("Normal Thief"), light wrapped round for the scattering in leaves. **Breath of the Wild** (CEDEC 2017, a summary read:
  [famicast](https://www.thefamicast.com/2017/12/part-5-art-and-implementation-of-3d.html)): three bands by distance, less told the further.
- **Elden Ring** (read: [a frame's breakdown](https://mamoniem.com/?p=2011)): one 8 × 8 dither fades all its foliage. Ours: offset each frame by the
  smoothing's 16-step Halton index, or it is never averaged. In winter ours keep their bare stems, as flora/07 asks.

## What the research corrects

- flora/07 `bush`: Rust's is 544 triangles and 0.26 to 1.14 m as drawn (not 456 and 0.2 to 0.9); its 1 to 3 m in woods stands.
- seeded-trees-plan phase 7's "the same grower": not the crown grower, whose limits are above, but a build of its own beside it. Not to be used
  (the first reports' check): a shrub's life of "about 8 years"; "most chaparral shrubs resprout" (a third of manzanitas do).

## Not done here

- Wind: done, 2026-12-23, [part 21](21-the-wind.md). Dwarf mangroves; bushes shaped by grazing beasts one can see; burnt bushes after a fire.

# 06. Rocks and stones: what they are, and how a world's are made

Part of [PLANT_MAKER_PLAN](../PLANT_MAKER_PLAN.md). How they lie, how many, life on them, drawn, culled, tested and their budget: part
[13](13-stones-lying-and-drawn.md). The Rust game read at rust-conversion's 1fb5a3c0 (2026-12-22); paths from `rust/`; nothing built or run.
Today's rocks in land [14](../land-up-close-plan/14-the-rocks.md) and [13](../land-up-close-plan/13-rocks-bushes-and-flowers.md), the ground's
stones by parallax in [16](../land-up-close-plan/16-the-ground-in-relief.md); the owner's rules in [LOOK_RULES](../LOOK_RULES.md) l.31-43: a
foot of its ground, sunk, a narrow berm seen in depth, no pebbles as things, never one thing on another. Sources: [flora/21](../flora/21-sources.md).
~: unsure.

**Built on 2026-12-22**: rust/docs/systems/rocks-made.md; what differs from what follows is in part 13, "As built".

## What there is

- **One bedrock a world** (`rules/src/environment.rs` `rock_of` l.231): the one chosen, else by seed (salt 5) among its biome's that its crust
  can make (`rules/src/geology.rs` `rock_possible` l.72: granite and slate with plates, limestone where water stood, sandstone with air, quartz
  in crystal and spire biomes, basalt anywhere).
- **Ten forms a world** (`forms/src/rocks/mod.rs` `FORMS` l.61) in its bedrock's style (`style_of` l.84: how long, wide and thick, how far off
  square, beds, rim, chips, corners, wear, roughness): four worn (a boulder, one on its end, one long and low, a great one and a small), four
  as they broke (a block, a column or a splinter; a slab aslant; three tumbled; the bedrock showing: a tor, columns of five or six sides,
  ledges, blocks with gaps, slate on edge, quartz spires: `breaks.rs` l.191, l.286), two of stones (four pieces, worn or broken).
- **How**: solids cut by planes, skinned, worn by drawing each corner to its neighbours' middle (`skin.rs` `weather` l.183); fitted to one
  ball the same on every world (`BALLS` l.65), cut 0.22 under its ground (`SUNK` l.67); the light left at each corner by 40 rays (`whole.rs`
  l.37); 450 to 3,300 triangles, some 1,000 on the mean; its shape for walking (`shape.rs`). A few-faced copy for the far shadows
  (`rough_mesh` l.186) is made and tested, never drawn (`desk/src/quarry.rs` l.45 keeps `.full`).
- **Made** on a job's thread with the grain (two blocks of 64³, the same for every world) and the plants (`quarry.rs` l.33-46): 33 ms a world,
  the grain 30 ms once (rust/docs/systems/rocks-made.md).
- **As things**: 1 to 8 the rocks, on the big lattice (cells of 5.6 m), 0.25 to 4.35 m; 11 and 12 the stones, on the small one (cells of
  1.4 m), 0.1 to 0.5 m (`forms/src/things.rs` l.12, l.45). Where, which and how big by the made rules: the stony pattern, a fresh crater's
  blocks, the cover's stoniness, the slope; worn or broken by cold, dryness, bare rock and slope (`pass_grown.wgsl` l.393-405; part 13).
- **Drawn** by today's programs: laid on the ground's slope, sunk by form (`strewn.wgsl` `sunkOf` l.162), painted with the world's one rock
  colour (`u_rock`), its bedrock's grain and beds (`world/src/moment/things.rs` `paint_of` l.15), moss, lichens and a desert's dark skin by
  cover (`GROWS`, l.30), none where nothing lives; models to 22 px across, then pictures.
- **Walked on**: the big ones meet a walker by their shapes (`desk/src/underfoot.rs` l.75-84); the stones are walked through.
- **Missing**: the stones that rivers, seas, ice, wind and frost bring, not the bedrock's; how many by size; how each sits; skins that tell
  their climate and age; any rock but the one bedrock; a colour of their own.

## The rework, read

The owner, 2026-12-22: "same applies for rocks, don't limit to the few types we have already", "It's a full rework" (the index). Read so: a
world's rocks and stones are **kinds of its own**, made from genes by its seed, its rocks, its grounds, its climate and its age, as many as its
grounds call for under a cap (below), big rocks and outcrops as well as stones. Today's six styles, ten forms and their numbers leave the game
in slice 5, with their test (part 13). What stays: the maker's way (solids cut by planes, worn by weather), the grain and its test, the bedrock (`rock_of`,
the land's too: its cliffs and bare rock), the 2D game untouched.

A kind is three things: **a rock** (how it breaks, its grain, its colour), **how it came where it lies** (in place, fallen, by a river, the
sea, ice, wind, frost or a crater: its shape, roundness and sizes) and **how it is worn** (its place's climate and age: its edges and skin).

## Measuring a stone

- **Shape** by its three axes a ≥ b ≥ c: compact where c/a is over 0.7; else platy, bladed or elongate as (a − b)/(a − c) is under 0.33, to
  0.66 or over, in bands of c/a 0.5 to 0.7, 0.3 to 0.5 and under 0.3, the "very" ones (Sneed and Folk) [F187]. Today's slate (b/a 0.62, c/a
  0.20) is very bladed.
- **Roundness** (Powers): very angular 0.12 to 0.17, angular to 0.25, subangular to 0.35, subrounded to 0.49, rounded to 0.70, well rounded to
  1 ~ [F187]. A river rounds a stone's corners first and makes it smaller after [F187].
- **Size**: cobbles 64 to 256 mm, boulders over that ~. Shape and roundness are measured on each made mesh (part 13, tests).

## Rocks

Seven families, each a range of genes: a world's rock of a family is its own within them. Its pieces' axes (b/a, c/a) are the family's as it
breaks (broken rock some 1 : 0.7 : 0.5 on the whole: land 14, l.8), wider than today's six styles; the way it came then bounds them (below).

| Family | How it breaks | Its pieces, b/a; c/a ~ | Grain, surface | Colour ~ | Rounds |
|---|---|---|---|---|---|
| Plutonic (granite) | big blocks, joints far apart; sheets peeling parallel to its face, cm apart near it to m deeper; tors mostly under 5 m, in tiers [F192] | blocks and corestones 0.6 to 0.95; 0.5 to 0.85 (corestones 0.6 to 0.8) | crystals 2 to 10 mm ~, quartz standing proud when worn; pits with flat floors on flat tops, 0.05 to 1.8 m across [F192] | grey, pink, buff | slowly |
| Volcanic (basalt) | columns of 3 to 8 sides, 6 the most, a few cm to 3 m across [F192], under six on the mean ~ [F223]; blocks | a column's piece 1 to 3 widths long: 0.33 to 1; 0.3 to 0.9, c/b some 0.87; blocks as granite's | bubbles near a flow's top, few in its core [F223]; a brown rind on black ~ [F193] | black, dark grey | slowly |
| Pyroclastic (scoria, tuff, bombs) | lumps, no plane | lumps 0.6 to 0.95; 0.5 to 0.85; spindle bombs 0.35 to 0.7 | more holes than rock; a bomb's crust split like a loaf's; tuff: ash with bits of 2 to 64 mm [F241] | red-black, ochre | fast ~ |
| Clastic (sandstone, conglomerate) | slabs; beds from 1 cm to over 1 m, cross-beds within to 30° or so ~ | slabs 0.5 to 0.9; 0.15 to 0.35; a conglomerate's boulders compact | sugary; pebbles proud of a conglomerate ~, touching or afloat in its sand, sharp bits in a breccia [F243]; honeycomb on steep faces [F192] | buff, grey; red only with oxygen | fast ~ |
| Carbonate (limestone) | blocks in beds | 0.5 to 0.9; 0.3 to 0.7, by its beds | dissolved: flutes 1 to 3 cm wide ~, pans, edges softened; black streaks [F198] | pale grey, cream | by solution |
| Foliated (slate, schist, gneiss) | plates along its cleavage; gneiss in blocks | plates 0.4 to 0.9; 0.05 to 0.2; gneiss as granite's | a sheen; bands 1 to 10 cm ~, straight, folds under a fifth of their length; some with pale eyes of 3 to 4 cm along them [F242] | blue-grey, green-grey, banded | slowly |
| Quartzite | splinters, curved breaks | splinters 0.3 to 0.7; 0.15 to 0.5 | sugary | white, pink, grey | slowest: rocks wear up to a hundred times apart [F189] |

**A world's rocks**: its bedrock's family first (granite plutonic, basalt volcanic, sandstone clastic, limestone carbonate, slate foliated,
quartz quartzite), its colour the land's own rock (`u_rock`, `world/src/sky/given.rs` l.288) so that its stones, cliffs and bare rock agree;
then, where its places call for them, others its crust can make (`rock_possible`): a lava's where it has lava (covers 12, 30, 31), a foreign
rock for erratics where ice lay, the mix a river or a coast brings down. **Three a world at most ~.** No red without oxygen (terrain 6-7).

## How it came where it lies

| Way | Where (covers: `world/src/numbers/covers.rs`) | Shape | Roundness | Sizes | Sits (part 13) |
|---|---|---|---|---|---|
| In place: outcrops | bare rock, high ground, frost-broken stone, thin soil; clints where limestone has over 500 mm of rain ~, most 1 to 5 m², grikes to 0.8 m wide and 2 m deep [F195] | its rock's blocks, tors, ledges, columns, plates on edge | by its wear | 1 to some 15 m ~; larger is the land's relief | rooted |
| Fallen: scree, talus, a tor's apron | under cliffs and steep slopes; frost-broken stone | its rock's: plates of slate, blocks of granite | very angular to angular | a power law, small at the top, large at the foot | on one another at 35 to 40° (terrain 3.14), none buried |
| River | where the land says gravel (`inputs.wgsl` l.39), banks, dry riverbeds | discs and blades | 0.5 to 0.85; quartzite gaining downstream [F189] | about a middle size, the largest 2 to 3 times it ~ | leaning upstream 15 to 35° [F191], a fifth to half buried ~ |
| Shore | beaches (16), lake shores | flat discs: sphericity 0.68 in rivers, 0.64 on calm beaches, 0.58 on rough ones [F190] | well rounded | sorted better | flat, loose |
| Ice | where ice lies or lay, as the land tells it (9b's glaciers ~): tundra, taiga, woods, meadows, heath, moors | facets, scratches along their length, a few bullet-shaped [F223] | subangular to subrounded | erratics 1 to 10 m ~, alone [F194]; stones of its till | alone; on a pedestal to 0.3 m over limestone [F194] |
| Wind | deserts, cold and polar deserts, dried sea beds; thin-air worlds | one to three polished faces meeting in keels [F192] | keels sharp | the k law [F188] | a pavement on dust, none buried [F192], faces to the strongest wind |
| Frost | tundra, polar desert, frost-broken stone | split, sharp | angular | the k law | on end, in rings or stripes [F196] |
| Crater | airless and cratered worlds: a fresh crater's blocks (`craterBlocks`, `relief.wgsl` l.114) | angular when young | rounder with age: a boulder lasts 10⁶ to 10⁸ years ~ [F223] | the k law | a fillet of dust at its foot ~ |
| Field | every other ground: the stones of its soil | its rock's | by its climate | the k law, low | part buried |

## Worn, by climate and age

| What wears | Its shape | Its skin |
|---|---|---|
| Frost | split, sharp; most where the rock sits between −3 and −8 °C for long, not "the colder the more" [F197] | breaks pale when fresh, dark and lichened when old (terrain 3.14) |
| Warm and wet | corestones rotted round from their cracks [F192] | shells peeling, a skirt of grit ~ |
| Dry and hot | sharp | varnish: black-brown to the sky, orange under, a band at the ground line; under 200 µm, growing 1 to 40 µm a thousand years, then no darker [F193] |
| Salt | honeycomb on steep faces, hollows under 1 cm to over 1 m [F192] | a white crust at the foot as high as water rises ~ |
| Rain on limestone | edges softened | flutes on sloping tops, pans; black streaks straight down from edges [F198] |
| Time | rounder | rinds, basalt's yellow-brown over its dark core ~; a fresh break darker on basalt and limestone, paler on varnished stone ~ [F193] |

The relief on a stone (pits, flutes, scratches, honeycomb, beds, bands) is painted and lit by its normal, never by moving its mesh (land 16,
LOOK_RULES l.35); always straight, no marbling.

## How many, by size

- **Under cliffs**: the number over D falls as D^−b, b 1.5 to 3: 32 to 1,000 stones over 0.1 m for each over 1 m, the fewest under massive
  rock [F189].
- **Stony deserts, pavements, Mars-like worlds, a crater's blocks** (Golombek's law): the share of ground under stones over D is k·e^(−qD), q =
  1.79 + 0.152/k, k the whole cover, 5 to 40 % [F188]. At k = 0.1, some 2,100 over 0.3 m a hectare, against a meadow's 290 of every size
  (land 13). One gene, k, gives how many and the largest. Viking 2's ground some 16 % ~ [F223].
- **Rivers and shores**: about a middle size; shores sorted better.
- How a law becomes a count on the lattices, the floor and the caps: part 13.

## A world's kinds

1. **Its rocks** (above). 2. **The ways present**: a way is where its covers are on the world, or its rivers, glaciers or craters; it gives a
kind in each of the world's rocks lying there, two where its places span two climates (split above the trees, worn below). 3. **Its wear** from
its places' climate (the year's mean and swing, wetness) and its age (a fresh lava's young, a pavement's old, the world's own age). 4. **Kept
apart** as `picked` keeps the trees that must differ (`world/src/numbers/trees.rs` l.219-240): no two kinds of a world twins. 5. **Ranked** by
the land their places cover; past the cap the least folded into their nearest.

- **The cap: 16 kinds a world**, 16 of the 64 thing numbers (part 08's split: today's ten and six more), each on the small lattice, the big or
  both by its sizes (part 13). Some 7 to 9 on an Earth-like granite world (field stones warm and cold, scree, a tor, river cobbles, shingle,
  erratics, a lava's), 5 or 6 in a sandstone desert (ledges, slabs, a pavement's ventifacts, a wadi's gravel, scree), 2 or 3 on an airless
  moon (a crater's young blocks, old rounded boulders, field stones) ~.
- **Forms**: 2 to 4 a kind, its genes drawn again, 40 a world at most; a lying stone's form by its own chance (`Lying::chance`), told with it,
  never in its word. Far off, one picture a kind, painted from its first form: under 22 px its forms are not told apart ~.
- An Earth-like world's kinds a yardstick only (a believable granite upland: a tor, scree, field stones, cobbles), as the nine grasses are.

## Genes

One table for the family (one `const` in its maker's file: part 08), each kind "Saved" by itself in the Ascended Editor.

| Gene | Range | Drawn by |
|---|---|---|
| Rock | its family's (the table of rocks): its pieces' `wide` b/a 0.3 to 1 and `thick` c/a 0.05 to 0.9 as the family breaks, `askew` 0 to 0.4 rad ~; beds 0 to 0.25 of a block, cleavage, a column's 3 to 8 sides, grain (crystals, pits, patches, rust), colour, how fast it rounds | the world's rocks |
| Shape | c/a and (a − b)/(a − c) within its way's class, the bound (an erratic's bullet and a splinter elongate, a river's discs and blades, a shore's flatter discs), ± 10 to 20 % a form | its way, its rock |
| Edges | `wear` from its roundness, set by measuring the mesh; `chips`, `corners`, `rim`; facets 0 to 3 and keels (wind, ice); a prism's sides | its way, its wear |
| Pieces | one; a heap of 3 to 5 resting on one another, one model (never one thing on another: LOOK_RULES l.42-43); an outcrop's blocks in place | its way |
| Relief, painted | pits, flutes, scratches, honeycomb, beds, cleavage, bands | its rock, its wear |
| Skin | rind, varnish (to the sky, under, at the ground line), polish, salt at the foot, streaks; a break darker or paler | its places' climate, its age |
| Life | lichens' palette by its rock (acid or lime), orange tops, shore bands, moss | its places, the world's life (part 13) |
| Sitting | buried 0 to 0.5; flat, upstream, on end, along the slope; alone, heaps, a pavement, rings | its way (part 13) |
| Size | its law: k; a power b and its count over 1 m; or a middle size and its spread | its way, its places |

Salts 6080 to 6099 (part 01): the world's rocks, its kinds, their forms; kind k's own seed by `seed_in`, a form's from its kind's.

## How it is made

- **The rocks' maker given a kind's genes** in place of a bedrock's `style_of` and a `Form`: `pieces_of` (`breaks.rs` l.191) makes one stone,
  a heap or an outcrop by its way; `block`, `bedded`, `column` (3 to 8 sides, today's 5 or 6: l.157) and `splinter` as today. A second way for
  lumpy ones (scoria, bombs, conglomerate): a hull of some 32 points, faces pushed out at two levels, bevelled (Infinigen's:
  [render-tricks/06](../render-tricks/06-plants-and-stones-made.md) 14.7). Worn by `weather`'s passes, as many as its roundness asks.
- **Fitted to its kind's ball** (its middle, its radius, a metre big), all its forms alike: the card knows a kind's size from its numbers.
- **With each form**: the light left at each corner, as today; its shape for walking (`shape_of`); **a middle level**, the same pieces skinned
  with longer edges (`skin_of`'s `fine`), a quarter of the triangles ~; its few-faced copy, now drawn into the far sun map (part 13).
- **Limits**: 3,300 triangles a form ~ (today's largest), its middle level 800 ~; corners numbered in 16 bits (`whole.rs` l.23).
- **Made with the world** (part 01), on the jobs' threads at the switch: some 3 ms a form (today's 33 ms for ten and their copies), 40
  forms with their middle levels ≤ 150 ms ~; their pictures painted on the card two kinds a beat (`quarry.rs` `paint`, `lying.rs` l.120).

## Found on the way

- rust/docs/systems/rocks-made.md says the rocks' shapes for walking are "asked by nobody yet": `underfoot.rs` l.76 asks them (stale).
- The few-faced copies are made and tested (`forms/tests/rocks.rs` l.48), never drawn: the far sun map takes the full models of what is over
  0.9 m wide (`lying.rs` l.253), where today's game drew some 50 triangles a rock (land 14).
- `stoneOf_` and `lichenOf_` (`world/rules/made/inputs.wgsl` l.590, l.586) are the shares of the plants `lichen` and `cushion` (19, 20) on stony
  covers (`treePlacesGlsl.wgsl` l.191-203), not the stones': slice 7's. The stones' share by cover is `rockyOf` (l.570), read by `keptAt` alone.

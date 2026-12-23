# 10. Small plants: ferns, flowers and herbs, the wet ground's, the grass-like, cushions, rosettes, creepers, mosses and lichens

Part of [PLANT_MAKER_PLAN](../PLANT_MAKER_PLAN.md). As the flora wants them: flora [07](../flora/07-woods-low-plants.md),
[09](../flora/09-desert-plants.md), [12](../flora/12-jungle-low-plants.md), [13](../flora/13-cold-and-dry-lands.md), [15](../flora/15-mild-coasts-low-plants.md),
[17](../flora/17-wet-ground-low-plants.md). Dwarf shrubs: part [09](09-bushes.md); how a family replaces today's: [01](01-the-maker-now.md). Sources:
[flora/21](../flora/21-sources.md). Code read at rust-conversion's 6b00fd81 (2026-12-22); paths from `rust/`; ~: unsure. **Built that night**: what
differs is in part [17](17-small-plants-as-built.md).

## What there is, and what slice 7 replaces

22 of the 43 thing kinds, **the same on every world**: one fixed seed and a dozen numbers each (`forms/src/flora/kinds.rs`, written from today's
text; the tuft made in `forms/src/things.rs` l.118), held to the web game's to the bit. Triangles made / drawn, from today's stored answers (the
small ones drawn at their middle level: `FEWER`, `desk/src/sprigs.rs`):

| Group | Kinds (numbers) | Makers | Triangles | Where the made rules put them |
|---|---|---|---|---|
| Ferns | `fern` (10), `bracken` (33) | `palm` (a rosette of 14 fronds on a stub, 160 / 120 of its triangles, mostly underground), `bracken` | 350 / 234; 560 / 560 | woods' floors; evergreen forest, heath, temperate rainforest, old lava |
| Flowers | `yellow` a cup (14), `orange` a globe (15), `white` an umbel (16), `spike` (21), `iris` (41) | `flower` | 540 / 270; 570 / 330; 294 / 174; 276 / 144; 246 / 144 | every grassy cover; the iris on wet ground |
| Cold ground | `lichen` (19), `cushion` (20) | `domes` | 1,400 / 480; 140 / 48 | lichen by its cover's share (`lichenOf_`); cushions on stony or grassy ground with a cool summer |
| Big leaves | `paddle` (26), `heart` (27) | `palm` | 328 / 328; 258 / 258 | the jungle, in the bush's spot |
| Wet ground | `reed` (38), `cattail` (39), `papyrus` (40), `lily` (37), `glasswort` (36) | `stalks`, `lilies`, `beads` | 1,344 / 420; 600 / 276; 1,064 / 308; 66 / 36; 1,112 / 540 | marsh, bog, swamp forest, green ribbons (`wetKind`); glasswort on salt marsh and a salt flat's rim |
| Roots | `pencils` (42), a mangrove's breathing roots | `pencils` | 900 / 300 | mangrove |
| Grass-like | `tuft` (13), `tussock` (25), `cotton` (29), `feather` (30), `hummock` (31) | the tuft (26 blades), `tuft`, `domes` | the tuft's own; 252 / 114; 284 / 138; 368 / 164; 140 / 140 | grassy covers, swapped by cover (`ofCover`) |

A world's cups', globes' and umbels' colours come evenly from three lists (`blooms_of`, `world/src/numbers/own_forms.rs` l.22, salt 4219);
`forms/src/flora/year.rs` l.90 opens the flowers by their names; `thereNow` (`flora.wgsl` l.2593) hides 10 to 21, 25, 29 and 30 under snow by
chance, the four flowers open only above 4 to 9 °C. Only ferns cast, within 50 m. Moss is the ground's paint (`inputs.wgsl` l.732-740). **None**:
horsetails, clubmosses, daisies, bells, thistles, creepers, rosette succulents, tall herbs. **Slice 7 replaces all 22, whole** (part 01): their
rows and the tuft, their lines where things lie (`wetKind`'s too: `wetGround.wgsl` l.40), their drawing, their tests of today's.

## What they are

**Ferns** [F210] [F19] [F102] [F211]:

| Fern | Frond | Stipe ÷ blade | Pinna pairs | Widest; lowest ÷ longest pinna | Habit |
|---|---|---|---|---|---|
| Male | (30) 50 to 150 (180) cm | 0.2 to 0.4 | 20 to 35 | mid-blade, 0.58 to 0.64 of the frond; ~0.8 | a crown, an arching vase |
| Lady | 40 to 120 cm | 0.25 to 0.5 | 15 to 30 | mid-blade; ~0.3 | clustered; yellow-green, frost-tender |
| Ostrich | sterile 60 to 170, fertile 20 to 65 cm | under 0.5 | | above the middle, tapering to ~0.1 | a shuttlecock of 3 to 12 fronds; crowns joined by runners |
| Royal | to 120 cm, rarely 400 | | 5 to 9 | pinnae to 30 cm | a brown fertile tip; bogs, stream banks |
| Oak | 20 to 40 cm | over 1 | 5 to 10 | the lowest largest: a triangle | single fronds, the blade bent at the stipe |
| Bracken | 0.6 to 2 m (4) | ~1 | | the lowest wings largest | single fronds a metre apart on the rhizome |
| Hart's tongue, spleenwort, polypody | 8 to 60 cm ~ | | 0 (a strap) to 18 | | clumps on lime; tufts in walls; on mossy rocks and limbs |

- **How they stand** ~: shuttlecock 75 to 85°; arching vase 60 to 70°; flat 10 to 30° (evergreen, pressed by snow). Deciduous ones die at the
  first frosts; bracken turns russet, its litter known until June; in sun 0.68 m and upright, in shade 0.96 m and four times thinner [F211].

**Horsetails and clubmosses** [F212]: jointed hollow ridged stems, the leaves a toothed sheath at each node.

| Kind | Stem | Thick | Ridges | Branches | Fertile shoot | Where |
|---|---|---|---|---|---|---|
| Field | 10 to 90 cm, to 20 joints of 2 to 5 cm | 3 to 5 mm | 4 to 14 | whorls, rising | 10 to 25 cm, off-white, in April | damp woods, pasture, streams; to 83° N |
| Great | 30 to 150 cm, whitish | ~1 cm | | 14 to 40 a whorl, to 20 cm | 15 to 45 cm, pale, early spring | seeps, spring fens, shady woods |
| Wood | 25 to 80 cm | | | branched again, drooping: lace | 10 to 40 cm | wet woods |
| Rough | 30 to 100 cm (2 m) | 3 to 6 mm | 10 to 30 | none; a black band at each joint | | banks, lake shores, dense in sun |

Clubmosses: the running one creeps to 1 m, its uprights 5 to 15 cm; fir clubmoss stiff forked tufts of 5 to 20 cm; ground pine a little tree of 15 cm.

**Flowers and herbs** [F213] [F22] [F25]:

| Plant | High | Head | Else |
|---|---|---|---|
| Ox-eye daisy | to 80 cm | 20 to 75 mm, 15 to 40 white rays round a yellow disc | 3 heads a plant at most |
| Dandelion | 5 to 40 cm | 40 to 100 florets; a clock of 6 mm parachutes | a flat rosette, leaves 5 to 45 cm |
| Foxglove, lupin | 1 to 2 m; to 1.5 m | a one-sided spike of hanging tubes; a tall spike | a rosette the first year |
| Harebell | low, slender | nodding bells 12 to 30 mm | dry poor grass, wall cracks |
| Spear thistle | 1 to 1.5 m | 2.5 to 5 cm, purple, downy seed | spared by grazing beasts |
| Cow parsley | 0.6 to 1.7 m | umbels of 4 to 10 rays | white drifts on verges, April to June |
| Hogweed; giant hogweed | to 2 m; 2 to 5.5 m | 4 to 25 cm, 10 to 25 rays; to 1 m, 50 to 150 rays | the giant's leaves 1 to 1.5 m, on banks |

- **Tall herbs** stand on deep, wet, rich ground: subalpine lee slopes, brooks, avalanche tracks [F213]; the cold islands' megaherbs [F88].
- **Colours** [F214]: over eight floras, yellow-orange 31 %, white 26 %, red-pink 15 %, purple, violet and green 7 % each, blue 5 %. Blue doubles in
  mountain floras (7 to 11 % in Switzerland above 1,100 m); one alpine flora is 53.5 % white. British grasslands flower most in June and July.

**Creepers, cushions, rosettes** [F215] [F17] [F18] [F81]: clover's runners creep 18 cm a year; thyme mats to 10 cm; ivy's carpets stop near the
−2 °C winter line [F220]. Moss campion reaches 60 cm in 350 years; cushions grow 0.6 to 18.2 mm a year (yareta 1.4 mm, to 6 m across), smaller
and denser higher up, big ones crescents with tails downwind. Rosettes keep 137.5°. *Puya raimondii*: a spike of 4 to 5 m (8) once, at 40 to 100 years.

**Mosses and lichens** [F216] [F15] [F126]: cushions in sun and dry, mats, wefts and tails in shade and wet (Mägdefrau's forms, quoted). Haircap
turf 5 to 10 cm (30). Lichens grow under 1 mm a year; green to olive when wet, grey or brown dry; yellow on dry exposed rock.

**The wet ground's, the jungle's big leaves, the grass-like**: reeds, cattails, papyrus, water lilies, glasswort, irises and breathing roots as
flora/17 has them [F108] [F110] [F124]; banana and elephant ear as flora/12 [F59] [F60]; cotton grass, feather grass and tussocks as flora/13.

## A world's small plants: as many kinds as its places call for

A world's small-plant kinds are made anew from its seed by **the places it has** (its covers, their climate and ground), not from a list.

| Place | Its covers | Forms a kind there may take | Today's there |
|---|---|---|---|
| Wood floors | woods, taiga, evergreen forest, temperate rainforest, swamp forest, old lava | ferns (crown, vase, shuttlecock, single fronds on runners), a woodland herb, horsetails where wet, creepers, moss cushions | `fern`, `bracken`, `cushion` |
| Open grassy ground | meadows, steppe, savanna, mediterranean, tussock moor, heath, green ribbons | flowers (cup, globe, daisy, bell, spike, umbel, thistle), rosette herbs, tall herbs on deep wet ground, creepers | the four flowers |
| Cold and stony | tundra, polar desert, bare rock; any grassy cover with a cool summer | cushion plants (crescents where windy), shrubby lichens, earth hummocks | `lichen`, `cushion`, `hummock` |
| Dry and stony | desert, cold desert, mediterranean | rosette succulents | none |
| Hot wet floors | jungle | big leaves: a false stem of paddles, great leaves on stalks | `paddle`, `heart` |
| Wet ground | marsh, bog, swamp forest, green ribbons | reeds; plume grass (pampas, kans), as reeds by warm rivers; clubbed cattails, mopheads where hot, floating leaves, sword leaves, rushes, horsetails | `reed`, `cattail`, `papyrus`, `lily`, `iris` |
| Salt | salt marsh, a salt flat's rim | jointed succulents, red in autumn | `glasswort` |
| Mangrove | mangrove | breathing roots: pencils or knees | `pencils` |
| Grass-like, by the world's grass kinds (slice 1) | every grassy cover, tundra and bog | a tuft of the place's grass; a tussock with its skirt of dead leaves; cotton heads on a sedge; feathered awns on a steppe grass; an earth hummock under its place's turf | `tuft`, `tussock`, `cotton`, `feather`, `hummock` |

- **How many**: one to three kinds a place the world has, by how much of its living land it covers ~; **at most 24 a world** (part 08 splits the
  64 thing numbers); past 24 the rarest place's kinds take the likest's, as `fewer` folds tree species (`trees.rs` l.244). Their numbers: today's
  22's first, then free ones; 36 and 37, named by the made `main_` (`pass_grown.wgsl` l.373, l.389), the world's salt-rim and floating kinds.
- **Kept apart** as part 09's (`seed_in`, `picked`: render-tricks/06, 14.13). A grass-like kind takes the genes of the world's grass kind that
  grows most where it stands, so its tufts match the turf round them.
- **Flowers' colours** each kind's own, drawn from the kind's stream, weighted as the eight floras, blue doubled above the tree line (the index, O18
  answered by the rework). `blooms_of` is left to the blossoming trees (`desk/src/blossom.rs` l.12, its fourth colour), whole.
- **Today's 22 as a yardstick**, never a target: their places each keep a believable kind on world 3000 and two other seeds ~ (tested, below).

## Genes, and what draws them

| Family | Genes, with ranges | Drawn by |
|---|---|---|
| Ferns | habit; fronds 1 to 60 (ostrich 3 to 12); frond 0.08 to 2 m; stipe ÷ blade 0.2 to 1.2; cut 0 (strap) to 3 (thrice pinnate); pinna pairs 5 to 40; widest point 0 (a triangle) to 0.7; lowest ÷ longest 0.1 to 1; lift 85 to 5°; arch 0 to 1.2; kept or shed | the form; in sun × 0.7, upright, paler |
| Horsetails | 12 to 30 shoots a clump ~; 0.1 to 1.5 m; 3 to 10 mm; joints 2 to 5 cm, 20 at most; ridges 4 to 40; branches 0 or 10 to 40 a whorl; drooping; spring shoots | the form; the ground's wetness |
| Flowers, herbs | form; 0.05 to 2 m; stems 1 to 8; heads 1 to 30; head 0.5 to 25 cm; rays 13 to 40 (daisy), 4 to 150 (umbel); rosette 0 to 30 leaves; how the head opens; flowering warmth 4 to 9 °C ~ | the form; colours as above |
| Wet ground's | stalks 5 to 40 a patch; 0.5 to 4 m; leaves along or from the foot; heads: plume, club, mop, cluster; pads 10 to 40, 0.1 to 0.4 m | the form; the water's depth; hot or not |
| Big leaves | a false stem 0 to 3 m; 5 to 12 leaves, 1 to 2.5 m, on stalks 0 to 2 m; torn | the form |
| Grass-like | the world's grass kind's blades and heads; 26 to 60 blades; a skirt of dead ones 0 to 0.3; hummocks 0.3 to 1 m across | the place's grass kind; its wetness |
| Cushions, rosettes, creepers | cushions 0.05 to 6 m from age × 0.6 to 18 mm a year, a crescent past ~0.5 m where windy; rosettes 15 to 200 leaves at 137.5°, a trunk 0 to 4 m; runners 5 to 20 cm a year, mats 1 to 15 cm | the place's wind and height; the form |
| Salt, roots | candles 5 to 15 of 3 to 6 joints; pencils 100 to 400 in a ring to 2 m ~ | the form |

Heights × g^(−0.1) ~ (the moss's), stems thicker; in shade longer, thinner, flatter. Ranges in one table a family, a `const` in its maker's file;
`kinds.rs`' small plants' rows go. Each form's ranges Saved by itself in the Ascended Editor. Salts 6120 to 6139; each kind's seed by `seed_in`.

## Where, and only where life is

- **Placed by our rules of where things lie** (part 01, ours since slice 2; `wetKind` since slice 6, part 09), their small plants' lines
  replaced. Which of the world's kinds by the place, read from its block; in season by the kind's numbers (today's `thereNow` rule as values).
- Horsetails stand to ~400 shoots a m²; as things one clump a cell at most (some 5,100 a hectare, shared): 6 to 15 shoots a m², the rest of a dense
  stand in the paint. Cushions on 15 to 50 % of windswept alpine ground [F91]; ferns some 900 a hectare over a third of a wood (flora/05).
- Never in deep shade for flowers; tall herbs only on deep wet rich ground; cushions and succulents only where it drains; reeds only in their
  water's depth; mopheads only where hot; ivy carpets not under −2 °C in winter. **Never on a world without life**, on ice or sand seas.

## How it is made

- **The flora's makers given each kind's numbers**, not today's rows: `flower` (`forms/src/flora/makers.rs` l.113) with `Head::Daisy`, `Bell`,
  `Thistle` and a compound umbel beside today's four (l.91), heads by Vogel's angle, a raceme opening from the bottom, a cyme from the top;
  `stalks` (`more.rs` l.403) for reeds, rushes, cattails, mops and horsetails (joints and sheaths, 150 to 400 triangles a clump ~); `lilies`,
  `beads`, `pencils`; `palm` for big leaves; `domes` for cushions (a crescent cut to the lee) and hummocks; `parts.rs` `rosette` (l.182) for
  rosettes; `tuft` for the grass-like, its numbers from the world's grass kind; creepers by slice 6's runner maker (`parts.rs` `limb` and
  `card`, some 30 lines ~, made for part 09's mats).
- **Ferns**: a frond a strip of 5 segments along its rachis, cut by an analytic pinnate outline (pinnae by ABOP's D and R, below; the widest point,
  the lowest pinna), painted by our things' programs from the kind's numbers in the world's block, never in a shader's text. The stub dropped.
- **Painted** by our things' programs, the kind's year in its row of the trees' list (`PLANTS_AT`, `draw/src/trees.rs` l.12), its ball, scale,
  sizes and place at the end of `World_` (part 09); made with the world on the jobs' threads (part 01). The moss on humus is the land's paint, asked of
  the main Rust session; the lichens' share by cover, `lichenOf_`, written in a rule of ours (part 01).

## Drawn, culled

- Models near (22 px across for most ~; the thin to 10, carpets and beds to 36 or 48, as `lying.rs` `far` has today's), then specks to 250 m; big
  leaves as big things, to 3 km, casting. **A kind's model reach and its specks' given way are one number of its own**: no width at which
  nothing draws (BUGS.md, reed beds: mended here). Ferns cast within 50 m, as today (`lying.rs` `cast`).
- Ferns, flowers and other cut-outs in slice 6's depth-first run.
- **Past their specks** the ground takes their colour (LOOK_RULES l.186): each kind's mean tone and each cover's share of it, read by our `grassed`.
- **Culled** with the things: `every_renderer_asks_the_sight` passing with our programs' rows.

## Cost and cap

A kind: its model 36 to some 1,000 triangles drawn, under 0.1 MB ~; specks 0.7 MB; made in ~1 ms (today's 32 plants in 37 ms); under 128 B ~ in
the world's block. **A world: at most 24**, some 18 MB of the card ~ (today's 22 on every world: 15.4 MB of specks), twice once made ahead and two
held; some 30 ms of one thread ~, at the switch. Part 08's budget: things ≤ + 0.2 ms ~, the beat ≤ + 0.1 ms ~, the sun's maps as today (ferns within
50 m). Timed once, alone, `--who="Plant generator, timing"`, in a meadow at a `--now` in its June, a damp wood, an alpine ridge ~.

## Tested

- **Plausible**, on 1,000 seeds: a male fern's blade widest at 0.5 to 0.7 of the frond; an ostrich crown 3 to 12 fronds; no flower in deep shade;
  heads within their form's sizes; rosettes at 137.5°; cushions' size from their age; creepers under 0.15 m; horsetails 12 to 30 shoots a clump,
  one clump a cell; reeds only in their water; a grass-like kind's blades its place's grass kind's; none on a lifeless world or a bare cover.
- **By the seed**: the same seed twice, the same kinds; the Rust's own kinds of eight worlds kept (`today::Kept`, `STARGATE_KEEP=1`); two seeds'
  kinds apart; on one world no two kinds nearer in look than a least distance.
- **Limits**: at most 24 kinds a world, folded past it; each within its triangles and its time; the kinds' numbers read back from the block.
- **Culled**, **far**: the sight's guard; specks within a few percent of the paint where they end, on three worlds; something drawn at every width.
- **Today's let go** for the 22 (leaving-todays-game.md): their part of the plants' three tests and of the stands' three, as part 09 lists them;
  the tuft's model in `the_things_kinds_are_today_s`. **Kept**: `a_worlds_flowers_colours_are_today_s` (`world/tests/strewn.rs` l.63), `blooms_of`
  unchanged; `the_card_answers_as_the_processor`, given the small plants' numbers.

## Methods (not in render-tricks/06, full)

- **Heads and leaves as rules** (ABOP ch. 3 and 5, read: [ch. 3](https://algorithmicbotany.org/papers/abop/abop-ch3.pdf),
  [ch. 5](https://algorithmicbotany.org/papers/abop/abop-ch5.pdf)): racemes open bottom up, cymes and panicles top down. A compound leaf by its
  delay D, a whole number 0 to 7, and its rate R from the book's table (1.17 to 2.00): "a change of 0.01" in R shows, so R is never drawn freely.
- **Umbels florets first** (Owens and others, SIGGRAPH 2016, abstract read:
  [its paper](https://www.algorithmicbotany.org/papers/inflorescence.sig16.pdf)): points on the flat top by Vogel, then each joined to the stem.
- **Graded siblings** (Xfrog, Lintermann and Deussen 1999, read in part:
  [its paper](https://data.cgmi.workers.dev/production/Lintermann1999InteractiveModelingPlants/Lintermann1999InteractiveModelingPlants.pdf)): the
  i-th of n takes v0 + i(v1 − v0)/(n − 1), then a curve or noise: inner fronds steeper and shorter, outer ones drooping.
- **Ferns** (Infinigen, read: [its paper](https://arxiv.org/pdf/2306.09310)): curl by the inverse of a frond's age, bending by the distance from the
  foot, pinnae shrinking to the tip; each lobe bent along its own line (Mündermann and others 2003, read in part:
  [leaves.cgi2003](https://www.algorithmicbotany.org/papers/leaves.cgi2003.pdf)).
- **Cut-outs**: hashed alpha (render-tricks/06, 14.11) needs a coverage; only `lineCover` (`flora.wgsl` l.273) gives one today, `inBlade` a yes or
  no. An analytic pinnate cut gives the distance to its edge: the coverage hashed alpha wants.

## What the research corrects

- flora/07: a male fern widest at some 0.6 of the frond, not a third; an ostrich crown 3 to 12 fronds; moss campion to 60 cm, not 3 m. flora/03:
  flowers' colours weighted, not even. flora/15: bracken 0.68 m in sun, 0.96 in shade. flora/22's cattail is 600 / 276. Yareta 1.4 mm a year.

## Not done here

- Wind: done, 2026-12-23, [part 21](21-the-wind.md). Seeds blowing; clubmosses (turf on boreal floors, later).

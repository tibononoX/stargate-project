# The plant maker: grass, cacti, bamboo, mushrooms, rocks and stones, bushes, small plants, vines and lianas, made anew from each world (the Rust game)

**Asked**, 2026-12-21, as the coordinating session relayed the owner's request (its words, not the owner's): "Upgrade the Rust game's current
procedural tree generator so that, besides trees, it also makes several kinds of each of these: grass, cactus (the column cactus included),
bamboo, mushrooms and stones. Each kind should be procedural and varied per planet by seed." With it: "Bamboo and the column cactus were never
brought into Rust; the old hand-made ones stay behind, so these are new procedural ones"; "finish one family at a time"; each family timed in the
game's own copy, alone (`--who="Plant generator, timing"`), its frame cost told. **Then, 2026-12-22, a full rework** (below).

## What the owner chose

| When | The owner's words | Read here as |
|---|---|---|
| 2026-12-20 | as the Rust plan records it (rust-plan/06 l.202, not verbatim): the old hand-made trees are not moved | the hand-made bamboo and column cactus stay behind; new procedural ones are made |
| 2026-12-21 | "Add a research for bushes and smaller plants too, like ferns etc etc"; "add vines and lianas to the research too" | parts 09 to 11, slices 6 to 8 |
| 2026-12-21 | "as said everything should be based on the Rust version from now on" (the editor's W8); "Web game is to be diregarded completely for this, it's only for the Rust game" (W4) | the web game is no reference for what is made here |
| 2026-12-21 | "Save as new default should be renamed as "Saved" and be specific to the thing it's saving only" (the editor's W3) | each family's ranges in one table, each form Saved by itself in the Ascended Editor |
| 2026-12-22 | "The grass types can be totally new, no need to keep ssstrictly the ones we have right now, and you can ofc add more, all of it must be procedural anyways" | a world's own grass kinds, as many as its places call for (part 02) |
| 2026-12-22 | "And same applies for rocks, don't limit to the few types we have already" | a world's own rocks and stones, big rocks included (parts 06, 13) |
| 2026-12-22 | "It's a full rework" | every family made anew from the world's seed, climate and ground, and replacing today's for it whole: bushes and small plants too (part 01) |
| 2026-12-22 | "Why so much mending?" | the plan kept lean: no step that only keeps today's answers unchanged, one check a doc, the questions the rework answers closed |
| 2026-12-22 | the plan's questions, as the coordinating session relayed them: O1 "As proposed"; O10 "As proposed"; O15 "Tree grower"; O20 "In the trees' models"; O13 not put to the owner apart, the proposal standing for the owner to object to, each slice reporting its real figures | the order grass, cacti, bamboo, mushrooms, rocks and stones, bushes, small plants, vines and lianas; stones as things from 0.3 m, at most 4,000 small and 250 big a hectare; tall bushes grown by the trees' grower; lianas over 5 cm in the trees' models; part 08's budgets |
| 2026-12-23 | "Redo all bushes with the generator yes, have them accurate too and more varied" (relayed) | every bush, the low ones too, grown by the trees' grower; each form after real shrubs measured; more forms, and plants of one kind that differ more (part 16) |

**The session's reading of the rework**, not the owner's words: today's fixed lists (nine grass rows, six bedrocks of ten rock forms, 32 plants
held to the web game's) are neither the target nor the limit; each family's kinds come from a maker of its own, a cap and a cost said; the
tests that held them to today's go by rust/docs/recipes/leaving-todays-game.md, tests of plausibility, of the seed, of limits and of culling in
their place. The trees (procedural, approved) stay as they are; cacti, bamboo, mushrooms and climbers were new makers already.

| Part | What it holds | Lines |
|---|---|---|
| This page | The request, what the owner chose, where we stand, the slices in short, costs and risks, what is left for the owner | |
| [01](plant-maker-plan/01-the-maker-now.md) | **The maker now, and how each family replaces today's**: the rework read; three ways in (a tree kind, a thing, the grass) and the rocks'; where a kind is chosen; what each family finds and replaces (today's 43 things dealt out, four kept); how a family replaces today's (four ways, its tests let go); a world's kinds as values, made with the world at the switch (ahead asked of the main Rust session), unit costs; what Rust has to build with; the limits (31 of 31 tree slots, 64 thing numbers a world, 2,048 layers, covers full, 64 KB a block); salts; culling; the frame; found on the way | 200 |
| [02](plant-maker-plan/02-grasses.md) | **Grasses**: what there is and what goes; what a grass is made of (habit, leaves, heads, sedges and rushes, C3 and C4, curing, grazing, fire); genes; a world's kinds by its places, 16 at most, kept apart; how a tuft picks its kind; as tall as real grass, walked through (part 15); made with the world, its cost; drawn by our module and passes, our `grassed`; culled; tested, the nine rows a yardstick; its budget | 200 |
| [03](plant-maker-plan/03-bamboo.md) | **Bamboo**: what a bamboo is (culms, internodes, nodes, sheaths, branches, leaves, clumps and groves, flowering); one of five forms a world in slot 18, its cost; genes; where; a maker of its own through the pool (`Build::Culms`), 6 to 8 culms a model, rings by length, nodes painted by a call of ours; aims per form; its foot; the other kinds held; drawn, culled, tested | 170 |
| [04](plant-maker-plan/04-cacti.md) | **Cacti**: ribs from the areoles' angle; the saguaro, other columns, barrels, globes, chollas, pads, look-alikes; one column form a world in slot 12 (`Build::Ribbed`), grown only with the cactus form; a world's own low kinds, four at most, the first family on our things' programs and rules; genes; where; a ribbed tube maker, aims per form, its foot; drawn, culled, tested | 159 |
| [05](plant-maker-plan/05-mushrooms.md) | **Mushrooms**: today's (five agarics); how a cap opens, gills, veils, proportions, clusters, rings, seasons, glow; a world's own kinds, four at most, a hand high; genes; where; outlines morphed, gills and skirts painted by our programs; specks gone by their size; drawn, culled, tested | 125 |
| [06](plant-maker-plan/06-stones.md) | **Rocks and stones, what they are and how made**: today's bedrock and ten forms (made, placed, drawn, walked on); the rework read; measuring a stone; seven rock families, their pieces' axes, and a world's rocks; how each came where it lies (in place, fallen, river, shore, ice, wind, frost, crater, field); worn by climate and age; how many by size; a world's kinds, 16 at most, 2 to 4 forms each; genes; the maker; found on the way | 166 |
| 07 | **The methods**, what others do and what we take: in [render-tricks/06](render-tricks/06-plants-and-stones-made.md) (section 14), as KNOWLEDGE.md puts a technique seen in a game or paper; it being full, those for bushes, small plants and climbers are in parts 09 to 11 | 200 |
| [08](plant-maker-plan/08-the-build-plan.md) | **The build plan, its rules**: the start (the ten tests failing; slice 0, the sun's maps' flag and the places as flags); the order and why; what every slice keeps (the land's pictures among them); the budgets (a world's kinds and the 64 thing numbers, the card, memory for one world held and for two once made ahead, making, the frame, the beat, the sun's maps); how a slice is timed; slices 1 and 2, each what it replaces, makes, draws, places, culls, tests, lets go, times, done when, risks | 199 |
| [09](plant-maker-plan/09-bushes.md) | **Bushes and shrubs**: today's six replaced whole; what a shrub is; a world's own kinds by eight places, eight at most, folded and kept apart; genes; where (`wetKind` ours from this slice); tall ones grown, low ones by the flora's makers; our programs and the things' depth-first run; cost and cap; tested; methods | 200 |
| [10](plant-maker-plan/10-small-plants.md) | **Small plants**: today's 22 replaced whole; ferns, horsetails, flowers, creepers, cushions, rosettes, mosses and lichens; a world's own kinds by nine places, 24 at most; genes; where; the flora's makers, the fern's cut, new heads, the grass-like from the grass kinds; no width drawn by nothing; cost and cap; tested; methods | 200 |
| [11](plant-maker-plan/11-vines-and-lianas.md) | **Vines and lianas**: how climbers climb, twine and hang, how many trees carry them; seven kinds, five in slice 8, a world's own form of each; genes; **how a climber reaches a tree's skeleton** (laid in the meshing, between the wood and the leaves); masses and thick ropes in the host's model, the thinner apart, drawn by laden runs; nothing between trees yet; culled with the host; where; tested; methods | 199 |
| [12](plant-maker-plan/12-the-later-slices.md) | **The build plan, slices 3 to 8**: bamboo, mushrooms, rocks and stones, bushes, small plants, vines and lianas, each as in part 08; what each family hands the Ascended Editor (one table); the state | 171 |
| [13](plant-maker-plan/13-stones-lying-and-drawn.md) | **Rocks and stones, how they lie and are drawn**: the two lattices and our rules; k at a place; the floors and caps (0.3 m and 4,000 a hectare small, 0.6 m and 250 big); how each sits; under the floor; life on them only where it can be; what one walks on; drawn (a kind's numbers in the block, a middle level, pictures, shadows); culled; tests; timed, the budget; what slice 5 replaces | 161 |
| [14](plant-maker-plan/14-colours.md) | **Every plant's colours, by its star; the ground by its grass** (the owner, 2026-12-22): the rule for every family (its star's pigment as trees' are, its own straw, the ground coloured by what grows on it, fungi and stones apart); grass's colours (a kind's green by `Colours::of`, a cover's grass, its plants through the year, a blade's tint, far off, cost); tested; not yet | 48 |
| [15](plant-maker-plan/15-tall-grass.md) | **Grass as tall as it grows, walked through** (the owner, 2026-12-22): how tall grass grows on the Earth, form by form; a kind's height by its form, its wetness and its gravity, 2 m of leaf at most; new forms (tallgrass prairie, wild grain, giants); one's way through it kept and the blades pushed aside, standing again; its cost; tests | 52 |
| [16](plant-maker-plan/16-bushes-as-built.md) | **Bushes, as built** (slice 6, made again on 2026-12-23): forty forms after real shrubs, every one grown by the trees' grower, four plants a kind; a world's own eight at most, how many a hectare; what the research changed; what differs from part 09; what is not done | 67 |
| [17](plant-maker-plan/17-small-plants-as-built.md) | **Small plants, as built**: the thirty-six forms, a world's 22 by nine places and the parts they take, how many stand where; what differs from part 10; found on the way (the leaf tint laid twice, the reed beds, the seed heads) | 49 |
| [18](plant-maker-plan/18-climbers-as-built.md) | **Vines and lianas, as built** (slice 8): the nine forms, which trees have them and how each tree carries its own share; what differs from part 11 (no overlay, no laden runs, the ball counts them); what is not done | 57 |
| [19](plant-maker-plan/19-what-is-left.md) | **What is left on the ground** (p3-11 of "Finishing the game"): old stumps, driftwood of a world's own trees, uprooted mounds, six ways termites build; what is real, what is ours | 27 |
| [20](plant-maker-plan/20-every-plant-up-close.md) | **Every plant looked at up close** (p3-10): what was wrong at one or two paces and what it is now, what is good as it is, what was seen on the way |
| [21](plant-maker-plan/21-the-wind.md) | **The wind**: what sways, how much, what never does; how it is drawn, and what is told to the smoothing; what is left |
| [22](plant-maker-plan/22-what-it-costs.md) | **What they cost a frame**: six places before the plants, that morning and now; the wind; what is the land's and not theirs |
| [23](plant-maker-plan/23-rocks-painted-better.md) | **The rocks' textures, made better** (the owner, 2026-12-24: "like the ground was"): what is wrong today and why; the rocks painted with the tools and the stone of the ground's bare rock; edges, lichens; the steps, pictures of propositions first; how a stone sits in its ground and takes its colour |
| [24](plant-maker-plan/24-more-shapes-for-stones.md) | **More shapes for stones, more bare rock in a jungle** (the owner, 2026-12-25): what a shape costs, where it is told; four steps |
| [25](plant-maker-plan/25-termite-mounds.md) | **Termite mounds made anew** (the owner, 2026-12-25): what real ones do; seven builders, a big and a small one a world; three steps |
| [26](plant-maker-plan/26-a-level-before-the-pictures.md) | **A level before the pictures** (the owner, 2026-12-25), trees first, then everything drawn by a picture afar: where each turns into its picture today; five steps, the far grass out of its rings among them |
| [27](plant-maker-plan/27-many-more-flowers.md) | **Many more flowers** (the owner, 2026-12-27): eight more forms, up to four sorts in a kind, each its colours, petals and markings; four steps |

Sources: [F148] to [F199] and [F201] to [F227] in [flora/21](flora/21-sources.md), "The plant maker".

## Where it stands (2026-12-23)

All eight slices are in the game, and what was left of them ("What is left"). Parts 01 to 15 are the designs, written before the building (their "nothing built or run" says when the code was read);
parts 16 to 22 and the system pages (`rust/docs/systems/`) say what is there. Left for later, as named there: a true weather's gales, the shadows of what sways, climbers between trees and on cliffs,
the sound of grass brushed aside, a kind's own year.

## Where we stood before (2026-12-22)

- At rust-conversion's 8ca437a6 (2026-12-22), read only. **Trees**: 31 kinds from a world's seed, **every slot used**
  (`world/src/numbers/kinds.rs`). **Grass**: nine rows shared by fourteen grassy covers, the same on every world, grown by the gate's climate
  wherever one is (BUGS.md). **Things**: 43 kinds, the same on every world but the rocks' ten forms by bedrock and seed; 32 plants among them,
  six bushes. **No climbers.**
- **A hole since phase 4**: deserts with cacti and monsoon forests stand nothing (kinds 12 and 18 placed, given a reach by hand, no model).
- **Room**: no tree slot free, 21 thing numbers of 64, no cover (32 of 32); `World_` 992 B, a block may hold 64 KB.
- **The frame**: 8.75 ms in a hilly view and 12.81 ms by the gate, against 10 (b9d73259). The processor's beat and the sun's maps have no
  figures yet (slice 0). What grows is made at the switch (ahead: asked of the main Rust session, part 01). **Ten tests fail**: none added.
- **Culling**: the skyline round the eye, for every renderer (`desk/src/sight.rs`); its guard passes since rust-conversion's 5e65aea6, mended
  from this plan's finding. Culling by the card's depth is not used, by design (rust/docs/systems/a-world-flown-over.md l.64).
- **Found on the way**, not this plan's: stale system pages (parts 01, 06); reed beds drawn by nothing between 36 and 28 px; no lip of soil
  round the rocks (`Mounds_` never filled); grass grown by the gate's climate far from it (BUGS.md, by reading, 2026-12-22).

## The slices

One a family, finished whole before the next, each with the owner's OK (parts 08 and 12); each followed by its tab in the Ascended Editor.

| | Slice | Replaces, whole | Done when |
|---|---|---|---|
| 0 | The start | nothing: the sun's maps' flag (`--suns-timed` ~) and the places timed, written as flags | every slice's before-build has both |
| 1 | Grass | `GRASSES` and its seeds, the made `grassy` and five passes, `grassed`: a world's own kinds, 16 at most, their pictures per world | three worlds' grass seen near and far, no seam at 32 m, 750 m nor from high up |
| 2 | Cacti | `BY_HAND`'s cactus: a ribbed column of five forms in slot 12; up to four low kinds, on our things' programs and rules (new here) | deserts of three worlds stand columns and low cacti; every other tree and thing as before |
| 3 | Bamboo | `BY_HAND`'s bamboo: one of five forms in slot 18, clumps of 6 to 8 culms | monsoon forests of three worlds stand their world's form |
| 4 | Mushrooms | thing 17: a world's own kinds, four at most, rings | three worlds' autumn woods and meadows show their own |
| 5 | Rocks and stones | things 1 to 8, 11, 12 and the rocks' forms: a world's rocks × ways × wear, 16 kinds, floors and caps, a middle level | three worlds' stones read their grounds; models, pictures and paint meet unseen |
| 6 | Bushes | six things and `wetKind`: a world's own kinds, eight at most, tall ones grown; the things' depth-first run | three worlds' bushes read as their places' |
| 7 | Small plants | 22 things, `stoneOf_`, `lichenOf_`, then today's things' programs: a world's own kinds, 24 at most | three worlds' meadows, wood floors, marshes and ridges show their own; nothing undrawn at any width |
| 8 | Vines and lianas | nothing (new): climbers laid in the meshing, thick ones in the models, the thinner by laden runs | three worlds' jungles and mild woods carry their own; today's trees unchanged with climbers off |

**Why this order** (part 08): grass is on every world, needs no slot nor thing number, and brings a world's kinds in its block; cacti fill
half the hole and lay our things' programs and rules on kinds that replace none of today's; bamboo the other half; mushrooms the smallest
family of things; stones change every world's look; bushes bring the run small plants need; climbers, in phase 9's files, last.

## What is left

The phase "Plants and stones" of [Finishing the game](rust-plan/14-finishing-the-game.md), in this order, each its own commit:

| Step | What | State |
|---|---|---|
| p3-08 | The chollas, as the real ones stand | done, 2026-12-23: part 04, "The chollas made again" |
| p3-09 | Mountain bamboo in cloud forests | done, 2026-12-23: part 03, "In cloud forests too" |
| p3-10 | Every plant looked at up close, the worst mended | done, 2026-12-23: part 20 |
| p3-11 | Stumps, driftwood, termite mounds, uprooted mounds, each world's own | done, 2026-12-23: part 19; seen in the open game on worlds 3000 and 53 |
| p3-12 | The old plant and stone models out of the Rust game | done, 2026-12-23: part 01, "Gone since"; one commit, which can be undone alone |
| after p3-12 | What grows moves in the wind (the owner, 2026-12-23) | done, 2026-12-23: part 21 |
| p3-13 | Everything timed against the game before the plants | done, 2026-12-23: part 22 |
| after p3-13 | Stones gathered in groups, none in rows (the owner, 2026-12-24) | built and tested, 2026-12-24: part 13, "As built"; the owner, 2026-12-24: "Put them in now"; handed over to be merged that day |
| | The rocks' textures, made better (the owner, 2026-12-24) | part 23; its first step, granite, done 2026-12-24: the owner keeps all three, shared out by how a stone came; basalt, sandstone, limestone, slate and quartz the same day, every look kept; scoria, gneiss and conglomerate too, all seven looks kept: T2 done; T3, chipped edges, lichens and moss, done the same day, kept by the owner; T4 to T6, in the game, sunk in their ground and taking its colour, as trunks, mounds, the gate and its DHD do, done the same day on their word |

## Costs and risks

- **Costs**, every cap reached: ~91 MB of the card a world (today's grass and things ~43), ~180 MB once made ahead and two held, under the
  card's 2.5 GB; ~10 KB of `World_`; ~2 s of one thread a world, at the switch; 60 of the 64 thing numbers; no tree slot, no cover; one new
  run (the things' depth first). Most worlds stay well under their caps. Each slice's frame, beat and sun's maps: part 08.
- **Risks**: placement rules ours from slice 2, compiled for the card and the processor alike, and every world's stands move family by family
  (said in each commit); two sets of the things' programs from slice 2 to 7; `modules.mjs` must run where today's views are; the frame is
  already over 10 ms by the gate, and slices 1, 4 to 7 may add some 1 ms there together; cut-outs are the trees' largest cost; the beat walks
  every thing of the held tiles (some 29,000 small stones at the caps: part 13); the ground's own stones, moss and lips, and making ahead (till
  then, through a gate, what grows is made as one steps out, as the trees are), are asked of the main Rust session; phase 9 is changing some
  of the same files (`pool.rs`, `forest.rs`, `lean.mjs`).

## The owner's choices, and what is left

**Decided** (2026-12-22, above): O1 the order as proposed; O10 stones from 0.3 m, at most 4,000 small and 250 big a hectare; O15 tall bushes
grown by the trees' grower; O20 lianas over 5 cm in the trees' models. **O13, the budgets**: part 08's tables stand (~91 MB of the card a
world at every cap, ~180 MB with two held, ~2 s of one thread a world), each slice reporting its real figures for the owner to object to.
Nothing is left open for the owner before slice 1; each slice's pictures and figures come to the owner for an OK before the next.

**Closed**: O2, cacti a world (the rework: one column form a world, up to four low kinds); O3, a 32nd tree slot (a fact: none, a family's forms
vary within its slot); O4, O11 and O19, later work the owner may ask for, named in their parts' "Not done here": bamboo outside the monsoon
forest (in cloud forests since 2026-12-23, part 03) and dead clumps and columns (parts 03, 04), wind (asked for since, 2026-12-23: part 21), lianas between trees (11); O5, plume grass (the owner's rule,
LOOK_RULES l.180: over one's head only as reeds, by warm rivers in slice 7: part 10); O6, a world's own grass (the rework: its own kinds, no
rows); O7, cut-outs (a step, not a question: both measured in slices 1 and 6, one kept, its pictures shown with the slice); O8, culling by the card's depth (the design's, a-world-flown-over.md l.64); O9, "a hand at most" (read as caps to 25 cm, the
parasol's; skirts painted; glow in a phase of its own); O12 (in O1); O14, the sight's guard (mended at 5e65aea6; `lean.mjs` the main Rust
session's tool, still used); O16, bushes by climate, and O17, new small kinds (the rework: a world's kinds by its places, 8 and 24 at most);
O18, flowers' colours (each kind's own, weighted as eight floras; `blooms_of` untouched, so no tree's blossom changes); O21, the block's test
(the main Rust session's; no slice waits for it).

## What comes with it

- Its rows in [KNOWLEDGE.md](KNOWLEDGE.md), placed by the session that places the rows: the plant maker's (l.144) to link part 13 too and say
  each family is made anew and replaces today's; render-tricks/06's in [RENDER_TRICKS.md](RENDER_TRICKS.md); flora/21, now 204 lines, cut into
  parts by that session. Each slice's files get their lines in `docs/layout/` as they are made.
- Each slice updates its family's system pages in rust/docs/systems and is marked done in part 08 or 12. The Ascended Editor plan's part 03
  §3 rows for grass, stones and bushes, written for today's lists, are its session's to align.

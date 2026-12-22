# 02. Grasses

Part of [PLANT_MAKER_PLAN](../PLANT_MAKER_PLAN.md). Each place's grass is in [flora/02](../flora/02-the-makers.md) ("The grass, place by place");
the year by climate and what a seed may change in [flora/03](../flora/03-why-plants-look-so.md); tussocks, hummock and dune grass in
[flora/09](../flora/09-desert-plants.md); cotton and feather grass in [flora/13](../flora/13-cold-and-dry-lands.md); reeds, rushes and cordgrass in
[flora/17](../flora/17-wet-ground-low-plants.md). Here: what a grass is made of, a world's own kinds, how a tuft picks one, slice 1's work. Read
at rust-conversion's 1fb5a3c0 (2026-12-22), paths from `rust/`; nothing built or run. ~: a judgement. Sources in [flora/21](../flora/21-sources.md).

## What there is, and what goes

- **Nine grasses, the same on every world** (`forms/src/grass.rs` `GRASSES` l.24), seven numbers each, their 288 card pictures from fixed seeds
  (5153, 5154: l.141). The same numbers in the made `draw/shaders/made/grassy.wgsl` (`G_TALL` to `G_DEAD` l.14-18, l.93-99), with what each is
  seen as far off (`SEEN0_` to `SEEN2_` l.162-166, `seenBy_` l.182) and which a tuft is (`grassOf__tufts` l.34: by cover, wood, summer, chance);
  and in `grassed` (`world/rules/made/turf.wgsl` l.42), which colours the far land (`globe.wgsl` l.460) and the ground past the cards
  (`ground.wgsl` l.317). A tuft is its cover's plants' tone (`plantsOf`, `grassy.wgsl` l.88), straw and heads one tone on every world
  (`pass_blades_corners.wgsl` l.68, l.71). Its climate is the gate's, read once a world (`world/src/moment/meadow.rs` l.22-27, `under.rs`
  l.59-60): far from the gate grass grows by the gate's summer and season (BUGS.md, 2026-12-22, by reading).
- **The rework** (part 01): all that is a row's leaves the game in slice 1, `GRASSES` and its seeds with it, for kinds each world makes from its
  own places. Kept: blades to 32 m, cards to 750 m in five rings, the ground's paint past them; the patches, the cells, the tables of a patch's
  tufts and of a tuft's six blades (5151, 5152: where they stand, not what they are; `desk/src/turfed.rs` l.32, l.39).

## What a grass is made of

- **Habit** [F148]: in bunches with bare ground between; by runners under the ground into a sod; by runners over it into a mat (buffalo grass, a
  tight mat, more of it where grazed [F226]); some both (tallgrass's tufts merge). A rush's tight cushions in the Andes' wet uplands [F227];
  spinifex hummocks, rings with a dead middle (flora/09). A bunch's middle dies as it widens: from 0.3 to 0.6 m across, rings to 2.4 m [F156].
- **Leaves**: two to five live on a stem, a new one every 10 to 72 days by the season [F154], in two ranks. Flat, folded on a keel, or rolled
  into bristles; dry, they roll along their length, some half as wide ~ and greyer [F157]. From bristles of 0.3 mm (sheep's fescue [F151]) to
  13 mm (big bluestem, to 51 cm long [F148]). A blade droops as its length cubed times g over its stiffness: shorter as g^(-1/3) or thicker as
  √g, a fold or a midrib stiffening it far more than thickness (flora/03; at 1.4 g a 30 cm blade bends as a 34 cm one at 1 g).
- **Heads**: open or tight panicles, spikes, racemes (big bluestem's "turkey foot" of 2 to 6, blue grama's 1 to 4 spikes set off at a right
  angle [F148]); awns on some; plumes (feather grass, flora/13). Stems 1.2 to 2.5 times the leaves ~; young heads purple, red or silver ~.
- **Sedges**: three-edged solid stems, leaves in three ranks, dark spikes; *Kobresia* mats 1 to 6 cm high over up to 98 % of the ground [F152].
  **Rushes**: round leafless stems 1 to 2.5 mm thick in clumps to 1.2 m, a brown cluster some 20 cm under the tip [F149].
- **Warm and cool** (C4, C3): 46 % of grass species are C4 [F148]; on mountains C3 take over under a mean year of some 12.5 °C (8.9 to 17.8)
  [F153]. C3 green early, flower in late spring; C4 green late, flower in late summer, cure copper to bronze and stand so all winter [F226].
  **Curing** by steps from 10 to 100 % [F155], heads first from the top, the stems' feet green longest; a perennial bunch from its outside in.
- **Grazing** favours short, prostrate plants, runners and rosettes over tall tussocks [F224]. **Fire** favours grasses that grow again fast from
  the foot, by their lineage (the bluestems'), whether C3 or C4 [F225]. **Shade**: longer, thinner, fewer leaves; none in deep shade (flora/03).

## Genes

Those its places set first, the rest drawn by the kind's own seed within what they allow (flora/03: sizes by gravity and rain, not at random).
Their ranges in one table of `forms/src/grass.rs` (part 08).

| Gene | Range | Set by |
|---|---|---|
| Family | grass, sedge, rush | its places: sedges and rushes where wet or cold |
| Habit | bunch, sod, mat (runners over the ground), cushion; tussocks and hummocks are things (slice 7) | water, cold, grazing, fire; then the seed |
| Path | C3 or C4 | its places' mean year over some 12.5 °C ± 3, their rain in summer ~ |
| Height, its blades' usual one (today's meadow 0.32 m) | mats 0.01 to 0.06 m, turf 0.03 to 0.15, short 0.05 to 0.3, meadow 0.15 to 0.45, tall 0.3 to 0.45; × 0.7 to 1.3 by rain; × g^(-1/3) | habit, rain, gravity; capped (below) |
| How thick | 0.15 to 1.5 of a meadow's 32 tufts a m²; 3 to 6 of a tuft's six blades shown ~ | habit, water, shade |
| Bunches | a share 0 (sod) to 0.9; cells of 0.15 to 0.6 m ~, a cell's tufts one height and facing; middles dead from 0.3 to 0.6 m | habit; rings where dry |
| Width | × 0.4 to 2 of today's drawn blade (1.1 to 1.8 cm before it: `pass_blades_corners.wgsl` l.33), by its real 0.3 to 13 mm | family, water, seed |
| Section; rolled when dry | flat, folded on a keel, rolled (a bristle), three-edged, round; rolled when dry 0 to 1, half as wide, greyer | family; its places' dry season |
| Taper, twist | narrowing over its last 15 to 30 % ~, a sedge's over half; 0 to 0.5 turn along a blade ~, more on flat ones | family, seed |
| Droop | the tip's fall by length³ × g over stiffness, stiffness by section and fold | length, gravity, section |
| Heads | open or tight panicle, spike, fingers, one-sided spikes, plume, a sedge's dark spike, a rush's side cluster, cotton, none; on 1 in 5 to 1 in 50 blades; awns 0 to 1; purple, red, silver, gold or buff, a sedge's brown to black | family, path, seed; none in shade, few where grazed |
| Tint | green, yellow-green, blue-grey, grey-green, × its cover's tone | dryness, salt, seed |
| Cured | straw; copper, orange, bronze to tan; light gold; silver-buff; a sedge's orange-brown ~ | path, seed |
| Its year | when green, flowering, cured, and how much, on the curing steps | path, its places' year (flora/03) |

## A world's kinds, by its places

**Its places read** as its trees' roles are (`world/src/numbers/trees.rs` `roles_by` l.85, `ask` l.113): some 9,000 of the map's cells, those
of grassy covers, and the covers too narrow for the map beside them (marsh, bog, salt marsh, green ribbons, old lava: `off_maps`, l.89, l.98),
each with its area, mean year and swing, rain and its season, driest moment (`place_of` l.151, a `TreePlace`), how it burns (`forms/src/place.rs`
`burnable` l.82, `pub(crate)` for the grass; the oxygen, `between_fires` l.100). Grazing, no animal of the game showing it: a world's own share ~.

**A niche** is a cover's places that ask one form: the same cover, the same path, the same side of the cold line (a summer of some 8 to 11 °C,
today's alpine turf's: `grassy.wgsl` l.36), or under its trees. Each niche of over 1 % ~ of the world's grassy land gets a kind; a smaller one
takes its likest's. Each kind is drawn among several (`seed_in`, salts 6000 to 6019: part 01), the most unlike those taken kept, as `picked`
keeps a world's trees apart (l.219-240): no twins. Over the cap, the rarest takes its likest's, as `fewer` folds the trees (l.244).

| Covers (their share of grass, `grassOf_`) | Forms their kinds may take | Today's rows |
|---|---|---|
| Meadows (1) | a hay meadow, bunch and sod; a grazed sod; where cold, a mat or fine bunches | meadow, alpine |
| Woods (1), evergreen forest (0.5), temperate rainforest (0.3) | in the open, the meadow's or tall bunches; under the trees a shade grass: long, thin, few, no heads | woodland, floor |
| Steppe (1), mediterranean (1), old lava (0.35) | bunches with bare ground, bristles, rolled when dry, rings; where warm, short mats; mediterranean's green in winter, straw all summer | steppe |
| Savanna (1) | tall bunches (C4); short ones where dry | savanna |
| Tundra (1), heath and moor (0.5), bog (0.5) | sedges, fine bunches, mats; cushions where wet and cold | tundra |
| Marsh (1), green ribbons (1) | sedges, rushes, a soft sod | wet |
| Salt marsh (1) | a salt sod: one level, stiff, grey-green, one-sided spikes (flora/17) | salt |

**As many as its places call for, 16 at most**: a world of one or two climates some 4 to 8 ~, the Earth's spread some 14 ~. None on a world
without life (`isBare`, `cover.wgsl` l.181; `kit_.y`) nor on covers without grass (LOOK_RULES l.46-48). **Not grass**: tussocks (hummock grass
in deserts only on worlds without cacti: LOOK_RULES l.181, `treePlacesGlsl.wgsl` l.232), cotton and feather grass are things, drawn in slice 7
from this maker's genes for their places; plume grass (pampas, kans), over one's head, only as reeds one goes round (LOOK_RULES l.180).

## How a tuft picks its kind

**Our rule, in place of `grassOf__tufts`**: a tuft's cover, the first or the second of its square as now (`pass_tufts_corners.wgsl` l.59-62),
gives it up to four slots of the world's block: each a kind, its share, the summers it grows in (°C, by the tuft's height: `summerHere`) and
whether it is the shade's. Under trees, by the wood (`turf.y`, l.66-67) as today's floor grass (`grassy.wgsl` l.39), the cover's shade slot;
elsewhere, of the slots whose summers hold its own, their edges soft over some 3 °C (as today's 8 to 11), one by their shares read off a noise
some metres across ~, so that kinds grow in patches, not tuft by tuft. The kind goes on to the blades and the cards as the row does now
(`t_lie.w`, l.106). Each grassy cover a world has gets one slot at least.

**Kept, the land's**: how much of a cover grass takes, `grassOf_` (`turf.wgsl` l.111) and its copy on the card `grassyOf` (`flora.wgsl` l.2578),
read also where things lie (`keptAt`, `treePlacesGlsl.wgsl` l.200, l.264) and by the specks' colour (`strewn.wgsl` l.202); `turfAt` (`turf.wgsl`
l.82: how much grows, the wood, how tall, how dry, by place). Where grass grows is the land's; which grass, ours. **The place's own climate**:
kinds chosen by summer need the summer where the tuft is: slice 1 reads it again where the grass's chart is laid (every 6 km, `under.rs` l.41),
with that place's half of the year, not once at the gate.

## To the thigh

Where one walks grass comes to the thigh at most, lower round the gate; over one's head only reeds, which one goes round (the owner: LOOK_RULES
l.180). The thigh is some 0.5 to 0.9 m up ~: **no blade nor head over 0.9 m**. A tuft's tallest blade, a seed stem with its head, is some 2.0
times its kind's height (× 1.06 at most, `pass_tufts_corners.wgsl` l.104; × 1.35, × 1.4 a stem, `pass_blades_corners.wgsl` l.32): so a kind is
0.45 m at most, the tallest's leaves to some 0.65 m, their heads to 0.9. Round the gate 0.62 as tall within 6 m, whole from 20 m, as now
(`turf.wgsl` l.93). The maker holds the cap; real tallgrass of 1.5 to 2.4 m (flora/02) is drawn as its thigh-high kind.

## Made with the world, and what it costs

- **The kinds' numbers** with the world's block (`numbers::of`, `world/src/numbers/mod.rs` l.96), as its trees' species are (`trees` l.151):
  their rows at the end of `World_` (`world/rules/world.wgsl`), after `shallows_`, filled in `with` (l.100) as `tree_rows` (l.80) fills the
  trees'. Per kind 128 B: its numbers, tint, straw, heads' colour, its year, its seen shares at three slants; per grassy cover four slots.
  Never a number in a shader's text (rust/docs/recipes/a-number.md): one program for every world.
- **Its pictures**: 32 a kind (four rings' sizes, eight each: `KINDS` l.47, `EACH` l.55) of 128 × 64, painted by today's painter's rules
  (`stems_of` l.89, `card_pictures` l.132) from the kind's genes, given as a value, and its own seed (no more 5153, 5154); on the jobs' threads
  (`Need::Ahead`, `meadowed.rs` l.65), as many layers as the world's kinds (`LAYERS` goes), with the `Forest` at the switch (part 01). Each
  kind's seen shares measured on them by the cards' own colour rule, as `grassSeen.ts` measured today's on screen (2026-12-16), and written
  into the block as they come. One world's set held; two once made ahead (part 01); worlds drawn beside their blocks alone.

| A kind of grass | Each | At the cap, 16 | Two held, once made ahead |
|---|---|---|---|
| Pictures on the card, with their smaller sizes | 1.4 MB; a world of 4 to 8 kinds ~ 6 to 11 MB, today's 12.6 | 512 layers of 2,048 (`draw/src/lib.rs` l.53): 22 MB | 45 MB |
| Painted, one thread | some 16 ms (today's 288 in 0.14 s: grass.md) | 0.26 s | |
| In `World_` | 128 B | 2 KB, with 0.9 KB of slots: some 3 KB of the 64 KB a block holds | |
| Blades near | nothing: they cost by blades, not by kinds | | |

## Drawn

**Our modules** (part 01's ways): one in place of `made/grassy` (234 lines, read by the five grass passes alone): the kinds and slots from the
block, the tuft's choice, `seenBy_`. The five passes ours (`pass_tufts_corners`, its `main_` of 104 lines cut under 100; `pass_blades_corners`,
`pass_blades`, `pass_cards_corners`, `pass_cards`), named in the `//! uses:` lines of our wrappers (`pass/tufts.wgsl` and the four others); the
six made ones put in `TAKEN` (`modules.mjs` l.404). **`grassed`** under its name and arguments in a rule of ours (`world/rules/`, not named as
`modules.mjs` l.19 skips); `modules.mjs`, run where today's views are, leaves the made one out (l.306), naming ours in `globe`'s and `ground`'s
uses (l.378).

- **Blades**, to 32 m: each tuft's kind gives its blades' height, width, taper, droop, twist, section (the normal rounded across a bristle or a
  rush, folded across a keel), rolled when dry, how many of its six show, its heads' form and colour, its straw now. From render-tricks/06
  §14.6, as numbers of each kind, not new passes: clumps from cells, their tufts one height and facing; blades turned toward the eye; rounded
  normals; the clump's normal far off, a field lit as one mass (The Witness's look); edge-on blades left out; fewer and wider farther as now
  (`there`, `wider / there`: `pass_tufts_corners.wgsl` l.80, l.103), the last fading by its width.
- **Cards**, 32 to 750 m: each kind's pictures, its layer its kind × 32 + its ring's first + one of eight (`pass_cards_corners.wgsl` l.36). A picture
  holds brightness, how far up its blade, straw and cover (`grass.rs` l.129-131); tint, straw, heads' colours and how cured now come from the
  block, so the cards cure as the blades do, their numbers worked out again as the year moves (`meadowed.rs` l.100). Their smaller sizes lose
  blades at the 0.45 cut (render-tricks/06 §14.11): both cures measured level by level, one kept, its pictures shown with the slice (O7).
- **Past the cards and from high up**, our `grassed`: the open ground's colour, its kinds' tints and seen shares mixed by the covers there and
  their slots as the tufts choose them. No seam at 32 m nor at 750 m, nor from high up (LOOK_RULES l.184-186). `globe.wgsl` l.460's tint stays:
  the near ground's own on the mean, not the grass's.

## Culled

As now: a patch by its ball (`turfed.rs` l.125), a ring's cell (`meadowed.rs` l.107), against the skyline (part 01). No new program (`tufts`,
`blades`, `tufts_far`, `cards`: `programs.txt` l.72-77): the sight's rows (`desk/src/sight.rs` l.124-125) hold, its guard (l.138) passes. Edge-on
blades left out on the card; none on bare rock, under snow, by the sea, fewer under trees, as now (`pass_tufts_corners.wgsl` l.68, l.83-90).

## Tested

- **Let go** by rust/docs/recipes/leaving-todays-game.md ("Why so" in grass.md): `the_grass_s_pictures_are_today_s` (`forms/tests/grass.rs`
  l.12), grass.md's line holding the 288 pictures (l.55); the land's views moved by our `grassed`, by the recipe's step 3 (part 08).
  **Kept**: `a_patch_of_grass_has_its_ground`, `a_squares_covers_are_packed_as_today_s` (`world/tests/turf.rs` l.23, l.72),
  `a_world_s_ground_is_today_s` (`worlds.rs` l.45): the ground and covers the grass reads.
- **New**, on 1,000 seeds where it says so. **Plausible by place**: a C4 kind only where its places' mean year is over 8.9 °C [F153]; sedges
  and rushes only on wet or cold covers; bristles, rolled leaves and rings only where dry or cold; tall bunches only where the rain is over
  some 0.6 m a year ~; a salt marsh's one level; shorter or stiffer by gravity. **Life only where it can be**: no kind on a world without life
  nor for a cover without grass; the shade's thin, headless. **The owner's cap**: no blade nor head over 0.9 m, every kind. **By the seed**: the
  same seed twice, the same kinds and pictures to the byte; two seeds of the same places, their kinds apart; no two kinds of a world twins.
  **Count and cost**: 16 kinds at most, one at least for each grassy cover a world has, their spread said in grass.md; 32 pictures a kind,
  painted in some 16 ms on one thread (timed by the test, as today's times its 288). **The block**: the grass's rows read back as made (part
  08); a shade slot only on wooded covers. **No seam**: a card's tones within a few percent ~ of its blades' at 32 m; the seen shares measured
  on the pictures within 0.02 ~ of the cards' mean colour at each slant. **Culled**: `every_renderer_asks_the_sight`. The plant maker's salts
  (part 01), whose test this slice brings.
- **The nine as a yardstick only**: an Earth-like world (world 3000 ~, and the Earth's own climates given to the maker) has, place by place, a
  believable meadow, alpine turf, wood floor, steppe, savanna, tundra, wet meadow and salt marsh, its kinds within today's nine rows' numbers
  × or ÷ 1.5 ~ and flora/02's heights; `GRASSES` kept in that test alone, never a target.
- **Pictures** by the session in the game's own window: three worlds' grass near and far, no seam at 32 m, at 750 m nor from high up. **Into
  the Ascended Editor**: a world's kinds side by side, near and far; a habit's ranges Saved by itself ~ (its part 03's grass row, written for
  the nine rows, to be aligned).

## Its budget

| On the card, at its densest | The processor's beat | The sun's maps | Made per world | Memory |
|---|---|---|---|---|
| the grass's passes ≤ today's + 0.1 ms ~ (blades 0.27, cards 0.09 ms: grass.md; the tufts' pass, outside the frame's list, timed first) | as now: patches and cells read the ground, not kinds (≤ 3 ms each a beat) | none: grass casts none | ≤ 16 ms a kind, 0.26 s at the cap, on the jobs' threads at the switch; the kinds' numbers ≤ 10 ms ~, ahead | ≤ 22 MB a world, 45 MB once two are held; some 3 KB of `World_` |

Timed as part 08 says, alone (`--who="Plant generator, timing"`): world 3000's meadow and hilly view; a savanna, a steppe of two other seeds ~.

## Not done here

- **Wind** on the blades as today: a new sway must say how each blade moved (O11). **Shadows** of grass: none. Burnt ground, grazed paths: none.
- The grass-like things (13, 25, 29, 30, 31) and plume grass: slice 7 (part 10).

## For the owner

- **Closed by the rework**: O6 (no rows: a world's own kinds, as its places call for); O5 by the owner's own rule (LOOK_RULES l.180).
- **The cap**, 16 kinds a world, 22 MB of the card (45 MB once made ahead and two held): one of the budgets (O13), yours to set otherwise.
- **A reading, not a question**: grazing, which no animal of the game shows, is a world's own share by its seed ~.

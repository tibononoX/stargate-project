# 13. Rocks and stones: how they lie, drawn, culled, tested, their budget

Part of [PLANT_MAKER_PLAN](../PLANT_MAKER_PLAN.md). What they are and how a world's kinds are made: part [06](06-stones.md); its slice, 5, in
part [12](12-the-later-slices.md). The Rust game read at rust-conversion's 1fb5a3c0 (2026-12-22); paths from `rust/`; nothing built or run.
Figures of the k law worked out from [F188] for this part. ~: unsure.

## Where they lie

- **Two lattices** (`world/src/patch/trees.rs` l.15-22): the small things' cells of 1.4 m (some 5,100 a hectare, one thing a cell, shared with
  tufts, ferns and flowers), the big ones' of 5.6 m (some 320), a tile 64 cells (90 m, 358 m). A kind lies on the small one under the big
  floor (below), on the big one over it, by the same number (6 bits of a thing's word: `world/src/strewn.rs` l.58).
- **Our rules**, ours from the first family of things (slice 2, part 01): `mayBe` draws a stone by the chance its count asks; our stones' rule
  (in `world/rules/`, its name not one `tools/today/modules.mjs` l.19 skips) says which of the world's kinds by the place: its way first
  (gravel: a river's; a steep slope or bare rock: fallen or in place; the cover: a shore's, the wind's, frost's; a crater's blocks; else the
  field's), then the nearest in climate (the year's mean and swing, wetness), ties by a hash. `keptAt` leaves none too steep to hold (over 50° ~,
  as today's l.160); `sizeIn` draws its size by its kind's law over the floor, kept in 7 bits on a log scale of its kind's sizes (3 % a step
  from 0.3 to 15 m). The made `main_`'s piece that picks a form (`pass_grown.wgsl` l.393-405) and the two that keep a stone off the wet ground's
  and the salt rim's plants (l.314, l.372: `kind_ != 11`) go by lines of `lean.mjs`, calls of ours (part 01).
- **k at a place**: its kind's (field stones 0.003 to 0.03 ~; a pavement, frost ground or a crater's blocks 0.05 to 0.4 [F188]; scree by its
  power law) times its cover's stoniness, today's `rockyOf` read as it is (`world/rules/made/inputs.wgsl` l.570: a cover's, not a kind's, at
  most 1.8), and the stony pattern and a fresh crater's blocks as today's `mayBe` reads them (`treePlacesGlsl.wgsl` l.49-55).
- **A small stone lies anywhere in its cell**, over its edges too (since 2026-12-24; kept wholly inside, they stood in rows: the owner, "Some faint
  grid-like pattern is still visible"); of two that would lie in one another the smaller is left out. The big ones are kept from the trees and one
  another within two cells (`pass_lies.wgsl` l.14-31): some 15 m across ~ is the most a thing can be, larger is the land's relief (tors over 5 m,
  inselbergs, Okotoks' 41 m [F194]).
- **Frost's rings and stripes** [F196]: a field of cells some 3.6 m apart, stones on their borders (1 m wide, 0.3 to 0.5 m high), none on the
  soil middles (2.4 m); drawn out into stripes down slopes ~.

## How many: the floors and the caps

**No pebbles as things** (the owner, 2026-12-13; LOOK_RULES l.38): under **the floor, 0.3 m ~**, stones are the ground's paint and parallax
alone (today's stones start at 0.1 m); the floor rises where the law asks more than the small cells' cap (the index, O10). Over **the big floor,
0.6 m ~**, they lie on the big lattice (what a walker meets), which rises too where they are too many. Per hectare, by Golombek's law [F188]:

| k | Over 0.3 m | Over 0.6 m | Over 1 m | Small floor | Big floor | Small, big lying |
|---|---|---|---|---|---|---|
| 0.02 | 106 | 2 | 0 | 0.3 m | 0.6 m | 104, 2 |
| 0.05 | 804 | 62 | 4 | 0.3 m | 0.6 m | 742, 62 |
| 0.1 | 2,108 | 268 | 31 | 0.3 m | 0.61 m | 1,858, 250 |
| 0.2 | 4,590 | 759 | 121 | 0.31 m | 0.83 m | 4,000, 250 |
| 0.3 | 6,992 | 1,265 | 225 | 0.38 m | 0.97 m | 4,000, 250 |
| 0.4 | 9,363 | 1,771 | 333 | 0.43 m | 1.08 m | 4,000, 250 |

- **The caps**: **4,000 stones a hectare** of the small cells' 5,100, room left for what grows among them; **250** of the big cells' 320 ~.
- **What the beat walks** (`desk/src/lying.rs` l.151-161): every thing of the tiles held, 4 to 9 small ones (3.2 to 7.3 ha) and the big ones
  within 420 m, listing those near enough to be models (22 px: a 0.3 m stone to some 30 m ~) and in sight. At the caps: some 29,000 stones in
  nine small tiles, 4,500 within 60 m; as many big ones in nine big tiles ~. **If over its budget**: each tile's things kept largest first, walked
  only while they may still be models at the tile's nearest point ~.

## How each sits

- **Laid** on its ground's slope and turned by its own chance (today's `laid_things`, `draw/shaders/made/strewn.wgsl` l.220), then as its way
  lays it: flat (a shore's discs), leaning upstream 15 to 35° (a river's: up its slope, where the land tells no flow ~) [F191], a share on end
  (frost's), the long axis down the slope (scree's), faces to the strongest wind (a pavement's) ~.
- **Buried** by its kind: nothing in a scree or a pavement, a fifth to half in a river ~, 0.05 to 0.4 of it in soil ~, an outcrop rooted; in
  place of today's by form (`sunkOf` l.162: worn ones 4 to 22 % of their size, the rest to 10 %). Its model cut under its deepest, as today's
  0.22 (`SUNK`).
- **Its foot** takes its ground's colour and grain, most at the base, up to some 45 cm on a rock (LOOK_RULES l.31-32; today's `footShare`
  l.245).
- **Heaps** are one model of several pieces (part 06), never things on things (LOOK_RULES l.42-43).
- **The lip**: a low, narrow, ragged berm round each one sunk, a few cm high and a decimetre wide, seen in depth by the near ground's parallax,
  never a mesh moved (LOOK_RULES l.33-35); soil banked higher uphill ~; a fillet of dust on an airless world ~. It is the land's (`bulges.wgsl`
  `moundOne` l.82, from a block of the nearest, `Mounds_`), and the Rust game never fills that block (`Given::empty`, `draw/src/given.rs`
  l.94; BUGS.md): asked of the main Rust session, with the lying stones to fill it from.

## Under the floor

The ground's own paint and parallax: its pebbles, gravel, grit and crust (`world/rules/made/inputs.wgsl` l.629-766), seen in depth within the
parallax's reach (10 m; 0, 6, 10 or 15 by the setting: `world/src/moment/under.rs` l.27, `desk/src/screened.rs` l.224) and painted past it
(LOOK_RULES l.36-37). For stones and ground to meet unseen, the ground's take the colour, shape and roundness of the place's kind from the
world's block: the land's paint, asked of the main Rust session. Till it is made the two may differ in colour where they meet: said in the
slice.

## Life on them, only where it can be

- **Lichens** by the rock [F198]: on acid rock (granite, sandstone, quartzite, slate, schist) yellow-green map lichens and grey crusts; on
  limestone pale grey crusts, black dots, orange ~; **orange tops** on big boulders and tors ~; **shore bands** above high water, black, orange,
  grey, by the stone's height over the sea, a metre high on sheltered shores, tens of metres on exposed ones [F198]. Old surfaces more covered:
  map lichen grows 0.3 to 0.7 mm a year (terrain 3.14).
- **Moss** on its tops, in its hollows, on its shaded side (today's `mossOn` l.251, `rockMoss_` l.321), and in a damp band at its foot on wet
  ground, 10 to 30 cm ~.
- **Black streaks** straight down from edges, most on pale limestone [F198]: streaks, never marbling.
- **Only where life is**: all by the cover's growth (today's `GROWS`) and the world's life (`u_life`, its habitability over 0.1:
  `world/src/moment/things.rs` l.12, l.47); none on a lifeless world (`isBare`). An alien world's lichens in its own pigments ~ (flora/19).
  Varnish faint where nothing lives: whether it needs life is not known [F193].

## What one walks on

The big ones are met by their shapes (`underfoot.rs` l.65-84: each form's outline and top, `shape_of`). **Small stones over 0.5 m ~ are met
too**, asked of the small lattice within the same reach, some tens at most: today's small things are walked through (`underfoot.rs` reads the
big alone), and a stone of 0.6 m to the big floor would be. Tested by walking at one (part 08, "What stops a walker").

## Drawn

- **By our things' programs** (slice 2 brings them: part 01), with their rows in `programs.txt`, `draw/src/list.rs` `FRAME`, `draw/src/suns.rs`
  and the sight's `ASKS`; today's programs draw only what no slice has reached. Laid, sunk, painted and lit as today's are (`rockPaint` l.268,
  `stone_things` l.348, written anew), each kind by its own numbers in place of the world's one colour, grain and beds: painterly, broad patches
  and few straight marks, as today's.
- **A kind's numbers** at the end of `World_` (after `shallows_`), 16 rows filled in `numbers::with` (`world/src/numbers/mod.rs` l.100) as
  `tree_rows` (l.80) is: its ball, sizes, room, burial and lie; colour, grain, beds, skins, life's palette, its tone far off; where it lies
  (covers, way, climate, k, law). Some 160 B a kind ~, 2.6 KB of the 64 KB a block holds; read by the card and the processor's rules alike.
- **Near**: its model while 22 px across or more (`lying.rs` `far` l.278-286); its **middle level** from 22 to some 100 px ~ (land 14's wish:
  most of the 0.3 ms its triangles cost); drawn by lots of a kind and a form.
- **Far**: its kind's picture (`draw/src/specks.rs` l.17-19, l.117: two of 256 × 256 a layer, five sizes, 0.7 MB), to where it is some 3 px ~
  (a 1 m stone some 700 m ~; the small ones to 250 m, as today's: `lying.rs` l.20). Past its pictures, the stones' tone and share seen by place,
  read by `grassed` widened to what lies low, as the bushes' (slice 6) ~.
- **Shadows** (`lying.rs` `cast` l.249): the big ones into the near sun map (30 m on foot, 90 flying: `world/src/moment/suns.rs` l.15) by their
  models, into the far one (170 m) those over 0.9 m wide by their few-faced copies, as today's game drew them; small stones over 0.5 m ~ into
  the near map by their middle level, as the ferns within 50 m are (today none).

## Culled

As every thing: out of the view or behind hills and thick woods (`lying.rs` l.157, `sight.shows`; the far ones by their tiles, `specked.rs`,
`shows_under`). Our programs named in `ASKS` (`desk/src/sight.rs` l.118-128), so `every_renderer_asks_the_sight` (l.138) passes with them.
Stones are opaque: no cut-outs, lit at once. What casts into the sun's maps goes by their reach, not the eye's sight: a hidden stone's shadow may
fall in view (today's `cast`).

## Tests

- **Let go** (rust/docs/recipes/leaving-todays-game.md): `a_world_s_rocks_are_today_s` (`forms/tests/rocks.rs` l.31). **Kept**:
  `the_rocks_grain_is_today_s` (l.93), the grain staying as it is (part 06). **Narrowed** for things 1 to 8, 11, 12:
  `trees_and_stones_stand_where_today_s_do` (`world/tests/places.rs` l.101), `what_stands_by_a_seed_alone_is_today_s` (`worlds.rs` l.194),
  `a_tile_is_given_what_today_s_is` (`patch.rs` l.34). `the_card_answers_as_the_processor` (`card.rs` l.93) for our rules.
- **Plausible**: each form's shape class and roundness measured on its mesh (axes from its corners; roundness by its corners' radii over its
  inscribed ball's, on three outlines ~), within its kind's; a shore's discs flatter where its waves are strong; frost's split kinds where the
  year sits longest between −3 and −8 °C; nothing buried in a scree or a pavement; a river's stones leaning 15 to 35° up their slope; no rock
  its crust cannot make; an Earth-like granite world's kinds believable (a yardstick).
- **Counts**: on a wholly stony tile, lying stones within 10 % of its k's under the caps (21 over 0.3 m on 100 m² at k = 0.1), the caps' where
  the floors rise (0.38 m and 0.97 m at k = 0.3); none under a floor, none out of its cell, on 1,000 seeds.
- **Life**: nothing living on a lifeless world's stones (lichen, moss, streaks none), on 1,000 seeds.
- **Seeds**: the same seed, the same kinds, forms and stones, bit for bit; two seeds apart; two worlds of one bedrock apart; no two kinds of a
  world twins.
- **Limits**: 16 kinds, 4 forms a kind, 40 a world; 3,300 triangles a form ~; a world's making ≤ 150 ms of one thread ~; the kinds read back
  from the block as made; salts 6080 to 6099 drawn by the stones' files alone.
- **Culled and walked**: the sight's test with our rows; one stopped at a boulder, one stepping onto a low stone (`underfoot.rs`).

## Timed, and the budget

Once, alone, in the game's own window (`--who="Plant generator, timing"`: part 08), before and after: a stony desert at k 0.2 or more (the
caps reached), a river's bank, a scree under cliffs, world 3000's places.

| | Budget ~ | Today's |
|---|---|---|
| The card, a frame at its densest | things ≤ + 0.2 ms with the middle level; specks of stony tiles ≤ + 0.2 ms | things 0.17 ms as models, 0.41 with specks (things-drawn.md) |
| The processor's beat (P: `what lies: near listed`) | ≤ + 0.3 ms with nine small tiles full | not told yet |
| The sun's maps, drawn every beat | ≤ today's + 0.1 ms | the rocks' full models in both |
| Made with a world, at the switch | ≤ 150 ms of one thread | 33 ms |
| On the card, a world | pictures 16 × 0.7 MB, models ≤ 2 MB ~: ≤ 13 MB; twice once made ahead and two held (part 01) | ten layers, 7 MB |
| In the world's block | 2.6 KB ~ | none |

## What the slice replaces

Things 1 to 8, 11 and 12 and their rows in `forms/src/things.rs` (`KINDS`, `model_of`, `sized`, `room`): today's ten numbers re-dealt with six
more (part 08's split); `Form`, `FORMS`, `STONES`, `BALLS`, `style_of` and the forms of `pieces_of` (`forms/src/rocks/`), salts 2300 + a form;
`quarry.rs`'s rocks by the bedrock (`rocks_of`, `ROCK_TINT`); the moment's paint by bedrock for rocks (`paint_of`); `underfoot.rs`'s forms (its
slab, `form == 7`); the made pieces of `main_` above; today's programs' arms for rocks (`rocky`, `sunkOf`, `laid_things`), left to the kinds no
slice has reached till the last family of things.

## Not done here

Rocks in the sea and in rivers' beds, wet ones by the water (land 14); ploughing boulders (a mound before, a furrow behind ~); snow on stones,
the snow's; cliffs, inselbergs and tors over 5 m, the land's relief.

## As built (2026-12-22)

- **Caps**: where the ways of one cover come to more than its cells may hold, each lies as much less (`numbers/stones.rs` `many`), in place of the
  floors raised: a floor for each place would be read by every cell.
- **The wind's stones** lie in stony stretches, sand bare between; evenly, they strewed the ripples too.
- **Settled more** than "How each sits" has it (scree 0.06 to 0.2 of its height under its ground, a pavement 0.08 to 0.22), on a face: laid on top
  as written, blocks stood on an edge with daylight under them.
- **Their own programs** (`stones`, `stoneFar`, `stoneShade`, `stonePainter`) beside our things' ones: a rock's paint has nothing of a leaf's.
- **Whole to 130 pixels**, the middle level to 22, pictures from there.
- **Counted**, two to four places a cover: small 100 to 400 a hectare in woods, meadows and steppe, 700 to 1,760 in deserts, up to 2,490 on frozen
  ground; big 8 to 30 on soil, up to 136 under slopes, 250 in the stoniest deserts; the biggest 7.0 m.
- **Under the floor** (begun 2026-12-24, with Game - Rust conversion; docs/rust-plan/20-the-ground, small stones): the ground's paint takes the sizes under
  0.3 m by the same laws. **Done**: a kind that lies too flat to stand 5 cm out begins wider, 0.36 m at the most; the share of the ground under a kind's
  painted ones, told a kind; a river's and a shore's pebbles (sizes and shares ours ~). **Next**: all sizes gathered in the same groups (the owner's yes,
  2026-12-24), the solid ones **done** by Game - Rust conversion's rule (clusters.wgsl); pictures before and after for the owner before it goes in the game.
- **The small ones timed** (2026-12-24, RTX 4060 Ti, 2560x1440, the stoniest places found of worlds 374 and 3000): those of 0.3 to 0.45 m cost 0.16 and
  0.21 ms of a frame of 7.0 and 7.7 as things, and up to 0.6 ms by the soil raised round them; from 0.45 m on instead, 135 frames a second stay 135 and
  123 become 137. They stay things from 0.3 m.
- **Not done**: the lip round each (the main Rust session's); stripes down
  slopes; wet stones by the water. Timed: no more than the old ones ([part 22](22-what-it-costs.md)). A river's, a shore's and a volcano's seen apart only, not where they lie.

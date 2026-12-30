# 08. The build plan: its rules, the start, slices 1 and 2

Part of [PLANT_MAKER_PLAN](../PLANT_MAKER_PLAN.md). A full rework (the owner, 2026-12-22: the index, "What the owner chose"): each slice is one
family, made anew from each world's seed, climate and ground, and **replaces what today's game had for it, whole**. What each family is: parts 02
to 06, 09 to 11 and 13; how a family replaces today's code, and the limits: part [01](01-the-maker-now.md); the methods: [render-tricks/06](../render-tricks/06-plants-and-stones-made.md).
Slices 3 to 8, what each family hands the Ascended Editor and the state: part [12](12-the-later-slices.md). Read at rust-conversion's 8ca437a6
(2026-12-22), paths from `rust/`; nothing built or run. ~: unsure.

## The start

From rust-conversion at 5e65aea6 or later, where the culling guard (`desk/src/sight.rs` `every_renderer_asks_the_sight`) passes again. Built
where the main Rust session's `rust/answers/` and `rust/worlds/` are at hand (its worktree; `STARGATE_ANSWERS` elsewhere): without them today's
tests pass saying "today's answers are not here", and `tools/today/modules.mjs`, which slices 1, 2, 6 and 7 run, has no views to write from.

Ten tests of the Rust game against today's fail there (BUGS.md on that branch, "The Rust game against today's", `--release -- --test-threads=1`):

| Test | What fails |
|---|---|
| world `pieces`, `moment` | the 1 km view's sea at −1,437 m (today's −1,559); the moon view's card |
| world `worlds`: `a_world_s_ground_is_today_s` (l.45), `what_stands_by_a_seed_alone_is_today_s` (l.194) | covers apart at over 1 % of places (worlds 161, 107, 41: l.114); more stands at a seed alone than today's |
| desk `whole`: `whole_worlds_are_drawn_as_today` (l.102), one test | the moon view (113 of 255 apart from today's picture) and the suns view (48 of 255) |
| world `numbers` | `the_numbers_of_a_world_are_today_s`: our `World_` is 992 B, today's kept ones 976 (BUGS.md has them the other way round): it stops at its first seed, comparing no number |
| world `bodies`, `place` (two), `sky_hours` | a body come down on, a place drawn, a gate's place by its seed alone, a sky at any hour |

**A slice adds no new failure**, and its commit says which of the ten it moved and how. A test failing at the start is narrowed for a family
like any other, never copied as the Rust's own (`today::Kept`): a copy would keep its fault unseen (leaving-todays-game.md). The block's test is
the main Rust session's, to leave out what lies past today's 976 B (rust/docs/recipes/a-number.md); no slice waits for it.

**Slice 0, one commit before any family, nothing moved**: (1) a flag, `--suns-timed` ~ (not `--sunmap`, the near map's reach), that draws both
sun maps every beat with the clock held and the eye still, their passes given card times as the frame's have (`draw/src/frame.rs`, `Times`;
`draw/src/suns.rs` has none); (2) the places every slice is timed at, written as whole flags (below), timed once before any family. So every
slice's before-build has both. Some 30 minutes ~, most of it the timing.

## The order, and why

| Slice | Family | Why there |
|---|---|---|
| 1 | Grass | On every world with life, at one's feet; its way whole (no slot, no thing number, no new program). It brings what each family after takes: a world's places read into niches, kinds drawn and kept apart, their numbers at the end of `World_`, pictures made per world on the jobs' threads, our `grassed` (stones, bushes and small plants add their colour far off to it), the salts' test |
| 2 | Cacti | Fills half of phase 4's hole (deserts with the cactus form stand nothing). Lays our things' programs and our rules of where things lie **on kinds that replace none of today's**: every other thing must stand as before, which tests that groundwork alone. And the pool's (a maker's model, flowers and fruit for any kind), which bamboo takes |
| 3 | Bamboo | The hole's other half, on the cacti's pool groundwork; the costliest model, once that groundwork is proven |
| 4 | Mushrooms | The smallest family of things, the first to replace one of today's (17): the way a thing kind is let go, tried on one |
| 5 | Rocks and stones | Ten of today's things, big rocks and outcrops with them; every world's look changes; must meet the ground's parallax and the walker |
| 6 | Bushes | Brings the things' depth-first run for cut-outs, the runner maker and our `wetKind` (heather on bogs), which slice 7 takes |
| 7 | Small plants | The most kinds (24), the grass-like from slice 1's genes, cut-outs in slice 6's run. The last family of things: the four things no plant move into our programs as they are, and today's things' programs go |
| 8 | Vines and lianas | Laid in the trees' meshing, after slice 3 has settled `mesh::tree::made`'s arms; it touches `pool.rs`, `forest.rs` and `trees.rs`, which phase 9 changes: last |

What binds: grass before what paints into `grassed` or takes its genes (5, 6, 7); cacti before every family of things; bushes before small plants;
bamboo before climbers. Within that the owner may reorder (the index, O1): cacti and bamboo first fill the hole sooner.

## What every slice keeps

- **Replaced whole**: its kinds by a maker of its own, as many as its places call for under its cap (below); today's list for it leaves the game
  (`GRASSES` in 1, the rocks' styles and forms in 5, the family's rows of `forms/src/flora/kinds.rs` in 2, 4, 6, 7); its rules and passes ours
  by part 01's four ways, never a made file changed by hand nor today's web code. A list of today's stays only as a test's yardstick. Stands
  that move are said in the commit.
- **Plausible, varied, no twins**: each kind within its form's ranges, set by its places first (sizes by gravity and rain); a world's kinds kept
  apart as `picked` keeps its trees (`world/src/numbers/trees.rs`), past the cap the rarest folded into its likest, as `fewer`. **Life only where
  it can be**: nothing on a world without life (`isBare`) nor on a bare cover, on 1,000 seeds. In the game's look as it is now; relief by paint and
  parallax, never a mesh moved; streaks straight, no marbling (LOOK_RULES).
- **Nothing unseen drawn**: every family by a way the sight culls (trees, things, grass); a program of ours has its row in `ASKS`
  (`desk/src/sight.rs`), and `every_renderer_asks_the_sight` passes at the slice's end. Cut-outs depth first, then lit once a pixel.
- **Values, never a world's number in a shader's text**: a world's kinds at the end of `World_` (`world/rules/world.wgsl`), after `shallows_`
  (992 B now, 4 B of padding left), arrays sized by the cap, filled in `numbers::with` as `tree_rows`; read back from the block as made, a test
  each slice.
- **Made with the world**: the kinds' numbers with its block, ahead (`desk/src/ahead.rs`); their models and pictures with its `Forest` on the
  jobs' threads at the switch, as the trees' pool is today: one world's set held (part 01). Made ahead, which is asked of the main Rust
  session, two worlds' sets would be held while one flies between them; worlds drawn beside hold their blocks alone.
- **Ranges in one table a family** (a `const` in its maker's file), its numbers by name (`numbers!`). The same seed, the same kinds to the bit;
  two seeds apart; the Rust's own kinds of eight worlds kept as a copy (`today::Kept`, `STARGATE_KEEP=1`), so a later change shows and is said.
  Salts of the plant maker's block alone (part 01: 6000 to 6159, 20 a family); kind k's seed by `seed_in`.
- **Today's tests let go** by rust/docs/recipes/leaving-todays-game.md, narrowed to what is still today's (part 01's table), gone with the
  last of it; `the_card_answers_as_the_processor` held for every rule of ours, given the family's numbers. **The land's pictures**: slices 1, 5,
  6 and 7 change `grassed`, which colours the land in every view of `whole_worlds_are_drawn_as_today` (`desk/tests/whole.rs` l.102): they
  measure the views with `compare.mjs` before and after and replace the moved ones by the recipe's step 3, but not the moon and suns views,
  which fail at the start; said in the commit.
- **What stops a walker**: a maker of the pool sets `Made.foot`, read by `Forest::trunk`; rocks and stumps met by their shapes
  (`desk/src/underfoot.rs`), small stones over 0.5 m too from slice 5; plants walked through. A new form tested by walking at it, as
  `he_stops_at_an_ancient_trunk_as_it_is_drawn` (`desk/tests/trees.rs`).
- **Done**: its tests and the docs' check pass (`npm run check` only before a push: CLAUDE.md); its pictures taken by the session in the game's
  own window, few and aimed, in daylight, three worlds near and far; within its budget; its system pages (rust/docs/systems) said; then its tab
  in the Ascended Editor, built by that plan's own session from what the family hands it (part 12's table); the owner's OK before the next.

## Budgets

**A world's kinds and the 64 thing numbers** (6 bits of a thing's word, shared by every family of things; a number the made `main_` names keeps
its meaning, filled with the world's own kind: part 01). A family's numbers are today's for it first, then free ones (43 to 63).

| Family | Kinds a world, at most | Thing numbers | On the card, a world at the cap | In `World_` | Made, one thread |
|---|---|---|---|---|---|
| Grass | 16 (some 4 to 8 on a world of one or two climates) | none | 22 MB (1.4 MB a kind) | ~3 KB | 0.26 s |
| Cacti | a column form (slot 12); 4 low | 4 | ~11 MB the column; 2.8 MB the low | ~0.3 KB ~ | ≤ 0.5 s; ~10 ms |
| Bamboo | a form (slot 18) | none | ~11 MB | ~0.1 KB | ≤ 0.5 s |
| Mushrooms | 4 | 4 | 2.8 MB | ~0.3 KB ~ | ~5 ms |
| Rocks and stones | 16, 2 to 4 forms each, 40 forms | 16 | ≤ 13 MB | ~2.6 KB | ≤ 150 ms |
| Bushes | 8 | 8 | ~7 MB | ~1 KB | ≤ 0.6 s |
| Small plants | 24 | 24 | ~18 MB | ~3 KB | ~30 ms |
| Vines and lianas | a form of each of five kinds | none | ~1 MB | tens of B | ≤ 5 ms a model |
| Today's four (`stump`, `mound`, `drift`, `tipMound`) | as today | 4 | 2.8 MB, as today | | |
| **A world, every cap reached** | | **60 of 64**, 4 free | **~91 MB** (today's grass and things ~43), one world's held; **~180 MB** once made ahead and two held, under the card's 2.5 GB (rust-plan/05) | ~10 KB of the 64 KB | ~2 s, on the jobs' threads at the switch |

Most worlds stay well under their caps: few places call for few kinds. **The frame, each slice at its densest** (P, the card's times; the frame
8.75 ms in a hilly view and 12.81 ms by the gate, against 10: b9d73259):

| Slice | On the card | The processor's beat | The sun's maps, drawn every beat |
|---|---|---|---|
| 1 Grass | its passes ≤ today's + 0.1 ms ~ (blades 0.27, cards 0.09; the tufts' pass timed first) | as now | none: grass casts none |
| 2 Cacti | trees' passes in a stony desert ≤ a wood's of as many stands; things with specks ≤ 0.41 + 0.3 ms ~ | near trees listed, what lies among them ≤ + 0.2 ms ~ | columns ≤ as many trees' ~ |
| 3 Bamboo | trees' passes in a monsoon forest ≤ a broadleaf wood's of as many stands ~ | as a wood's ~ | clumps ≤ a broadleaf wood's ~ |
| 4 Mushrooms | things ≤ + 0.1 ms ~ | ≤ + 0.1 ms ~ | none: small things cast none |
| 5 Rocks and stones | things ≤ + 0.2 ms with the middle level; specks ≤ + 0.2 ms ~ | ≤ + 0.3 ms with nine small tiles full ~ | ≤ today's + 0.1 ms ~ |
| 6 Bushes | things with the depth-first run, at a wood's edge or a heath ≤ + 0.3 ms ~ | ≤ + 0.1 ms ~ | big things' depth ≤ + 0.1 ms ~ |
| 7 Small plants | things ≤ + 0.2 ms ~ | ≤ + 0.1 ms ~ | ferns within 50 m, as today |
| 8 Vines and lianas | trees' passes in a laden jungle ≤ + 0.2 ms ~ | near trees listed ≤ + 0.05 ms ~ | ropes of 3 cm and more, near map ≤ + 0.05 ms ~ |

By the gate's meadow slices 1 and 4 to 7 together may add some 1 ms ~ to a frame already over 10: each takes the place of today's cost where it
can (fewer cards' layers on most worlds, middle levels). The owner may set other budgets (the index, O13).

## How a slice is timed

1. **Alone**: no other copy of the game nor of a program running it (`Get-CimInstance Win32_Process -Filter "Name LIKE 'desk%' OR Name LIKE
   'ascended%' OR Name='Stargate 3D Dev.exe'"`: the dev runner's `desk-0.exe` and `desk-1.exe`, the Ascended Editor's `ascended.exe`); if one
   is timing, wait till it is closed; the card idle (`nvidia-smi --query-gpu=utilization.gpu --format=csv,noheader`). Nothing saved while it
   runs: the runner rebuilds and restarts on a save.
2. From `rust/`: `.\tools\dev.ps1 -Fresh <the place's flags> --clear --full --who="Plant generator, timing"` (`-Fresh`: each start as told,
   never resumed, `tools/dev.ps1` l.64). **Read nothing before the window's title says the eye is on the ground (`1.7 m up`) at full size
   (`2560 x 1440`)**: `--full` is undone as the window opens (F11 does it), and one walked from the start may fall under the land (part 12).
3. **A place is whole flags**, written in slice 0 and kept for every slice after: `--world=<seed>`; `--at=<lat>,<lon>` or
   `--from=<e>,<s>,-9999,<left>,<down>` (m from the gate; turns, degrees; flown at eye height over the ground, never `--walk`); `--now=<ms>` (held: the same day, season and snow)
   and `--hour=<h>`. The four places, written in slice 0: part 12, "Where every slice is timed" (b9d73259's hilly view was never
   written as flags: another in its place). A slice's own places are written in its commit.
4. At each place, still, once the land has come: **F8** tells the last 20 ms and the card's times of the frame it answered for
   (rust/docs/systems/profiler.md): the frame, the family's passes, the beat by its parts (`the woods: what lies among them`, `the woods: near
   trees listed`, `the shade: near things listed`...). Three readings, the middle one kept.
5. **The sun's maps** with `--suns-timed` ~: both drawn every beat, their worst in play (the near map each 3 m on foot or 0.03° of the light;
   the far one every fifth while the near is drawn every beat: `FAR_WAITS`, `world/src/moment/suns.rs`).
6. **Before and after**: the commit before the slice built in a worktree of its own (`git worktree add`), timed with its own
   `tools\dev.ps1 -Fresh` and the same flags, closed; then the slice's. Never both open. Made times (a kind, its pictures, a model) by the tests
   that time them.
7. The copy closed at once after. Some 2 minutes a place ~; three to five places, before and after: 12 to 20 minutes a slice, some 10 more for
   the before-build's first build ~. The figures in the commit and the family's system page.

## Slice 1: grass

- **Replaces**: `GRASSES` (`forms/src/grass.rs`), its fixed seeds 5153 and 5154 and `LAYERS`; the made `grassy` and the five passes reading
  it; `grassed`. Keeps the land's `grassOf_`, `grassyOf` and `turfAt`; the patches, cells, rings and bands; seeds 5151 and 5152 (where tufts
  and blades stand).
- **Made**: a world's own kinds from its places (part 02): niches by cover, path, the cold line and the wood, a kind for each over 1 % ~ of its
  grassy land, 16 at most; genes set by place, then drawn by the kind's seed (salts 6000 to 6019); kept apart, folded past the cap. Their
  numbers with the world's block, four slots a grassy cover; 32 pictures a kind from its genes and its own seed, on the jobs' threads, their
  seen shares measured on them and written into the block.
- **Drawn**: our module in place of `made/grassy` and our five passes, named in our wrappers' `//! uses:` lines, the six made files in
  `TAKEN` (`modules.mjs`). Blades with sections, taper, twist, droop, rolling when dry and head forms, and render-tricks/06 §14.6's (clumps,
  the turn to the eye, rounded normals, the clump's normal far off, edge-on blades left out, the fade by width). The cards' layer a kind × 32,
  their tints and curing from the block. Past the cards and from high up, our `grassed`, in a rule of ours (`modules.mjs`, run where today's
  views are, leaves the made one out).
- **Placed**: our rule in place of `grassOf__tufts`: a tuft's cover gives up to four slots (kind, share, summers, shade), one chosen by its
  summer, the wood and a noise some metres across, so kinds grow in patches. The climate read again wherever the grass's chart is laid
  (every 6 km, `world/src/moment/under.rs`), not once at the gate: this mends BUGS.md's line of 2026-12-22, which the commit ticks.
- **Culled**: as now, patches and cells against the skyline, edge-on blades on the card; no new program; the guard passing.
- **Tested** (part 02): plausible by place; life only where it can be; the owner's cap, no blade nor head over 0.9 m; the same by seed, two
  seeds apart, no twins; count and cost; the block read back; no seam (a card's tones within a few % ~ of its blades' at 32 m); culled; the
  plant maker's salts. Today's nine rows a yardstick only on an Earth-like world, `GRASSES` kept in that test alone.
- **Let go**: `the_grass_s_pictures_are_today_s`, and grass.md's line holding the 288 pictures. **Kept**: `a_patch_of_grass_has_its_ground`,
  `a_squares_covers_are_packed_as_today_s`, `a_world_s_ground_is_today_s` (failing at the start: never copied).
- **Timed**: world 3000's meadow and hilly view; a savanna and a steppe of two other seeds ~, written as flags.
- **Done when**: three worlds' grass seen near and far, each world's kinds its places', with no seam at 32 m, at 750 m nor from high up; within
  budget; grass.md said.
- **Risks**: the first module of ours in place of a made one; blades turned to the eye may shimmer under the smoothing (measured with
  `--edges`); the cards' smaller sizes lose blades at the 0.45 cut: both cures measured, one kept, its pictures shown with the slice (O7).

## Slice 2: cacti

- **Replaces**: `BY_HAND`'s cactus row where a column grows. No thing of today's: there is no low cactus.
- **Made**: a ribbed tube maker (`forms/src/flora/`); the column, one of five forms a world (saguaro, cardon, organ pipe, tree, woolly), by
  `Sort::Ribbed` and `Build::Ribbed`, kind 12's row at the end of `ASKS`, grown only where `forms & CACTUS`; seven ages within `LIMITS` and its
  form's aim (part 04), its `foot`. The low cacti: a maker of their own, 0 to 4 kinds of barrel, globes, cholla and pads as the deserts'
  places call for. Salts 6020 to 6039.
- **Our things' programs and rules, from here on** (part 01): programs of ours beside today's (rows in `programs.txt`, `draw/src/list.rs`
  `FRAME`, `draw/src/suns.rs` and the sight's `ASKS`), their per-kind looks 128 long (`u_plantLooks`, 86 today); our `mayBe`, `ofCover`,
  `keptAt` (111 lines, cut under 100), `sizeIn` and `roomOf` in rules of ours, today's lines for every other kind copied as they are; the
  processor's lists by kind (`lying.rs` `far` and `cast`, `sprigs.rs` `FEWER`, `things.rs` `sized`, `room`, `balls`) read from each world's
  kinds, so a world whose number 10 is no fern casts nothing as one.
- **Drawn**: the column through the pool at seven ages, its pictures, dots and groups; the pool tells flowers and fruit for any kind
  (`u_blooms`, `u_budsOf`, `u_kindYears`); spines a fringe on the crests, coloured by the world's genes (mat 35's dots are one pale tone:
  `flora.wgsl` l.915-926). The low kinds by our programs: models while over ~22 px, then specks to 250 m.
- **Placed**: `roles_of` as it is; kind 12 out of `fewer`'s count, its ancient and dead shares 0; the desert's stands move with the column's
  reach (said). The low kinds by our rules: only with the cactus form, never with hummock grass, in washes, sand seas, beaches, ice or salt.
- **Culled**: the column with the trees; the low kinds by our programs' rows in `ASKS`; the guard passing.
- **Tested** (part 04): the column's model at each age the ribbed maker's, within `LIMITS` and its aim, on 200 seeds; ribs never jump; arms only
  past 2.4 m; barrels 2 to 6 times as tall as wide, leaning to the sun; each low kind within its sizes and triangles, four at most, thing numbers
  under 64; the same seed, the same cacti, two seeds apart; a walker stopped at a saguaro and at an organ pipe; **every other thing standing as
  before** (our rules against today's, card and processor alike: `the_card_answers_as_the_processor`, given the low cacti's numbers).
- **Let go**: `the_plants_of_a_world_are_today_s` held to a copy of the Rust's own, apart in kind 12 alone; the desert's stands and the low
  cacti's cells in `trees_and_stones_stand_where_today_s_do`, `what_stands_by_a_seed_alone_is_today_s` (failing at the start: narrowed, never
  copied) and `a_tile_is_given_what_today_s_is`.
- **Timed**: a stony desert of a world with the form; thorn scrub ~; world 3000's places (unchanged, read).
- **Done when**: three worlds' deserts stand columns and low cacti as the flora asks, none without the form; every other tree and thing as before;
  within budget; plants-made.md, a-worlds-species.md and things-drawn.md said.
- **Risks**: our programs (some 1,900 lines of today's to take the place of) and rules, two sets of the things' programs till slice 7;
  `modules.mjs` must run where today's views are; half the worlds would grow a column for nothing if the gate (`forms & CACTUS`) were missed.

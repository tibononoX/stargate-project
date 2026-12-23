# 04. Cacti, the column among them

Part of [PLANT_MAKER_PLAN](../PLANT_MAKER_PLAN.md). The column, the barrel, the prickly pear and the agave as the flora wants them are in
[flora/09](../flora/09-desert-plants.md); the candelabra spurge, which looks the same on another continent, in [flora/08](../flora/08-savanna-and-deserts.md);
how many a hectare in [biomes-plan/08](../biomes-plan/08-what-grows-in-each.md) (stony desert: some 10 a hectare, 44 to 156 in a stand). This part adds how
a cactus is built, its kinds, and how the game makes them. Sources: [flora/21](../flora/21-sources.md). Code read at rust-conversion's 1fb5a3c0
(2026-12-22), its lines as there; nothing built or run. ~: unsure.

## What there is

Kind 12 in the Rust game: the desert's tree (`pass_grown.wgsl` l.513), as dense as a world's cactus form allows (l.172; half the worlds have it,
`own_forms.rs` `CACTUS`), never dead, a reach of 0.9 m and a thickness of 0.3 m by hand (`BY_HAND`), **and nothing drawn** (part 01). Its role is
asked on every world with desert, cactus or not. No low cactus is a thing. The hand-made ones stay behind: these are new, made from the world's
seed, climate and ground, the web game's no measure of them (the rework, part 01).

**The owner's rules**: cacti on some worlds, hummock grass on others, never both; never in frost that lasts; life only where it can be.

## What a cactus is

- **Ribs come from the angle between areoles** [F169]. At the golden angle (137.5°) they stand in spirals and no rib forms: tubercles, pads. Near a
  fraction p/q of a turn they line up in q ribs: 5/13 (138.46°) gives 13. A small barrel's ribs rise with its size, 3, 5, 8, 13 [F169]; a barrel
  goes 8 to 13 by new ribs slipped in [F170].
- **Columns take any number**, rising one rib at a time as the stem widens [F170]: saguaro 12 to 24 [F171], or 12 to 30 by the USDA's guide (quoted,
  [F199]): both given, unsettled; organ pipe 12 to 19 [F173]; big barrels 15 to 28 (*F. wislizeni*), 18 to 27 (*F. cylindraceus*), to 60
  (*E. platyacanthus*) [F174]. **The count follows the girth**, not a Fibonacci number.
- **Ribs are an accordion**: a column takes up a tenth of its weight in water within four days of rain [F169], and shrinks in the dry season ~: its
  valleys deepen.
- **Areoles and spines**: a saguaro's areoles some 2.5 cm apart along its crests, 15 to 30 spines each, to 5 to 7 cm ~ [F171] [F199]. Seen from metres off,
  the crests are a pale fringe ("stars of spines" at 10 m, flora/09); a dense coat (chollas, *Mammillaria*, woolly columns) a halo against a low sun.
- **The saguaro** [F38] [F171]: 3 to 16 m, 23.8 the tallest (armless); 0.3 to 0.75 m thick. 0.3 m at 13 years, 1.5 m at 27, 3 m at 41, 6 m at 83,
  9.1 m at 131; half as fast where drier. **Arms from 2.4 to 6 m high** (50 to 100 years), by its size more than its age; 0 to 8 on most, 78 the
  record. White flowers 8.6 to 12.4 cm at the tips alone, April to June; red fruit 6 to 9 cm. Killed by −6 to −8 °C held 15 to 20 hours [F172].
- **Other columns** [F173]: the cardon, 10 m (19.2 at most), branching low from a short trunk to 1 m; the organ pipe, stems of 5 (7 to 8) m × 15 cm
  from **a single short trunk**, rarely branching, a clump to 3.5 m wide; woolly highland columns (*Oreocereus* 3 m, hair to 5 cm; *E. atacamensis*
  1.5 to 10 m × 25 to 70 cm, 1,700 to 3,900 m; *Cephalocereus* 5 to 15 m, unbranched, white); the creeping devil lying down, its tip raised.
- **Barrels** [F174]: old ones **2 to 6 times as tall as wide** (*F. cylindraceus* 3 m × 0.5); a ring of flowers at the crown. They **lean due south**:
  77 % of tips within 15° of it [F175].
- **Globes and chollas** [F176]: *Mammillaria* heads 1 to 20 cm, mounds to 100 heads, tubercles on the golden angle, flowers from between them.
  Teddy-bear cholla 0.3 to 1.5 m, joints that break off and root, a silver halo; jumping cholla to 4 m, fruit in hanging chains. Their spines, 2 to 3 cm,
  all but hide the young stems (sparse on the old): a joint is seen as thick as its coat, not as its 3 cm or so of stem; a cane's trunk to 25 cm. A dead cholla is a
  lattice tube, 8 helices one way and 13 the other [F169].
- **Prickly pears**: pads face east and west, or north and south above 27° N only where they grow in winter [F177]; *O. fragilis* takes −29 °C (the
  mean of 20 hardened populations) and grows north to 56°17′ N [F178].
- **Look-alikes**: the candelabra spurge (12 m, 20 at most) [F179]; *Myrtillocactus* and *Cereus* are cacti grown as a crown on a trunk [F179].

## The kinds

**One column a world** (one species a kind; slot 12, every tree slot being used), its form drawn by the seed; and **low cacti**, a world's own
kinds of things, as many as its deserts' places call for, **four at most** (part 08), each of one of the forms below, kept apart as the trees
are (part 01). A Sonoran-like world has a column, barrels, chollas and pads together: flora/09's "one kind a world" holds for the column alone.
**Their cost**: the column as any tree species, some 11 MB of pictures, at most 0.5 s of one thread with the pool; a low kind 0.7 MB of specks, its
model, the four made in some 10 ms ~; each kind's numbers tens of bytes in the world's block; twice once made ahead and two held (part 01).

| Kind | Form | Size | Built | Way |
|---|---|---|---|---|
| `column` | saguaro | 3 to 16 m × 0.3 to 0.75 | a post to its middle age, arms then, out a hand's breadth and up | T, slot 12 |
| | cardon | 8 to 15 m | many stems from a short trunk near the ground | T |
| | organ pipe | 4 to 7 m, stems 12 to 18 cm | stems from a single short trunk, a clump to 3.5 m wide | T |
| | tree cactus | 4 to 10 m | a trunk, then a crown of 5 to 10 ribbed stems | T |
| | woolly | 2 to 8 m | one stem or a few, hair densest at the tips | T |
| `barrel` | barrel | 0.3 to 3 m, 1 to 6 times as tall as wide | the ribbed tube, short, leaning to the sun | P |
| `globes` | *Mammillaria*, hedgehog | heads 5 to 20 cm, mounds of 3 to 100 | tubercles on the golden angle; or 4 to 26 ribs | P |
| `cholla` | teddy-bear, jumping, cane, staghorn, pencil | 0.5 to 4 m | joint on joint, each way of growing its own; old wood; dropped joints round its foot ("The chollas made again") | P |
| `pads` | prickly pear | 0.5 to 3.5 m | pads of 15 to 30 cm, each from the last one's rim, facing the world's way | P |

## The chollas made again (2026-12-23)

The owner, relayed: "Yes make each plant realistic for that case, if cholla aren't, then improve them". The first ones were one shape for all, joints in
whorls on a post. Now a kind is one of five ways of growing, each after a real plant (`HABITS`, `forms/src/flora/cacti/chollas.rs`), and four plants.

| Way | After | High | Its look |
|---|---|---|---|
| teddy-bear | *C. bigelovii* [F232] | 0.5 to 1.8 m | one dark trunk, its low branches fallen; a dense crown of near-level joints hidden whole under pale spines; many dropped joints |
| jumping | *C. fulgida* [F233] | 1.6 to 4 m | a small tree: a trunk forking low, a wide crown, its last joints hanging, chains of green fruit under them |
| cane | *C. imbricata* [F234] | 0.8 to 3 m | ropy canes in whorls, upright, a candelabrum as wide as high; yellow fruit on their ends all winter |
| staghorn | *C. acanthocarpa* [F235] | 1 to 3.2 m | a few trunks from the ground, long thin joints forking like antlers, open |
| pencil | *C. leptocaulis* [F236] | 0.5 to 1.7 m | a tangle of stems a finger thin or less, lone long spines; red fruit all along it |

- **How it grows**: its trunks first, then each joint from another's end at its habit's angle into what room its crown has left, wide apart first, closer
  and closer until it has its joints (`plant`). A trunk ends within its crown's foot: some old canes leaned out of it and grew nothing. What carries many is old wood: thick, dark, its spines gone (`dress`).
- **Four plants a kind**, as a bush's: a young one, a grown one, one with small plants rooted from its fallen joints, an old one, taller and barer.
- **Drawn**: old wood in tubes, a young joint a stem in two crossed cards of its coat of spines; a card a joint at the middle level. Painted by
  `draw/shaders/chollas.wgsl` (materials 69 to 71): tubercles, stars of spines, cracked bark, a chain's fruit. 4,000 triangles whole and 1,000 at the middle
  level at most, a bush's; 3,968 and 939 at the most over five hundred kinds
- **Where**: a world's cholla is one of those that live through its deserts' coldest hours: the cane to -24 °C, the pencil -16, the staghorn -13, the
  teddy-bear -9, the jumping -8. So colder deserts have chollas they had not, and their other low cacti share the ground with them.

## Genes, and what draws them

| Gene | Range | Drawn by |
|---|---|---|
| Column's form; the low kinds, how many, their forms | of those above; 0 to 4 low kinds | the world (cactus form on), its deserts' places |
| Ribs | from the girth: one a 3 to 10 cm of it ~, rising one at a time | the form; the stem's width |
| Rib depth | ~0.06 of the radius when full to ~0.15 when dry | the place's rain through the year |
| Spine cover | 0 (green, stars on the crests) to 0.7 (a white or golden fuzz) | the form; cold and height for wool |
| Spines' colour | yellow, red, white, grey, black | the world |
| Arms | 0 to 8 (to 20 on a few ~), from 2.4 to 6 m up | the form; the plant's height |
| Skin | green, blue-green, grey-blue wax; purple in cold or drought ~ | the world |
| Flowers, fruit | where (tips, upper ribs, crown ring, between tubercles, pads' rims); the world's colours | the form; the world's flowers (`blooms_of`) |
| Lean, facing | barrels to the sun's side; pads by latitude and rainy season | the world's place on its planet |
| Height by age | the saguaro's table, × g^(-1/3) | the stand's age |
| Dead | rib cage, lattice tube, grey pads, black shell | the form |

## Where, and only where life is

- On worlds with the cactus form, never with hummock grass (the same bit decides). Stony desert slopes that drain, thorn scrub's rock; never in
  washes (flora/09).
- Never where the coldest hours fall under the form's limit: a saguaro's −6 °C held for hours, a prickly pear's −29. Woolly columns go highest.
- Never on a world without life, never on sand seas, beaches, ice or salt flats.

## How it is made

- **The column**: a ribbed tube maker, new in `forms/src/flora/`: a star of 2 × ribs corners (crests at R, valleys at R(1 − depth)), swept up its
  axis; each flank's normal its own (three-quarters flank, a quarter outward); **uv.x counts ribs**, so mat 35 paints its spine dots
  and darkens away from the crests; its top a dome; ribs added one at a time where the girth grows, **fewer on arms and stems** (they are
  thinner); **rings by length and bend**, one every ~1 m ~, closer at the dome, the elbows and where a rib is slipped in; arms an elbow, then
  up. Spines a coverage fringe along the crests, never single spines: a fin on each crest every second span (every span for the woolly's hair).
  The middle level a smooth tube of 6 to 10 sides over half the spans, whose light is bent by the ribs, relief by shading.
- **Its aims**, grown, each form's (a ribbed span costs 4 × its ribs; a fin 2; a smooth span 2 × its sides), held to `LIMITS` (grown 12,000
  full and 4,000 middle); the other ages within these × `LIMITS`' own ratio (young 0.3, half-grown 0.6, old and ancient 1.25, dead 0.42,
  ancient dead 0.58):

| Form | Laid, grown | Full | Middle |
|---|---|---|---|
| saguaro | a trunk of 20 ribs × 11 spans; 8 arms of 12 ribs × 7 | ~4,600 | ~500 |
| cardon | a trunk of 16 × 2; 10 stems of 12 × 8 | ~5,000 | ~500 |
| organ pipe | a short trunk of 14 × 1; 10 stems of 12 × 7 | ~4,400 | ~500 |
| tree cactus | a trunk of 10 × 4; a crown of 8 stems of 10 × 6 | ~2,600 | ~350 |
| woolly | 3 stems of 20 × 9, hair a fin every span | ~3,200 | ~300 |

- **In the pool**: the maker's corners wrapped in `mesh::tree::Made`, `.packed()`; seven ages (a post, a post, arms, old; dead a rib cage), one
  model a kind and age as every tree's, turned and sized by its stand (part 03). **Its `foot`**, what stops a walker (part 08): the stem's radius
  at the ground, a saguaro's trunk, the cardon's and organ pipe's short trunk where its stems part (one post). **The pool tells flowers and
  fruit for any kind**, not only the blossoming tree's (`pool.rs`, `u_blooms`, `u_budsOf`, `u_kindYears`): white flowers then red fruit on buds
  at its tips.
- **How kind 12 reaches its maker**, as kind 18 reaches the bamboo's (part 03, "How it is made"): a sort of its own (`Sort::Ribbed`), kind 12's
  row at the end of `ASKS`; `whole_of` returns a `Whole` whose `build` is `Build::Ribbed { ribbed }`, the column's genes (form, ribs, arms,
  skin...) drawn from the species' seed and a salt of the plant maker's block (6020 to 6039); `mesh::tree::made` sends `Ribbed` to the ribbed
  tube maker, nothing grown; the pool grows it as any kind (its flowers and fruit apart, above).
- **The other kinds unmoved**. `roles_of` stays as it is: kind 12 asked of every desert (`trees.rs` l.95), every kind's share as now. In
  `trees_by` (told the world's forms), kind 12's species is grown **only where the world has the cactus form** (`forms & CACTUS`, or half the
  worlds would grow it, 7 ages × ~76 ms, for nothing); elsewhere its share, reach and foot are pushed as `BY_HAND` pushes them now (l.210-215).
  Kinds 12 and 18 are left out of `fewer`'s count (l.244: it counts every species `ASKS` grew), so no other kind is folded for them; their
  ancient and dead shares stay 0, as `BY_HAND` leaves them (`trees_by` sets them for every `ASKS` row). Where a column stands, its reach is its
  genes' (half its width), which moves the desert's stands (said in the commit). Its dead age, the rib cage, stands only if `NEVER_DEAD`
  (`kinds.rs` l.49) and the made rule's never-dead test (`pass_grown.wgsl` l.621, by a line of `lean.mjs`) let kind 12 die; not in slice 2.
- **Low cacti**, the first family of things (part 01): a maker of their own in `forms/src/flora/`, their ranges in one table, salts 6020 to
  6039, each kind's seed by `seed_in`; made with the world's numbers, their models and specks on the jobs' threads at the switch. Their numbers
  (sizes, ball, scale, room, season) at the end of `World_`, filled in `numbers::with`; thing numbers among the free (43 to 63). Drawn by
  **our things' programs**, which start here beside today's (their rows in `programs.txt`, `list.rs` `FRAME`, `suns.rs`, the sight's `ASKS`);
  placed by **our `mayBe`, `ofCover`, `keptAt`, `sizeIn` and `roomOf`**, written whole in a rule of ours from this slice, today's lines for the
  other kinds copied as they are: only on worlds with the cactus form, none on a bare world. Barrel: the ribbed tube, short (~200 to 730: 13
  to 28 ribs × 3 to 5 spans, and fins). Globes: tubercles placed by Vogel's angle, pushed up to the next free place where they would touch
  (Fowler). Pads: chains from the last one's rim. Cholla: joints in whorls.

## Drawn, culled, tested

- **Column**: by corners near and middle, its pictures far, then dots and groups; standing apart, it colours no wood. **Low cacti**: by our
  things' programs, models while over some 22 px as today's things (`lying.rs` `far` l.278), then specks to 250 m (`FAR`); past those, the
  ground's paint.
- **Culled**: the column with the trees, no new program; the low cacti by our things' programs, each with its row in the sight's `ASKS`
  (`desk/src/sight.rs` l.118): `every_renderer_asks_the_sight` passing with them.
- **Tests**:
  - the pool's model of kind 12 at each of its seven ages is the ribbed tube maker's (the `Made` of `whole_of` for `Sort::Ribbed`, not a
    grown tree), within `LIMITS` and its form's aim at that age, on 200 seeds;
  - a column's ribs rise by one at a time with its girth, never jump; arms only past 2.4 m; arms and stems fewer ribs than their trunk;
  - old barrels 2 to 6 times as tall as wide, leaning to the sun's side; each low kind within its form's sizes and triangles;
  - no cactus on a world without the form, none with hummock grass, none on a bare world, none under the form's cold, none in washes, on sand
    seas, beaches, ice or salt;
  - **the other trees kept**: `the_plants_of_a_world_are_today_s` (`world/tests/numbers.rs` l.78) held to a copy of the Rust's own by the
    recipe (`today::Kept`, `STARGATE_KEEP=1`), apart from the copy before in kind 12 alone (18 in slice 3), every other kind's role, share,
    species and whole as before; card and processor stand kind 12 at the same places (left for kind 12 by the recipe, with a test of its own);
  - one walking stopped at a saguaro and at an organ pipe (as `he_stops_at_an_ancient_trunk_as_it_is_drawn`, `desk/tests/trees.rs`);
  - the same seed, the same cacti; two seeds apart; a world's low kinds four at most, its thing numbers under 64;
  - today's tests of the things let go where the low cacti now stand (part 01's table), held for the rest; `the_card_answers_as_the_processor`
    (`world/tests/card.rs` l.93) for our rules, given the low cacti's numbers.

## Not done here

- Cacti do not sway. Their flowers' and fruit's year follows the place's, as every plant's.
- The creeping devil, crested saguaros (one in 10,000), woodpeckers' holes ~; the agave stays as flora/09 has it.
- **Later, if the owner asks** (O4): a dead column's rib cage, with `NEVER_DEAD` and the made never-dead test changed together.

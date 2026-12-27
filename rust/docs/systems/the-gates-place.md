# The gate's place

## Job

Where a gate can stand on its planet, where its seed draws it, and what it is there: its ground's slope, its biome, whether people could live there.
**Not its job**: changing the land for it: nothing is. The gate's address and machine ([what a seed is](a-seeds-world.md)).

## Owns

- `world/src/map/place.rs`
- `world/src/map/own.rs`
- `world/src/map/rolling.rs`
- `world/src/map/covers.rs`
- `world/rules/gateLand.wgsl`
- `world/rules/mapCover.wgsl`
- `world/src/worlds/trodden.rs`: its ground judged as it is drawn, and the way it is turned
- `world/src/worlds/scenes.rs`: before which of its world's sights it is put, or deep in its cover
- `world/src/worlds/view.rs`: what one sees as one comes out of it, scored
- `world/tests/place.rs`
- `world/examples/gates/`: the views of so many gates told, `as_they_were.tsv` those of seeds 1 to 200 before any was turned
- `world/examples/flat_spot.rs`: finds where in the relief's pattern every gate stands; run again when a rule of the relief changes

**Door**: `place`: `Places` (`new`, `draw`, `place_at`, `spot`), `Placed`, `dangers_of`, `placed_environment`, the trait `Finest`; `covers`: `MapCovers` (`cover_at`, `biome_at`), `There`, `QuickBiome`; `own`: `Carved` (`of`, `at`), `Own` (`new`, `standing`, `drawn`, `bare`, `fine`, `lattice`); `rolling`: `mid_of`, `mid_shift`, `grows`.

Door sum: `dca1c7c6`

## In and out

In: a map, its environment, its gravity, what its sky does to people. `draw` is handed two answers it does not give itself: whether a way is off a live volcano's lava, ash and springs (`cold`: `lava::off_fires`), and its finest level's ground (`Finest`: [the tiles](tiles-of-the-map.md)' `Underfoot`; none: the map alone judges). Out: `Placed`.

## How it is built

- Each cell's middle is judged as the land is drawn there: dry, over its lakes, its own ground under 1°, its region under 10°. The relief round a gate is the same round every gate, only more or less of it (`CARVED_AT`): its slopes are worked out once for each step of how mountainous and how cut (`Rings`).
- **The land is asked, never written again**: `Own` sets the relief's lattices where every gate stands and asks the land's own rules there, eight places at a time (`rules/gateLand.wgsl`: its relief formed by its climate and footed, how cut it is, its finest bumps, what its shores and rolling land add). A map's cover is asked the same way (`rules/mapCover.wgsl`: `coverWeights`, its borders unbroken, the cover that has most).
- **It is told what the land's rules are told** (`Carved`): its planet's size, how high its ranges stand, how deep its spurs' valleys, how gullied its slopes. On land held to
  today's none of these, and today's spot (`OWN_AT`).
- One of those cells is drawn, four times likelier where people could live, twice by water; then a place in it; then, with its tiles, places round one till one is flat enough: the ground of its own 20 m, and half the slope its squares tell for the 800 m round it, which the spurs, gullies and crests run down (`tiles/finest.rs`; since rust-plan/18, A5: by its own 20 m alone, world 2's stood on 5.6°).
- **What passes is then judged as it is drawn** (`worlds/trodden.rs`, since A6): its world made as if its gate stood there, facing as it would, and its ground read 16 ways round at 5, 10 and 20 m. A guess from its squares let three gates of twelve stand on 2 to 4°. Not on land held to today's.
- **Where it is put** (`Trodden::chosen`, `worlds/scenes.rs`; docs/rust-plan/29, GP3; the owner, 2026-12-27), by a stream of its own (2931): 7 gates in 10 before one of their world's sights, 2 in 10 in its woods, jungles and moors (`Places::draw_in`), 1 in 10 anywhere, as above. A sight is drawn
  among those `tiles::sights` tells, by its kind (`seen_from`: how much rather, and from how near to how far it is best seen) and its rank; 12 places are tried round it, their views told by the map's 1.6 km squares; the best 3 are looked at again on the finest, where level ground is found within 1.5 km
  (`Places::level_near`). The best stands if its view is worth `ENOUGH`; else the next sight, 3 at the most, then anywhere. A place people can live in is worth more, one in the dark of a sun that never moves less. A world of the show keeps the cover it is known by: only places in that cover are tried.
- **It is then turned to the best of what lies round it** (`Trodden::turned`; docs/rust-plan/29, GP2; the owner, 2026-12-27: "most of them to offer a really pretty sight once you arrive"). One comes out the way it faces (`+z` of its chart). `view::Panorama` reads the land along
  rays to 60 km (its height, its water, its covers) and says what shows over what stands before it; `Panorama::view` tells eight parts of a view, 0 to 1, `score` weighs them (`PARTS`: a first guess, to be set on pictures in GP7). The small land round a gate turns with it, so 72 ways are looked
  at by the land as it lies for one, and the best four, and as it was drawn, by the land as it lies for each; the best whose own ground is still level is taken. Its near land by its finest squares, past 4.5 km straight off the level above (`tiles::finest::Afar`: its small relief left out), far fewer to make and far sooner read; all it asks for is made, then read, by the crew at once (`view::Land`). Its score is rounded to a
  thousandth, the first of equals: every machine turns it alike. `Stand::Unturned`: as its seed drew it, to compare.
- **`place::RULE`** counts the rules that placed the gates: one more each time a gate may stand or face otherwise, so that what is kept of a visit (`desk/src/resume.rs`) from before is told apart.
- No such cell: the gentlest dry one; none dry: the highest.
- Its biome is its sea, its sea's ice, or the cover that has most of the place by the land's own covers, without the field that breaks their borders nor what water or fire lays.

## What is modular

What makes a place likelier: `Places::new`. A biome: `QuickBiome`, its line in `Year`, its game's biome in `game_biome`.

## What must hold

- A place is drawn as it was, from the map alone and with tiles made up, 192 times (the Rust's own answers, kept, since its maps left today's): `a_place_is_drawn_as_it_was`.
- A gate's place from its seed alone, tiles, fires and all, on 48 seeds: the Rust's own answers, kept (`tests/given/map/ours.jsonl`; again: `STARGATE_KEEP=1`): `a_gate_s_place_is_drawn_by_its_seed_alone`.
- A gate's own ground, as it is drawn and not only as it is judged, slopes by no more than 1° within 20 m, the parked jumper's place in it, on twelve worlds:
  `a_gate_stands_on_level_ground_as_it_is_drawn` (ticket 115: from 2026-12-21 to 23 the rule was told no size and no ranges, every world was a small moon to it
  without a hill, and world 3000's gate stood on 11°).
- A place is the biome it is today, 6,000 of them, on worlds with all, without plants, without water: `a_place_is_the_biome_it_is_today`.

## Why so

- **One rule, since 2026-12-20** (the owner, 2026-12-17: "if this can be avoided and unified, do it"). Until then `own.rs` wrote the relief a second time in 64 bits, `covers.rs` the covers' chain, a file of `numbers` their shares, and `rolling.rs` the shores, the feet and the cut, each to give today's very answer. By the rule itself, in 32 bits, a cell that stands on a hair of a limit may be judged otherwise: 3 cells of 442,368 on the eight kept worlds, 126 covers of 228,096. A cell tipped moves the sum the draw is taken in: 9 gates of 40 stand elsewhere than today's (seed 161's among the eight). Both are as good: it is what the card itself draws there.
- **A gate may be said to stand somewhere** (`worlds::Stand::At`): what is compared with today's game at its gate (pictures, the land's numbers) states where today's stood, so that the comparison is of the same place.
- `mid_of` stays in 64 bits beside the card's `same3`: `mid_shift` looks for where the rolling land slopes least under the gate by differences over 200 m, which 32 bits cannot tell at its noise's size. What it finds is a number of the world's (`midAt_`), which the rule then reads.

## Cost

2026-12-20: 21 to 38 ms a world at 96 cells, with the pool, for where it could stand; some 41 with the one or two tiles its draw asks.

## State

Works. The land near passes no mountains to its covers (`coverWeights`' `belts`: 0 in `ground.wgsl` and on the card), the map's covers and the gate's biome do, as today's: one to choose when today's game need no longer be matched (phase 9's list).

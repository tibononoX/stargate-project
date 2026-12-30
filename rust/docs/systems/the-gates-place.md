# The gate's place

## Job

Where a gate can stand on its planet, where its seed draws it, and what it is there: its ground's slope, its biome, whether people could live there.
**Not its job**: changing the land for it: nothing is. The gate's address and machine ([what a seed is](a-seeds-world.md)).

## Owns

- `world/src/map/place.rs`
- `world/src/map/own.rs`
- `world/src/map/rolling.rs`
- `world/src/map/covers.rs`
- `world/src/glade.rs`, `world/rules/glade.wgsl`: the glade before a gate in a wood
- `world/rules/gateLand.wgsl`
- `world/rules/mapCover.wgsl`
- `world/tests/place.rs`
- `world/examples/gates/*`: the views of so many gates told; its table, those of seeds 1 to 200 before any was turned
- `world/examples/flat_spot.rs`: finds where in the relief's pattern gates may stand; run again when a rule of the relief changes

**Door**: `place`: `RULE` (counts the rules that placed the gates), `Places` (`new`, `draw`, `draw_in`: among some covers alone, `place_at`, `spot`), `Placed`, `dangers_of`, `placed_environment`, the trait `Finest`; `covers`: `MapCovers` (`cover_at`, `biome_at`), `There`, `QuickBiome`; `own`: `Carved` (`of`, `at`), `Own` (`new`, `standing`, `drawn`, `bare`, `fine`, `lattice`); `rolling`: `mid_of`, `mid_shift`, `grows`.

Door sum: `514821a1`

## In and out

In: a map, its environment, its gravity, what its sky does to people. `draw` is handed two answers it does not give itself: whether a way is off a live volcano's lava, ash and springs (`cold`: `lava::off_fires`), and its finest level's ground (`Finest`: [the tiles](tiles-of-the-map.md)' `Underfoot`; none: the map alone judges). Out: `Placed`.

## How it is built

- Each cell's middle is judged as the land is drawn there: dry, over its lakes, its own ground under 1°, its region under 10°. The relief round a gate is one of twelve, by its world's seed, only more or less of it (`CARVED_AT`: each level under the gate, and open for 60 degrees each side of its way out, for it turns with the gate; rust-plan/29, GP5): its slopes are worked out once for each step of how mountainous and how cut (`Rings`).
- **The land is asked, never written again**: `Own` sets the relief's lattices where every gate stands and asks the land's own rules there, eight places at a time (`rules/gateLand.wgsl`: its relief formed by its climate and footed, how cut it is, its finest bumps, what its shores and rolling land add). A map's cover is asked the same way (`rules/mapCover.wgsl`: `coverWeights`, its borders unbroken, the cover that has most).
- **It is told what the land's rules are told** (`Carved`): its planet's size, how high its ranges stand, how deep its spurs' valleys, how gullied its slopes. On land held to
  today's none of these, and today's spot (`OWN_AT`).
- One of those cells is drawn, four times likelier where people could live, twice by water; then a place in it; then, with its tiles, places round one till one is flat enough: the ground of its own 20 m, and half the slope its squares tell for the 800 m round it, which the spurs, gullies and crests run down (`tiles/finest.rs`; since rust-plan/18, A5: by its own 20 m alone, world 2's stood on 5.6°).
- **What passes is then judged as it is drawn** (`worlds/trodden.rs`, since A6): its world made as if its gate stood there, facing as it would, and its ground read 16 ways round at 5, 10 and 20 m. A guess from its squares let three gates of twelve stand on 2 to 4°. Not on land held to today's.
- **Where it is put** (`worlds/scenes.rs` `chosen`, [the worlds'](worlds.md); docs/rust-plan/29, GP3; the owner, 2026-12-27), by a stream of its own (2931): 7 gates in 10 before one of their world's sights or under its mountains, 2 in 10 in its woods, jungles and moors (`Places::draw_in`), 1 in 10 anywhere, as above. Of the first, some (`WOODED_ONES`) have a jungle or a dense forest for their sight, where their world has one, a glade always open there (the owner, the same day: "jungle or dense forest spawn can also be considered as a great sight"). A range (`RANGE`, twice at
  the most) or a sight is drawn, the sights among those `tiles::sights` tells, by its kind (`seen_from`: how much rather, and from how near to how far it is best seen) and its rank; passed over if the map alone has no ground for a gate round it (`fit`). 12 places, on one stretch round it, are looked at towards it, the land read by the map's 6.5 km squares; the best
  few are looked for again on the finest, where the ground is sorted by its slope for 5 km round and the gentlest and nearest tried first (`Places::level_near`), the gate facing its sight 15 degrees aside from there. Once a view is worth `FINE` no more are drawn; else the next, 4 at the most, then the ranges and the valleys not tried yet, till one is worth `ENOUGH`. The best five places are then each turned their best way (below), and
  the one that shows the most so stands: what a place shows is not worth a thing where its ground is level the other way only (the owner, 2026-12-27: "Placing the gate can take as much as 5 seconds", "focus on great views"). A place people can live in is worth more, one in the dark of a sun that never moves less; in a wood nothing is seen. A world of the show keeps the cover it is known by: only places in that cover are tried.
- **Under a range** (`under_the_high`): 3 regions are drawn by how mountainous the map has a cell and those round it (`Places::by_mountains`); of each the heights are read every 6 km (`Land::heights`), and the 4 places with the highest land before them (`stands_before`) that are level by all that is told of them are looked at, all round: the
  edges of mountains, for within them the small land leaves no level ground.
- **Within the mountains** (`among_the_high`, `worlds/hollows.rs`; docs/rust-plan/29, GP8; the owner, 2026-12-27: "Don't forget about canyons, valleys between mountains etc"), drawn as rather as a range (`AMONG`): 16 of the finest squares, drawn by how mountainous a cell is, whatever a gate can stand on (`Places::in_mountains`), one
  with a canyon eight times as likely. `hollows` tells from a square alone, 1.6 km a cell, its three best valleys (a wall on each side, `WALLS`, none across the way) and its two best drops (250 m and more within some 3 km), and how fine a view each has by its cells alone (`Hollow::shows`); the ten that have the most are gone to, till five have level ground. By each, level ground is looked for on the ground alone, as it is drawn (`Places::level_within`): the small land's worst, that the other ways go by, refuses nearly all of a mountain's.
  The 10° of its region do not hold there; the 1° within 20 m does. A river's valley is no more shut to a gate: it keeps 40 m and twice its half width off the water (`finest.rs` `BY_RIVER`).
- **It is then turned to the best of what lies round it** (`worlds/trodden.rs` `turned`, `worlds/view.rs`, both [the worlds'](worlds.md); docs/rust-plan/29, GP2; the owner, 2026-12-27: "most of them to offer a really pretty sight once you arrive"). One comes out the way it faces (`+z` of its chart). `view::Panorama` reads the land along
  rays to 60 km (its height, its water, its covers) and says what shows over what stands before it; `Panorama::view` tells eight parts of a view, 0 to 1, `score` weighs them (`PARTS`: set on 33 arrivals looked at in the game: high land first, broad and before one; water only as it is seen; a salt flat, a delta and springs are no sights). The small land round a gate turns with it, so 72 ways are looked
  at by the land as it lies for one, and the best six by the land as it lies for each; the best whose own ground is still level is taken. One put before a sight already is turned by 30 degrees at the most. Its near land by its finest squares, past 12 km straight off a level two coarser (`tiles::finest::Afar`: its small relief left out), far fewer to make and far sooner read; all it asks for is made, then read, by the crew at once (`view::Land`). Its score is rounded to a
  thousandth, the first of equals: every machine turns it alike. `Stand::Unturned`: as its seed drew it, to compare.
- **A glade opens the wood before it** (`glade.rs`; docs/rust-plan/29, GP4): an open place that begins at the gate and goes out the way it faces, its edge straying, its length by its world's seed: 300 to 340 m where the view through it is worth `OPENS` or the gate is put before a sight, else 100 to 140 m; half of the gates put deep in a cover have
  one, those put anywhere none. Its view is told as it would be with the glade (`Panorama::view`: the trees of a ray's near steps passed over where they stand in it), so a gate may be put before a sight in a wood (the coarse look takes `IN_WOODS` off it). No tree, bamboo or other of the wood's is made in it (`woods.rs` `made`, by `glade::clears`), its ground is painted as a gap's
  (`rules/glade.wgsl` `outOfGlade_`, `u_glade` of the frame, the same shape: held by a test). The land under it is as it was. The gate keeps its length (`worlds::Gate::glade`).
- **A gate the owner wants somewhere is held there** (`worlds/held.rs`): world 3000's, in its jungle by the water (the owner, 2026-12-27: "keep it in jungle like was (and lock world 3000 as a dev world anyway)"): the nearest level ground in that cover to where it stood, facing as it did, whatever the rules or the land become.
- **`place::RULE`** counts the rules that placed the gates: one more each time a gate may stand or face otherwise, so that what is kept of a visit (`desk/src/resume.rs`) from before is told apart.
- No such cell: the gentlest dry one; none dry: the highest.
- Its biome is its sea, its sea's ice, or the cover that has most of the place by the land's own covers, without the field that breaks their borders nor what water or fire lays.

## What is modular

What makes a place likelier: `Places::new`. A biome: `QuickBiome`, its line in `Year`, its game's biome in `game_biome`.

## What must hold

- On a small moon, on the finest ground it has, no finer (`tiles::finest`, `Underfoot.level`): `a_small_moon_is_come_down_on_by_the_ground_it_has` (world/tests/rock.rs).
- A valley is looked along, a drop looked over, a plain and a sea floor told as neither: `a_valley_is_looked_along`, `a_drop_is_looked_over`.
- World 3000's gate stands in its jungle, within 100 km of where it was held, facing as it did: `world_3000_has_its_gate_in_its_jungle`.
- A glade opens before its gate alone, whatever its length, and its ground is painted by the shape its trees are left out by: `a_glade_opens_before_its_gate_alone`, `its_ground_is_painted_by_the_same_shape`.
- A gate's place from its seed alone, tiles, fires and all, on eight seeds with unlike gates (no air, bare rock on a locked world, a shore's jungle, badlands, ice, a desert, woods, woods by a shore), put there each way there is: the Rust's own answers, kept (`tests/given/map/ours.jsonl`; again: `STARGATE_KEEP=1`): `a_gate_s_place_is_drawn_by_its_seed_alone`.
- A gate's own ground, as it is drawn and not only as it is judged, slopes by no more than 1° within 20 m, the parked jumper's place in it, on twelve worlds:
  `a_gate_stands_on_level_ground_as_it_is_drawn` (ticket 115: from 2026-12-21 to 23 the rule was told no size and no ranges, every world was a small moon to it
  without a hill, and world 3000's gate stood on 11°).
- Half at least of the gates whose seeds ask for a sight have a view one stops for (3.5), on level ground: `most_gates_stand_before_a_sight`.
- A place is the biome it is today, 6,000 of them, on worlds with all, without plants, without water: `a_place_is_the_biome_it_is_today`.

## Why so

- **One rule, since 2026-12-20** (the owner, 2026-12-17: "if this can be avoided and unified, do it"). Until then `own.rs` wrote the relief a second time in 64 bits, `covers.rs` the covers' chain, a file of `numbers` their shares, and `rolling.rs` the shores, the feet and the cut, each to give today's very answer. By the rule itself, in 32 bits, a cell that stands on a hair of a limit may be judged otherwise: 3 cells of 442,368 on the eight kept worlds, 126 covers of 228,096. A cell tipped moves the sum the draw is taken in: 9 gates of 40 stand elsewhere than today's (seed 161's among the eight). Both are as good: it is what the card itself draws there.
- **A gate may be said to stand somewhere** (`worlds::Stand::At`): what is compared with today's game at its gate (pictures, the land's numbers) states where today's stood, so that the comparison is of the same place.
- `mid_of` stays in 64 bits beside the card's `same3`: `mid_shift` looks for where the rolling land slopes least under the gate by differences over 200 m, which 32 bits cannot tell at its noise's size. What it finds is a number of the world's (`midAt_`), which the rule then reads.

## Cost

2026-12-20: 21 to 38 ms a world at 96 cells, with the pool, for where it could stand; some 41 with the one or two tiles its draw asks.

## State

Works. The land near passes no mountains to its covers (`coverWeights`' `belts`: 0 in `ground.wgsl` and on the card), the map's covers and the gate's biome do, as today's: one to choose when today's game need no longer be matched (phase 9's list).

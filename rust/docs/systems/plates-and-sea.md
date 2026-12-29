# Its plates and its sea

## Job

How a world's land stands before any rain: its plates and continents, what they raise and open where they meet, its volcanoes, its big craters; then the sea that fills its lowest, its coasts, its worn heights, its glaciers.
**Not its job**: the order of it all ([a planet's map](a-planets-map.md)); craters under 82 km and hills ([relief](relief.md)).

## Owns

- `world/src/map/plates.rs`
- `world/src/map/edges.rs`
- `world/src/map/belts.rs`
- `world/rules/tileBelts.wgsl`
- `world/src/map/land.rs`
- `world/src/map/coasts.rs`
- `world/src/map/stands.rs`
- `world/src/map/sea.rs`
- `world/src/map/volcanoes.rs`
- `world/src/map/lattices.rs`
- `world/src/map/fire.rs`
- `world/src/map/lava.rs`
- `world/src/map/craters.rs`
- `world/src/map/map_craters.rs`
- `world/src/map/rock.rs`
- `world/tests/rock.rs`
- `world/tests/mountains.rs`
- `world/examples/graded.rs`: how well worlds' land fits their rivers, no game opened ([what it told](../../../docs/rust-plan/25-erosion/03-the-steps.md))
- `world/examples/heights/main.rs`, `world/examples/heights/told.rs`: worlds' heights written out, no game opened, for measuring where their mountains stand ([how it is run](../../../docs/rust-plan/18-where-mountains-stand/03-what-was-built.md#the-measure))

**Door**: `plates::Ground` (`round`, `shape`, `crust`), `finer_for`; `belts::Belts` (`of`, `met`, `wanting`, `olds`), `Edge`, `Pair`; `stands::Standing`, `stand_at`; `Volcano` (`rise`, `rough`); `lattices::SmallFacts` (`spots`, `at`); `craters::crater_world`, `CraterWorld`; `fire::LiveFire`, `fire::erupts` (whether one's first flow runs now, before it is drawn: its crater holds no lake); `lava::off_fires`; `rock::RockShape` (`height`, `base_of`, `own`), `ROCK_UNDER`.

Door sum: `8a151d73`

## In and out

In: a world's regime, size, heat, age, its share of sea. Out: each cell's height in its plates' own heights (m; the sea at `Sea::level`), how mountainous, its continents' crust, what made its hollows; its volcanoes and craters as a list; its shelves, four numbers a cell.

## How it is built

- Plates: some seven big and as many small (the Earth's size), each turning about its own pole. A place is on the nearest, read a little aside so that no edge is straight. How two push at their edge says what is there (`Meet`): a range, a cordillera, an arc, a trench, a ridge, a rift.
- Each belt of mountains is its own (`Belt`: a pair of plates): its age, its height, its width, how flat and how wide the high land behind it, which plate rides over. Drawn from a salt and each plate's own draw, taken again until no two belts of the world are alike and there are a young one, a worn one, a wide plateau and a narrow one (`Belts::settle`).
- Across a belt (`Belts::across`): its foothills and its crest, ranges and basins behind, the rim of its high land; a plain bent down before it (two continents) or behind it (a coast's range). Along it, by how far one is along the edge (`Edge::along`): knots and saddles, wider and narrower places, a line that wanders. Never a noise's level line, so nothing closes into a ring. How mountainous it is (`Across::rough`) is what its ridges' height is told by (`relief_of`): a young belt's crest all of it, a worn one's two fifths; behind it the ranges much, the basins between them hardly.
- The three nearest plates make three edges, each as much of the land as it is the nearest (`Pair::three`): no step where one takes over. How far an edge is counts the angle between the two plates' middles (`Edge::of`): plates close together have edges as wide as others.
- Its old belts: a second, older set of plates (`Belts::olds`, some eleven on a world as big as the Earth), still, whose edges that had met are low worn ranges across the continents, cut off at their coasts, two in three of them; behind a live collision and along it they are raised again, basins beside them (`edges::Place::old`).
- The card's rule (`tileBelts.wgsl`, `tilePlates.wgsl`) says the same again in 32 bits: a number changed in one is changed in the other.
- Away from its belts a continent is low (`inland`): platforms and plains some 50 to 300 m over its sea, wide swells over them; lowest along a coast no plate dives under, where its crust thins out.
- A continent's crust is its plate's, a noise over all, thinned towards an ocean's plate; they spread until its water fills what is left. An ocean's floor sinks with its age from its ridge.
- A world without plates: one crust, broad swells, its volcanoes by its regime.
- A small moon (under `ROCK_UNDER`, 300 km of radius): its shape alone (`RockShape`, today's `rock.ts`), three axes and eight broad lumps, the rounder the bigger, where a world has its swells; no volcanoes. Its craters on its map are its own (`RockShape::craters`, today's list: from 0.07 of its sphere's radius at its lowest to nine tenths of its own, 260 at most), drawn by its stream on after its lumps and laid by its world's crater rule (`CraterWorld`: its rate, its age, how deep as worn, ice); finer, its land's lattices'. Told as its heights over its sphere, so that its map, its tiles and its land read it as any world's; its heights over its lowest place, as a dry world's, and its map's sphere there (`GlobeMap::radius_km`, its own less that), so that its ground stands where its shape has it. Its ice lies over its rock near as from afar (`ground.wgsl` `coversHere`): standing kilometres over its sphere, all its near ground was bare rock's as a mountain's is, and a moon of ice, white from afar, went dark as one came near (2026-12-25).
- Volcanoes: the big ones by one run of draws, in order; the small ones on lattices, each place its own (`SmallFacts::at`), so that a tile asks only for those near it.
- Its sea: the lowest land filled to its share. Its continents' insides worn down towards it (`lowered`), its coasts filled by what its land sends down (`shelves_of`), its sea then as its history left it, higher or lower; its ranges cut near their snow line.
- A crater as a cell too wide for it sees it: a smooth dip that holds as much (`crater_seen`).

## What is modular

A regime: its volcanoes in `big_volcanoes`, its lattices in `Lattice::of`, its ages in `crater_world`. What plates make where they meet: `edges::Place` (`together`, `apart`, `old`), and `Meet`; a belt across: `Belts::across`.

## What must hold

- A world with plates or without is what it was, through its map's lists: `every_list_is_as_it_was_by_its_sum`.
- No two belts of a world are as wide and as high, to a tenth: `no_two_belts_of_a_world_are_alike`. The map's land is its squares' own, to a few metres: `the_map_s_land_is_the_squares_own`. An edge is as far as it is on the globe: `an_edge_is_as_far_as_it_is`.
- Land is worn, never raised nor drowned by it, and higher land stays higher: `land_is_worn_never_raised_nor_drowned`.
- What a crater holds, written as a number, is its shape summed: `the_craters_hold_what_is_written`.
- A small moon's shape is today's (five moons of three systems, its axes and seven ways, written down from `rock.ts` as today's answers keep none): `a_small_moon_s_shape_is_today_s`.
- Its craters as its stream draws them are today's, given today's surface (three moons, how many, ways, widths, depths, to 1e-9): `a_small_moon_s_craters_are_today_s`.
- Its map and its squares stand where its shape and its craters have it (under a metre): `a_small_moon_s_land_stands_where_its_shape_has_it`.

## Why so

- Its mountains left today's game on 2026-12-23 (the owner: "Option A is good"): today every belt was one smooth bell with the same numbers, all young or all worn; [the plan and its figures](../../../docs/rust-plan/18-where-mountains-stand/03-what-was-built.md).
- `Sea::settle` reads the land from its sea's level now, where `shores` reads it from the one it was worn down to: so does today's game, and the two differ on a world whose sea has risen or fallen since.
- A square of a length is `x * x` in `ShelfFacts::edge` (1.3 million of them at 96 cells), `pow(x, 2.0)` elsewhere, as the recipe has it: to the bit the same here.

## Cost

Of the map's 360 ms alone: its plates 63, its land and volcanoes 33, its sea 22, its live volcanoes some 90 (half a million places of its lattices asked).

## State

Works. **Fires**: `map/fire.rs` draws them all: which volcanoes live (`live_fire`), their flows and ash (`Drawn`), their hot springs, one at most each, on a share of them (`SPRING_AT.share`: 0.6, so at most 1.67 times as many). Read by `lava.rs` (a gate keeps off them, so gates move with them) and by `patch/fires.rs` (the ground, what grows, what is painted). Of today's `fire.ts`: which volcanoes live, where their springs lie, and whether a place is off their lava, ash and springs (`lava.rs`, for the gate's place). How thick their lava is, how old, what is painted there, is the card's too: a rule of land, to come, and `lava.rs` then goes into it. Same for how bright a far disc's young craters are (`discFresh`).

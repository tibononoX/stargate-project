# Weather and wet ground

## Job

The weather of a world, a function of its seed, the shared moment and the place: the one wind all read (what grows, what is heard, the sea and its glint), what the weather keeps of its climate, its clock, its systems (lows and their fronts, blocks, cyclones, easterly waves). The same for every player. And, till the new one is whole, the 2D game's as it was moved here: the weather at a gate, its gusts, its lightning, what lies on its ground.
**Not its job**: its climate over the planet ([climate](climate.md)); what it looks or sounds like.

## Owns

- `world/src/weather/*`
- `world/rules/weather.wgsl`
- `world/rules/winds.wgsl`
- `world/examples/weather/*`
- `world/tests/one_wind.rs`
- `world/tests/systems.rs`
- `world/tests/shares.rs`
- `world/tests/day.rs`
- `world/tests/cells.rs`
- `rules/src/weather.rs`
- `rules/src/weather/*`
- `rules/src/ground.rs`
- `rules/src/lightning.rs`

**Door**: `Clock`, `Hours`; `Table` (`land_at`), `Belts` (`give`), `in_season`, `falls_in`; `Ground` (`on`), `Grounds` (`new`, `turned`, `at`), `Coming` (`new`, `go`, `had`: the same in shares); `AtEye` (`of`, `towards`, `shown`, `word`, `CLEAR`); `cells`: `Cells` (`born`, `slot`, `slots`), `Shower`, `under`; `flashes`: `flashes`, `Flash`, `rate`; `round`: `Round` (`beat`, `whole`, `showers`), `born`; `wind_at`, `wind_over_sea` (the same over open sea), `Wind`, `pushes`; `systems`: `Made` (`at`, `find`), `Systems` (`give`), `over` (`Over`, its `combed`: the wind its clouds are combed by); of the 2D game's: `Skies` (`of`, `at`, `worked_out`, `between`, `shown`, `round`), `weather_at`, `climate`, `storm_power`, `local_temperature`; `wind_at`, `gust_factor`, `squalls_between`; `ground_since`, `ground_wetness`, `ground_after`; `storm_flashes`, `flashes_of`, `lightning_at`.

Door sum: `1ef29480`

## In and out

In: an environment, its seed, the server's ms. Out: a `Weather` (parts from 0 to 1, °C), a `Wind` (m/s, radians in the gate's view), a `Ground`, flashes. Any thread.

## How it is built

- **The one wind** is one rule, `winds.wgsl` `windOver`: its ways are the climate's own (its trades, its westerlies under its jets, its polar easterlies, a monsoon's turned trades; on a locked world from its night to under its sun), eased where the climate's four moments step, its belts gone with the sun. Four numbers of `World_` tell a world's belts, `u_light.x` how far its sun leans now. The processor asks it for what grows and for the ear, at the middle of the grass's chart (`Meadow::wind`) and by thirty-seconds of its sun's lean: its gusts are counted from there, and would run back and forth if it turned as one went. **Its strength by belt is ours** (4 m/s under the rain belt, 6.5 in the trades, 10 under the jets, 6 beyond, 0.7 of it over land) till the climate has it (docs/rust-weather-plan/12, weather 1b). A tree's lasting bend (`bend.rs`) still goes by its latitude alone.
- **Its storms blow over it** (`weather.wgsl` `weatherWind_`, `gale_`; 2026-12-30): the belts' wind, harder and slacker by the hour and a sixth less under the jets, and what each system turns, in to a low and out of a block, a cyclone's the most at its eye's wall. The map on the card has it (its third layer), and `AtEye::wind` how far it is from the belts' at the eye: what grows and what is heard add that (`Meadow::wind`), its way held till it has turned some 15°, then taken in a lull of 4 s. The sea's glint and waves still read the belts' alone.
- **What it keeps of the climate** is `MapPlan::weather`, copied as the climate is worked out, never in `GlobeMap`. `in_season` reads four moments as a smooth wave whose seasons have their means: for warmth and belts; `falls_in` for what falls and dries, never under nought.
- **Its clock** is the worlds' own (`Hours`: an Earth's day in 24 minutes of the rules' clock).
- **Its systems** (`systems/`) are worked out in closed form at any hour: nothing is carried from one moment to the next. `Placed::weather` makes what is made once
  (`Made`: its rings of slots by its size and day, its warm sea); `Made::at` lists all alive (lows from families of waves, none born where an earlier would lie in it;
  blocks, which turn the lows round them; cyclones over warm sea in its season; easterly waves); `Systems::give` tells the block that `weather.wgsl` reads, the same
  on the card and here (`over`). Each low carries its own steep line of warmth, wound round it: [why](../../../docs/rust-weather-plan/19-the-lows-and-their-fronts.md#as-built).
- **Its climate cuts it**. `shares.rs` says what each cell's climate has over its season: how much of its sky each layer covers, how often steady rain and showers fall, how hard (by its rain, its warmth,
  its dryness, its sea, till weather 1b has the map make them). The systems give each layer a field (`weatherFields`); `evened.rs` samples that very rule as the world is made (0.3 s, on a thread), by 24 bands
  from the rain belt and by season, so the rule knows how rare a field's value is there (`even_`), and a cover is that rarity cut where the climate's share leaves off (`covered_`, `falling_`). A desert keeps its few
  strongest hours, a storm track most of its own.
  A field is told by finer steps the nearer it is to what it has most hours (`spread_`): the rarity is read by 32 steps, and evenly laid ones put all of a quiet place's hours in two or three of them.
- **Its systems weigh more than its noise**, which tears their edges. A slow noise 2500 km wide (`vast_`) says where a sea is broken by clouds and where it lies clear, so that heaps and storms come in groups; `combed_` is
  the wind that combs what is there, its drift and its turn round each low, for the drawing alone.
- **Its noise is laid three ways round** (`tipped_`): a cover is cut so sharply out of its field that the sides of the noise's cells show. On one lattice they fell together, and banks of cloud ended along straight lines hundreds of
  km long; for the same reason nothing a system brings may begin at once (a front's cells, a wave's high cloud), and a front's line is pushed about by the noise. Where one shows: `weather <seed> jumps` ([a sheet](../recipes/a-sheet-of-the-weather.md)).
- **What kind they are** (`Sky_.kinds`, `heights`): heaped or a sheet, streaked, how far anvils spread, how high the low ones' bases (by how dry the air is) and tops stand.
- **The place's own** (`placeOwn_`, `fogAt_`): each layer's share goes up and down with the hour of its sun (`hourly_`: heaps after noon and towers late in the day over warm land, grey sheets and the sea's towers before
  dawn) and with how the land lifts the wind the systems turn there; both are nought in the mean, so that each place keeps its climate's share (`day.rs`, the test). The wind that always blows lifts nothing here: the climate
  has its rain already. The sun is its own sky's (`Sunned`), not `Tracks::day`, which is the body's and often another. On a world locked to its sun there is no day. Fog (`place_.x`) lies over damp land in still clear nights, over cold seas and their coasts,
  and as ice in a great cold: in the map, drawn by nothing yet. The land's rise is read from the climate's cells, some 100 km wide: a single valley or peak does nothing.
- **Its showers and storms** (`cells.rs`) are born in a grid of 8 km on the map's cube, slot by slot of half an hour, each decided once by a hash and by its place's towers then: so many that together they
  cover what the climate asks (`1 − e^(−ρA)`). Towers come all at once or hardly, so how much of a shower it rains on is solved for that (`raining`), or it rained a quarter too much. `Cells::born` lists a slot's within reach, on a thread; `Shower` says where it stands, how much it covers and rains at any moment after. `round.rs` keeps those round an eye, slot by slot, on a thread: in the game they are the towers of the clouds near it.
- **Its lightning** (`flashes.rs`): the world in cubes of 20 km, eight turns of 1.1 s dealt so that no two that touch share one: never two in a neighbourhood within 0.9 s. **Not in the game yet.**
- **In the game they are [the clouds from high up](clouds-from-high-up.md)**, through [the card's map](the-weathers-map.md); and where the eye is, `AtEye` (`at_eye.rs`) tells its sky ([a sky at an hour](a-sky-at-an-hour.md)), what rains on the ships and the panel's word: so much of the sun and of the sky hidden, how its clouds go aloft there (`aloft`, km/h: [the clouds near](the-clouds-near.md) lean and drift by it), what falls and how much of it is snow, the fog. The 2D game's is read by none of these any more. The fog is told but not drawn: no haze over the land yet ([sky and air](sky-and-air.md)). No dust blows till weather 11. To look at them: [a sheet](../recipes/a-sheet-of-the-weather.md).

The 2D game's, as moved:

- Four waves pass over, a planet's own; their sum, made even, is how severe a moment is. The biome's climate, in its season, cuts that into clear, cloud, rain, storm; fog, dust, mist and ash have dice of their own in fair weather.
- It is worked out every half minute and drawn between by a curve through four. `Skies` holds what never changes of a world. At each frame: keep the four of `worked_out`, ask `between`.
- The ground is followed 24 steps a spell, from a bare one ten spells back. Keep the `Lying` that `ground_since` gives: the next call follows only what is new.

## What is modular

A system more: its file in `systems/`, its list in `Systems`, its kind in `give`, its function in `weather.wgsl` `weatherAt`. How many lows: `ODDS` (`lows.rs`); their shape: `shape.rs` and `frontAt_`, together.

The 2D game's, a weather: a name in `WeatherKind`, its parts in `parts_of`, how often in `climates`, what the air makes of it in `allowed`. A gust or a flash draws by its own slot of time.

## What must hold

- With no weather there, plants, sound and glint have one wind at a place: `plants_sound_and_glint_have_one_wind`; it blows the climate's own way: `it_blows_as_its_climate_has_it`.
- Storms raise it, turning round their middle and in to it, a cyclone's eye still: `storms_blow_at_the_ground`; it turns in a lull, never at once: `the_wind_veers_in_a_lull`.
- Two players at one moment have one weather, and the table is the map's own: `two_players_have_one_weather`.
- A low passes every 3 to 4 days under its track, over ten years: `a_low_passes_every_three_to_four_days`; never more systems than the card is told: `the_systems_are_few`.
- None unwinds, none lies in another: `none_unwinds_nor_lies_in_another`. One moment is the same for all, at one cost: `any_moment_is_the_same_for_all_at_one_cost`.
- Nothing steps from a minute to the next, nor in 500 m by more than a tower's edge: `nothing_jumps`.
- Each belt has its climate's clouds and rain, each place near its own: `each_place_has_its_climate_s_share`; an Earth-like world's sky is near the Earth's: `a_world_s_sky_is_near_the_earth_s`; most cloudy hours under a storm track are a system's: `its_systems_decide_its_cloudy_hours`.
- Showers cover and rain as their climate asks: `they_cover_what_the_climate_asks`; the same from wherever asked: `they_are_the_same_from_wherever_they_are_asked`; flashes never together: `flashes_never_come_together`.
- Climates, storms and, at three moments, weather, warmth, wind and gusts of a thousand seeds are today's: `its_weather_is_today_s`.
- Ground, squalls, flashes and weathers asked for, 300 seeds: `its_ground_and_its_storms_are_today_s`.
- The table that makes the waves even is their own sums: `the_knots_are_the_waves_sums`.

## Why so

Today's keeps the weather it worked out in the module; here who asks keeps it. The table is 80,000 sines, worked out once and written down.

## Cost

2026-12-17, one core: a `Skies` 14 µs; the weather all anew 70, between four kept 0.6; a wind 0.9; the ground from a bare one 1.07 ms: never at a frame.

## State

Works.

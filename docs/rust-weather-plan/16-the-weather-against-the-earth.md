# 16. The weather against the Earth

Part of [RUST_WEATHER_PLAN](../RUST_WEATHER_PLAN.md). Asked on 2026-12-22 through the Optimization session: "Plan for the same Earth check on weather: storm tracks,
cloud cover by season, monsoons compared with Earth's records." Researched the same day by four agents (the game said to do it, the Earth's records, how models are
scored, our climate map), each note checked against its sources by another agent, then a critic of what was still missing; the notes stay out of the repository.
What the weather takes from the climate map: [part 15](15-the-weather-on-the-climate-map.md). Sources W179 on: [part 17](17-sources-from-w179.md). Nothing here is built.

## The idea, and what was found of it

- **The owner read** that Starship Simulator's climate model is given only the Earth's heights, water, orbit and sun, makes the whole climate from them, and matches
  the Earth within 10 %. **That claim was not found** in what its makers have written that could be read [W184]: their steps make the heights themselves (plates,
  noise, erosion to a 4,096 × 2,048 map), then a 1° warmth grid, winds and currents, a "typical" cloud cover and the rain carried inland; their weather so far is a
  test of planet-wide climate cells with storm lightning. Nothing on seasons, fronts, seeds or players sharing it, nor any Earth check. X, Discord and their spoken
  streams could not be read: a link from the owner would settle it.
- **Others that hold a made climate to the Earth's**: FantasyWorldBuilder, on the Earth's terrain, 70 % of the land in the right main group and 37 % in the right class
  [W185]; World Orogen, 74.9 to 78.6 % and 47.0 to 49.5 % of its 30 classes against Beck 2023, some 88 % when fed the Earth's real climate [W186]; our map 60.6 % and
  29.6 % of its 15 at first, 69.3 to 71.0 % and 44.1 to 44.9 % after its third fix (`docs/terrain/4.10` on its branch). ExoPlaSim is held to other models, PlaSim to
  ERA5 field by field and season by season, without figures [W187]. **No game publishes a check of its day-to-day weather**: the yardstick is the Earth's records,
  and what climate models reach against them.
- **"10 %" means nothing without its unit**: 10 % of 288 K is 28.8 K, of 15 °C 1.5. Each statistic is held in its own unit, to what its record can say (below).

## Three runs, one scorer

The weather is cut to the map's shares ([part 04](04-the-model.md)), so held to the Earth alone it would mostly measure the map again. Its error splits in two,
weather − Earth = (weather − map) + (map − Earth), and the climate's check gives the second. **Three runs of the same weather, scored by one scorer:**

- **A. On the Earth's own climate**: the weather cut by the Earth's seasons (Beck 2023's warmth and rain by season, kept every degree by the climate's check) and by
  the Earth's cloud and wind where the map has none yet. It gives the weather's own errors, as `EARTH_TRIAL=seas` gives the map's. **The only run where a constant may
  be tuned.**
- **B. On our map of the Earth**: the whole chain, the weather a player would see on an Earth.
- **C. Against its own map**, with no Earth data: the cut's own error ([part 05](05-the-map-and-the-ground.md)'s share test, on the Earth's land).

The design is VALUE's: downscaling methods and weather generators driven by "perfect" reanalysis at 86 stations, so that their own errors show apart from those of the
model above them; the generators did well where their structure allowed, and fell short on the spread from year to year and from place to place [W188].

- **Relations survive the map's errors**: the share of wet days against the mean rain and warmth; the hour the rain peaks over land and over the sea; fog against a cold
  coast; snow or rain by warmth (as often one as the other at 1.0 °C on average, −0.4 to 2.4 °C at 95 % of stations [W189]).
- **The weather's own twelve months, classed as Köppen does**, against Beck 2023: four moments cap the map at 90.0 % and 79.7 %; the weather's months need not.

## What is scored

The first score comes with **weather 2b** ([part 12](12-phases.md)); later phases add theirs as they bring what is scored. Every tolerance is a proposal ([part 13](13-questions.md), 15).

| What | Measured as | Against | Held to | What climate models reach |
|---|---|---|---|---|
| **Storm tracks** | The 2 to 6 day spread of sea-level pressure, by season; lows found by one tracker above a depth: their density, births and lives | NCEP R1, daily, 1991-2020 [W190]; ERA5 as a second if the owner wants it [W191]; the 2 to 6 day band as Hoskins and Hodges' [W192] | The track's latitude within 2°; its strength and the northern counts within 10 %, the southern within 15 % | Too even along the latitudes, too weak; better in CMIP6 [W193] |
| **Blocks** | Blocked days by longitude, by one index on the 500 hPa height; their lengths | NCEP R1 [W190]; the indices as Woollings et al. weigh them [W194] | The record's two standard errors | Euro-Atlantic winter blocking 18 % short in the median CMIP6 model, 33 % in CMIP5's [W195] |
| **Cloud** | Total cover by month: the world's, by latitude, by place; clear, few, scattered, broken and overcast skies in their shares; each kind's frequency and amount | ISCCP-H from above [W196]; Warren and Hahn from below [W34, W197] | The world's within 5 points (10 % would be 7), by latitude within 10 | The models' mean cover 59.5 to 64.1 %, against some 70 % seen from space, which depends on what each instrument sees [W198] |
| **Monsoons** | The domain, by one rule named (the year's range over 300 mm and over half its mean [W200]); onset and withdrawal dates; spells and breaks | IMD [W201], Wang and LinHo [W202], Sultan and Janicot [W203], JMA, Darwin, North America [W204]; GPCP [W205] | A domain threat score of 0.63 at least, 0.74 the aim; dates within the record's own spread (Kerala's some 7 days, West Africa's 8, Darwin's 14) | 0.625 for the CMIP5 models' mean, above every single one; onsets early or late by domain [W206] |
| **How often and how hard it rains** | Days of 1 mm or more, rain per wet day, the 99th percentile, by season on 2°; dry and wet spells | GPCP daily [W205]; GHCN-Daily's stations [W208]; Sun et al. [W207] | Inside the products' range; spells by a two-sample test at the record's length, as weather generators are judged [W214] | About twice too often and too light; over 90 % of CMIP6 models give too many wet days [W209] |
| **The day's rain** | The hour of its peak over land and over the sea, by season | Dai's [W210] | Within 2 hours | Convection too early [W209] |
| **Tropical cyclones** | Counts by basin and month (seven basins, the South Atlantic's near none a control), births and tracks, lives | IBTrACS since 1980 [W211] | The world's within 10 %, a basin's within two standard errors or 15 % | Too few on CMIP's grids, nearer at 25 km [W212] |
| **Year to year** | The spread of seasonal totals, their trend taken out | the same records | A ratio of 0.80 to 1.34, all that thirty years can say | Weather generators too low [W188] |

- **Added by later phases**: lightning by month (LIS/OTD [W215]) and thunder days with weather 10; snow's extent by month (Rutgers [W216]; the northern June's has
  halved since the 1970s, so one fixed period) with weather 8; the wind at sea and its gusts (SCOW [W217], GHCN-Daily) with weather 9; fog (Warren and Hahn; over the
  sea Dorman et al. [W218]) and sunshine (the WMO 1991-2020 normals [W219]) with weather 11. **When the owner wants them**: fronts and their rain (up to 90 % of the
  storm tracks' rain comes with fronts [W220]), hail [W221], how far wet and dry days agree [W222], extremes (HadEX3) and the day's cloud by layer (HadISD) [W223].

## What a record can hold the weather to

- **The record's own spread**: a statistic's year-to-year standard deviation over its years (σ/√N), widened by the spread between records; the game's own noise made
  small by running long (ten times the record's years adds 5 % [D]). It passes when the record lies inside the 2.5 to 97.5 % range of the game's long run cut into
  windows as long as the record, as a large ensemble's spread is read; models are scored the same way, on a common grid with area weights, by bias, error and
  pattern [W224].
- **Where 10 % fits**: the world's rain (0.27 of 2.67 mm a day [W205]), its cloud, the world's and the North Atlantic's cyclone counts (86 a year, one standard
  deviation some 9 % [W213]), the size of a season's wave. **Where it cannot**: patterns (10 % would ask a correlation of 0.995, and records of the clouds' net
  radiative effect agree with each other to 0.98 or 0.99 [W198]; a place's monthly cloud varies 7 to 9 % from year to year at 280 km [W199]), the spread from year
  to year (thirty years pin its ratio between 0.80 and 1.34), the north Indian cyclones (±16 % from their small count alone), a desert's days of rain (a few a
  year). Those are held to the record's own range, and said so.
- **How long the game runs** for ±10 % at two standard errors, and what thirty years of record allow [D, on spreads from memory, M: the wet days' sd of 7 and 3
  days, the blocked share's 5 to 8 points, a Gumbel cv of 0.35 for the 20-year day]:

| Statistic | Game years | Thirty record years allow |
|---|---|---|
| Wet days a season, temperate (27 of 90) | 27 | ±10 % |
| Wet days a season, a desert (3.5) | 290 | ±31 % |
| The blocked share of winter days (15 %) | 44 to 114 | ±12 to 19 % (±8 to 12 % from NCEP R1's 77 winters) |
| Tropical storms a year: the North Atlantic's 14, the north Indian's 5 | 29; 80 | ±10 %; ±16 % |
| A place's 20-year day of rain | 125 | ±20 % |
| A monsoon's onset, to ±2 days | 64 | ±2.9 days |

- **Like with like**: places against stations, grid boxes against grids (light rain falls on 20 to 30 % of summer days at Eurasia's stations and on 40 to 50 % in a
  grid made from the same kind of gauges [W207]); daily rain remapped to 2° before any index; every statistic weighted by area (a cube's corner cell covers 0.19 of a face's
  middle one [D]); rain and cloud from satellites and gauges, pressure and wind from the reanalyses; one period, 1991-2020, where a record allows (as the climate's
  check uses Beck's), the others their own, the warming's trend taken out.
- **Held as the climate's are**: each statistic's worst seed never under its first score less a margin (its `FLOOR`), raised with each fix to the map or the weather.

## Like with like for the systems

- **The lows carry a depth, and the model a sea-level pressure** (weather 2): each system's pressure summed in closed form at any place and moment, taken 6-hourly on
  2.5° for the check; the 500 hPa height from it and the air's warmth [D]. Then **one tracker, one blocking index and one front finder** run on the game and on NCEP
  R1 alike: counting the game's own objects tests nothing, and trackers differ most on totals and weak lows [W225]. They are written in Rust: an outside tracker or
  front finder would be a dependency, to ask for first.
- **Counts above a depth**: the southern hemisphere holds some 35 to 38 lows at a time (1958-97), densest south of 60° S, more born than die north of some 50° S
  [W225]; the plan's rings hold at most 10 a hemisphere (5 slots, two generations: lives of 2 to 6 days against a birth each 3.3 to 4.6; some 3 to 4 alive on average; it said "at most 15", three generations: (the check of 2026-12-23, [part 18](18-the-check-of-2026-12-23.md)), 1.2), the weak ones a noise (part 04). The check says at what depth they count, and
  holds their density poleward of their births.
- **Fronts** lie where the twisted warmth changes fastest (part 04), as the thermal front parameter finds them; a finder's choices change front counts by 40 to 80 %
  [W220], so one finder on both. The Earth's slow subtropical fronts (the meiyu, the South Pacific's convergence zone) have no object yet: the check shows them missing,
  an object later if wanted.

## Repeatable, and quick enough

- **On the climate check's Earth** (its door, the Earth's heights every half degree on the map's cells, the Earth's orbit since its first fix, seeds 0 to 4), as a
  module beside its test, `world/tests/earth/weather.rs`, sharing its set-up (agreed with it, 2026-12-22).
- **Fixed world-hours from an epoch**, never the live clock; the game's day set to the Earth's solar day, since convection's hour follows the game's sun; fixed
  stations and grid boxes, never places picked by our own class (right on some 44 % of the land after three fixes); the cube turned once against the Earth, a score that moves
  with the turn being the grid's.
- **What cells of 96 km cannot hold**: sea breezes, lake snow (within 40 km of a shore), föhn, valley fog, narrow ranges and straits: left out of the score, or the
  Earth's heights fed finer.
- **Two modes** [D, from the plan's own guesses: 10 to 30 µs a place, 0.1 to 0.4 ms a map]: **quick**, 200 places for 30 years, some 0.5 to 1.7 min on 16 threads;
  **full**, 1,000 places for 300 years, some 27 to 82 min (9 to 27 at three-hourly steps), the grid boxes from the card's maps (30 years in 0.5 to 2 min). The tests
  that always run hold the floors in seconds, from the systems' list alone (tracks, counts, blocks); the quick and full scores run by hand, the full one only with the
  owner's OK and its time said first, one game and nothing timed beside it.
- **Pinned records**: each raw file's version, date, size and SHA-256 kept with the fetch (GHCN-Daily changes every day).
- **The table of quantiles** (part 04) is the weather's own convergence: by cell, a dry place's cut near 1 % of the hours would need some 800 simulated years [D on figures from memory, M]. It is
  pooled by place in the circulation, and its error measured before any score is read.

## Tuning without copying the Earth

- **Earth figures already in the rules** pass on the Earth by construction: 85 tropical storms a year, the blocks' lengths and shares, Kew's wet days, the cover
  targets, cyclones of 423 km, lows living 2 to 6 days (part 04). Only their spread over places and seasons is a test.
- **Tuned in run A only, against held-out halves**: one hemisphere tunes, the other judges; one record tunes, another judges; a frozen set tunes nothing (extremes, wet
  and dry against distance, fronts, Mars). **Each constant logged with what fitted it**: tuning can bind a model in ways no one meant [W226].
- **No constant keyed to a place**: a rule keeps its physical form, the Earth one check of it ("the Earth a blueprint, never a copy"). The worlds of each kind
  (part 05) guard every change made for the Earth. **Mars is a second anchor** (weather 13): its travelling waves go 1 to 3 times round it, of 6.6, 3.5 and 2.3 sols,
  strongest in its northern autumn and winter with a pause at the solstice [W227]; the plan's rules give it 3 lows round 50° every 3 to 4 sols, all year [D].

## The spread from year to year

The model has no slow mode: its years differ by its regimes and systems alone, its slowest wave 30 to 60 days; nothing like El Niño. The North Atlantic's and the
North Pacific's patterns behave as red noise of some 7 to 10 days [W228]; from their shares of forced and of noise, noise alone keeps some 92 % of the North
Atlantic's year-to-year variance and 47 % of the North Pacific's [D]: the first passes, the second and the tropics fall short. Those are marked as expected
failures, the owner wanting no slow mode for now (part 13, 18); the regimes' persistence is held instead (an e-folding of 7 to 10 days), and part 05's "a world's year
never the same twice" gets its size.

## The records, each with the owner's leave

Each asked for first, by name, source, size and licence; small, coarse derived copies kept in the repository where the licence allows, credited in
`docs/terrain/sources.md` (and on /legal if the game ever ships any), the raw files outside it and fetched by a script, as the climate's check does. None has an OK yet: none for now, the owner said on 2026-12-22, each to be asked for again when weather 1b or 2b first needs it.

| Record | For | Raw | Licence | A derived copy in the repository |
|---|---|---|---|---|
| NCEP R1, daily, 1991-2020: sea-level pressure, winds at 850 and 250 hPa, warmth and damp at 850, the 500 hPa height [W190] | tracks, lows, blocks, fronts, wind | some 1.8 GB in 16 bits, on 2.5° [D] | CC0, no login | yes |
| GPCP: daily V3 at 0.5° from 1998; monthly v2.3 [W205] | how often and how hard, monsoons | some 9 GB | no restrictions (a NOAA record) | yes |
| IBTrACS since 1980 [W211] | tropical cyclones | 145 MB | open; WMO's rule for commercial use | yes |
| ISCCP-H Basic, monthly [W196] | cloud from above | some 12 GB | no restrictions | yes |
| LIS/OTD's climatology; Rutgers' snow; SCOW [W215, W216, W217] | lightning; snow; wind at sea | not found; a table; 258 MB | US government work; no restrictions; CC BY 4.0 | yes |
| Warren and Hahn's maps; the WMO 1991-2020 normals [W197, W219] | cloud kinds, fog; sunshine, thunder and snow days | small; not found | none stated; CC0 but listed "non-public" | ask |
| GHCN-Daily, its GSN stations [W208] | spells, gusts, snow, hail, thunder, fog | some 180 MB (all, 3.8 GB) | the United States' open, others unclear | ask |
| CRU TS 4.10: cloud, wet days, the day's range, damp [W229] | the land's cloud, wet days, the day's swing | cloud some 128 MB | Open Database License: copies stay under it | ask |
| HadEX3; HadISD [W223] | extremes and spells; the day's cloud by layer | not given | Open Government Licence; non-commercial | HadEX3 yes, with its statement; HadISD ask |

- **The derived copies**: some 0.7 MB for every statistic here, 0.5 MB for the first score's, maps on a 5° grid holding each statistic's mean and its year-to-year spread, and small tables [D].
- **ERA5** needs a Copernicus account of the owner's own, its terms accepted by hand; its copy on Google Cloud reads without one but holds petabytes, so a script would
  take a few fields and times only [W191]. NCEP R1 alone serves the first score.
- **Beck 2023**, which run A reuses from the climate's check: its record states no licence, and its page says CC BY in words but links a non-commercial one [W230]. To
  settle before more is built on its copies (told to the climate's check, 2026-12-22).

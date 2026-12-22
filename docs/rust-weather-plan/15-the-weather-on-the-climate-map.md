# 15. The weather on the climate map

Part of [RUST_WEATHER_PLAN](../RUST_WEATHER_PLAN.md). Asked on 2026-12-22 through the Optimization session, on the owner's idea: "Build on the climate map's averages,
its winds and storms included." The climate map: [terrain 4.7-4.8](../terrain/4.7-4.8-climate-map.md) and its page `rust/docs/systems/climate.md`; how it fares on the
real Earth: its own check, `docs/terrain/4.10-the-earth-check.md` (on the branch `claude/earth-climate-check-0dbf5c`, not yet merged); the weather's own check:
[part 16](16-the-weather-against-the-earth.md). The code as at `d99a6575` unless said. Nothing here is built.

## The rule

- **The climate map gives the weather its long-run means; the weather has no climate of its own.** Over years, at each place and season, its warmth, its rain (both
  parts), its cloud by layer, its wind, its snow and its storms average to the map's (a test of [part 05](05-the-map-and-the-ground.md)). What the weather adds is
  when and how: which hours, which front, the spells, the day's course, the extremes.
- **One source for both**: a field the weather needs and the map lacks is made in the map, by a rule the climate's Earth check scores, never guessed a second time in
  the weather; so the evaporation, the land's covers and the sky one sees agree. The owner's yes, 2026-12-22 ([part 13](13-questions.md), 17).

## What the map works out, and what it keeps

- **The grid**: six faces of 96 × 96, 55,296 cells (`FACE`, `world/src/map/mod.rs`:52), on an Earth some 96 km a side, from 59 at a corner to 133 in a face's
  middle [D] (the code's "some 120 km", `mod.rs`:51, is its trial world's). **Four moments a year**, the two solstices and the two equinoxes, each a whole pass of the eight.
- **Kept for the world's life**: eight numbers a cell (`u_map`: the height, the year's warmth, its rain, how mountainous; `u_climate`: the warmest moment's excess, the
  rain's season as Köppen's term, the driest moment's share, the belts' rain), two of the three cubes on the card (the third, `u_water`, the water's; 2.65 MB in all);
  on the processor, in `GlobeMap` and `MapPlan`, the jets, the tropics' edge and the warmest season at its sea by latitude (`MapPlan.summers`). **Everything by
  moment is dropped** once the map is made: the four warmths and rains, the rain belt's place, the winds' ways, the currents and coasts, the cloud, the evaporation,
  the storms' coasts, the class (`making.rs`:88-115, 290-347).
- **Since the climate's Earth check** (on its branch): `Climate` keeps each cell's four moments' warmth and rain while the map is made (`6ee6a0e9`), and the map takes
  a world's orbit as a fact, the Sun's planets their real one (`af0eac67`); its later fixes change rules inside `year.rs` and `currents.rs` (`6141e0a7`, `9f274a4b`,
  `47ed617b`), no door. Its sixth (`65f9ed0e`) gives a world with no sea a ground of its own (`ClimateFacts.ground`, by `ground_of`: the average ground's
  height; 0 with a sea), `high(c)` the height over it: **the weather measures heights from the same ground** (warmth by height, the air's pressure; weather 13).

## What the weather needs, and where it comes from

| The weather needs, by place | What the map has | Made by |
|---|---|---|
| Warmth and rain by season | the four moments (`Climate.seasons`, `Climate.rains`) | kept, weather 1 |
| What its sun and air could evaporate, by season | `year.rs`:502-513, averaged, then dropped | kept, weather 1 |
| Where it lies in the circulation: its latitude from the rain belt, by season | `year.rs`:293 | kept, weather 1 |
| The wind's way at the ground by season, sea cells too | the sweep's ways (`year.rs`:296-300), land cells only | kept and widened, weather 1 |
| How far its windward sea is, by season | `swept` (`year.rs`:371) | kept, weather 1 |
| Its class; its sea's gyre warmth and side; its coast's fog, warmth, passing storms, winter rain and mildness | `year.rs`:523; `currents.rs`:93-206 | kept, weather 1 |
| The rings' latitude through the year | `jet_at` (an Earth's at 52.0° [D]) and the belts' swing | kept, weather 1 |
| **Wind speed** at 10 m, by season | none, though 4.7-4.8 asks for one | a new rule, weather 1b |
| **Cloud by layer** (low, middle, high, towering), by season | one cloud a year, from the rain, read by the evaporation alone (`year.rs`:500) | a new rule in its place, weather 1b |
| **The storm belts' strength**, by season | one strength all year | a new rule, weather 1b |
| **Each sea cell's cyclone potential**, by season | none: `storms` raises the solstice rain of warm coasts with sea to their east (`year.rs`:473-484): no sea cell, no basin, no season of their own | a new rule, weather 1b: the sea's warmth, 5° from the equator and a weak shear (part 02), the shear new to the map; without it a basin likely comes off Brazil, where the Earth has almost none (part 16's control) |
| **Thunderstorm potential, the day's swing, damp**, by season | none (the day's swing, 4.7-4.8's pass 3, is not ported) | new rules, weather 1b |

- **What it takes**: the kept list some 38 numbers a cell, 2.8 MB packed; with the new rules some 76 to 79, 4.9 to 5.0 MB [D], some 1.9 times the map's three
  cubes. **On the processor, in the weather's own table made with the world**, beside its quantiles; **never in `GlobeMap`**, which stays as it is (agreed with the
  climate's check, 2026-12-22). The card reads the weather map made from them (part 05).
- **Three files shared**: `world/src/map/year.rs` (`Climate`, `climate_of`), `currents.rs` and `making.rs` take the new fields here and the climate check's fixes
  there: whichever lands second rebases.

## Three clashes, settled

1. **The seasons' timing.** The map works its moments out on the solstices and equinoxes: its warmth answers the sun in size (`swings_in`) but not in time, so on a
   circular orbit both equinoxes are equally warm. The climate's check pairs each moment with the three-month season it falls in (June's with June to August), that
   season's middle some 25 days after it [D]; **the weather reads them the same way** (agreed 2026-12-22) and adds no lag of its own. Between them the year's course
   is two harmonics through the four seasons' means (the mean, the yearly wave's two terms and the half-year's cosine: all that four moments hold [D]), each wave
   raised by what a three-month mean takes from it (by 1/0.900 and 1/0.637 [D]), so that the curve's seasons give the moments back; rain never under nought, each
   season's mean kept. The real lag is some 29 days over land and 56 over the sea [W179] (the map's own time constants, 32 and 607 days, would give 29 and 86 [D]):
   the pairing's 25 days are near the land's. **The sea's extra month** shows first in the cyclones' season (the Atlantic's runs from June to November, its peak on
   10 September [W180]); it is the map's to add if the owner asks, and the climate's check tells the weather first. Autumn and spring differ in length by up to two
   months in places [W181]: the half-year's wave holds some of that.
2. **The storm tracks' latitude.** `jet_at` puts an Earth's jet, and its storm belt's rain, at 52.0° [D]; part 02 sized the rings at 45°. **The rings follow the map**:
   their latitude through the year is the storm belt's, by the same curve (on an Earth it swings some ±3.9° at sea and ±7.7° over land between the solstices [D]);
   their count, set once a world at the belt's mean latitude, stays. Which latitude is right, the weather's Earth check says ([part 16](16-the-weather-against-the-earth.md)):
   if the map's is wrong, `jet_at` is mended, and the rain and the lows move together.
3. **Cloud.** The map's one cloud follows the rain (`0.2 + 0.35 min(rain / the world's mean, 2)`, less where dry, half its fog more): some 0.13 under a subtropical
   high, from 0.54 at 65° to 0.26 at 85° over the polar seas [D]. There the Earth has its decks, in places over half the sky in the year's mean on cool subtropical
   seas [W182], and 71 to 78 % over Arctic sea ice ([part 03](03-real-weather-the-place.md)): the weather's targets are the opposite of the map's. **One cloud rule,
   by layer and season, made in the map** (weather 1b), takes its place: the evaporation reads the sky the weather draws, and the climate's check scores it, from
   above against ISCCP-H and from below against Warren and Hahn's atlas.

## Where the two overlap

- **Rain on slopes**: the map's rain already climbs slopes and dries past ranges (`year.rs`:150-156, 464, 470); the weather's lift is a departure from its cell's mean
  ([part 04](04-the-model.md)), and that mean is the stored rain, smoothed over 3 × 3 cells (`making.rs`:154-168): no slope gets it twice.
- **A cyclone's rain, once**: the map adds up to 40 % to the solstice rain of warm coasts. With each sea cell's cyclone potential by season (weather 1b) that share moves to
  the cyclones' own season, and the weather's cyclones bring it: the cut gives them their share of a place's rain, never more on top of it. On the Earth they bring 8
  to 9 % of the season's rain over the North Atlantic, 11 % over the north-west Pacific, 5 % over the north Indian ocean, some 55 % near Baja California and on parts
  of Australia's coast, 35 to 40 % near Taiwan [W183].
- **Winter storms over the sea**: the map's belts rain alike all year, and over land each season by its warmth, so summer is wetter; the lows are stronger in winter.
  Cut to that, the weather would thin its winter storms at sea: the belts' strength by season (weather 1b, from the four moments' fall of warmth across the jet) is
  read by the rain and the lows alike.
- **One wind** (weather 1): the sweep's ways by season, sea cells too, with its speed, in place of `Winds::at`, which knows only the latitude: the monsoon's turn is in
  the one wind that the grass, the sound and the glint read.
- **Inland seas count as land** under 0.3 % of the sphere (1.53 million km² on an Earth; `water.rs`:111, `year.rs`:121-123): on the climate check's Earth the Black
  Sea alone, so no lake snow and no steam fog there (the Red Sea, the Baltic, the Persian Gulf and Hudson Bay stay open to the ocean on its cells [D]). The
  climate's rule, for its check to settle.

## What the weather inherits from the map until it is mended

The climate's check, first scored on 2026-12-22, then through its fixes on its branch (seeds 0 to 4, as its commits of that day tell them): the world's mean and its
fall by latitude (`af0eac67`), the land's winters (`6141e0a7`), the subtropical highs and the belts' bend (`9f274a4b`), the seas' swing under the jets (`47ed617b`),
Antarctica's rain looked into (`80162741`). Each moves every world's averages, and so every world's weather, with no change in the weather:

| The map on the Earth | The weather drawn round it |
|---|---|
| The land 5.2 °C too cold at first, 1.9 after the second fix, its swing now right; Europe's winters 13 °C too cold at first, 5.5 after the second | too much snow, frost and lake snow; rain falling as snow |
| The deserts under the subtropical highs too wet: after the third fix the Sahara 4 times (15 before it), Arabia 10 (6 before it) | their days of rain several times too many |
| The continents' east sides 3 times too dry, 1.5 after the third fix (the south-east of the United States, East China, south-east Brazil); North India 10 times too dry; the Amazon's west half as wet as it is | their summer monsoons too weak, their storms too few |
| Sea ice too wide: at its most the Arctic's 23.3 million km² at first, 19.3 after the fourth fix, for 15.6; the Antarctic's 37.2, now 27.1, for 18.6; at its least 10.1 and 3.3 for 6.2 and 2.8 | polar lows, fog and the ice's cloud in the wrong places |
| The ice sheets' rain too wet inland and high, too dry on their coasts (East Antarctica 265 mm for 147, West Antarctica 196 for 381) | snow too often on the ice sheets' heights, too seldom on their stormy coasts |
| No lag of the sea's own | the cyclones' season some weeks early (above) |

The weather's Earth check shows them through the weather in its run on our map, and not in its run on the Earth's own climate ([part 16](16-the-weather-against-the-earth.md)).

## How it is held

- **The weather's seasonal means are the map's** (part 05's "its climate's share", widened): warmth, both rains, cloud by layer, wind and snow's share at sample places
  over long runs; a cyclone's rain counted once; the curve's seasons giving the four moments back.
- **Each new field scored on the Earth before the weather is cut by it**, by the climate's check, widened in weather 1b: the wind against SCOW at sea and NCEP R1 on land;
  the cloud by layer and season against ISCCP-H and Warren and Hahn; the storm belts' latitude and strength against NCEP R1's 2 to 6 day spread; cyclone births by basin
  and month against IBTrACS; the warmest month's date. The records are part 16's, each fetched with the owner's leave.

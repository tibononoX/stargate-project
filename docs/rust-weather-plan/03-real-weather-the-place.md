# 03. Real weather: the place's scale

Part of [RUST_WEATHER_PLAN](../RUST_WEATHER_PLAN.md). What a place gets from the systems of [part 02](02-real-weather-the-planet.md) and from its own ground: winds of the
day, fog, clouds, what falls, storms, gusts, and the climate's weather class by class. Sources `[W…]` in [part 14](14-sources.md); [M] and [D] as in part 02.

## 1. The day's own weather

- **Sea breeze** [W22, W23]: by day cool sea air flows onto the warm land, from some 2 to 3 hours after sunrise to sunset [M]; behind its front the air is
  8 to 11 °C cooler and damper; a line of cumulus (in the wet season cumulonimbus) along its front. **Its reach**, by the wind blowing off the land:
  some 50 km at 1.5 m/s, 12.5 km at 4.5, none past some 7 m/s [W23, D]; a wind onshore never lengthens it past its calm reach and drowns it by 2 to 4 m/s. Poleward of the
  latitude where `2Ω sin φ` equals the day's own `2π / day` (30° when the solar and sidereal days are near) it stays within some 100 km; nearer the equator it
  goes further [W23]. Two coasts' breezes meeting raise storms. **The land breeze** by night is much weaker [W22]. Lakes have their own, drowned by 3 to 5 m/s.
- **Slope and valley winds**, under clear skies when the systems' wind is under some 2 to 3 m/s (by 5 m/s aloft the night's flows are gone) [W24]: up the slopes by day at 1 to 5 m/s, down them by night at 1 to 4;
  up the valley from mid-morning at 3 to 10 m/s, down it from the evening; cold air pooled in the hollows at night, the lid broken 3 to 5 hours after sunrise.
- **Fog**: visibility under 1 km; mist, 1 km or more in damp air; haze, dry air under some 80 % damp. It forms when the air is within some 2.8 °C of its dew point
  [W25]; radiation fog is foretold from the night's least warmth against the dew point (the guide's 83 and 90 % are for sea fog over the Gulf of Mexico).
  - **Radiation fog**: a clear, long, damp night under a high; still air keeps it shallow, 1 to 3.6 m/s thickens it, more prevents it; **first in valleys and
    over wet ground**; it lifts into stratus after sunrise and goes from its edges inward, 1 to 4 hours after [W25, D].
  - **Advection fog**: damp air over a colder sea or land (cold currents, winter coasts), in winds of 1.5 to 4.6 m/s, more lifting it into stratus; it creeps
    inland with a late-afternoon sea breeze [W25].
  - **Steam fog** over lakes and rivers when the air is far colder than the water; **ice fog** at −29 °C and colder; **upslope fog**, stratus past 5 to 6 m/s;
    **valley stratus** under a winter high, thicker each night, for two weeks or more [W25].
- **Lake-effect snow**: downwind of at least some 100 km of open water along the wind [S], when it is 13 °C warmer than the air at some 1.5 km: bands along
  the wind, most of the snow within 40 to 80 km of the shore, late autumn till the lake freezes [W27, S].
- **Föhn**: in a range's lee when the wind crosses it: warmer by 9.8 °C a km less the moist rate on the way up, for each km of the windward rise that rained out: some 4.8
  as a rule, 6 in warm air, 3 or less in cold; 10 to 40 % damp, gusty; a wall of
  cloud on the crest, lenses downwind [W28, D]. **Rain shadows** and the windward's double rain: terrain 4.4.

## 2. Clouds

- **The ten kinds by height** (WMO's étages) [W29, W30]:

  | Étage | Kinds | Polar | Temperate | Tropical |
  |---|---|---|---|---|
  | High | cirrus, cirrocumulus, cirrostratus | 3 to 8 km | 5 to 13 km | 6 to 18 km |
  | Middle | altocumulus, altostratus (nimbostratus spans all three) | 2 to 4 km | 2 to 7 km | 2 to 8 km |
  | Low | stratus, stratocumulus, cumulus, cumulonimbus (towers into the high) | 0 to 2 km | 0 to 2 km | 0 to 2 km |

  On another world the middle and high étages scale with `z_T` (part 02, rule 6). **Cumulus bases** sit where rising air condenses, some **125 m higher per °C**
  between the air and its dew point at the ground [M]: low over damp ground, up to 2.75 km in dry air, thunderstorms' up to 3.5 km [W30].
- **How much sky they cover** [W31]: two thirds of the Earth (67 %); the sea 72 %, the land 55 %; least over the subtropical oceans' gyres, deserts and the ice sheets (the Arctic's sea ice is 71 to 78 % cloudy [S]);
  most in the rain belt, the "roaring forties" and the cold seas' stratocumulus. **Stratocumulus** covers 23 % of the ocean and 12 % of the land, 80 % of it at
  sea [W32]; the more stable the low air, the more of it.
- **The day's cycle** [W33]: twice as large over land as over sea. Fog, stratus and stratocumulus peak near sunrise and thin until the evening; **cumulus peaks just
  after noon**; **cumulonimbus in the late afternoon over land, in the early morning over the open sea**; bases highest from 15 to 21 h. Land has up to a fifth
  more cloud in the afternoon than in the morning [W31].
- **How long one lives**: a fair-weather cumulus some 10 to 30 minutes [M]; a single thunderstorm cell 30 to 60; in clusters a new cell some every 15 minutes
  [W47]; a supercell many hours [W41]; a mesoscale convective system 6 to 12 hours, unbroken rain over 100 km or more [W21, W47].
- **Which kinds come with what** [W29, W8; M]:

  | Situation | Sky |
  |---|---|
  | Fair weather | cumulus humilis, under a third of the sky; cirrus now and then |
  | A warm front coming | cirrus, cirrostratus (halo), altostratus (watery sun), nimbostratus (part 02) |
  | A cold front | a line of cumulonimbus, shelf cloud on its gust front, then cumulus and stratocumulus in clear cold air |
  | Unstable afternoon | cumulus mediocris to congestus, then cumulonimbus: calvus, then capillatus with its anvil (incus) at the tropopause, mamma under it, a cap (pileus) over a fast tower; altocumulus castellanus in the morning before |
  | Under rain | ragged scud (fractus, pannus); virga where rain dries before it lands |
  | Over and behind a range | a cap on the crest, lenses (lenticularis) in lines downwind in stable air and a strong wind across it, the föhn's wall |
  | Stable and damp | stratus, fog, stratocumulus under a lid |
  | Tropics | trade cumulus, cumulonimbus clusters, cirrus spread from their anvils |

## 3. What falls

- **How hard** (WMO, over 3 minutes) [W26]: drizzle under 0.1 mm/h slight, 0.1 to 0.5 moderate, over 0.5 heavy; rain (and hail) under 2.5 slight, 2.5 to 10 moderate, 10
  to 50 heavy, over 50 violent; snow (as water) under 1, 1 to 5, over 5. **How far one sees**: in snow, 1,000 m or more when slight, 400 to 1,000 m moderate, under
  400 m heavy [W26], some `1,000 × R^−0.57` m [D], though it varies tenfold with the kind of snow and is twice as far at night [S]; in rain 8 to 20 km at
  1 mm/h, some 0.5 km at 100 [S] ([part 08](08-wind-rain-snow-and-what-lies.md) works its own from the drops).
- **How often it rains** at a place = its mean rate over its rate while raining [D]: a mid-latitude place's 600 mm a year at under 1 mm/h is 7 % of the hours or more; a
  rain forest's 2,000 mm at 1.5 to 3 mm/h 8 to 15 % [S]; a desert's 50 mm, a few hours a year. Days with 1 mm or more: London (Kew) 31 %, Cairo some 1 % [W99]. **A day of rain here is 1 mm or more**
  (WMO's), the threshold the model is held to.
- **Drops** [W35, W37]: how many of each size falls off as `N₀ e^(−ΛD)`, `Λ = 4.1 R^−0.21` per mm (Marshall and Palmer) [W122]: half the water falls in drops over `3.67/Λ`,
  0.9 mm at 1 mm/h and 2 mm at 50, while the mean drop `1/Λ` is only 0.24 mm at 1 mm/h [D]; a drop of D m
  falls at `√(ρ₀/ρ) × (9.65 − 10.3 e^(−600 D))` m/s: 2 at 0.5 mm, 4 at 1, 6.5 at 2, 9 at 5 [W35]. **On another world** [W37]: the largest drop goes as `g^−½` and does not
  depend on the air (bigger drops in low gravity); big drops fall as `g^¼ / √ρ_air` (slower in thick air).
- **Snow, graupel, hail** [W36, W38]: single crystals 0.3 to 0.6 m/s, flakes of 1 to 14 mm 0.5 to 1.4; graupel 0.8 to 2.4; hail 4 to 11 m/s under 25 mm, 11 to 18 up to 44
  mm, 20 to 32 up to 100, over 45 beyond. Hail needs a strong updraft with liquid water in it: cumulonimbus, mostly over mid-latitude lands in spring and summer, rare
  in the deep tropics; severe from 25 mm; a swath up to 16 by 160 km.
- **Which kind**: rain or snow by the logistic of [3.13](../terrain/3.13-snow.md) (half and half near 1 °C); snow that melts in a warm layer aloft and falls into a cold one
  at the ground gives freezing rain (a shallow cold layer: glaze) or ice pellets (a deep one); a partial melt, wet snow or sleet [M]. Freezing rain lies on a
  warm front's cold side in winter, in a cold valley under a mild sea wind. **An ice storm** is glaze of 6 mm or more [W39].

## 4. Thunderstorms and lightning

- **How many**: some 2,000 storms at any moment on the Earth [W40]; **44 ± 5 flashes a second, some ten times likelier over land than sea** [W42, W45]; a quarter reach the
  ground [W44]. The sea's flashes are rarer but twice as bright, their ground strokes twice the current [W45]. Most lightning lies near mountains; the world's
  hottest spot has its storms at night [W43].
- **When**: over land from mid-afternoon to evening (later on wide plains, where storms merge into night-long systems), at sea near dawn [W33, W40].
- **A flash** [W44]: 3 to 5 strokes (1 to 26), dark gaps of tens of milliseconds between them (the flicker); a third to a half carry a glow for 40 ms and more; positive
  flashes, a tenth of the ground strokes, single and strong, in dying storms, winter storms and the rain trailing behind a line.
- **Thunder**: 3 seconds a km; heard to some 16 km as a rule, up to 40 km in quiet air; a far flash rumbles for tens of seconds [W40, W149].
- **Kinds of storm** [W41, W47]: a single cell, 30 to 60 minutes, moving with the wind at 5 to 7 km; a cluster, a new cell each 15 minutes on its right or right rear;
  a squall line hundreds of km long for hours; a supercell where the wind turns and strengthens with height (mid-latitude spring), with most of the big hail.
- **Their outflow**: a gust front ahead of the rain (a shelf cloud, dust), several °C colder, gusts of 15 to 30 m/s [M]; now and then a microburst under 4 km across, its
  damaging winds 2 to 5 minutes and up to 75 m/s, or a macroburst, 5 to 20 minutes and up to 58 m/s, seen as a foot of rain or dust [W46].
- **Flash rates**: 1 to 10 a minute at an ordinary storm's height; a severe one over 60, some 500 [S].

## 5. Wind

- **What it does** (Beaufort) [W48]: calm under 0.3 m/s; leaves rustle from 1.6 (to 3.3); leaves and twigs always moving 3.4 to 5.4; dust and paper raised,
  small branches move 5.5 to 7.9; small trees sway, wavelets on lakes 8.0 to 10.7; large branches move, wires whistle 10.8 to 13.8; whole trees move, walking is
  hard 13.9 to 17.1; twigs break off 17.2 to 20.7; damage 20.8 to 24.4; trees uprooted 24.5 to 28.4; a hurricane from 32.7. Waves at sea from 0.1 m at 1 to 2 m/s to 9 m at 25 to 28, building over hours.
- **Gusts** last under some 20 s, a squall minutes [W49]. **Gust factor** (the 3-second gust over the 10-minute mean): 1.23 at sea, 1.38 on a coast with the wind off
  the sea, 1.52 with it off the land, 1.66 over open land inland, more in convection [W59]. **Turbulence** at 10 m: the wind's spread 12 % of its mean over sea,
  19 over open land, 28.5 over woods and suburbs, 43 in a city's heart; its eddies 40 to 100 m long there (`L = 300 (z/200)^α` m) [W59].
- **Mean winds**: trades 5 to 8 m/s; westerlies under a jet 10 to 13 at sea; the day's own winds 1 to 10 (section 1); stronger in a low's tight middle and behind a
  cold front; weaker in thick air (part 02).

## 6. Extremes

- **Blizzard**: wind of 16 m/s or more with falling or blown snow, visibility 400 m or less, for 3 hours at least; a ground blizzard from blown snow alone [W39].
- **Haboob**: a wall of dust raised by a storm's outflow over dry land: up to some 2 km high, advancing at up to 70 km/h, winds of 35 to 100 km/h, an hour to six;
  walls up to 100 km wide [W50]. A dust storm brings the visibility under 1 km, a severe one under 200 m; dust lifts from loose ground at some 6 to 8 m/s [M].
- **Records, the caps on an Earth-like world** [W51]: 305 mm of rain in an hour, 1,825 in a day; a gust of 113.2 m/s; a hailstone of 1.02 kg; pressure from 870 to
  1,084 hPa; a flash 829 km long, one 17.1 s long. On others, rain scales with the air's water, wind with its thinness.

## 7. The climate's weather, class by class

Mostly [M], the Earth's as known; what was read is marked.

| Class | The warm or wet season | The cold or dry season | Its mark |
|---|---|---|---|
| Af | cumulus by late morning, cumulonimbus and short heavy showers from mid-afternoon over land, clear nights, valley fog at dawn; at sea storms near dawn [W33] | the same | thunder on 100 to over 200 days a year (251 at Tororo, Uganda [S]) |
| Am | as Af, heavier: the monsoon's burst and breaks | a short dry season, hazy | breaks of 1 to 3 weeks |
| Aw, As | as Af | clear and hazy (dust, smoke), a large daily swing, a dry trade wind | squall lines at the seasons' turns; easterly waves [W15] |
| BWh | clear (10 to 30 % cloud [W31]), dust devils by afternoon, haboobs where storms reach the edge [W50] | mild, clear, a rare trough's rain, frost on clear nights | rain on a few days a year; virga, flash floods |
| BWk | hot, clear | cold, clear, windy, blown dust and snow | the largest swings |
| BS | afternoon storms, hail on high plains, dry lines [W8, W38] | fronts, föhn warm spells, blizzards on the plains [W39] | hail |
| Csa, Csb | months of clear dry high; on cold-current coasts a morning sea of stratus and fog that burns off [W25] | fronts every few days, 8 to 15 rain days a month | dry hot wind off the land; fire weather |
| Cfa | damp heat, afternoon storms; tropical cyclones late in summer on east coasts [W16] | fronts and lows, cold outbreaks, ice storms at its poleward edge | squall lines |
| Cfb, Cfc | fronts every 2 to 4 days, showers behind cold fronts, few storms | gales in the storm track, overcast and drizzle, fog under highs | rain on 150 to 200 days a year on windward coasts |
| Cwa, Cwb | monsoon rain, afternoon storms on highlands | dry, sunny, frost on highlands | the monsoon's onset |
| Dfa, Dfb | storms, fronts, heat waves under blocks [W12] | snowstorms, blizzards on open plains, lake-effect snow [W27], cold clear highs | ice storms; cold spells under blocks |
| Dfc, Dfd | long days, showers | a steady cold high: clear, calm, deep lids, ice fog under −29 °C [W25] | the coldest clear nights |
| Dw | summer monsoon rain | very dry, clear, bitter | |
| ET | low cloud, coastal fog and drizzle, wind, snow in any month | dark, windy, blowing snow | |
| EF | winds down the ice, clear, cold | the same | whiteouts in blown snow |

**Height, the sea, the latitude**: mountains raise the day's first cumulus and storms before the plains, and most lightning lies near them [W43]; a belt where the cloud
base meets the slopes (cloud forest, 1 to 3 km in the tropics, terrain 4.8); caps and lenses; föhn in the lee. Near the sea the day's swing and the clouds' daily
cycle are halved, storms come at night, fog by advection; inland, radiation fog. Clouds stand lower towards the poles [W29]; polar lows (100 to 500 km across,
3 to 36 hours) over open water in cold outbreaks [S].

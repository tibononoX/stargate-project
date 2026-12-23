# 02. Real weather: the planet's scale

Part of [RUST_WEATHER_PLAN](../RUST_WEATHER_PLAN.md). The science the model stands on, as rules with their figures, for any world: the Earth is the blueprint for the rules, never
a map. Sources `[W…]` in [part 14](14-sources.md); **[M]** marks a figure from textbooks not read again here, **[D]** one worked out from those beside it.
Researched 2026-12-22. **Already in our docs, not repeated**: the climate's belts, jets, trades and westerlies, rain shadows, the rain belt's reach, the
day's swing, cold coasts and their fog, where tropical cyclones may form, locked worlds' warmth ([terrain 4](../terrain/4-climate.md),
[4.7-4.8](../terrain/4.7-4.8-climate-map.md)); rain or snow, snow's depth and melt ([3.13](../terrain/3.13-snow.md)).

**Where our docs were thin or wrong**, found by this research:

1. **The weather's period** is the storms' length over their speed, not a count of days: some 4,000 km at 40 to 50 km/h, 3 to 4 Earth days. On another world
   the length goes as 1/spin, so in the world's own days it stays near 3 to 4 (rule 2).
2. **Fronts and cyclones stop much sooner** than the 100 days of terrain 4's pass 4: weather systems stop carrying the heat below some 0.2 of the Earth's spin (a day of
   some 5 Earth days) and a world turning once in 10 Earth days or more is "all tropics" [W1, W2]. The 100 days are the threshold of the day side's cloud deck on a locked
   world (terrain's [S59](../terrain/sources.md)), another thing.
3. **The number of jets** is bound to a model: our formula gives 2 a hemisphere at a 6-hour day, another model 3 [W1]. The range is kept, not one answer.

## 1. The circulation, from the spin, the size and the air

1. **How big a storm is.** The deformation radius `L_D = N H / f` (the air's stability N, its depth H, `f = 2Ω sin φ`) is some 1,000 km at mid-latitudes on the
   Earth: a cyclone's size [W53]. The storms that grow fastest from the contrast of warm and cold air are some 4,000 km long on the Earth, and that length goes as
   `1/Ω` [W1, W2]. So: **wavelength `λ = 4,000 km × Ω_E/Ω`** (× `N H` against the Earth's where the air differs), a cyclone a quarter to three quarters of
   it across (1,000 to 3,000 km on the Earth) [M]. The Earth has 5 or 6 lows round a latitude, some 4,700 to 5,700 km apart at 45° [W175]: the rings of part 04
   take `λ` as the 4,000 km × `Ω_E/Ω` of fastest growth since 2026-12-23 (6 at the map's 52°, 7 at 45° [D]); they took 5,000 km, which gave too few lows ([part 18](18-the-check-of-2026-12-23.md), 1.2).
2. **How often weather changes.** At a place the period is `P = λ / c`, c the steering wind: 4,000 km at 40 to 50 km/h is 3.3 to 4.2 days on the Earth [D, W1, W8].
   Since λ goes as `1/Ω` and c stays, **P is some 3 to 4 of the world's own days** on any world that has fronts.
3. **Storminess by the spin**: weather systems carry the heat poleward on worlds turning faster than some 0.2 of the Earth [W2]; slower, the mean overturning does and
   the world is tropics everywhere past some 10 days [W1]. **`s = clamp((Ω/Ω_E − 0.1) / 0.15, 0, 1)`**: full under a turn of some 4 Earth days, two thirds at
   5, none past 10 [D]. **The spin is the body's own turn** (`Spin.hours`, `retrograde`), drawn apart from the game's day (`Day.minutes`, which moves the sun):
   10 to 60 hours for most worlds, full storminess; **100 to 250 Earth days for some 5 % of free worlds**, half of them turning backwards: no jets, tropics
   everywhere (`jet_count` 0, `tropics_of` 90°), no storminess; a locked world's and a giant's moon's turn is their orbit (section 4).
4. **Storminess by the air**: more air, a smaller contrast between the equator and the poles, weaker storms [W2, W5]: **`× 1 / (1 + 0.35 p)`**, p in bar [D] (terrain 4's
   own factor). Venus's ground wind is 0.3 to 1 m/s; Mars's 2 to 10 m/s, 17 to 30 in a dust storm [W7].
5. **Jets**: one eddy-driven jet a hemisphere on the Earth, three at four times its spin [W1]; terrain 4's `n` stands, a fast spinner allowed one more. **The storm tracks lie under
   them** (`jet_at`).
6. **How tall the weather is**: in every thick atmosphere of the Solar System the tropopause lies near 0.1 bar, above which the air lets its own heat out [W6]. So the
   weather fills **`z_T ≈ H ln(p_s / 0.1 bar)`**, `H = R T / (M g)`: some 17 km in the Earth's tropics [D]. That 0.1 bar holds in the rain belt; poleward the
   tropopause falls with the warmth, to some 9 km at 50° and 6 to 8 km at the poles on the Earth (some 0.25 to 0.3 bar) [M], so **`z_T(φ)` has a latitude
   term**. Every cloud top below scales with it; cloud bases do not (they follow the air's damp, [part 03](03-real-weather-the-place.md)).
7. **Tilt**: the seasons (terrain 4); the winter hemisphere's tropical cell is much stronger than the summer's [W1]; **storms are strongest in the winter hemisphere**,
   where the contrast is [M], smoothly with the year's phase.
8. **Gravity and size**: the scale height goes as `1/g`, and every height of weather with it; a denser world of the same size has a larger contrast and stronger
   eddies [W2].

## 2. The middle latitudes: lows, fronts, highs, blocks

- **Air masses** take their source's warmth and water and change over what they cross: continental arctic and polar (cold, dry), maritime polar (cold, damp),
  maritime tropical (warm, damp), continental tropical (hot, dry) [W9]. One can hold a place for days to months [W8].
- **The wave cyclone** (the Norwegian model) [W8, W9]: a stationary front; a wave on it where a trough passes aloft; a warm front ahead and a cold front behind;
  the cold catches the warm (occlusion); the low, cut off from warm air, fills. They travel west to east along the front (east to west on a world spinning
  backwards) and live from a few days to over a week [W8]: **2 to 6 days** on the whole [W10].
- **How many**: some 37 at any moment between 30 and 70° S [W10]; some 234 significant ones form each northern winter [W10]. At the heart of the winter storm
  tracks a place is inside one up to 30 to 35 % of the time, 15 % in a secondary track [W11].
- **How deep**: a "bomb" deepens 24 hPa in 24 h at 60°, scaled by `sin φ / sin 60°` [M]; bombs fall under 980 hPa, the deepest 900 to 920 [W10].
- **The warm front** [W8, W13]: moves at 16 to 40 km/h; its slope some 1 in 100 to 300, 150 to 200 fitting the measured sky best. Its surface lies that many
  times its height ahead of the front at the ground, so it is seen coming: **cirrus at 8 to 10 km some 800 to 2,000 km ahead, then cirrostratus (the sun's halo)
  600 to 1,600 km, altostratus (the sun as through ground glass) 300 to 1,200 km, nimbostratus and steady rain from up to some 500 km ahead** [D]: the first
  cirrus 0.8 to 5 days before, the rain 12 to 30 hours before, light to moderate, 1 to 4 mm/h [D, M]. On its passage it gets warmer, the pressure levels off, the wind veers (northern hemisphere of a forward spinner).
- **The cold front** [W8]: moves at 40 to 48 km/h, the worst up to 97; steep, some 1 in 50; a band tens of km wide passing in one to three hours: gusts, heavy
  showers (10 to 50 mm/h for minutes), maybe thunder and hail, several °C colder in an hour; then clearing, cumulus and showers in the cold air, **the best
  visibility of the cycle**. Over stable warm air, overcast and rain behind it instead.
- **The occluded front**: the warm front's weather, then at once the cold's; **a stationary front**: days of mixed weather; **a dry line** (damp sea air against
  desert air on a continent's plains): it moves on in the afternoon and back at night, severe storms on its damp side [W8].
- **Highs**: sinking air; clear, or a flat stratocumulus under the lid; light winds; cold clear nights with dew, frost and fog at dawn (part 03).
- **Blocks**: a high (or low) that stands, most often in spring, over the eastern oceans and some lands [W12]; heat waves in summer, cold spells in winter,
  droughts; lows go round it or die against it. **5 to 30 days, spread exponentially, mean 9 (10 in winter)**: most last 5 to 10; some 15 to 30 % of winter days
  blocked in their favoured sectors (the Atlantic some 20 %, Europe 30, the western Pacific 15, the eastern 18) [W174].

## 3. The tropics

- **The rain belt** follows the sun (terrain 4.7): within some 10° of its mean place, two wet seasons a year; further out they merge into one [W20]. **Its rain is
  convective, short and heavy**: some 40 % of its rates are over 25 mm/h [W20].
- **Trade-wind skies**: cumulus with bases near 500 m, tops held under the trades' lid at 1.5 to 4 km (some 2 km and 8 % of the sky in one Atlantic campaign,
  to 4 km in another [S]), a shower now and then; 10 to 30 % of the sky and trades of 5 to 8 m/s [M].
- **Monsoons**: the onset comes as a burst (Kerala's on 1 June, give or take a week [S]); the wet season has breaks of a week or more between its active spells [M].
- **Easterly waves**: every 3 to 4 days in the tropical summer, 2,000 to 2,500 km long, westward at 7 to 10 m/s; a day of showers and cumulonimbus, then clearing.
  They start some 60 % of the Atlantic's tropical storms and 85 % of its major hurricanes [W15, W18].
- **The intraseasonal wave** (Madden and Julian): an eastward wave of cloud, rain and wind round the tropics in 30 to 60 days, over seas warmer than 28 °C, at 4 to 8
  m/s; wetter and stormier for two to three weeks, then drier, and the cyclones and the monsoon's spells follow it [W19].
- **Tropical cyclones**:
  - **Where**: sea at 26.5 to 27 °C or more through some 50 m; damp air at 3 to 6 km; at least 5° of latitude (some 556 km) from the equator; wind shear under some 10
    m/s; a disturbance to start from. Needed, not enough: most disturbances that have them come to nothing [W15, W16, W52]. Our map's `storms`
    (`year.rs`:473-484) only raises the solstice rain of warm coasts with sea to their east: no sea basin, no season, nothing kept. Weather 1b makes each sea
    cell's cyclone potential by season ([part 15](15-the-weather-on-the-climate-map.md)).
  - **How many**: some 85 tropical storms a year on the Earth, 45 of them hurricanes; 72 % in the northern hemisphere [W14]; the western Pacific some 25 [S]; on average one or two at once [D].
  - **When**: late summer and early autumn of each hemisphere, each basin its own season [W14, W16].
  - **How big**: where the wind dies out, a median radius of 423 km, spread log-normally (168 km); gales out to a median 197 km; a size scaling with the
    potential intensity over `f` comes from theory and fits the measured sizes worse [W17], so the model takes at most `Ω_E/Ω` for the whole world [D]; the eye 32 to 64 km across, calm; the eyewall 16 to 32 km from the centre; then rain bands, heavier and longer towards
    the middle [W16].
  - **How strong**: a depression up to 61 km/h, a tropical storm from 63, a hurricane from 119, the five categories up to 252 and more [W16].
  - **Their way**: west with the trades at some 5 m/s, then poleward and east into the westerlies after 3 to 7 days, faster after turning; from about a day to
    over a month, the record 36 days, about a week as a rule [M, S]; weakening fast over land. Their rain is hundreds of mm a passage, the world's record 1,825 mm in a day [W51].

## 4. Worlds unlike the Earth

| World | Its weather |
|---|---|
| **Locked to its star, turning in over 20 days** | Rising air and strong convection under the star; a thick cloud deck over the whole day side, flow from day to night, a clear night; the same storm under the star for good [W3] |
| **Locked, 5 to 20 days** ("Rhines" regime: the deformation radius larger than the planet, the Rhines length smaller) | The same, plus jets at mid-latitudes, strong winds aloft and vortices that come and go at mid-latitudes and the poles: the only locked world with weather that changes [W3] |
| **Locked, under 5 days** | Weak convection under the star; banded clouds carried east of it; clear air just west of it [W3] |
| **A giant's moon** | It turns once an orbit (days): a slow or "Rhines" world, broad cells, little change from day to day; once a day the giant's eclipse: the air a few °C cooler (up to some 5 under a total eclipse on the Earth), the wind stilled, the cumulus gone, dew, frost or fog where the air was near saturation (terrain 4.6) [W173] |
| **A slow spinner, free** (100 to 250 days a turn) | No jets, tropics everywhere: broad disturbances moving with the mean wind, convection under the sun (part 04) [W1, D] |
| **Thin, dry air** (a Mars) | The day's swing and dust: dust devils by the afternoon, plumes over 800 m tall; regional dust storms (17 to 30 m/s) each year when nearest the star, one over the whole world every three of its years on average; snow of water evaporating before the ground, snow of its own air over the winter pole [W7, W172] |
| **Thick air** (a Venus) | Ground winds under 1 m/s; a deck over the whole world; little weather at the ground [W7] |
| **Another liquid** (methane) | The same rules by the liquid's own numbers: larger drops in low gravity, falling slower in thick air (part 03) [W37]; on a Titan drops to some 9.5 mm falling at 1.6 m/s, rain rare and near the equinoxes, clouds over the summer pole [W171] |
| **No air** | No weather |

**What the spin and the air change, in one place**: the storms' size and period (rules 1 and 2), whether there are fronts at all (3, 4), how many storm tracks (5), how tall the
clouds stand (6), which hemisphere storms more (7); the sea breeze's reach, the day's cycle stretched over the world's own day, the night's length for fog
([part 03](03-real-weather-the-place.md)).

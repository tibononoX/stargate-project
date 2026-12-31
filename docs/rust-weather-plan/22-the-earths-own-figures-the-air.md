# 22. The Earth's own figures: its warmth, its wind, its rain, its cyclones

Published figures only, gathered on 2026-12-30 (no record downloaded): what `world/tests/earth/weather.rs` is read against. They are an Earth's with industry: no smog, no city's warmth and no aircraft's trails are copied from them ([part 12](12-phases.md), "No civilisation on its worlds").

Marks: **[R]** read on the page or paper. **[R*]** read from a plotted curve's own points. **[F]** read off a figure by eye. **[S]** seen only in a search summary: check before a test hangs on it. **[D]** derived here from [R] numbers. **[N]** not found. "Section 5" and later are in [part 22](22-the-earths-own-figures-the-air.md), 1 to 4 in [part 21](21-the-earths-own-figures.md).

## 5. Temperature

### 5.1 SD of daily mean temperature, °C [F, ±1]
Hamal & Pfahl 2025, ERA5 land: https://wcd.copernicus.org/articles/6/879/2025/ . Whether the seasonal march was taken out was not found in the text.

| | DJF | JJA |
|---|---|---|
| Alaska, N Canada | 9–10+ | 3–5 |
| Central Canada | 8–10 | 3–5 |
| N United States | 6–8 | 2–4 |
| SE / W United States | 5–6 / 3–4 | 2–4 |
| W Europe | 3–4 | 3–4 |
| E Europe | 5–6 | 3–4 |
| W Russia, Scandinavia | 6–8 | 3–4 |
| Siberia | 7–10 | 4–5 |
| China | 3–5 | – |
| Sahara | 3 | – |
| Tropics | <1–2 | <1–2 |
| N Argentina | – | 4–5 |
| Australia | 2–4 | 2–3 |

In the text [R]: tropics 1–4, SH extratropics 2–8, NH mid and high latitudes ≥4 in DJF and 2–6 in JJA. SD of the day-to-day change: Canada, N US, Siberia 4–6 in DJF, Europe 2–3, tropics 0–1; JJA 1–3 [F]. Lag-1-day correlation 0.7–0.9 in the extratropics and Sahara, 0.4–0.6 in equatorial rain forest [R]. Over oceans: [N].

### 5.2 SD of the daily maximum within a month, stations worldwide, dry days
GWGEN's fit (7.3) [R]; values [D], ±0.5 since its printed coefficients are rounded.

| Mean daily maximum | −30 °C | −20 to −10 | 0 | 10 | 20 | 30 |
|---|---|---|---|---|---|---|
| SD | 6.9 | 6.4 | 4.7 | 4.9 | 4.5 | 3.8 |

### 5.3 Range between day and night

Zonal, land and sea together, °C, MERRA2 1980–2016 (a reanalysis, not stations): mean daily maximum less mean daily minimum [R*, D], same E3SM folder as 2.1, `MERRA2/`

| | 60S | 50S | 40S | 30S | 20S | 10S | 0 | 10N | 20N | 30N | 40N | 50N | 60N | 70N |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| DJF | 1.3 | 1.8 | 2.1 | 3.9 | 3.4 | 2.1 | 2.1 | 4.2 | 5.3 | 6.7 | 6.0 | 6.0 | 5.7 | 5.0 |
| JJA | 3.4 | 2.1 | 2.2 | 3.7 | 4.3 | 3.1 | 2.0 | 2.7 | 4.5 | 6.7 | 7.1 | 7.6 | 6.4 | 4.7 |

- Cloud (with wet soil and rain) cuts the range by 25–50 % against clear days over most land, ~6,500 stations (Dai, Trenberth & Karl 1999) [S].
- Canadian Prairies, warm season: a nearly clear day ends ~2 °C warmer than it began; 69 % of fully overcast days have >1 mm of rain; snow cover takes ~10 °C off (https://www.frontiersin.org/articles/10.3389/feart.2016.00001/pdf) [R].
- Range in °C for clear and overcast days, and by climate: [N].
- Cold front: up to 30 °C at the extreme (Wikipedia) [S]. The ordinary fall: [N].

## 6. Wind

| 10 m wind | Value | Source | Mark |
|---|---|---|---|
| Mean, sea / land stations | 6.64 / 3.28 m/s | Archer & Jacobson 2005, https://web.stanford.edu/group/efmh/winds/global_winds.html | [S] |
| Southern Ocean belt, year | over 10 m/s in a large part | NOAA blended sea winds 1995–2005, https://ams.confex.com/ams/pdfpapers/160288.pdf | [R] |
| Subpolar N Atlantic and N Pacific, year | over 9 m/s | same | [R] |
| Gulf Stream and N Atlantic Current | over 10 m/s | same | [R] |
| Over **20** m/s, Cape Farewell (the windiest) | >16 % of the year, >25 % of winter | Sampe & Xie, https://iprc.soest.hawaii.edu/newsletters/newsletter_sections/iprc_climate_vol8_1/mapping_seawinds.pdf | [R] |
| Over 20 m/s, Gulf Stream in winter | 16 % on a warm meander, 2 % on the cold side | same | [R] |
| Over 20 m/s, tropics | hardly anywhere above 1 %; E of Taiwan in summer 2–3 % | same | [R] |
| Weibull shape from mean and SD | k = (mean / SD)^1.086 | Liu 2008 | [S] |
| Wind on wet / dry days, land | 1.09 / 0.94 of the month's mean | GWGEN (7.3) | [R] |
| Lag-1-day correlation of √wind, land | 0.67 | GWGEN | [R] |
| SD of the daily mean wind, land, dry days | 1.4 / 1.9 / 2.6 m/s at mean 2 / 4 / 6 | GWGEN | [R], values [D] |
| Same, wet days | 1.2 / 1.8 / 2.4 m/s | GWGEN | [R], values [D] |

Zonal wind aloft, m/s, MERRA2 1980–2016, west wind positive [R*] (same folder as 2.1, `MERRA2/`)

| | 60S | 50S | 40S | 30S | 20S | 10S | 0 | 10N | 20N | 30N | 40N | 50N | 60N | 70N |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 850 hPa DJF | 7.5 | 12.9 | 7.5 | −0.7 | −4.1 | −1.5 | −3.7 | −7.3 | −3.2 | 3.8 | 6.5 | 5.1 | 2.8 | 1.2 |
| 850 hPa JJA | 9.2 | 11.4 | 9.2 | 3.5 | −3.7 | −6.9 | −3.6 | 0.0 | −2.8 | −0.2 | 2.7 | 3.7 | 1.5 | 1.6 |
| 200 hPa DJF | 17.5 | 29.8 | 27.4 | 20.9 | 8.3 | 0.6 | 2.7 | 9.4 | 26.4 | 42.9 | 31.4 | 19.1 | 12.7 | 8.8 |
| 200 hPa JJA | 23.7 | 27.8 | 31.3 | 42.0 | 26.7 | 5.0 | −5.3 | −7.3 | −0.2 | 7.6 | 20.9 | 17.6 | 8.6 | 6.6 |

10 m zonal means by latitude, share of time over 17 m/s, regional k, spread of the trades: [N].

## 7. Rain

### 7.1 Zonal mean, mm a day, land and sea, GPCP v2.3 [R*] (same folder as 2.1, `GPCP_v2.3/`)

| | 60S | 50S | 40S | 30S | 20S | 10S | 0 | 10N | 20N | 30N | 40N | 50N | 60N | 70N |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Year | 2.9 | 2.8 | 2.9 | 2.3 | 1.9 | 3.3 | 4.0 | 4.6 | 1.9 | 2.1 | 2.8 | 2.5 | 2.3 | 1.3 |
| DJF | 2.6 | 2.7 | 2.5 | 2.4 | 3.1 | 5.1 | 4.3 | 2.4 | 0.9 | 2.0 | 3.3 | 2.6 | 2.3 | 1.3 |
| JJA | 2.7 | 2.8 | 3.4 | 2.2 | 1.0 | 1.8 | 3.3 | 7.0 | 3.0 | 2.3 | 2.4 | 2.6 | 2.4 | 1.4 |

### 7.2 Days and amounts

- Days with <0.1 mm: **54 %** of the world's days on a 1° grid, GPCP 1996–2015; 47 % by TRMM in the tropics, where GPCP has 56 % (Pendergrass & Deser 2017, https://staff.cgd.ucar.edu/cdeser/docs/pendergrass.climatological_daily_precip.jcli17.pdf) [R].
- Most of the world's rain falls on days of about 18 mm; the commonest rainy day has 5.5 mm; a second peak of 22 mm a day at 3.5S (same) [R].
- **A grid cell is wet far oftener than a station**: about 0.52 of days on a grid against 0.1–0.2 at stations, heavy days 11 against 22–24 mm (Sun 2006, https://www.image.ucar.edu/idag/Papers/Sun_etal_Rain.pdf) [R]. Score a point against a point.
- Share of JJA days with 1–10 mm at stations: N high latitudes 20–30 %, US ~10 %, Asian monsoon 20–30 % (same) [R].
- mm per wet day at stations with a ≥1 mm count: section 1. Range: Punta Arenas 4.5, Berlin 5.3, London 5.5, Reykjavik 5.7, Wellington 10.3, Bergen 12.4, Manaus 15.6, Darwin 19, Lagos 20 [D].
- Wet-day share by latitude, land and sea apart: [N].

### 7.3 Rules fitted to stations all over the world: the best check of day-to-day chance
GWGEN weather generator (Sommer & Kaplan 2017, fitted on GHCN-Daily and cloud reports, month by month): https://gmd.copernicus.org/preprints/gmd-2017-42/gmd-2017-42-manuscript-version5.pdf [R]. *f* = share of wet days in the month.

- P(wet | wet) = 0.2549 + 0.7451 f
- P(wet | wet, dry before) (pattern wet-dry-wet) = 0.8463 f; P(wet | two dry days) = 0.7240 f
- Wet-day amounts: a gamma curve, shape 0.792, scale 1.262 × the mean wet-day amount, with a heavier (Pareto) tail on top.

| f | 0.05 | 0.1 | 0.2 | 0.3 | 0.4 | 0.5 | 0.6 | 0.7 |
|---|---|---|---|---|---|---|---|---|
| P(wet after wet) [D] | 0.29 | 0.33 | 0.40 | 0.48 | 0.55 | 0.63 | 0.70 | 0.78 |
| P(wet after dry), balancing [D] | 0.04 | 0.07 | 0.15 | 0.22 | 0.30 | 0.37 | 0.45 | 0.52 |
| Mean wet spell, days [D] | 1.4 | 1.5 | 1.7 | 1.9 | 2.2 | 2.7 | 3.4 | 4.5 |
| Mean dry spell, days [D] | 27 | 13 | 6.7 | 4.5 | 3.4 | 2.7 | 2.2 | 1.9 |

Wet-day amounts as multiples of the wet-day mean, gamma part alone [D]: median 0.62, 90th percentile 2.4, **95th 3.3, 99th 5.2** (the real 99th is higher, by the Pareto tail). So 5.5 mm a wet day gives about 18 and 29 mm; 19 mm gives about 62 and 99 mm.

Observed wet spells in Europe: mean 1.5 days (Ukraine, S Russia) to 5 (Atlantic coast of Scandinavia); longest 3–12 (Zolina 2013) [S].
Lag-1-day correlation, stations worldwide [R]: daily minimum 0.93, maximum 0.42 (as printed; low, use with care), cloud 0.60, √wind 0.67.

### 7.4 Fronts: % of rain that falls with one, 60N–60S
Catto 2012, table 1, in https://presentations.copernicus.org/EGU2020/EGU2020-9371_presentation.pdf [R]

| | All | Cold | Warm | Stationary |
|---|---|---|---|---|
| Globe | 46 | 17 | 18 | 11 |
| Mid-latitudes 30–60 | **68** | 28 | 29 | 11 |
| Tropics | **28** | 8 | 9 | 11 |
| N Hemisphere land / sea | 46 / 39 | 13 / 14 | 18 / 16 | 15 / 9 |
| S Hemisphere land / sea | 46 / 52 | 11 / 21 | 15 / 21 | 19 / 10 |

DJF, east coast of N America and N Atlantic: up to 60 % with a cold front.

### 7.5 Convective share and hour

- Convective share of rain: tropics and mid-latitude land in the warm season 55 % (40 % of the rainy area); mid-latitude sea and land in the cold season 15 % (8 %) (GPM radar, 8 years, GRL 2023, https://doaj.org/article/156478277e964c8fa8d61412f93229e0) [S].
- Stratiform share 20S–20N: 40 %; 25 % Maritime Continent to 60 % E-central Pacific (Schumacher & Houze 2003) [S].
- Tropics (Bowman 2005, https://people.tamu.edu/~k-bowman/pdf/Bowman_et_al_2005.pdf) [R]: sea peaks 03–06 local time, daily wave under 25 % of the mean; land's wave often over 50 % of the mean. Land's hour: later in the day [S].

## 8. Cloud sizes, times and speeds

| Figure | Value | Source | Mark |
|---|---|---|---|
| Lengths of cloud along a line | power law, exponent about 1.6–1.8 (aircraft 1.62–1.77), from 0.1 to 1,500 km | Wood & Field 2011, https://atmos.washington.edu/~robwood/papers/my_papers/Wood_Field_JCLI_2011.pdf | [R] |
| Share of cover from clouds ≥200 km / <10 km | ~50 % / ~15 % | same | [R] |
| Size at which half the cover is reached | >300 km over mid-latitude seas in summer, W Pacific, monsoon lands; <100 km in the trades and deserts | same | [R] |
| Perimeter exponent | 1.26 ± 0.06, much the same at every latitude, land and sea | https://acp.copernicus.org/articles/24/109/2024/ | [R] |
| Outline's fractal dimension | 1.5 ± 0.1 | same | [R] |
| Area power law holds from | 3 to 3×10^5 km² | same | [S] |
| Half-life of cover at a place | 5–40 h (Jones 1992) | https://molmod.github.io/stacie/examples/cloud_cover.html | [R] |
| Correlation time of hourly cover, Ghent 2010–2020 | 19.0 ± 2.1 h | same | [R] |
| Life of one small convective cloud, followed | ~30 min, ~7 km | Bley 2016 | [S] |
| Low over middle/high multi-layer systems, length | 10 km in the tropics to 20 km poleward of 40° | https://acp.copernicus.org/articles/15/519/2015/ | [R] |

Cloud-motion winds, July 2014 only, satellite / balloon mean speed, m/s (mosdac.gov.in table; a single month, few pairs) [S]: high (100–400 hPa) NH 15.3/16.2, tropics 14.1/16.0; mid (400–700) NH 11.2/10.8, tropics 12.3/7.3; low (700–975) NH 10.1/7.4, tropics 10.3/7.3. For how clouds drift by latitude the 850 and 200 hPa winds of section 6 are a better stand-in, but those are zonal means of the west–east part only.
Speed of cyclones by latitude: [N].

## 9. Tropical cyclones, named storms a year

| Basin | A year | Period | Peak | Mark |
|---|---|---|---|---|
| N Atlantic | 14.4 (7.2 hurricanes, 3.2 major) | 1991–2020 | 10 September; most mid-Aug to mid-Oct | [S] count, [R] peak |
| E + Central Pacific | 16.6 | 1981–2016 | late August; late June to early October | [R] |
| W Pacific | 26.0 | 1981–2016 | early September; all year, least Feb–Mar | [R] |
| N Indian | 4.8 | 1981–2016 | May and November | [S] count, [R] peak |
| SW Indian | 9.3 | not stated | mid-February to early March | [R] |
| Australian region | 11.0 | not stated | same | [R] |
| S Pacific | 7.1 | not stated | same | [R] |
| World | 86 (47 hurricanes, 20 major); 87.5 for 1991–2020 | – | September most, May least | [R]; 87.5 [S] |

Counts: https://en.wikipedia.org/wiki/Tropical_cyclone and https://en.wikipedia.org/wiki/Tropical_cyclone_basins ; Atlantic and E Pacific peaks: https://www.nhc.noaa.gov/climo/ . The 1981–2016 period comes from a search summary of the HRD FAQ with the same counts. Wikipedia's table gives 12 for the N Indian basin (another agency's depressions counted, by the look of it): 4.8 is the one that fits a world of 86.

## 10. Not found

- Unfiltered SD of daily sea-level pressure anywhere; band-pass SD outside the N Atlantic; the usual lowest winter pressure; how fast cyclones move.
- 10 m sea wind by latitude and season; share over 17 m/s; Weibull k by region; spread of the trades.
- Okta tables; heights of altocumulus, altostratus, nimbostratus by latitude.
- Day-night range on clear and overcast days in °C, or by climate; the ordinary fall at a cold front; temperature SD over the sea.
- Wet-day share by latitude for land and sea apart; measured P95/P99 by climate (7.3 gives a rule instead).
- US station counts at ≥1 mm.
- Refused or unreachable, not forced: AOML/HRD pages, NOAA's repository, PMC, core.ac.uk, JPL air-sea, Young & Donelan (zonal sea wind; best lead for the second).
- All of these can be computed from ERA5 or GHCN-Daily, whose download waits for the owner's leave ([part 16](16-the-weather-against-the-earth.md)).
- From Lukens, Berbery and Hodges 2018 (NOAA's repository, 48336) [R]: strong storms are some 16 % of a northern winter's (some 259) and bring 30 to 50 % of the storm tracks' rain; over 70 % of North America's winter rain comes with cyclones.

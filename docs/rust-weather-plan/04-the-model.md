# 04. The model: weather as a function of the seed, the moment and the place

Part of [RUST_WEATHER_PLAN](../RUST_WEATHER_PLAN.md). The heart of the plan. How others do it and why this way: [part 06](06-how-others-do-it.md); the science: [02](02-real-weather-the-planet.md),
[03](03-real-weather-the-place.md). Nothing here is built.

## The principle

**`weather(world, moment, place)` is a pure function.** In: the world's seed and what is made from it (its climate map, calendar, air, spin, land), the shared
moment, a place on it. Out: what the sky holds there and then. Nothing is kept that could not be worked out again, nothing is sent, no player changes it: every
player at the same moment on the same world sees the same sky, from the ground or from orbit. A cache may keep what was worked out: it is the same however it
was got.

**The climate decides how often, the systems decide when and where.** Each place gets its climate's share of rain, cloud, fog and storm over a season; the
weather systems decide which hours, so that neighbours get their rain from the same front passing. **The climate is the climate map's**, never the weather's own:
a field the weather needs and the map lacks is made in the map ([part 15](15-the-weather-on-the-climate-map.md)).

**Only inputs every player shares**: the moment as whole world-hours from the epoch and a fraction; places as whole cells of a lattice fixed for the world and an
offset in it; the land at one level made for the whole world from its seed (the climate map's own heights and slopes), never the tiles made round a player, so a
storm is the same seen from under it, from 300 km or from orbit. The tiles shape looks only: a cloud base on a slope, fog in a hollow, a cap's outline.

## Two clocks

- **The weather lives in the world's own time**, physical. **The shared moment is the live clock's** (`sim::clock::DayClock::live`): at 1x the real date, as the
  owner asked on 2026-12-17 (rust-plan [04](../rust-plan/04-the-living-parts.md)); a front then takes a day to pass, as it does. Desk still runs the 2D game's pace
  (its "1x" 60 times life, its 300x 18,000 times: a world-hour in 0.2 s); **weather 1 moves desk onto `DayClock`** if the Rust plan has not by then (it will have: the clock at real time is the first phase of "Finishing the game" since 2026-12-23).
- **No player changes the clock** (the owner, 2026-12-22, [part 13](13-questions.md), 12): 1x is true real time, the baseline, the game's Earth at the Earth's
  own and every other world following; holding or speeding it is for debugging only ([the backlog](../backlog/03-the-3d-game.md)); the star system map's own time speed is a
  preview that never moves the world (which moment's weather its worlds show, if any, weather 4 settles). So every player sees the same weather at the same moment, together or apart.
- **What one sees fall, flicker or gust goes by real seconds** (rust-plan 04: "what flies and falls always goes by real lengths"): drops at their real speed, a
  gust's rise and fall, a flash's light. Their slots are keyed by the wall clock's milliseconds since 1970, which at 1x is the shared moment: every player
  sees the same gust; at a debug pace they keep their real lengths. The grass's gust phase (`u_wind.w`, the rules' clock today) moves to it.
- **Cloud shapes drift with the wind in the world's time** as far as the smoothing over frames keeps up (some 10 to 30 times life, to be found); past that, at
  the debug clock's fastest paces, they form and melt in place (the owner, 2026-12-22).

## What scales by the world

- **Its turn** (`Spin.hours` and `retrograde`, the body's own; not the game's day, `Day.minutes`, which moves the sun and is drawn apart from it): every
  dynamical scale (λ, P, the storminess `s`, the rings' count and speed, a regime's step, a cyclone's size), in physical time. The day's own cycle (convection's
  hour, fog's night) goes by the game's sun. **σ = sign(Ω sin φ)**: on a world turning backwards lows turn the other way, the trades blow the other way (the
  climate's `Winds` and currents already swap them), the warm boundary currents lie on the other edges.
- **Its year** (8 to 840 rules-hours, 20 to 2,100 Earth days of physical time; `calendar.rs`): **every seasonal quantity a smooth function of the year's phase**
  (the climate's four moments, each read as its three-month season, as two harmonics: part 15), never a table by season; episodes and look-backs capped at a share of a season; rates per physical time (the
  Earth's 85 tropical storms a year become a rate per day of warm sea). The weather reads only `Year::phase` and the sun's declination: never the 2D game's
  seasons by biome (`season_at`, `season_now`, `seasonal_temperature`, `swing`, `SEASONAL_BIOMES`).
- **Each period says what it is in**: the systems and their lives in the world's own days of its turn; convection, drying and cells in hours.

## Six scales

| Scale | Size, life (on an Earth) | What | How |
|---|---|---|---|
| **The climate** | the world; its year | How often it rains, how hard, how cloudy and with what, the day's cycle, fog, dust, snow, by place and year's phase | The climate map, made once with the world |
| **Regimes** | a hemisphere's sector; 5 to 30 days | Blocks; the storm track pushed poleward or back, stronger or weaker; the monsoon's spells and breaks; the tropics' slow wave | Onsets by hash, each with its own length; smooth hashed values eased between steps |
| **Systems** | 1,000 to 3,000 km; a day to weeks | Lows and their fronts, highs, blocks, tropical cyclones, easterly waves; dust storms, a locked world's storm | Seeded objects with a birth, a path and a life, in closed form |
| **The place's own** | 1 to 100 km; hours | The day's convection; sea, land, slope and valley winds; lift and shadow of ranges, föhn, caps and lenses; fog by its kind; lake snow; decks over cold seas | Fields from the land, the climate and the systems: no dice of their own |
| **Cells** | 2 to 25 km; minutes to hours | Showers, thunderstorms, squall lines, fog banks, dust devils; tornadoes and waterspouts, rarely; flashes | Points born in a fixed grid, each carried by the wind from its birth |
| **The moment** | seconds to minutes | Gusts, squalls, a flash's light, turbulence by the ground's roughness | Hashed slots of real time |

**What may be dice and what may not**: anything the game or the sound depends on (a front one sees coming, the rain's start, a flash and its thunder) is an object
or a hashed cell, the same for all; what is only seen (the shapes inside a cloud, a deck's ripples) may be noise.

### Regimes: onsets with their own lengths

**Blocks** come as onsets drawn by a hash per sector and step, each with its own seeded length from the measured spread (5 to 30 days, mean 9; 15 to 30 % of a
winter's days blocked in the favoured sectors [W12, W174]) and its own centre in the sector. The weather at `t` holds every block whose span covers it: a walk
back over the longest length, exact and bounded. **A block is an object**, a high some 2,000 to 3,000 km across round its centre, rising and fading over a day or
two, which turns passing lows poleward round it: no step and no sector's edge shows. A chain of states by coupling from the past [W87, W88] was weighed and
left: its runs are geometric (a third of its blocks would end within four days) and it switches a whole sector at once. **The storm track's shift and
strength, the monsoon's spells, the tropics' slow wave** (30 to 60 days): hashed values a step, eased between, smooth in time.

### Systems: rings of slots under the storm tracks

- **Lows**: each storm track (`jet_count`, `jet_at`) carries a ring of `n = round(2πa cos φ̄ / λ)` slots, their count fixed once a world at the storm belt's mean
  latitude φ̄, their latitude following the belt through the year (part 15): 5 on an Earth at the map's 52°, some 4,900 km apart [D] (the Earth has 5 or 6 round a latitude [W175]).
  Its angle `θ(t) = θ₀ + ω₀t + (ω₁/Ω_yr) sin(Ω_yr t + φ)` in 64-bit numbers, reduced round the circle:
  its speed changes with the year, never with a regime. On a world with no jet (a slow spinner, 100 to 250 days a turn), broad disturbances moving with the mean
  wind take the rings' place, and convection under the sun.
- **Generations**: a slot gives birth every period `P` with a hashed jitter within a quarter of it; each low **moves from its birth point** at its own steady
  speed (±20 %) and drift, old ones slowing and turning poleward as occluded lows do; a new wave is born on the old one's trailing cold front, 1,000 to 2,000 km
  upstream and equatorward. Lives of 2 to 6 of the world's days; the hour's list holds every low alive at any moment of the hour; offsets and drift bounded so
  that no two centres come within 0.8 R (a test). **Alive or not** by odds smooth in the year's phase (stronger in winter), by the regime, and by where it is born
  (warm boundary currents, the edge of land and sea: the climate map). A missing one leaves a ridge, a fair spell. Its strength rises to a peak at a third to a
  half of its life, then it occludes and fills. **Each low carries a depth** (hPa) with its strength: the systems' pressures summed give a sea-level pressure in
  closed form, for the wind's swirl round them and the Earth check's tracker ([part 16](16-the-weather-against-the-earth.md)).
- **Highs**: the ridges between lows; the climate's subtropical highs and the rain belt (the map's belts); blocks (above).
- **Tropical cyclones**: basins found once at the world's making (warm sea, at least 5° of latitude from the equator, inside the tropics' edge `tropics_of`, a
  weak shear; the map's cyclone potential by sea cell and season, part 15); births at a rate per physical time (the Earth's 85 a year, scaled by the warm sea's area and `s`), smooth in the year's
  phase; paths along the climate's `Winds::at` (with the trades, then poleward into the westerlies), each followed once (64 points) against the land and kept.
  Lives from about a day to over a month, about a week as a rule; size log-normal round 423 km (σ_ln some 0.36) [W17], times `Ω_E/Ω` at most for the whole
  world [D].
- **Easterly waves**: slots like the lows' (2,000 to 2,500 km, 3 to 4 days, westward 7 to 10 m/s [W18]), with jittered births and odds of being alive.
- **Other worlds** (part 02, section 4; [part 09](09-fog-storms-heat-and-the-gate.md)): dust storms where the air is thin and dry; the locked world's storm under its star,
  its vortices in the middle regime, bands in the fast one; a moon's eclipse in its giant's shadow, from its orbit; the giant's own bands and storms; none
  without air.

**How many**: on an Earth, 2 rings of 5 slots, three generations at most, a few cyclone basins, the blocks: **under 64 systems at once**. The weak lows come
from a noise turning as a solid body with each wind band, eased between bands, two phases crossfaded every few days (so it never shears into streaks).

### Fronts: the warmth twisted round each low

The warmth of the air falls poleward, steepest along the storm track. **Each low twists it round its centre**: a point at r is turned by
`α(r) = σ α_max(stage) e^(−(r/R)²)`, `α_max` from nearly 0 at birth (a wave) to **one comma at most** (some 270°), the occlusion a cut-off of the warm air at the
centre rather than more turns, so no bands lie closer than a fifth of their length (never marbled). The lows' displacements are summed, not chained, so their
order never matters, and each fades to nothing at its death, so its fronts never snap back. **Only the smooth warmth is twisted**: the noise rides unwound. The
fronts are where the twisted warmth changes fastest: **the warm front where warm air advances, the cold front where cold air does**.

### The place's own

From the world's own land, the climate and the systems' answer:

- **Convection**: a potential from the warmth, the damp, the year's phase and the sun's hour (land after noon, sea at dawn, slopes first); lifted along a sea
  breeze's front, a cold front, a dry line; held down under a high.
- **Lift by the land** as a departure from its climate cell's mean, so the cell keeps its rain (the map's already holds the slopes' share, terrain 4.4): the
  windward side wetter, the lee drier; föhn there, the lee gaining some 4.8 °C a km of rained-out rise (9.8 less the moist rate, by the warmth); a cap on the
  crest; lenses in lines downwind when the air is stable and the wind strong.
- **Fog** by its kind (part 03): radiation fog when the night's least warmth meets the dew point, in hollows under a clear still high; advection fog on cold
  coasts; steam fog over warmer water; valley stratus night after night under a block (its age from the block's onset, at most some 14 nights); ice fog under
  −29 °C.
- **Breezes**: slope flows when the systems' wind is under some 2 to 3 m/s; the sea breeze reaching up to its calm value onshore and fading by 2 to 4 m/s, none
  past 7 m/s offshore; **lake snow** downwind of 100 km or more of open water, mostly within 40 km of its shore; **stratocumulus decks** over cold seas, thickest at
  dawn; trade cumulus under an inversion at 1.5 to 4 km.

### Cells

- **Born in a fixed grid on the cube's faces** (some 5 to 10 km for showers and storms, finer for fair cumulus and dust devils): each grid cell holds a count of
  points drawn by hash in each slot of time (a Poisson count, so their cover is `1 − e^(−ρA)` [W90]); **each point's life is decided once, at its birth**, from the
  potential there, and it moves from its birth point with the wind there for its bounded life, found by searching upstream as far as the longest drift.
- Lives: a cumulus 10 to 30 minutes, a storm cell 30 to 60, a cluster putting up a new one each 15; lines and night-long systems 6 to 12 hours, children of a
  cold front or the rain belt. Their density makes the share of hours under a raining cell the convective part of the place's rain (below).
- **Cells wider than the big map's texel** (an anvil, a cluster, a line) are drawn in it as themselves, by the same hash; only smaller ones as their mean cover.
- **Rare events of the cells**: tornadoes under the strongest, waterspouts over warm shallow seas, dust devils over hot dry ground (part 09).

### Flashes

- **Thinned in the model, the same for all**: the world in a fixed grid of regions some 20 km wide; the 0.9 s slots dealt among them so that no two neighbours
  share one (four turns); a storm cell's flashes, at its rate, fall in its region's slots, picked by integer hash. Each flash an event (its moment, place, kind,
  strokes); **the bolt's walk seeded by its flash**; its thunder from it ([part 10](10-sound.md)).
- **In the view**: two that light much of it are never within 900 ms; a later one is drawn as its bolt alone, without light on the land and sky, its thunder still
  heard by all. Small far ones (on the horizon, from orbit) flash as they come ([part 13](13-questions.md), 10). The map's flash rate only places the faint glow
  seen from orbit: the card makes no flash. **Flashes stay out of the eye's metering**, or the view would rise, dip and rise again.

## The cut by the climate

1. **A field per layer**, from the systems: **high cloud** from each warm front's sloping surface (cloud at a height z some 150 to 200 times z ahead of the front at
   the ground: cirrus 0.8 to 5 days ahead of the rain [W13]); **the middle deck** from 300 to 1,200 km ahead; **the low deck and the steady rain** from the bands and
   the comma head (rain 12 to 30 h ahead of the warm front); trade cumulus, decks over cold seas and convection from the place's own; **fog and dust by their own
   rules** (above), with no share cut. Each with a slow noise in its system's frame, sized so that wet and dry agree between places as real rain does: daily rain
   parting over some 45 km in Britain [W89], frontal bands 50 to 400 km wide with cells in them, showers 5 to 25 km.
2. **Made even at each place**: when the world is made, a job samples the model itself over many years and keeps each field's quantiles by place in the
   circulation (the latitude from its ring, the distance past the favoured births, land or sea) and year's phase (some 16 knots), pooled over every cell alike: by
   cell, a dry place's cut near 1 % of the hours would need some 800 simulated years [D on figures from memory, M]. Its error measured first (part 16); one table, read by processor and card. Campbell's theorem [W91] gives the mean and spread only for shapes at random: on the
   rings' even slots, simulated, a 1 % climate off the track rained 2.1 % of its hours, and places downstream of favoured births twice their share.
3. **Cut by the climate's shares**: each layer's cover a ramp above its cut, whose mean over time is the climate's mean cover for that layer (some 67 % of the sky
   on an Earth, 10 to 30 % over deserts, 70 to 90 % in storm tracks, rain belts and over polar sea ice [W34]), so few, scattered and broken skies come in their
   shares, not only clear or overcast; each kind's frequency and amount held to Warren and Hahn's atlas [W34].
4. **Rain in two parts**, split by the climate: **stratiform**, cut from the field of the cloud that gives it (`f_strat ≤ f_cloud`, that cloud's cover some 0.8 or
   more at the rain's cut); **convective**, from the cells alone (some 40 % of the tropics' rain falls stratiform [W21]; a mid-latitude winter's mostly).
5. **The rate while raining** `R_wet(place, phase)` from the warmth (some 7 % more a °C) and the convective share, anchored on mid-latitudes' under 1 mm/h, the
   tropics' 1.5 to 3 and Kew's 31 % of days with 1 mm or more [W99]; `f_rain = mean / R_wet`, at most some 0.5. The rates over the cut drawn round `R_wet`,
   never past the records (part 03).

So a desert's rare rain is the strong system crossing its top few percent; a coast in a storm track gets its rain every few days, from the fronts one watches
come. **What falls lands under its cloud, carried downwind over its fall** (a test): sun showers and fallstreaks can be; near the eye rain falls only where the
drawn column holds cloud.

## What it gives

At a place and moment, `Weather`: the cloud layers (low, middle, high, towering: cover, kind, base, top); what falls (how much, what, how big); the wind (at 10 m
and aloft, its way, gusts, turbulence); fog, mist, haze, dust, ash (how far one sees, and what veils it); the warmth and its change, the dew point; storms (how
near, how strong) and the flashes as events; the ground's state ([part 05](05-the-map-and-the-ground.md)); a name for the sky for tools, tests and a forecast ("a warm
front coming", "cumulonimbus to the west"). For the whole world, the map on the card (part 05).

## Where it lives

- **`world/src/weather/`**, since it needs the map, which `rules` may not read: weather 1 rewrites the page that exists (`rust/docs/systems/weather-and-ground.md`:
  it owns `world/src/weather/*`, `world/rules/weather*.wgsl` and the answer's type in `rules`, which `sound` may read; a new door; the owner's words under "Why
  so"); MAP's row stays, and "weather" moves from the `rules` row of its crates to `world`'s.
- **Split as law 4 allows**: **the systems' list, the blocks, the generations, the cyclones' paths, the flashes and the table of quantiles** are Rust alone, in
  64-bit numbers with `base::sums` and integer hashes, sent to the card as buffers; **the field at a place, the cut and the cells** are one rule in
  `world/rules/weather*.wgsl`, run on the card and as the 32-bit Rust made from it, which gives the same bits on every processor from the shared inputs above
  (ring angles and grid offsets reduced in 64 bits first; the potential rounded to 12 bits before a cell's hash is weighed against it).
- **What decides is the processor's** (law 5): near the eye, the cells alive in the windows' reach are decided there and sent as a list the card draws, as the
  near trees are; far, the card draws the same rule's cover, within a margin of the processor's. Random numbers only from integer hashes of integers
  (`base::stream::cell`, whose twin in WGSL is `one3`; `Stream` serves the processor's own lists) [W84, W85, W86]; nothing read back from the card to decide.
- **Laws 3 and 8**: every list with its most (systems, a bin's eight, cells in a window, flashes, a bolt's segments), no memory asked in a frame, every cache a `Cache`.

## Moving time by hand

Any moment costs the same: the systems alive are a bounded set, cells and flashes are hashes, blocks look back at most their longest. At 300 times life a
world-hour passes in 12 s: the map keeps up (part 05). The ground's memory is the same carried forward or worked anew (part 05). **A forecast comes free**: the
same function at a later moment; none for players for now (the owner, 2026-12-22), at most a view of it for development.

## What it costs (to be measured)

The quantiles' table: a job of some seconds on the processor's cores when a world is made, hidden by the trip, kept with the world. The systems' list: a few µs a
world-hour. The weather at a place (the 3 to 6 systems near, the climate, the cells near): some 10 to 30 µs, against 70 µs for today's worked out anew. The map:
part 05.

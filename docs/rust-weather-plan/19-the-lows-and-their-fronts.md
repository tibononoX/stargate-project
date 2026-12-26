# 19. The lows and their fronts

Part of [RUST_WEATHER_PLAN](../RUST_WEATHER_PLAN.md); cut out of [part 04](04-the-model.md), the model, on 2026-12-23. **The systems of the model's second scale**: where the lows are born,
how many, how they move and die, and how their fronts are drawn. **Built on 2026-12-26** (weather 2a): what its pictures changed is at the end, [as built](#as-built). The check of 2026-12-23 ([part 18](18-the-check-of-2026-12-23.md), 1.1, 1.2, 1.4,
1.5 and 1.7) changed it, and the owner took its advice that day ("Yes, take it", [part 13](13-questions.md)): more lows, their fronts' shape set from pictures
before anything is built on top. **Figures said to be the try's** come from a small model made outside the repository, my reading of the plan and not the game's
code: they are where weather 2a starts, and its pictures from orbit judge them.

## Systems: rings of slots under the storm tracks

- **Lows**: each storm track (`jet_count`, `jet_at`) carries a ring of `n = round(2πa cos φ̄ / λ)` slots, their count fixed once a world at the storm belt's mean
  latitude φ̄, their latitude following the belt through the year (part 15), λ the fastest-growing length (4,000 km × `Ω_E/Ω`, part 02): **6 on an Earth** at the
  map's 52°, some 4,100 km apart [D] (the Earth has 5 or 6 round a latitude [W175]; 5 slots by 5,000 km until 2026-12-23: too few lows, [part 18](18-the-check-of-2026-12-23.md), 1.2).
  Its angle `θ(t) = θ₀ + ω₀t + (ω₁/Ω_yr) sin(Ω_yr t + φ)` in 64-bit numbers, reduced round the circle:
  its speed changes with the year, never with a regime. On a world with no jet (a slow spinner, 100 to 250 days a turn), broad disturbances moving with the mean
  wind take the rings' place, and convection under the sun.
- **Families**: a slot starts a family every period `P = λ/c` with a hashed jitter within a quarter of it, and **a family's next wave is born on the last one's
  trailing cold front**, 1,000 to 2,000 km upstream and equatorward, a third to a half of `P` after it, so that three generations overlap. Each low **moves from
  its birth point** at its own steady speed (±20 %) and drift, old ones slowing and turning poleward as occluded lows do. Lives of 2 to 6 of the world's days; the
  hour's list holds every low alive at any moment of the hour. **Lows may catch each other up**: their turns are summed, and two centres 0.7 R apart draw one
  doubled low, nothing marbled (the try). The tests: no two centres within 0.3 R, no bands nearer than a fifth of their length.
- **Alive or not** by odds smooth in the year's phase (stronger in winter), by the regime, and by where it is born (warm boundary currents, the edge of land and
  sea: the climate map), **set so that a low passes a place under the track every 3 to 4 of the world's days** (part 02), counted over ten years before anything
  else is built (weather 2a's first hour). In the try, one birth a slot each `P` at odds of 0.33 to 0.9 gave a low every 9.6 days and 2.6 alive a ring; six slots
  with every birth alive, one every 4.3 days: so families at odds of some 0.4 to 0.7, 7 to 9 alive a ring [D on the try's counts: a guess until counted]. A
  missing one leaves a ridge, a fair spell. Its strength rises to a peak at a third to a half of its life, then it occludes and fills. **Each low carries a
  depth** (hPa) with its strength: the systems' pressures summed give a sea-level pressure in closed form, for the wind's swirl round them, the clear ridges
  between them (the cut, [part 04](04-the-model.md#the-cut-by-the-climate)) and the Earth check's tracker ([part 16](16-the-weather-against-the-earth.md)).
- **Highs**: the ridges between lows; the climate's subtropical highs and the rain belt (the map's belts); blocks ([part 04](04-the-model.md#regimes-onsets-with-their-own-lengths)).
- **Tropical cyclones**: basins found once at the world's making (warm sea, at least 5° of latitude from the equator, inside the tropics' edge `tropics_of`, a
  weak shear; the map's cyclone potential by sea cell and season, part 15); births at a rate per physical time (the Earth's 85 a year, scaled by the warm sea's area and `s`), smooth in the year's
  phase; paths along the climate's `Winds::at` (with the trades, then poleward into the westerlies), each followed once (64 points) against the land and kept.
  Lives from about a day to over a month, about a week as a rule; size log-normal round 423 km (σ_ln some 0.36) [W17], times `Ω_E/Ω` at most for the whole
  world [D].
- **Easterly waves**: slots like the lows' (2,000 to 2,500 km, 3 to 4 days, westward 7 to 10 m/s [W18]), with jittered births and odds of being alive.
- **Other worlds** (part 02, section 4; [part 09](09-fog-storms-heat-and-the-gate.md)): dust storms where the air is thin and dry; the locked world's storm under its star,
  its vortices in the middle regime, bands in the fast one; a moon's eclipse in its giant's shadow, from its orbit; the giant's own bands and storms; none
  without air.

**How many**: on an Earth, 2 rings of 6 slots, three generations at most (36 lows), a few cyclone basins, the blocks: **under 64 systems at once**. The weak lows come
from a noise turning as a solid body with each wind band, eased between bands, two phases crossfaded every few days (so it never shears into streaks).

## Fronts: the warmth twisted round each low

The warmth of the air falls poleward, steepest along the storm track. **Each low twists it round its centre**: a point at r is turned by
`α(r) = σ α_max(stage) g(r/R)`, `α_max` from nearly 0 at birth (a wave) to **one comma at most** (some 270°), the occlusion a cut-off of the warm air at the
centre rather than more turns, so no bands lie closer than a fifth of their length (never marbled). The lows' displacements are summed, not chained, so their
order never matters. **Only the smooth warmth is twisted**: the noise rides unwound. The fronts are where the twisted warmth changes fastest: **the warm front
where warm air advances, the cold front where cold air does**.

- **Their shape is set from pictures before anything is built on it** (weather 2a): one sheet of lows seen from orbit, at each stage of a life, the rule changed
  until they read as commas with a long trailing front. As first written (`g = e^(−x²)`, the centre on the steep line) the try drew whirls of two equal arms
  some 1.5 R long, with nothing between them. Three changes did most there, each **the try's figure, not a rule**: the centre some 700 km on the cold side of the
  steep line; a steep line half as wide (4° of latitude for 8°); a turn that dies off slowly, `g = 1/(1 + x²)`, eased to nought at a reach set with the pictures.
- **A dying low pales where it is and never unwinds.** If its turn faded, its spiral would run backwards over its last hours (189°, 97°, none, 12 h apart in the
  try). So within a dying low's reach the warmth and the fields are worked out with it and without it and mixed by its fading weight, its turn left as it was:
  one more sum for a dying low near [a way reasoned, not tried].
- **How far a place is from a front, and on which side**, is what the layers ask (the cut, [part 04](04-the-model.md#the-cut-by-the-climate)). The front is the steep line carried by the turns: the place is
  carried back through the summed turns to its latitude before them; its distance from the steep line there, over how much the turns squeeze the ground at the
  place (the slope of that carried latitude, from the same sums), is the signed distance to the front, in km, at a cost per low near [reasoned, not tried].

## As built

Weather 2a, on 2026-12-26 (`world/src/weather/systems/`, `world/rules/weather.wgsl`, [its page](../../rust/docs/systems/weather-and-ground.md)). The figures are ours
unless a source is told above; the counts are over ten years on a world given the Earth's size, day and air.

- **Each low carries its own steep line**, wound round its own middle; the summed twist of one line for a whole hemisphere is gone. Tried first outside the game: one
  line summed gave thin rings round the pole, closer than a fifth of their length. A low's own reads as a leaf at birth, a comma, then an occluded one, and a dying
  one only pales: its turn is left as it is, with no sum worked out twice.
- **Its shape**: wound up to 250°, over 1 + u²; the line from under its middle to 0.75 of its radius away by three quarters of its life; its cold front 2.9 radii long,
  its warm one 1.7; its cold band sharp behind, thinning out before it and along its tail.
- **Families**: a wave is born 1.35 to 1.95 radii back along its parent's cold front, whose tail then ends at 1.5; odds 0.95, then 0.75, then 0.52.
- **None in another**: a low is not born where an earlier one would come within 0.75 of the larger's radius over the life they share, so no two middles lie within
  0.3 of one (a test, over two years).
- **Counted**: a low within 1,000 km of a place under the track every 3.8 days in one half, 4.0 in the other (3.4 to 4.8 by place), 9 alive a ring, 43 systems at once
  at most. This is at the rare end of the 3 to 4 days asked; `ODDS` (`lows.rs`) moves it.
- **Other worlds**: the slots by a world's size and day, two to eight a ring, 24 in all; what is slower or larger is stretched with it.
- **Left for later**: the storm tracks' births by coast and current (weather 1b's fields), a locked world's own storm, dust storms, a giant's bands (weather 14); between
  the systems a stand-in (`between_`) until the climate's shares cut every cloud (weather 2c). No band nearer than a fifth of its length is held by the winding's
  limit and judged on the sheets: it is not measured on them.

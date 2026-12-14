# Terrain rules: climate over the whole globe (4.1 to 4.6)

Part of the terrain rules: [the index](../TERRAIN_RULES.md) says which section is in which file; the [S…] are in [sources.md](sources.md).

## 4. Climate over the whole globe

### 4.1 Sunlight by latitude and season

- **Says**: the year's sunlight at each latitude comes from the axis's tilt: a low tilt makes the equator far warmer than the poles; at about 54° every
  latitude gets the same light over a year; beyond, the poles get more than the equator, with wild seasons; at 90° each pole has months of sun and
  months of dark [S19]. A high-tilt world may have ice in a belt round its equator instead of caps at its poles [S19].
- **Numbers**: the year's mean sunlight at latitude φ, as a share of the world's mean, `s(φ) = 1 + S2 × P2(sin φ)`, with `P2(x) = (3x² − 1) / 2` and
  `S2 = −(5/8) × P2(cos tilt)` (Earth: −0.48). The seasons' swing at each latitude grows with the tilt (the sun's declination ±tilt, as `calendar.ts`
  already has it).
- **Warmth**: `T(φ) = T_mean + ΔT × (s(φ) − 1) / 0.48`, `ΔT` the contrast that thick air spreads away (today's `60 / (1 + 0.35 × pressure)` in
  `gateTemperature`), plus the season's swing, larger inland (4.4).
- **From**: tilt (`yearOf`), the air. **Source**: [S19], [S20]. **Seeded**: no new draw.

### 4.2 The planet's real spin

- **Says**: the air's belts depend on how fast the planet turns. The game's day (12 to 60 real minutes) is a clock for players, not the spin; the
  planet needs a physical day for its climate, as its year has a physical period beside the game's (`orbit.periodDays`).
- **Numbers**: by seed, log-even between 10 and 60 hours; a giant's moon turns once per orbit round its giant (days); a locked world once per year;
  now and then (5 %) slowly or backwards (a Venus: 100 to 250 days). **Seeded**: stream 2020. Shown in the facts beside the game's day (done:
  `spinOf`, `PlanetBody.dayHours`), and taken into the generation from the start (the owner's decision 2): the cells' width (4.3), the winds' way,
  the climate's map.

### 4.3 The air's belts: where it rains

- **Says**: warm air rises where the sun is strongest, rains there (the tropical rain belt), flows poleward high up and sinks dry at the edge of its
  cell (the deserts' belt); beyond, storms ride the westerlies (wet middle latitudes); the poles are cold and dry. The faster and bigger the planet, the
  narrower the cells and the more of them; a slow turner has one cell from the equator to the pole, rain and deserts spread wide (Titan, Venus)
  [S21]. The rain belt follows the sun through the year: the higher the tilt and the more land, the farther it swings (monsoons).
- **Numbers**: the edge of the tropical cell `φ_H ≈ 30° × √(Ω_E / Ω) × √(1 / R)`, held between 12° and 90° (Earth 30°). Rain over the year by
  latitude, as a share of the world's mean: a peak at the rain belt (±10°), a low at `φ_H` (its desert belt, deserts from `φ_H − 12°` to `φ_H + 5°`),
  a second peak in the storm belt (`φ_H + 10°` to `φ_H + 30°`), dry poles. Savannas where the rain belt comes part of the year only (between its
  furthest reach and a few degrees from the equator; their dry season: [4.7-dry-season.md](4.7-dry-season.md)), mediterranean climates on the western
  coasts just poleward of the desert belt (dry summers, wet winters). The world's mean rain grows with its warmth and water: about 1,000 mm a year on
  Earth, more on a warm wet world, little on a cold one (`climate` in `weather.ts` already rains by biome; this sets it by place).
- **Winds**: trade winds from the east in the tropics, westerlies in the middle latitudes, east winds round the poles; a backwards turner's the other
  way.
- **From**: spin, R, tilt, warmth, water. **Source**: [S21], [S20]. **Seeded**: stream 2020 (spin), nothing else.

### 4.4 Mountains, coasts and currents

- **Rain shadows**: wind blowing over a range rains on its windward side (up to 2 to 3 times the plains' rain, rising to a height of some 2 to 3 km),
  and is dry beyond (a third or less): the westerlies' ranges have wet western and dry eastern sides, the trade winds' the other way.
- **Inland**: rain fades with distance from the windward sea (about half every 1,000 to 2,000 km); summers hotter, winters colder (the season's swing
  grows inland up to three times a coast's).
- **Cold currents**: on the western coasts of continents in the desert belt, cold water and fog make coastal deserts (the Atacama, the Namib); warm
  currents make the eastern coasts wetter.
- **Height**: the air cools with height by the lapse rate, `Γ ≈ 0.65 × g / c_p` (c_p the air's heat capacity by its gases: nitrogen 1,040, carbon dioxide
  about 850, methane 2,200 J/kg/K; Earth 6.5 °C a km). Low gravity, gentler cooling, higher snow lines.
- **Source**: [S20], [S16].

### 4.5 Locked worlds

- **Says**: one face always to its sun: the warmth peaks under it, falls with the angle from it; the air rises there in a great storm of rain and cloud,
  flows to the night side high up and comes back along the ground; the night side is cold, dry, its water frozen out into ice; the twilight ring between
  is where the climate is mildest [S22]. Clouds over the point under the sun keep it from boiling (a reason such worlds can be habitable farther in).
  **How far apart the day and the night are is the world's own**: some 140 °C at 1 bar without a sea [S134 to S136], 25 to 70 °C with one, less the
  warmer the world (its vapour keeps its night warm: the world's mean counts more than its air) [S136, S137]; a little sea under the sun is enough to even it
  out [S138]. The night is as cold all over. So a cold world is an eye of open land and water in a shell of ice, and a warm sea world's night may not
  freeze at all. **Its rain is one storm**: half of its peak some 25° from the point under the sun, next to nothing past 50° [S138, S139]; land there makes it
  narrower and dries the whole world out [S138]. Past some 50° hardly any water evaporates either, so the little that falls counts [S140].
- **Rule** (in the code since 2026-12-12, climate.ts `LOCKED`, `lockedOf`, `lockedRain`): the climate's coordinate is how high the sun stands at a
  place, `h` (90° under it, 0 on the twilight ring, −90 in the middle of the night), not its latitude; `μ = sin h`; biomes in rings, not belts.
  - **Where its sun stands**: over its equator, at a longitude by the seed (stream 2021); the gate's `day.locked` follows from its place on the map.
  - **Warmth**: dry, noon is `189 / (1 + 0.35 p)` °C warmer than night (p in bar over the gravity, Earth's 1); over a sea, `37 × e^(−T / 35) / (1 + 0.05 p)`
    (T the world's mean, °C), never over 0.65 of the dry; between the two by `d = (1 − s)³`, s the share of the day side that is sea. Then `T(h) = T + C ×
    (m (1 + k (1 − m)) − 0.2575 − 0.0858 k)`, `m = max(0, (μ + 0.03) / 1.03)`, `k = 0.8 − 0.3 d`: the world's mean kept.
  - **Rain**, over its mean: `(0.95 − n) × 2 (a + 1) μ^a + 0.2 μ + n`, `a = 7 + 50 L³` (L the share of land within 50° of the point under the sun), `n` 0.05, 0.3
    on a dry world; the mean itself times `s²`: what its day side's sea gives its air.
  - **Dry or not** by what its sun can evaporate there (4.7, pass 7), not by Köppen's edge, made for a world that turns: 0.4 of it, at least 60 mm a year.
    **Nothing grows** where the sun is never nearer than 4° under the horizon, whatever the rain.
  - **Winds** along the ground from the night to the point under the sun; no jets, no belts, no currents' sides. **No seasons** but its orbit's.
  - **Its gate** stands four times likelier where there is light (its sun 6° under the horizon at most), as the 2D game's (environment.ts `lockedPlace`).
- **Left out**: a spin under some 5 days (a good part of ours: they circle small stars near) has a warm belt all round and colder high latitudes, and from 5 to 20
  days two cold pools in the night [S137, S141]; the night's ice flowing into the twilight and melting there, the ring's likeliest water; a locked
  world is also 15 to 60 °C colder than a turning one under the same light [S136, S137]: ours keeps the mean its facts say.
- **Source**: [S22], [S134] to [S141].

### 4.6 A giant's moon

- Its spin is its orbit (slow: a single cell, broad belts), its giant eclipses its sun daily (a little cooler), its tides heat it (2.2): more geysers and
  hot springs, more volcanoes, and with `tidalHeat` 1 on a hostile rocky world, an Io.

# The suns: red dwarfs' daily flares, and oval hot stars

Part of [19, the suns](../19-the-suns.md). The owner, 2026-12-24: "yes to the daily flares and the oval hot stars". **The flares are written** with step 2 (2026-12-25, in hand: [04](04-the-steps.md)); **the ovals are not**:
they go in with step 4. The science behind, with its sources: [17.8 and 17.9](../../render-tricks/09-what-a-sun-looks-like.md#178-a-red-dwarfs-small-flares).
Both rules are fits made here to published counts, not published laws: looked up by one reader, taken apart by a second (which put four of the first's figures right), then
tried on the game's own first 6,000 worlds.

## What a player will meet

| | On the game's worlds | What it looks like |
|---|---|---|
| **Daily flares** | A red dwarf lights **22 %** of worlds. One adding a third or more of its light, about what one would notice: on 15 % of those worlds once or more in 24 hours of its light, on 29 % once a week, on 57 % less than once a month. One that doubles it: at the very most every two days, on 19 % once a week | The day brightens and whitens within a few minutes and goes back over ten to twenty; on the wide orange disc, a small blue-white patch. Under the most restless tenth of red suns two hours of daylight hold one 15 % of the time, under the usual old one almost never: each red sun has its temper |
| **Ovals** | A star hot enough (over 6,450 K) lights **12 %** of worlds. A quarter of those are over a tenth wider than tall, one in twelve over a fifth | **From the ground, nothing**: such a sun is some 7 pixels wide, 11 at the most (1,440 lines), in its own glare, and the oval takes 2 of them at the very most. **Seen on the star map, through a zoom, and from space near it** (six times nearer than its world for the coolest of them, thirty for a B star), its poles the brighter, the waist of the fastest about half as bright |

## The daily flares: the rule

A main-sequence star under 3,900 K, of any place in its system, by its own id. `A` is the light a flare adds at its height, for an eye, the star's own = 1; a day is 24 hours of life
with the star in the sky.

- **How many a day over A**: `N = R × A^-1.2`, for A from 0.005 to 3; `R = R1(T) × S`.
  - `R1`, doublings a day of the most active: 0.45 up to 2,900 K; 0.065 at 3,100; 0.030 at 3,200; 0.028 at 3,400; 0.0055 from 3,850 (straight lines in its logarithm between).
  - `S = clamp((activity / a)^5, 0.004, 1)`, `a = 5.4 + 5.5 × clamp((T - 3100) / 750, 0, 1)`: old quiet stars flare hundreds of times less.
- **Drawn** from A = 0.02 (under 0.05 none is seen) to 3 (over it, the great ones, the storms' own, which stay as they are). By chance alone, never by the star's turning.
  Slots of 5 minutes of life; in each, one with the chance `R (0.02^-1.2 - 3^-1.2) × 5 / 1440` (one in six at the most; drawn so and not by `1 - exp`, which lost one in twenty of them, a slot having one flare at the most); its size, `u` a share: `A = (0.02^-1.2 - u (0.02^-1.2 - 3^-1.2))^(-1/1.2)`.
  Two at once add up.
- **How long** over half its height, minutes of life: `min(15, 55 (A L)^(1/3))`, L the star's light in Suns, times a draw of 0.6 to 1.6 even in its logarithm. Its shape: `burst`, as now.
- **Its colour**: 9,000 to 10,000 K. **Where**: anywhere on the face seen.

| Red dwarf | Over 5 % | Over 10 % | Over 30 % | Over 100 % |
|---|---|---|---|---|
| Quiet, 3,100 K, activity 1.2 | 106 days | 8 months | 2.7 years | 14 years |
| The game's middle one, 3,100 K, 3.5 | 3.7 days | 8.5 days | 34 days | 184 days |
| As Proxima, 3,000 K, 4.7 | 8 hours | 18 hours | 3 days | 16 days |
| Very active, 3,250 K, 15 | 22 hours | 2.1 days | 8.5 days | 46 days |
| Very active and cool, 2,950 K, 15 | 2.4 hours | 5.5 hours | 22 hours | 4.9 days |

The mean wait for a small one (up to 3; the great ones come on top), in time with the star in the sky: where it sets, about twice that by the clock. Held to what was counted on Proxima, AD Leonis, GJ 1243
and active red dwarfs type by type: within about three times, most within one and a half. Real stars of one kind differ by ten.

**Where it sits**: `rules/src/face.rs`: a `SmallFlares` beside `Flares`, made once a star (`of(star, seed)`), asked each beat (`at(now)`), its draws on stream **2032** (free on
2026-12-24) by the star's id, as `own_number` takes it. A slot is 5 minutes of life, so 5 seconds of the rules' clock (`LIFE`), as every length here. `with_flare` takes the
sum. The longest is over in twelve widths, five hours: some 60 slots looked back at, so the few alive are kept and looked for again only as a slot ends. Tests: the table above within
a tenth over a thousand years; none on a star over 3,900 K; the sum never jumps by more than `a_flare_rises_once_and_falls_once` allows.

**What would spoil it**: the eye. If the metering follows the light, it closes as the flare rises, and nobody ever sees one. It must be told the star's steady light, and the flare come
on top.

## The great ones were too bright: put right with it

`ADDS` in `face.rs` says 68 times the star's light at 3,000 K, for an eye. **Howard and others' 68 is in blue-green light** (the g' band, 400 to 550 nm), where a red dwarf is darkest.
To an eye that flare was **some 25 times** (our sums, 22 to 27 by the flare's warmth): `ADDS` goes from 1.83 to **1.4**. Nothing reads it yet, so no player has seen it wrong. The counts of
great flares in [04](04-the-steps.md#to-measure-first) were made with 68: fewer of them pass ten times.

## The ovals: the rule

Main-sequence stars over 6,450 K; under it a star turns slowly and is round, and so are two suns that go round each other in under ten days (the tides hold them). One share `u` a
star, on stream **2033** (free the same day), by its id: no other draw moves, so no world moves.

**1. How fast**, `x`, its waist's speed over the one that would tear it: straight lines between columns, by the logarithm of T between rows, the last row held.

| K | u = 0 | 0.1 | 0.25 | 0.5 | 0.75 | 0.9 | 0.99 | 1 |
|---|---|---|---|---|---|---|---|---|
| 6,450 | 0.02 | 0.02 | 0.02 | 0.02 | 0.02 | 0.02 | 0.02 | 0.02 |
| 6,650 | 0.03 | 0.10 | 0.15 | 0.23 | 0.32 | 0.41 | 0.55 | 0.62 |
| 7,200 | 0.03 | 0.16 | 0.30 | 0.43 | 0.54 | 0.65 | 0.82 | 0.90 |
| 7,800 | 0.06 | 0.28 | 0.39 | 0.50 | 0.61 | 0.72 | 0.88 | 0.95 |
| 9,700 | 0.03 | 0.12 | 0.25 | 0.48 | 0.65 | 0.79 | 0.93 | 0.95 |
| 12,300 | 0.04 | 0.17 | 0.39 | 0.57 | 0.73 | 0.85 | 0.94 | 0.96 |
| 17,000 | 0.03 | 0.11 | 0.26 | 0.47 | 0.64 | 0.78 | 0.91 | 0.95 |
| 24,000 | 0.02 | 0.08 | 0.17 | 0.32 | 0.48 | 0.68 | 0.86 | 0.92 |
| 33,000 | 0.02 | 0.07 | 0.13 | 0.21 | 0.33 | 0.50 | 0.80 | 0.90 |

**2. Its shape**: `e = x² / (3 - x²)`, how much wider than tall (a half at the most). R the star's own radius: waist `Re = R (1 + e/3 + 0.18 e³)`, pole `Rp = Re / (1 + e)`. A plain
ellipse is near enough (off by 1.5 % where e is 0.2, 5 % at 0.37). Its waist lies in its worlds' plane, so from a world it is seen from the side, long along that plane.

**3. Its warmth**: pole `T √(R/Rp) exp(e / (3 (1+e)³))`, waist `T √(R/Re) (1 - 2e)^(1/12)`; between, z the cosine of the angle from the pole:
`waist + (pole - waist) (z²)^(1 - 1.8 e + e²)`. How bright: `surface` of that over `surface(T)`, then the edge's darkening as now, by the oval's own outward way. The light a world gets
stays as it is.

| Star | u | Wider than tall | Pole, waist, K | Waist beside pole, to an eye |
|---|---|---|---|---|
| A7, 7,800 K | 0.5 / 0.9 / 0.99 | 9 / 21 / 35 % | 8,220, 7,560 / 8,620, 7,200 / 8,960, 6,660 | 0.75 / 0.54 / 0.35 |
| A0, 9,700 K | 0.5 / 0.9 / 0.99 | 8 / 26 / 40 % | 10,180, 9,420 / 10,900, 8,730 / 11,270, 7,890 | 0.80 / 0.53 / 0.35 |
| B3, 17,000 K | 0.5 / 0.9 / 0.99 | 8 / 25 / 38 % | 17,800, 16,540 / 19,060, 15,360 / 19,660, 14,140 | 0.87 / 0.66 / 0.52 |

Held to seven measured stars: Altair, Vega, Regulus, Achernar within two hundredths in waist over pole; Alderamin, Rasalhague and Caph within four. The weakest part is the fastest tenth
(`u` over 0.9) and the 24,000 K row.

**Where it sits**: `face_of` gives a `Face` one field more, its oval (waist, pole, their warmth), none where it is round; `ui/src/map/looks.rs` `star_look` and the map's `stars.wgsl` draw
it; the one star drawing of steps 3 and 5 reads the same. On the ground nothing asks for it: a face is drawn past 16 pixels, and no such sun is so wide. `Star::spin` is a dead star's
turn in seconds: not that one.

**Seen beside**: the rules' law makes hot stars too large: at 17,000 K 8.5 Suns' mass and 8.3 radii, where 5.4 and 3.6 are measured (Pecaut and Mamajek). The oval uses shares alone and is
not touched; a turn's length must be worked out from the measured table.

# 15, part 08: the night's light

Part of [the new light](../15-the-new-light.md). Planned on 2026-12-26 by World - New light. **The owner, that day, asked how far it goes: "The full rework"**, all five steps. N1 to N4 built that day; N5, the six nights, shown to the owner that day: "Yes all six are perfect to me". **All done.**

## The owner's words

2026-12-26, of world 128 under its northern lights (ticket 171's picture), passed on by Debug - Tickets: "it's the aurora borealis lighting up the ground, I asked for it but this is too strong and looks bad. What I meant is that basically, the sky
should light up the ground realistically, as planetshine would etc"; "Maybe that's a full rework to plan tho, not just a ltitle bugfix". This takes the place of the land "plainly green" of [part 07](07-the-last-steps.md), "The northern lights".
The standing rule is the same: no light comes from nowhere ([LOOK_RULES](../../LOOK_RULES.md)); "I just want REALISTIC light behavior".

## What is wrong

- **The land has the northern lights twice.** Once in their true amount, among the moons', the giant's and the planets' (`Sky::lights`, `LightOf::Aurora`, `world/src/sky/hour.rs`): what the owner asks for was there, though told by the gate's own
  place for the whole planet. Then again since 2026-12-25 (`world/src/sky/northern.rs`), `STRONGER` 13 times `CAST` 91.5, some 1,190 times what they are, held only by `RICHEST`: a great display gives some 0.1 lux, as a weak full moon.
- **They have an eye of their own.** `COLOURS` tells the night sight (`rodded`) that there is light enough to see all colours, so the whole land is one green; under a moon as bright the eye would see it nearly grey.
- **They light evenly from all round**, added to the sky's own light, whichever side of the sky they stand in: the gate's stone is lit where it faces away from them, and nothing is shaded.
- **Not checked yet**: whether the night's other lights are in their true amounts beside each other. The code has them so; nobody has measured them side by side on the ground.

## What it is to be

One rule: **what is seen in the sky is what falls on the ground**, for each thing in it alike, seen by one eye.

- Their light on the land is that of the curtains as the picture shows them, no more: one number for both (`STRONGER`) and one hold for the brightest (`northern::shown`), no `CAST`. A quiet display leaves the land dark; a great one lights it about half as a full moon does.
- By place, as before (`northernOn_`): under their ring, none far from it; once, not twice, nor by the gate's place for the whole planet.
- From their side of the sky, soft: what faces them is lit, what faces away less, no sharp shadow.
- One night sight for all: colours come back by how much light there truly is.

## The steps

| Step | What | Done when |
|---|---|---|
| N1, done | The northern lights' light on the land brought down to what the sky shows: `CAST` and `COLOURS` out, the double count out | World 128's view, a quiet and a great display, from the ground and from orbit, before and after: the land dark, its pale stones and the gate faintly seen, never brighter than the sky over it |
| N2, done | The night's lights measured one beside the other on level ground, lux | The table below, held by `world/tests/night_lights.rs`. Nothing else was off |
| N3, done | The side they come from: a second sun's own path (`besideFalls_`), told half a sky wide (`besideFaces_`, `northernTo_`, `northern::side`). The giant already had its side: it is the strongest light of its night, and casts it as the sun does | The gate and the jumper seen from both sides, in an open copy. Its cost, timed alone on 2026-12-26 (RTX 4060 Ti, 1920 x 1080, world 128 under a great display, twice each): none to be told. Land 5.31 ms for 5.30 and 3.72 for 3.70 at the gate, 5.02 for 5.03 from 300 km up |
| N4, done | Thick cloud keeps back as much of each of them, stars and airglow too, by one rule (`CLOUDED`, `Hour::clear`); from orbit the cloud drawn over the land hides it. The northern lights' own picture fades behind cloud as the stars do (`give_aurora`): they shone through it whole | A clear night and an overcast one, side by side: sky and snow dim together |
| N5, done | Six nights looked at together: stars alone, a full moon, a giant, a quiet and a great display, snow under each | The owner's yes, 2026-12-26 |

## Measured

On level ground, lux, the most of four thousand moments at five worlds (128, 3000, 167, 7, 114), and how bright a land that gives back a fifth is then shown (by day 0.2 or so). For the northern lights, under their ring, what they truly are; the land shows them as the sky does.

| Light | Here | On Earth | Land as shown |
|---|---|---|---|
| The stars and the air's glow | 0.0009 to 0.001 | 0.0002 to 0.002 | under 0.001 |
| A planet | 0.000004 to 0.0007 | Venus some 0.0001 | none |
| Northern lights, quiet (0.2 of 1) | 0.0004 to 0.0006 | below what the eye sees colours by | under 0.001 |
| Northern lights, strong (0.6) | 0.008 to 0.013 | some 0.01 | 0.003 |
| Northern lights, the greatest (1) | 0.02 to 0.07 | some 0.1 | 0.018 at most as given, of all worlds |
| Another sun, far | 0.003 | | 0.001 |
| A moon, full and high | 0.25 to 1.1 (worlds with nearer moons) | 0.3 | 0.04 to 0.05 |
| A giant that fills its moon's sky | 1,100 | an overcast day's | 0.12 |

## The six nights

All over snow, from the gate: `--views` with `gate <hour> 1.7,200,-6 on=foot`. Others, for any world: `nights_to_look_at` in `world/tests/night_lights.rs` (it counts the light of the world's own star: a moon by a dead star gives none, as world 151's).

| Night | World | Hour | `--now` |
|---|---|---|---|
| The stars alone | 98 | 19.29 | 1797215700000 |
| A full moon | 98 | 1.04 | 1803354400000 |
| A giant | 129 | 17.05 | 1802691860000 |
| Northern lights, quiet | 151 | 16.20 | 1804122130000 |
| Northern lights, great | 98 | 20.92 | 1806335830000 |
| The same, under cloud | 98 | 2.41 | 1806178830000 |

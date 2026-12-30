# 15, part 12. Sunrises and sunsets from the ground

A part of [15, the new light](../15-the-new-light.md): what [the sunrise from orbit](11-the-sunrise-from-orbit.md) found, brought to the sky as it is seen from the ground while the sun is low. **Planned on 2026-12-29**; it is next:
part 11 has the owner's yes since 2026-12-30.

## The owner's words

- 2026-12-29: "Would ground sunrises/sunsets benefit from such features?", and, told what follows: "Yes, add ground sunrises and sunsets to the plan".

## What it would bring

Judged from the code and from real skies; nothing tried on the ground yet.

| What | On the ground now | Gain |
|---|---|---|
| True colours, by four wavelengths | Three, taken for the screen's red, green and blue: most of what ozone takes is missed. It is a large part of why the sky overhead goes deep blue after sunset; ours is thought to lean violet | The most |
| The light scattered many times, its columns closer together round the level | A column each 3.7 degrees of the sun's height (`pass_many`, 32 by 32) | Good: the glow gathered where the sun went down, fading evenly |
| Haze sending some light nearly straight on | One lobe alone (`phaseCS`) | Good, with care: a warm bright patch round a low sun, by each world's own haze |
| The sun's light bent on its way into the air | Straight | Small: the last light a few minutes longer |
| The sun itself: raised, pressed flat, reddened | The same as from space, by one rule: done in part 11 (the owner, 2026-12-29) | Done there |

## The steps

| Step | What | State |
|---|---|---|
| G1 | A dusk off the game by twelve wavelengths beside our three, from the ground, for world 3000's air and the Earth's: how far ours is off, overhead and round the sun, by the sun's height. If it is little, stop there and say so | To do |
| G2 | The sky's picture (`pass/skyview`) by the four wavelengths while the sun is low, by the rim's table (`rules/src/light/rim.rs`), which has the bent light and the closer columns already | To do |
| G3 | With it, by the same rule and at the same time: the far land's air (`pass_air`), the sky's light on the land (`sky_light.rs`, `pass/skylight`), the sun's own colour on it (`sunThrough`), and the eye's metering, or the hills no longer go with their sky | To do |
| G4 | Haze round a low sun, held so that it stays gentle | To do |
| G5 | Sunsets and sunrises before and after on several worlds: clear, hazy, dusty, thin; the cost, timed alone; the owner's yes on the look | To do |

## Where to begin (what part 11 leaves)

- One sum already for the sun at every height: `rules/src/light/rim.rs` (`Turns`, the table), `draw/shaders/rim.wgsl` (`rimOver_`, `rimTurn_`, `rimLeaves_`), `world/src/sky/edge.rs` (`Sky::comes`, `lift`, `bent_down`).
- Still the older sum of three wavelengths: `pass/skyview`, `pass_air`, `pass/skylight` with `sky_light.rs`, `sunThrough`, and what the eye is metered by (`world/src/sky/eye.rs`).
- Two small things left for it, from World - Suns' review and our looks: a sun half behind a hill has its glare's hard middle still round (`glareFrom_`, `shafts.wgsl`, is soft at the world's edge alone); and the rays of a sun that touches
  the ground's horizon through thick air.

## What must hold

- One sky, from the ground to space, as the sun is one: the rim's sum and the ground's become the same, with no blend of two left as one climbs.
- Full daylight stays exactly as it is: the new sum comes by degrees as the sun gets low, with no step in it.
- The colours come from each world's own air, none painted. No marbled pattern, no bands.
- A night with no moon stays black.
- The sky, the far hills and the light on the land change together.
- Nothing of it goes into the shared game before the owner has seen it before and after.

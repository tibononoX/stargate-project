# Sky and air

## Job

The sky behind the land, and the air between the eye and the land.
**Not its job**: who works out where stars and moons are, and every number it is given ([a sky at an hour](a-sky-at-an-hour.md)); the land's own light ([land](land.md)).

## Owns

- `draw/shaders/no_air.wgsl`
- `draw/shaders/pass/air.wgsl`
- `draw/shaders/pass/sky.wgsl`
- `draw/shaders/pass/sky_corners.wgsl`
- `draw/shaders/rim.wgsl`

Their sums are in `draw/shaders/made/`: today's ([today's shaders](todays-shaders.md)).

**Door**: the passes `air` and `sky`; in a shader, `airAt` and `airTo`.

Door sum: `4fd0bfc1`

## In and out

In: the air's pictures (how the sky looks, what it lets through: [a world on the card](a-world-on-the-card.md), or a view's), the frame's numbers. Out: the air's far picture, kept from frame to frame; the view whole.

## How it is built

`air`: a picture of 96 ways round, 64 distances, 20 heights, its light and what it lets through a layer each, both of one sum and so drawn at once (`pass/air.wgsl`, 2026-12-24: one under the other, as today's, each was summed for itself); none on a world without air, whose programs never read it; drawn again only as the eye climbs; from 700 m up, or, with the look from high up (the game's own since 2026-12-21, the owner's words; `--old-look` the way back), whenever one flies, where the land's air is then read from it alone (plan part 11, B6: `world/rules/fromHigh.wgsl`). `sky`: where no land is, into the land's own picture, one sample a pixel. From as high as the planet's radius, with the look from high up, the land's air is summed at each pixel too, as the picture would, in 8 steps where it has 16 (`fromHigh.wgsl` `airToSeen`, `SEEN_STEPS_`, crossfaded into it up to twice that): there the planet lies within a few of its ways, and the lit air's light was spread past the day's edge (world 3000 from 40,000 km, a wide grey band over the night side; from 200,000 km, lit patches). At 2560 x 1440 its land's colour pass 0.25 ms more from 40,000 km, 1.2 in the crossfade (from 9,000 km); in 16 steps, as before 2026-12-24, 0.35 and 2.2, the picture the same by day, by night and across the day's edge.

The far air's picture summed down to each of its heights (9b, y; the owner, 2026-12-22: "coastlines changes A LOT from further away"), with the look from high up alone: its distances begin at the eye's height over its highest layer, so a low layer's nearest were nearer than straight down to it, and their sums ended that far over it, short of its lowest and haziest kilometres. The land right under the eye was read from them: from 1,500 km the sea there was a dark disc as wide as the eye was high, which slid over the coasts on the way down. Each sum now goes at least as far as its layer is under the eye (`pass_air.wgsl`, laid in by `tools/today/lean.mjs`).

Haze by place (plan part 11, B2; the owner, 2026-12-21: "Do 1 & 2 right now"), with the look from high up alone: the sky's light, its picture, the star's light through the air and the eye's metering take an air with only the share of its haze that is everywhere (`Sky::air_now`, `rules` `haze_everywhere`: a quarter up to a haze of 0.2, all of it from 0.5, a Titan's), world 3000's some 0.045 at 550 nm of 0.18, the Earth's clean air (straight down from 400 km it adds 0.026 0.054 0.117 and lets through 85 % 81 % 70 %; the Earth's 0.026 0.051 0.110). The rest lies low where the climate puts it, a layer of 1.5 km over the sea (`fromHigh.wgsl` `hazePlaced`): along each way of the far air's picture, and in the near air on foot as it is where the eye is (`nearPlaced`). World 3000 at 550 nm: 0.14 over its land on the whole, 0.12 over its sea, its hot dry land's dust up to 0.4; at the gate (1,190 m, 22 °C, wet) 0.11, where the one air had 0.22. `light::Light::look_from_high` makes the star's table again when the look is changed; the card's is told again (`Scene::through_anew`).

No haze over the land for now (the owner, 2026-12-22, of a haze that came over the sea from 2 km down, grey there, nearly white at 1 km: "remove it completely from the planet for now, no haze until weather is being worked on"), with the look from high up alone: the land and the sea are seen through the air's gas alone, near and far, from space to the ground: none of its haze (the share everywhere and the low layer by place above: `fromHigh.wgsl` `placedDensities`), its dust, the weather's fog and dust near the ground (none told: `world/src/sky/hour.rs`) or the gate country's low mist (`hazeOnLand`, laid into the near air by `tools/today/lean.mjs`). One switch each side, `world::sky::HAZE_ON_LAND` and `fromHigh.wgsl` `HAZE_ON_LAND_`, both off. The sky's own picture, its light and the eye's metering keep the share everywhere, and the weather its clouds. Straight down over world 3000's shelf, the pale band the low layer laid over the shallows (thicker over land and shallow sea than over the deep) is gone with it. The other planets' balls in the sky are seen through their gas alone too, with no clouds spread evenly over them (the owner, 2026-12-24, shown before and after: "Keep it"; `Neighbour::seen_through`; a Venus's deck stays), so that a planet far off is of the colours one lands on.

The rim of the air from outside it (`rim.wgsl` `rimOver_`, since 2026-12-29): in the place of `globeOver` for a way that passes the ground and goes on out, while the sun stands less than some 6 degrees over the ground there (none
from 14), and the eye is over 0.3 of the air's height (all of it from where the air ends). Sixteen steps on each side of the nearest place, by the rim's own table (`rules` `light/rim.rs`): the sun's light bent into the low air,
its colours by four wavelengths. All else of the sky is as it was.
The suns are seen by one rule from the ground out to space (`rimTurn_`, `rimLeaves_`; `Sky::bent_down` the same): looked for along the light's own way, turned and reddened by the air as from an eye so high. Low over the ground a sun is
raised by half a degree and a little flat; from orbit it comes as a thin lens, with no shape drawn: there a pixel near it is up to six looks, one over another (`rimLooks_`). What covers it (`Hour::hides`), its light and where its glare
lies go by the same bend ([a sky at an hour](a-sky-at-an-hour.md)).

**The stars are points as fine as a pixel shows** (the owner, 2026-12-29; `starsAt`, `world/rules/made/sky.wgsl`): half a pixel wide in the window's own pixels, still while the rest is moved a hair each frame (the sky's own `u_light` tells it by how much: `Scene::aside`), and left alone by [the smoothing](smooth-edges.md) (`STAR_IS_`). They shimmer by the air before them, less and less as the eye climbs, none over it (`shimmer_`). Why and by how much: docs/rust-plan/19-the-suns/10-the-background-stars.md.

## What is modular

A world with no air takes `no_air.wgsl` in the place of both its modules: `programs.txt`.

## What must hold

- The air's picture is drawn before any pass reads it: `each_pass_reads_what_is_already_made`.

## Why so

- One picture of the air for all the land, in place of the sum at each pixel: today's way, kept.
- `airLight`'s loops over the bodies that light the air are written out (`modules.mjs`): their shares, in lists read by an index, lay in the card's slow memory, and the sky took 3.4 ms at 1 km in place of 1.9.
- A moon's, a giant's or a planet's light is summed in the air only where it can be told from the star's (`leastLit_`, `lowSun.wgsl`, 2026-12-31): by day a moon's is under a thousandth of it, and six of them made
  each step seven times as dear. At night all are, but for the faint ones far under the horizon there.

## Cost

2026-12-17, 2560 x 1440: the sky 1.9 ms at 1 km up (today's 1.4), 0.4 on the ground, 0.8 from space.

## State

Works, from the ground to space, by day and by night.

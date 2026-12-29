# The suns: the other stars brought up to the new suns

Part of [the suns](../19-the-suns.md). Before it: [a sun's life](08-a-suns-life.md).

The owner, 2026-12-29, on a sheet of the six others as they were (a pulsar, a magnetar, a white dwarf, a hot blue star, a Wolf-Rayet): "This is better, but can be improved, jet stream of light etc, it's matter
being ejected at high velocity, should be more impressive visually".

## What real jets have

Looked at on 2026-12-29, measured, nothing traced: the jet of M87 (Hubble, opo0020a), HH 211 (Webb, weic2322a), the Crab's and Vela's pulsars (Chandra, 2002 and 2013).

| What | Real | Ours till now |
|---|---|---|
| **Broken up** | M87: a thin core, then knots at 1, 1.7, 2.6, 3.7, 5.4 and 7.8 times the first one's distance, dark between; the greatest are few. Each is sharp on one side and trails off on the other | A smooth cone, with soft patches |
| **Fast** | A third to seven tenths of the speed of light in the Crab's and Vela's; shock fronts curved like a bow wave (HH 211) | Its patches took two seconds and a half to go twice as far out |
| **Bent and wound** | Vela's turns like a corkscrew; HH 211's core sways; both alike on the two sides | Straight as a rod |
| **Its end** | It spreads, breaks up, and is gone in torn threads | It dimmed evenly |
| **The ring** | Some two dozen knots that flare and fade where they stand; wisps leave it outward at half the speed of light | An even hoop |

## Step 1: the pulsar and the magnetar (done, 2026-12-29)

1. **Its streams** (`deadStream_`, `draw/shaders/dead.wgsl`), the beams and the jets alike: a white-hot core, three strands wound about it, streaks, shocks that run out through it, a frayed end. Its matter goes twice as
   far out in a third to two thirds of a second.
2. **They trail**: a beam's matter is behind the pole that threw it the farther out it is, as water from a hose that is swung; the jets on its axis wind a little.
3. **The ring** of knots, and wisps that go from the inner one to the outer.
4. **Its ground**: no more net of cracks, that looked like tiles. Smooth, glowing by itself; at the poles, where the streams leave, white heat; a thin glow past its edge.
5. **A magnetar's field** in bundles of fine threads, each line of its own strength; its flash runs out along its streams too. The green stripe on its axis is gone.

## Step 2: the stars that lose their gas to their light, and the white dwarf (done, 2026-12-29)

A Wolf-Rayet and a hot blue star throw theirs out at a thousand kilometres a second and more: torn streams and clumps in place of an even halo. A white dwarf has none to throw: a finer ground, a truer edge.

## Step 3: every star is seen to move (done, 2026-12-29)

The owner, 2026-12-29: "we'll part way a little bit with realism here: I want the stars animations to be sped up and not real time like right now, just enough for the player to see movement and give that "sci-fi" vibe.
Right now everything looks static for a human, and it's realistic, but I want some visual effects". It takes the place of "you'll make our suns real time" (2026-12-27).

In truth a patch one sees from afar lives hours: nothing stirs. And ours were sixty times slower still: the game's clock goes 60 ms of life in each of its own (`sim/src/clock.rs`, `REAL`), and `SunFace::pace`, `showers_on`
and the shaders' other clock (`BOILS`) took it for the player's seconds. So the shimmer, the jets, the winds and the rains, made to move, stood all but still too, in the game alone: no test and no draft could show it, nor an open copy, whose `near` holds the worlds' clock.
Found on 2026-12-29. The tests now go by a game's beat, and `near 3 1` puts one there a second of play later. Now, on every star, from wherever one is (`SunFace::pace`, `LIVES` and `GOES` in `world/src/sky/faces.rs`, two numbers that set all of it):
1. **Its ground**: the widest patches live some ten seconds, the smallest seven: so it churns, and does not flicker.
2. **Its gas** goes three hundredths of its radius a second, some two hundred times as fast as in truth: up its fans and its glow, down its arches in a quarter of a minute.
3. **Its small eruptions** burst and are gone in 5 to 24 seconds, by their size: they took 14 seconds to half an hour.
4. **Its rains, a great flare's loops and the gas a storm throws** go sixty times as fast as in life (`QUICKER`, `rules/src/face.rs`): a rain falls for six minutes, the loops stand for ten, the gas goes a radius in 7 to 20 seconds.
   When a storm flares, and when it comes to the planet, stays life's own.
5. **A black hole's disc turns**, once in twenty seconds, its finer streaks faster; the gas it draws off a sun flows. Both stood still.
A greater star is a little slower than a small one. The great flashes are as they were.

**A flare from close** (the owner, 2026-12-29, on a picture of one: "What's that white shape bug?"): it was a flat blue-white disc laid on the star, a hard white dot for a red dwarf's small one. Now two torn ribbons, white hot, that churn, a lace
of fire between them and the ground lit up round them, all of the star's own tone (`sunBurns_`, `draw/shaders/life.wgsl`); a small one is a spark with a soft glow. From its world its light is as it was.

## Step 4: the sun as it breaks a world's edge, seen from orbit (after step 3, with "World - New light")

The owner to that session, 2026-12-29: "The sunrise/set from space needs to be much more improved", then "See with World - Suns about this actually"; no lens flare or camera glare. Their film is kept:
`clips/sunrise-from-orbit_space.mp4`. That session does the air's rim; this one, once that rim is merged:
1. **The disc raised and flattened from orbit**: `Sky::bends` leaves none at that height, while light that grazes an air is bent on its way in and again on its way out. It moves the disc, its glare and `Hour::hides` together.
2. **Its colour as it breaks**: deep red, orange, white within some two seconds. It goes by the way through the air at each point already; to look at first: `asSeen` clips it at `CEILING_` before the air reddens it (`globeOver`).
3. **The corona and the pink edge** held against the rim, which should far outshine them near the break.

**From "World - New light"** (2026-12-29, its rim written, not yet built): `rimOver_` (`draw/shaders/rim.wgsl`) takes the place of `globeOver` where a look passes the ground and goes on out, the sun low there and the eye high up. There
the light is reddened first and cut to the ceiling after, which settles 2's doubt on that path alone. The sun's light in the rim is already bent on its way into the air (`way_bent`, `rules/src/light/rim.rs`, by `refract`), so the rim lights up
before the straight edge clears: the disc's lift has to agree with it. Step 4 waits for its note that the rim is merged, itself waiting for the owner's yes on the look.

**Shared out anew** (2026-12-29, the owner to that session: "Also focus on the sun itself precisely"): "World - New light" does 1 and 2 too, the disc looked for along the bent way (`Sky::bends`, `raised`, `lifted`, `Hour::hides`, the sky's pass), since
its `rim.rs` follows such ways already. Left to this session: 3, the glare's colour and strength there, and a look over what it does to `Hour::hides`.

## What it costs

Timed alone, twice, on 2026-12-29 (2560 × 1440, the sky's pass on the card; `timed/others.txt`): the yellow sun 7.7 ms from 1.5 radii and 9.4 from 1.01 (7.9 and 9.6 on 2026-12-27, before the new pace), the red dwarf 7.3 (9.1);
the pulsar 4.0 from 3 radii and 3.0 from 300, the magnetar 3.1 and 2.6, the Wolf-Rayet 4.6 and 7.3 from 1.2, the hot blue star 5.3, the white dwarf 7.0. None costs more than the suns did.

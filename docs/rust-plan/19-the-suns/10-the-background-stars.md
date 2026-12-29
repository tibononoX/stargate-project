# The suns: the stars of the night sky, sharp, and shimmering through the air

Part of [the suns](../19-the-suns.md). Before it: [the other stars](09-the-other-stars.md).

The owner, 2026-12-29: "can you improve the visuals of the background stars themselves? Making them shimmer a bit when there's an atmopshere above you, shimmer that gently stops as you reach space. The need to be
"sharper" and better defined too, right now background stars looks blurry".

## Why they were blurry

Each was a soft point 0.6 of a pixel wide by the sum of a pixel's two sides (0.85 of one, 2 pixels across at half its light), moved a hair each frame with all the rest to smooth its edges, then laid over its own past nine parts in ten.

## What is done

1. **A point as fine as a pixel shows** (`starsAt`, `world/rules/made/sky.wgsl`; `STAR_WIDE_`): half a pixel wide, measured in the window's own pixels, so round at its edges too; all its light in it, so nearly three times as bright at its middle. The brightest are up to twice as bright as they were, the faintest half, or the sky is one even carpet of them.
2. **Left alone by the smoothing**: it stays where it is while the rest is moved (`Scene::aside` tells the sky's pass by how much), and its pixels say so in the picture's fourth channel (`STAR_IS_`, `draw/shaders/swift.wgsl`), as long as nothing nearer is beside it.
3. **It shimmers by the air before it** (`shimmer_`): a little overhead, more low down, there with its colours; the less the higher one flies, and not at all over the air (`under`) or on a world with none. A planet's point does not, as on Earth.

Measured in an open copy on world 27, a dark night, six pictures some fifth of a second apart (2026-12-29): a star's light changes by 20 % on the ground and at 5 km, 18 % at 12 km, 15 % at 25, 6 % at 50, 2 % at 100, not at all at 300. A
bright star is 2 pixels across, 5 before.

## What it costs

Timed alone, twice, one after the other (2026-12-29, 2560 x 1440, world 27, the sky's pass on the card): on the ground at night 0.84 ms before, 0.94 now; from 12 km 7.29 and 7.76; from 300 km 1.04 and 1.13; by day 1.00 and 1.10. The smoothing 0.27 as before.

Done on 2026-12-29. From the jumper's seat on the ground at night few stars are seen: the eye is set by the lit cabin, as before; from 15 km and from space the windshield is full of them.

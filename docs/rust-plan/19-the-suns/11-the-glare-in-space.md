# The suns: the glare in space, one for each kind of star

Part of [the suns](../19-the-suns.md). Before it: [the background stars](10-the-background-stars.md).

The owner, 2026-12-30, on a picture of both ships' windshields, mossy, facing the sun 400 km up: "the glare of the sun in space isn't good, especially on dirty windshield"; "The sun's glare in space isn't right at
all I think"; then "No maybe drop the glare altogether, it doesn't look realistic".

What it was: a flat white ball some eight times as wide as the sun, its edge as steep as a cut-out's, in a ring of thin rays all as long, laid over the finished picture as through clean glass.

**What is made** (`Sky::glares_there`, `world/src/sky/faces.rs`): out in space a sun is its own disc, clean and white, on a black sky, with no glare, no rays and no beams; dirt and moss on a windshield cover it as they cover
the rest. By degrees from 30 to 120 km up (`CLEAN`), and on the ground of a world with no air.

What keeps its light: the sun from the ground and from low flight, through air; the first of a sun over a world's edge, seen from orbit (step 4 of [the other stars](09-the-other-stars.md)), which fades as the whole of it comes
up; the small halo a pulsar's or a magnetar's own point is seen by; the corona at an eclipse and from close.

A softer glow in its place, held by the dirt on the glass, was written and dropped at the owner's word before they saw it.

## A glare for each kind of star (asked for on 2026-12-30, waits for the owner's choice)

On a picture of world 43's pulsar from orbit, the only glare left: "Actually the one is good, just needs to be a bit more discreet"; then "Each stars should get their dedicated glare, do me mockups so I can choose from
multiple choices". So "No glare in space" above is not handed over: it stays on this session's branch until these take its place.

Mockups made: thirteen kinds of star, three choices each, their strength set by a bar; since the owner asked, a choice opens five more below it ("B-4"), then five amounts of that one ("B-4-1"). "The different choices aren't varied enough": the five are now five shapes, of some twenty (`F` in the page: ball, veil, halo, seven points, rays standing off, hairs, streamers, fans, plume, shells, sparks, clouds…) (`rust/out/glares/glares.html`, not in the repository). To build once chosen:
1. Each kind's own numbers (how strong, how far, its rays, its tone) told with its face (`SunTold`, `world/src/sky/faces.rs`), drawn by `glareFrom_` (`draw/shaders/shafts.wgsl`) in space; from the ground as it is.
2. What covers a windshield before the sun dims it, or it lies over the moss as before.
3. The general glow (`besideSuns_`, `draw/shaders/pass/glowFrom.wgsl`) leaves a sun out in space too: with no glare told, it laid a square halo of its own round the disc, seen on world 3000 from 400 km.

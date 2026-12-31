# The suns: the glare in space, one for each kind of star

Part of [the suns](../19-the-suns.md). Before it: [the background stars](10-the-background-stars.md).

The owner, 2026-12-30, on a picture of both ships' windshields, mossy, facing the sun 400 km up: "the glare of the sun in space isn't good, especially on dirty windshield"; "The sun's glare in space isn't right at
all I think"; then "No maybe drop the glare altogether, it doesn't look realistic".

What it was: a flat white ball some eight times as wide as the sun, its edge as steep as a cut-out's, in a ring of thin rays all as long, laid over the finished picture as through clean glass.

**What was made first, and is now replaced** (`Sky::glares_there`, `world/src/sky/faces.rs`): out in space a sun is its own disc, clean and white, on a black sky, with no glare, no rays and no beams; dirt and moss on a windshield cover it as they cover
the rest. By degrees from 30 to 120 km up (`CLEAN`), and on the ground of a world with no air.

What keeps its light: the sun from the ground and from low flight, through air; the first of a sun over a world's edge, seen from orbit (step 4 of [the other stars](09-the-other-stars.md)), which fades as the whole of it comes
up; the small halo a pulsar's or a magnetar's own point is seen by; the corona at an eclipse and from close.

A softer glow in its place, held by the dirt on the glass, was written and dropped at the owner's word before they saw it.

## A glare for each kind of star (chosen on 2026-12-30, built the same day)

On a picture of world 43's pulsar from orbit, the only glare left: "Actually the one is good, just needs to be a bit more discreet"; then "Each stars should get their dedicated glare, do me mockups so I can choose from
multiple choices". Thirteen kinds of star, some twenty shapes, each adjusted as often as wanted (`rust/out/glares/glares.html`, not in the repository). "That'd be my rough choices":

| Star | Its glare | Half as bright so far from its edge |
|---|---|---|
| Yellow sun (A-1-4-3-3-2-3-1-2-1-3-3-2-2-3-2-3-2) | soft, bright and close, in its own colour | 0.48 degrees |
| Orange sun (A-1-3-3-2-3-3-2-2) | the same, stronger, amber | 0.40 |
| Red dwarf (A-2-4-3-3-3-2) | a thin red glow round its wide disc | 0.25 |
| Red giant, supergiant (A-2-3-3-4-1-3-2) | the same, half as strong | 0.31 |
| White star (A-2-3-3) | tight and white, blue outside | 0.20 |
| Hot blue star (A-1-4-2) | wide and soft, violet outside | 1.52 |
| Wolf-Rayet (A-1-3-4-2) | soft, plum outside | 0.92 |
| White dwarf | small and white, blue outside | 0.30 |
| Brown dwarf (B-2-3-2) | a dull red edge | 0.76 |
| Neutron star | as the pulsar's, smaller and paler ("needs rework (more like pulsars)") | 0.50 |
| Pulsar (C-1-4-3-3-2) | blue white, violet blue outside. "keep the halo but removethe two rays" | 0.71 |
| Magnetar | a blue violet halo, less white in its middle ("a bit more in the blue/violet to differentiate them from neutron and pulsar") | 0.50 |
| Black hole (B-1) | faint and warm | 1.20 |

Of the first choices the owner then said: "Most glares are good when it's a halo/haze around, but the special ones aren't good, and they don't grow seamlessly as they should". So every one is a halo: the neutron star's
long points, the magnetar's shells and the white dwarf's edged haze are gone; and round ("I don't like elliptical glare", of the black hole's): the pulsar's and the hole's were drawn out.

**By how far it is** (the owner, the same day: "a lot of the size differnece in glares should be tied to how close you are from the star. When you're very far the glare should be faint, as you get closer, it should get
stronger until the star isn't a single dot anymore"): the table is what is seen from its own world's way round it. Farther, it is fainter and smaller, by the light that comes; nearer, it goes on from there at the same pace, slower and slower, with no step anywhere, until it is a point no longer (0.3 degrees in radius): a dead star, a point almost
to its ground, grows wider all the way there. Its disc comes out of the middle of its halo, which then draws back by degrees to an edge as the disc grows to 11 degrees, a fifth of it left. It lies over the disc too until then, so that no star is darker than the glow round it. To try it: `rust/out/glares/distance.html`, not in
the repository.

**The same star all the way** (the owner, 2026-12-30: "all stars should look coherent at any distance and seamlessly transition as you approach them"). It was a blue white disc at 40 radii and an orange ball at 6, all of the
change between 23 and 10. Now its own colour begins at a disc of 0.12 degrees in radius and deepens to 11 (`WARMS`, `comes_near` in `halo.rs`), at one pace on the screen ("make the transitions smoother": `held_there`; by its light alone it was white for long, then orange in a moment): the disc, how bright it is held, its halo and the light it casts go by that one curve;
its ground, edge and arches come from 0.8 degrees to 9 (`CLOSE`).
"The stars would progressly dim as you get closer to reach the visuals we have currently": a point in space blinds, four times as bright as it is held through the air (`BLINDS`), and dims by the same curve down to the
look from close, which is as it was.
"The player really shouldn't notice any abrupt changes": a test follows a star of every kind from its world to four of its radii, a fiftieth nearer at a time, and finds no jump in what is told of it
(`no_star_changes_by_a_jump_on_the_way_in`). A pulsar's beams come over a longer way, from 2.5 million of its radii to 120 000 (`DEAD_FROM`); an oval star's glare begins at its own edge. A dead star's halo loses its white and
deepens to its ball's blue as that comes to be seen, as the others' go to their fire: it lay round a pulsar's blue ball as a ring of cream. A giant hotter than 6500 degrees, a blue one, has the glare of others so hot, not the red ones'.

**What it lights is of its colour** (the owner, 2026-12-30, to World - New light: "make sure the atmosphere and planet properly adapts/reflects the new star visuals"): one function says a star's light (`cast_color`,
`halo.rs`), its spectrum's own on the main sequence and for giants (they light many a plain or forest); any other kind's goes half of the way to its glare's, a magnetar's world lit by violet. The air, the sea and the land take it as they took the last one.

How:
1. Each kind's numbers and the law of its distance: `world/src/sky/halo.rs`; stars on the main sequence between two of the table go from one to the other by their warmth. Told with its face (`SunTold`).
2. Drawn by `sunHalo_` (`draw/shaders/halo.wgsl`), laid with the rest of what the eye scatters; out in space alone (from 30 to 120 km up, `CLEAN`; on the ground where there is no air). From the ground, and as the first of a
   sun comes over a world's edge, as it was.
3. What covers a windshield before the sun dims it (`clearTo_`, `draw/shaders/clearing.wgsl`).
4. The general glow (`besideSuns_`, `draw/shaders/pass/glowFrom.wgsl`) leaves a sun out in space too: with no glare told, it laid a square halo of its own round the disc, seen on world 3000 from 400 km.

Seen in the game on 2026-12-30, on the way in: yellow, orange, white, red dwarf, hot blue, blue supergiant, giant, white dwarf, pulsar, magnetar, black hole; the Wolf-Rayet from its world alone; the sun through a mossy
windshield with the new scratches, 400 km up. Not looked at: a brown dwarf, a neutron star, a mossy windshield close to a star. A small halo thins out no fault of what is beside a sun: `desk:ball` failed by it, for the rim of a planet's ball, wrong before (rust-plan/15, part 12).

**In the main game since 2026-12-30** (`f340be96a`); its pass with the windshields' new scratches run by `merging` there (`desk:windshield`, `ball`).

**What it costs**, timed alone, once, on 2026-12-30 (2560 × 1440, free camera in space, the halos in; `timed/halo.txt`), the sky's pass on the card, all of the sky with its star and not the halo by itself:

| Look | The sky's pass | Frames a second with nothing to wait for |
|---|---|---|
| The yellow sun from 150 radii, a point | 1.7 ms | 343 |
| From 20, a disc | 1.9 ms | 329 |
| From 4 | 2.8 ms | 251 |
| A hot blue star from 20 | 2.3 ms | 270 |
| A pulsar from 20, the dearest | 3.6 ms | 195 |

No same look was timed without the halos, so what they add is not known; a pulsar was 4.0 ms from 3 radii and 3.0 from 300 the day before (part 9). The tone's pass, that clears a windshield before a sun, is 0.3 ms here with no
windshield in view: from the seat it is not timed.

## A halo lies behind what is solid (the owner, 2026-12-30, on a picture from a cockpit: "Star outline shows above cockpit")

It was laid over the whole view, as light scattered in the eye, and with a wide star behind a window's frame it drew that star's outline on the frame. Now it is told as what it looks like, a haze round the star:
1. **A ship's frame, a hand, the land** hide it: the smoothing's picture keeps in its fourth channel how much of a pixel is open sky, smoothed over frames as the picture is, so its edge does not shimmer (`openThere_`,
   `draw/shaders/smoothing.wgsl`); read by `sunInEye_` (`shafts.wgsl`).
2. **A world, a moon, the giant before it** hide it by their balls (`worldsLeave_`, `halo.wgsl`): they are drawn with the sky, with no depth.
3. **Round its own middle** (`SunTold::seen`): seen behind world 15, a star half hidden had its halo round the middle of what was left, off its disc, a dark gap between them; that is still where its glare through air is.
4. **What a world hides of it is counted once** (`own_glares`, `faces.rs`): by its points in the picture and by the sum of the bodies before it, it was told twice behind a world whose land is drawn, and not behind
   its ball.

`desk:ball` at 155 degrees, its sun at a planet's edge, may now be 4 of 255 apart, not 3: the halo no longer lies over the planet's dark side, whose pixels, hardly apart, held the mean down. Measured both ways: 2.7 over 56 thousand
pixels, 3.5 over 37 thousand, the whole of it less (133 thousand for 151). What is left is the halo's strength beside it (1.9) and its rim of air, simpler on a ball (18).

Seen on 2026-12-30: a yellow star from 2.6 of its radii behind the Tel'tak's frame (no outline on it, its edge as smooth as the frame's); world 15 before its brown dwarf, three depths. Not seen: the same from the jumper's seat.

**In the main game since 2026-12-31** (`2b9c428ec`). What it adds to a frame in space is still to be timed, with the others' timings there: before it, at the five looks of the table above, `smooth` took 0.27 to 0.28 ms and `tone` 0.27 to 0.29.

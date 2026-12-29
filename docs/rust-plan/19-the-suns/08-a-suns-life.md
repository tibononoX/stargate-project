# A sun's life: what the real one shows

Part of [the suns](../19-the-suns.md). The owner, 2026-12-27, with a picture and a film of our own Sun: "You can see what the surface looks like (yours are good, but lacks good enough 'sun life'), look at small eruptions of matter, how many there are, how bright some are etc. This is a
timelapse tho, 1 month of sun condensed in 44 minutes, you'll make our suns real time".

**The references** (kept with `scripts/showRef.mjs`, tags Sun, Space, Real): `real-sun-euv` (ESA's Solar Orbiter, 17.4 nm, 7 March 2022, the whole disc), `one-month-of-sun` (NASA's SDO, remastered by Seán Doran, 44 minutes for 30 days: a second of it is 16 minutes).

## What they show, measured (2026-12-27)

| What | The Sun | Ours till now |
|---|---|---|
| **Its ground's light**, the middle of it 1 | A tenth of it under 0.68, a tenth over 1.5, a hundredth over 2.3; 2.4 % of the disc over 2 | Mottled about as deep in its dark places; nothing over 1.6 but the rains |
| **Restless regions** | Two wider than a tenth of its radius on that face, a dozen of half that; 2 to 3 times as bright: a lace of bright knots, low tangled arches, a dark moat about them | None: spots on an even ground |
| **Fans** | From a bright foot a sheaf of fine threads opens upward, 0.05 to 0.3 of the radius high, fading; two to five a region, leaning each its way. At the edge they are the tallest thing there is | None |
| **Small eruptions** | Some 150 at once on a face from 0.008 to 0.05 of the radius wide, 1.4 to 3 times their ground's light; half last under 18 minutes, a tenth over 90; most a bright head with a short plume. In 11 hours 440 to 780 begin on a tenth of the disc | None |
| **Filaments** | Dark, drawn out, feathered: between the regions, and as dark tufts over the edge | None |
| **Past its edge** | 1.7 of the middle's light at the edge, 0.9 at 1.06 radii, 0.55 at 1.1, 0.35 at 1.15; twice that over a region | A haze of half a hundredth of the radius |

Finer than either shows, by the same Solar Orbiter from nearer: "campfires", 400 to 4,000 km long, each lit for 10 to 200 seconds. They are what is seen to live in real time.

## Real time, till 2026-12-29

**No longer so**: the owner wants them sped up, to be seen to move: [the other stars, step 3](09-the-other-stars.md). What follows is what it was, and why it looked still.

A second of play is a second of the star's: its boiling, its small eruptions, its arches, its rains. Its life went 60 times as fast till now, as the worlds' days do.
- **What is small goes fast, as in truth**: a cell of the Sun's 1,000 km wide lives eight minutes; one smaller lives less, by the power two thirds of its width: 100 km, under two minutes; 1 km, five seconds. So from far a star hardly stirs, and it is the more alive the lower one flies.
- **Its gas goes at its true speed**, some 100 km a second along its threads: a loop's rain takes a quarter of an hour to fall.
- **Left as it is**: the shimmer of its heat, which is of the look through it, not of the star; a great storm's flash and the gas it throws, which go by the worlds' clock, for the northern lights they bring come by it 24 to 72 minutes of play later (its loops and their rain go in real time).

## To build

1. **The clock**: a word of its own for the card (`SunTold::pace`): seconds of play, a cell's life by its size and the star's, how fast its gas goes in its radii.
2. **Restless regions** where its arches and its spots stand already, so that all of it is one thing: lace, moat, knots that flicker.
3. **Fans** on their feet, over the disc and over its edge.
4. **Small eruptions** all over it, a head and a plume; campfires from nearer.
5. **Filaments**, and the glow past its edge.
6. Compared with the picture (the same measures taken of ours), each kind of star in its own tones, timed.

For the stars that boil, by how stirred each is: a quiet one has few regions, a red dwarf many. Not for the hot ones, the giants' faint skin, the dead, the brown dwarfs, till the owner says.

## Built and looked at (2026-12-27)

All five parts are drawn (`draw/shaders/life.wgsl`; what is told: `SunFace::pace`, `world/src/sky/faces.rs`). In the open copy, a yellow sun (world 3000) and a red dwarf (5046), whole and from low down. What the first look taught:
- **Nothing shone, for want of room.** Our ground lay at 174 of 255, the brightest there could be 1.17 times that; the Sun's picture has its ground at 79 and goes to 2.6 times. So the ground of a star that lives is held down to some 0.3 of what it was, its dark places wider and deeper, and
  what burns rises out of it. Its middle light in the view is 122 now.
- **Each colour from one fire**: the fans were salmon over gold; they have the tone of the hot ground (`sunFanned_`). A spot's pale ring is as dark as the ground about it.
- **Small eruptions of five sizes**, for each height one flies at: two seen from afar, the wider for some half an hour, the narrower a quarter; then of some four minutes, one, and seconds.

| | The Sun | Ours, the yellow one whole |
|---|---|---|
| A tenth of its ground under, over | 0.68, 1.49 | 0.78, 1.23 |
| Past its edge: 1.0, 1.06, 1.1, 1.15 radii | 1.42, 1.04, 0.63, 0.38 | 1.09, 1.02, 0.81, 0.59 |

Its contrast is less than the picture's on purpose: that is far ultraviolet, in which a sun's ground is nearly black; ours is to stay a star to the eye.

## More of it (asked for on 2026-12-27)

The owner, shown the first two pictures: "It's already much better but I'm sure you can improve it even more". What the real one still has over ours, side by side:
1. **Loops over the ground**, not at the edge alone: three arches a region in place of one, of three heights, turned each its way, seen before the disc in the gold of all the rest.
2. **Thicker sheaves**, that bend outward as they rise, more of them.
3. **Fibres**: the ground round a region is combed toward it, as it is round a spot; more and wider filaments.
4. **A bright edge**: its thin outer gas lies before its disc too, the more the nearer its edge; so no dark rim is left between the ground and the glow.
5. **More small eruptions**: some hundred and fifty at once on a face, as measured; there were some thirty.
6. Where its regions stand is worked out once a beat and told (`SunTold::places`), not at every pixel, so that all of it costs less.

All six are drawn. What the looks taught: a small eruption was cut across where the share of cells that have one changes, so each comes and goes by degrees with it; smooth, they were balls out of focus, so they are torn and knotted by the grain of their ground.

**What it costs**, timed alone twice at 2560 × 1440 (2026-12-27), the sky's pass, against the build before it:

| | Before | The first way | Two cells for eight | As it is handed over |
|---|---|---|---|---|
| The yellow sun from 1.5, 1.12, 1.01 radii | 5.4, 6.2, 6.8 ms | 9.8, 11.5, 11.8 ms | 8.4, 9.8, 10.1 ms | 7.5, 9.0, 9.3 ms (108, 94, 91 frames a second) |
| The red dwarf from 1.6, 1.03 | 5.0, 6.4 ms | 10.8, 12.0 ms | 9.9, 10.6 ms | 8.7, 10.1 ms (96, 84) |
| A brown dwarf, that has none of it | 4.9 ms | 5.0 ms | 4.9 ms | 4.9 ms (153) |

Too much: a small eruption was looked for in eight cells for each of five sizes. Each keeps to its own cell now, and two rooms of cells, one half a cell beside the other, leave no place bare: two looks in place of eight.

Then each part was left out in turn: none is dear by itself. Low over the yellow one, of 10.0 ms: its arches 1.2, its fans 1.0, the small eruptions 0.9, the combed ground 0.4, regions and filaments 0.3; its outer rays 0.15. What was dear in arches and fans was to work out where each stands, again at every pixel: that is told once a frame now (`world/src/sky/regions.rs`). To pass by those behind the star gained next to nothing.

**A faint ring** round a region, a cut in the ground's threads, was a star's own ways not square to one another: its zero meridian was told with no thought of its lean, so a place on it, worked out in two ways, was not the same place. Mended where they are made (`Sky::suns_now`); a picture of the very spot with it and without found it, after two wrong guesses. Two tests more look for any cut (`nothing_on_a_star_is_cut`, `what_is_passed_by_has_nothing_to_show`).

If it is ever to cost less: the small eruptions (`sunBurst_`, three hashes a cell, some six cells a pixel), then the arches past its edge (`sunThreads_`, two layers each).

## The glow past its edge (asked for on 2026-12-27)

The owner, with a picture of the yellow one from afar: "I think the outline "glow" needs improvements". Measured on the Solar Orbiter's picture and on that one, in light, the disc's middle 1; the dimmest tenth of the edge, its middle, the brightest tenth:

| Radii | The Sun | Ours till now |
|---|---|---|
| 0.95 | 0.67, 1.57, 2.43 | 0.59, 0.82, 1.16 |
| 1.005 | 1.89, 4.52, 5.54 | 1.37, 1.71, 1.93 |
| 1.04 | 0.67, 1.34, 2.78 | 0.99, 1.24, 1.44 |
| 1.1 | 0.12, 0.28, 1.51 | 0.44, 0.59, 0.71 |
| 1.2 | 0.02, 0.04, 0.40 | 0.10, 0.14, 0.18 |

So ours was an even band with even spokes, a drawn sun; the real one:
1. **Is uneven**: twelve times as bright here as there at a tenth of a radius; tall over its restless regions, next to nothing between them and at its poles.
2. **Falls fast, then trails**: by half in 0.025 of the radius where it is quiet, in 0.07 where it is not, its last light a deep red.
3. **Has a thin bright line at its very edge**, and its ground grows brighter toward it: no dark rim.
4. **Is made of soft plumes** that lean, each of its own length, no spokes.

**Built the same day** (`sunAura_`, and the haze over each region in `sunFans_`, `draw/shaders/life.wgsl`), measured again: 0.95: 0.61, 0.91, 1.26; 1.005: 2.21, 2.44, 2.66; 1.04: 0.67, 1.10,
1.80; 1.1: 0.14, 0.27, 0.81; 1.2: 0.04, 0.06, 0.15. Its brightest places are kept under the real one's: as bright as those, they looked like painted flames. Ruled out on the way: plumes that lean and
tell more (hair), a haze over the disc (it washed its dark patches out). Paler on a paler star. It costs 0.1 to 0.5 ms more in the sky's pass at 2560 × 1440, timed alone twice (84 to 134 frames a second near a yellow one and a red dwarf), the most from low over its horizon or whole in view; nothing on a brown dwarf.

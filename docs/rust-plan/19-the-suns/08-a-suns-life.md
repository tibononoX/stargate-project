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

## Real time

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

## Where it stands (2026-12-27, 04:40)

**A draft, neither built nor looked at when it was committed**: steps 1 to 5 are written, none of them tried. Not to be merged yet.
- `draw/shaders/life.wgsl` (new): `sunLives_` (a cell's life by its size), `sunPlace_` and `sunReach_` (the regions, on its spots and its arches' feet), `sunRestless_`, `sunFilaments_`, `sunBursts_` and `sunSmall_` (the eruptions, three sizes), `sunAlive_` (all of that on its ground), `sunFans_`.
- `draw/shaders/close.wgsl`: `sunDrawn_` calls `sunAlive_`, `sunArches_` calls `sunFans_` and has the glow past the edge; every size of its ground goes by `sunLives_`.
- `SunTold::pace` (`world/src/sky/faces.rs`, `SunFace::pace`; `suns_told.wgsl`); its arches are 6 to 14, from 3 to 9. A flare's loops (`rules/src/face.rs`, `Flares::rained`) and the small rains (`rules/src/showers.rs`) go in real time.

**Next**: build it (`hold.sh`, in the suns' build folder, holds one copy open for its shaders to be tried); look at a yellow sun whole and from close, a red dwarf, a brown dwarf and a giant, which should look as before; take the measures of ours beside the Sun's (`ref/ours.mjs`, there too); time it alone against `timed/before.exe`; then the tests (`rules` faces, `desk` suns), the systems' page (`life.wgsl` is not named there yet), and to `merging`.

# The moons

The moons as the planets became in [the other planets](08-the-other-planets.md) and [going to them](10-going-to-the-other-planets.md): each a world of our
own generation, drawn as the round ball it is with its own ground on it, turning as it really turns, and one may come down to it by ship. Asked for by the
owner on 2026-12-14, after flying the puddle jumper to a moon (docs/jumper-plan/12, "Coming to a moon"): "Fix all those" (a moon's ground not turning, and a
moon drawn up close as a white egg), "Make moons real generated "planets" too". Part of [the real sky](../REAL_SKY_PLAN.md). One phase at a time, each with
the owner's OK before the next.

## What a moon is now

- **On the system map** (shared moons.ts, read here, never changed: the 2D game reads it): a `World` (its radius, mass, gravity, the light it gets, its
  warmth, its air: only a haze moon has one, 1.5 bar of nitrogen and methane; its day: none, locked, one face always to its planet; its tilt) and a ground
  (`surface`: rock, dark, ice, sulphur or haze), its round (`distanceKm`, `days`, `inclination`, `retrograde`). The gate's world's (up to three) take their
  round and size from its sky (environment.ts skyTraits); each other planet's from its own stream; a giant's siblings too. No seed of its own; an id each.
- **In the sky** (heavens.ts): the gate's world's go round on planes of their own (`MoonOrbit`, its axis), the other planets' as the map has them; neither
  with its id, its axis or the way its face looks.
- **Drawn**: the gate's world's from anywhere by the sky's moon program (glSky360.ts `u_moons`): its ball's sum is exact, but its plains and craters, a
  faint pattern, are kept to the way from the eye (so its face never turns as one flies round it), and the eye's meter never counts it: near it the eye
  stays open for black space and its lit side is blown white, its gibbous shape an egg. The other planets' moons near their planet as small discs of
  their colour (world.ts `NEAR_MOONS`, no ground).
- **Flown to** (jumper-plan/12): carried with it as it nears, flown by it as by a world, resting on its sphere powered off. No page of its own.

## Phases

1. **Each moon a world of our own, drawn as it is.** Its own seed (a stream of its own, by its planet and its place round it), and from its card a world
   as ours are made (otherWorld.ts, as `ownWorld` for a planet; the card's World read, nothing of shared changed): its body (radius, gravity), its air
   (a haze moon's thick and orange, else none), its ground by its kind (rock grey, dark basalt, ice pale and blue-white, sulphur volcanic, haze under
   its air), its day (locked: one turn in one of its rounds; else its own). Its ground baked as a neighbour's is, once its disc is
   some pixels across, finer near (world.ts `askShownGrounds`, `FINE_FROM`; maps/ground.ts, keyed by a moon as well as by a planet). Drawn from high up
   by the planets' program (glSky360.ts PLANETS: its ground turned by its axis and its meridian, its finer ground on its ball near), the gate's world's
   moons and the near planets' alike: its face as it really turns (locked: its meridian to its planet, going round with it), its ball's sum exact when
   it is wide (the planets' program takes it as small, wrong past some 20°), the eye metered by it as by a planet's disc (no white). From the ground
   they stay the sky's small discs.
   **Done, 2026-12-14.** A moon's world (otherWorld.ts `worldOfMoon`, `ownMoon`): its seed on a stream of its own by its id (`moonSeed`, 3200 and on),
   its ground by its kind (`MOON_GROUNDS`: rock a rocky world's barren ground, dark a volcanic one's ash, ice a glacier's, sulphur a volcanic one's lava,
   haze a glacier's under its air), its card's air, size, mass and pull, its day one of its rounds (every moon of the card's is locked) at the game's pace,
   its year its planet's; its map made as a planet's, however small (an 11 km one too, some 0.7 s). Its ground baked by its id beside the planets' by
   their place (maps/ground.ts `Other`, groundWorker.ts), asked for as it shows (world.ts `askShownGrounds`: 4 pixels across its small one, 250 its
   finer one). In the sky (heavens.ts) each moon has its id and its axis (the gate's world's its own plane's, another planet's its planet's), its face
   to its planet (neighbours.ts `moonFace`: its prime meridian the way to it, square to its axis). From space (world.ts `planetsFrom`, `asPlanet`) the
   page's own world's moons and the near planet's are drawn by the planets' program, each its ground in a place of its own after the planets'
   (glSky360.ts `MOON_SLOT`: 17 grounds, 17 bodies as before), as lit as its planet lets it, its planet's light on its dark side; the sky's moon program
   then leaves them out. One finer ground drawn, the widest body's. The planets' ball's sum made exact (a moon filling the view was drawn as small). The
   eye metered by a moon big in view as by a planet's disc further out; and seated, the cabin's walls lit out in space by the sun's own light, not by
   the land's under it (at night there, the eye was left open in a sunlit cabin: all of it white, the moon most). The white egg was that: its lit side
   blown white, its gibbous shape an egg, its dark side unseen. Seen in the browser, world 3000's moon 2 (1,820 km): from 8,000 km a round grey ball,
   its dark low basins, its terminator and its night side faintly lit by its planet, the cabin as lit as it is; from 1,500 km filling the view, round
   to its edge; no console error. Not in it: craters (our land makes none) and its relief lit (a near planet's, phase 7, is the held one's alone).
2. **Its ground turning under the jumper, matched.** Carried with the moon's turning as with its motion (jumperSpace.ts `carryOf`): the more the nearer
   its ground, wholly within a few of its radii, its HUD saying MATCHING GROUND SPIN meanwhile, how much is left and how long. Its turning in the frame
   the jumper is flown in is the sky's (sixty times its own, as its motion is): carried, not pushed by the drive.
   **Done, 2026-12-14** ("Start phase 2"). Each moon's ground as it lies each beat (CameraTrial.tsx `moonGroundsOf`: its axis, its face to its planet, as
   the sky draws it), kept from the last beat in the frame the jumper is kept in; the carrying moon's turn between them (jumperSpace.ts `groundTurn`)
   carrying it about the moon's middle (`turnedWith`: where it is, how it goes, which way it faces), after its motion and before it is flown, so much of
   it as `spinShare` has: wholly within 3 of its radii of its middle (`SPIN_NEAR`), none from 6. Its HUD meanwhile MATCHING GROUND SPIN, how fast its
   ground goes there not carried yet and, as it closes, how long (`spinMatching`; after the moon's own MATCHING, which is done by then: its reach is 6
   radii at least). Seen in the browser, world 3000's moon 2: its ground turning at 5.6 to 6.7 thousandths of a radian a second there (one turn in some
   16 minutes, the game's day); from 8,000 km carried 10 %, "MATCHING GROUND SPIN · 58.0 km/s"; from 2,000 km wholly, still over the same place of its
   ground to the metre for 15 s while it turned 4.8° (some 320 km otherwise).
3. **Down to it: a moon's own page.** For a moon big enough to stand on (its land made as a planet's: some hundreds of km across at least), its page as
   phase 8 made a planet's: its land made from its seed and its ground, its gravity, no gate; its sky from there, its planet looming, wide and round
   (the planets' program's exact sum of phase 1), its sister moons, the sun as big as it is from there; made ahead unseen as the jumper heads for it and
   handed over within so many of its radii, seamlessly, and back. To put right on the way: each moon known by its id on every page (space.ts keys
   `moon0`, `planet6moon1` change from page to page; its id kept), the page's own moon never among its planet's moons (else it is a body at its own
   middle: `mostAt` none, every place within its edge), the sun's size from the sun's distance (heavens.ts takes it from the page's world's round, a
   moon's round its planet), the gate's world's moons placed on their sky's planes on their own page as on the gate's world's, every planet index taken
   for a page's world (planet.ts `INDEX`, worldMap.ts, `From`, `Ground.neighbour`, `canLand`, `nearing`).

## For the owner to choose

- Which moons one may come down to (phase 3): those of some hundreds of km across or more (the gate's world's are some 150 to 2,200 km; most other
  planets' small ones 6 to 120 km, too small for the land as it is made); the rest drawn as they are, kept from as now.

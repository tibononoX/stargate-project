# The moons

The moons as the planets became in [the other planets](08-the-other-planets.md) and [going to them](10-going-to-the-other-planets.md): each a world of our
own generation, drawn as it is with its own ground on it, turning as it really turns; the small ones the rocks they are, flown to, landed on and walked on;
the big ones worlds one comes down to by ship. Asked for by the owner on 2026-12-14, after flying the puddle jumper to a moon (docs/jumper-plan/12, "Coming
to a moon"): "Fix all those" (a moon's ground not turning, and a moon drawn up close as a white egg), "Make moons real generated "planets" too"; then "can't
we simply just make every moons anyway and keep the smallest ones as asteroids, like Mars has with phobos and deimos? I'm sure we can work out the
newtonian physics and render for those too so the player can interact", and "Rewrite the plan, asteroids first, then big moons". Part of
[the real sky](../REAL_SKY_PLAN.md). One phase at a time, each with the owner's OK before the next.

## What a moon was, before phase 1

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
3. **The small ones as the rocks they are.** Every moon under some 300 km of radius (the smallest world a page is made for: shared system.ts makes dwarf
   planets from 0.05 of the Earth's radius, some 320 km): most other planets' moons (6 to 120 km), a giant's sisters of the gate's world (8 to 70 km), a
   dwarf's. None has a page: each is a body of its own in the scene of the page one is on, as the jumper is, made as it comes near and let go as it falls
   behind. Its shape a lumpy rock, as Phobos (27 by 22 by 18 km) and Deimos are: its three axes, its lumps and its craters from its seed, its size and
   mass the card's; its whole shape its mesh (a rock's, as the jumper's hull is its own), finer as one nears it, its fine detail by its textures and
   their parallax (the owner's rule: relief never by displacing the mesh); its ground's colours by its kind (rock, dark, ice: its world's of phase 1).
   Its face to its planet and turning so (phase 2's), lit by its sun as the jumper is out there (glTrial.ts `spaceLit`, jumperSpace.ts `sunShown`), its
   planet's light on its dark side; far off, as now, the planets' program's disc with its ground, its mesh once it is some pixels across; drawn only
   seen (culling.test.ts: out of the view, behind its planet, it is not drawn). Its pull from its mass, from its middle (Phobos's some 0.0057 m/s² at
   its ground, an escape of 11 m/s): the jumper drawn to it, coming round it in orbit at a walking pace. The jumper kept from its shape, not a ball's
   (its height over the ground under it, for its guard and its radio altimeter, `keptOut`), landing on it as on a ground, still on it as it goes round
   and turns (phases 2 and the jumper's carry), hovering and flying over it its up the way from its middle; its HUD's ALT and RAD its height over it.
   **Done, 2026-12-14** ("Start phase 3"). Its shape (rock.ts `rockShape`, by its world's seed, otherWorld.ts `moonSeed`): its three axes as rocks' are,
   less apart the bigger it is (as round as a ball by 300 km), eight broad lumps, 36 craters a bowl and a rim each, their sizes as small ones are many, a
   Stickney now and then; its ground from its middle any way (`rockRadius`), its mesh a sphere cut five or six times put on it (`rockMesh`, 10,242 or
   40,962 corners, some 40 and 110 ms, made once a moon). Drawn (glRock.ts) once it is 12 pixels across (`ROCK_PX`), its disc then left out of the sky
   (glSky360.ts `apart`), its fine mesh from 400: its world's ground on it, lit as its dust (Lommel and Seeliger's) by its sun as much as it sees it
   (jumperSpace.ts sunShown: in its planet's shadow, dark), its planet's light on its dark side, through the eye's curve as the land is; its craters
   finer than its mesh in four sizes, each five times smaller, a cell noise's, by its light alone, each gone under a few pixels, an old one worn
   shallow, a fresh one brighter. In the scene's depth when the land reaches it, else behind all of it; placed on the chart from the jumper flown
   (rock.ts `inChart`: the chart true only near where one is), else from the eye; from out of the air only (12 of its scale heights over the ground),
   within 3,000 of its reaches; one a nearer body covers some of left to the sky's disc (`rockCovered`), which the sky orders. Flown by it (CameraTrial.tsx
   `rockUnder`): its ground under the jumper as it lies, by its body's ways as phase 2 keeps them (jumperFly.ts flownAloft `shape`), its radio
   altimeter on it, the HUD's ALT over it; kept from as its ground there is, a metre within it (`keptFrom`), not its ball. Its legs never softer than
   on the Moon (jumperFly.ts `GEAR_LEAST`, 1.62 m/s²): sprung for its weight there, a thousandth of a g, they gave way. Come down on it under power, in
   hover, it slows over its ground and rests on it, still; powered off at a walking pace it hops as one would there, as Philae did on its comet, never
   through it nor off it (test/moonRocks.test.ts, a Phobos of 11 km). Seen in the browser, world 3010's first moon (32.6 km, ice): from 150 km a lumpy
   ball, its craters, its gate's world passing behind it; from 6 to 10 km its ground's own colours, its craters at every size, no console error. Not
   seen in the browser: a landing (in the tests only: flying down there by hand is minutes). The page's `&aim=` now takes where a moon is this beat (it
   took the sky's last working-out, seconds old: a small moon's reach was left behind).
   **Its craters by the rule, 2026-12-14** (the owner, through the biomes session: "Send the fix to real planets"; docs/terrain/2-geology.md 2.9). As many
   as its surface's age makes them (rock.ts `craters1km`, `cratersOver`: the Moon's chronology, D^-2 over 1 km, D^-3 under, never past the equilibrium
   0.08/D²), its surface as old as its star, its system's bombardment seeded 0.3 to 3 (stream 2010), a giant's moons 2 to 4 times more (`rockSurface`):
   world 3000's (4 Gyr) covered, some 140 on its mesh; world 3010's (0.55 Gyr) one. A fresh one's bowl a fifth of its diameter deep (they were a tenth:
   its width taken for its radius), its rim 0.036 of it (Pike); worn shallower, as many as are older than rays last; on ice 0.7 as deep; complex past
   3 km over its pull in g (on ice half): a flat floor, a central peak, shallower. Round on its own ground, not by their angle (the shader's on where it
   is, the mesh's by how far apart on its ground). Its light's in five sizes from 12 cells a radius, each four times finer (from 30, a gap was left
   between them and the mesh's, which hold from 0.07 of its radius), each size's cells as full as the rule makes them; its young ones (`youngShare`: made
   within RAYS_LAST, a billion years, the smaller the more) on a lattice four times coarser, a bowl as made, its ejecta and a few thin rays out to three to
   nine radii, brighter, at most three in ten of its cells (`RAYED`: every small one is young under the equilibrium, few show rays). Not in it: its mesh's
   large young craters' rays (at the Moon's chronology one in some thousands is young), the leading side hit more. A steep fresh wall (some 45°) is
   one the jumper tips on, its legs alone touching (its tests land on a level place).
4. **Stepping out on it.** **Put off, 2026-12-14** (the owner: "Walking out on small moon is postponed for now"): in docs/backlog/03-the-3d-game.md,
   "Walking out on a small moon". The character on a small rock: down towards its middle, changing as one walks round it; its pull a thousandth of a g and less,
   so walking is bounding, and a hard jump sends one off it, into orbit round it or away (Phobos's escape speed 11 m/s, Deimos's 5.6); its frame one's
   own as the jumper's is inside it (jumperFly.ts: "inside it, its frame is one's own"). No air: no sound but through one's own body, one's steps on its
   ground heard through one's boots (lib/ambience/engine.ts, as everywhere).
5. **Down to a big one: its own page** (done, 2026-12-15). For a moon from some 300 km of radius (its land made as a planet's: phase 3's bound), its page as phase 8 made a
   planet's: its land made from its seed and its ground, its gravity, no gate; its sky from there, its planet looming, wide and round (the planets'
   program's exact sum of phase 1), its sister moons, the sun as big as it is from there; made ahead unseen as the jumper heads for it and handed over
   within so many of its radii, seamlessly, and back. To put right on the way: each moon known by its id on every page (space.ts keys `moon0`,
   `planet6moon1` change from page to page; its id kept), the page's own moon never among its planet's moons (else it is a body at its own middle:
   `mostAt` none, every place within its edge), the sun's size from the sun's distance (heavens.ts takes it from the page's world's round, a moon's round
   its planet), the gate's world's moons placed on their sky's planes on their own page as on the gate's world's, every planet index taken for a page's
   world (planet.ts `INDEX`, worldMap.ts, `From`, `Ground.neighbour`, `canLand`, `nearing`).
   **Its page, done, 2026-12-14** ("Start phase 5"). A page's world may be a moon of some 300 km and more (`?body=` its id on the system map: planet.ts
   `MOON`, `WHICH`, `MOON_OF` its planet; smaller ones are rocks, phase 3): its world as phase 1 made it, its map made as a planet's (worldMap.ts, its
   `body` an index or an id), its ground its own by its id (world.ts `homeGround`), no gate. Its sky from it (heavens.ts `From` its `moon`): a moon of the
   gate's world where that world's sky has it, on its own plane (else, seen from the gate's world and from it, its place was two: the system map's and
   the sky's); its axis and its face to its planet as every page draws it (phase 1: on its prime meridian's equator its planet straight up); itself never
   among its planet's moons; the sun as big as from its planet (its own round is its planet's); a giant it goes round drawn once, as the giant where the
   system map gives it a face (only the gate's world's giant has one), else as every page draws it, its kind's plain disc (as the owner keeps them for
   now: backlog, "Gas giants with volumetric clouds"); every planet among its neighbours, its own with them (neighbours.ts `neighboursFrom`, -1). No
   other world's page made while the page's own holds the eye (CameraTrial.tsx `nearing`: a moon's planet is always within the 3,000 of its radii a
   planet's page is made from; the free camera on Moon b went straight over to World 3000's page). Seen in the browser, world 3000's Moon b
   (`planet-3000-3-moon-2`, 1,820 km; fifteen of its system's moons are as big): its grey barren land, a black sky, the low sun on its hills, World 3000
   half lit over its horizon with its own ground and air; no console error. Seen from it, World 3000 is 202,000 km off as World 3000's own sky has Moon
   b; its sister Moon c 45,300 km off from each.
   **Handed over to it by ship** (the owner chose, 2026-12-14: "And go for Option A"). A page draws its own world as a disc only from 200 of its radii
   out (space.ts `HOME_DISC`); nearer, as its land. Planets' pages go over at 240 radii, where both draw it as the same disc. A moon is never so far from
   its planet (Moon b: 31 of World 3000's radii; 200 of its own would be 364,000 km): anywhere between them each page draws its own world as its land and
   the other's as a ball. So:
   - **The two drawn alike.** Each world's land from the edge of its moon's sphere and the ball the other page draws of it, side by side in the browser
     from the same place at the same moment (`?moon=` with `&away=` its radii, `&back` the other way; a moon's page `&land=0,0&fly=`), made alike: their
     light, their colours, their air's rim.
   - **Over at the moon's sphere.** Every page's own world holds the eye within its sphere (heavens.ts `home.sphere`): there, only what goes round within
     it is made ahead (a planet's big moons); out of it, every world one may come down to. A big moon's page is made ahead within three of its spheres,
     heading for it, and takes the ship once within its sphere; its planet's page takes it back once out past 1.1 of it (so it never goes to and fro at
     the edge). Each by voyage.ts as the planets' (`Following.over`: where it goes over, in its radii).
     **Done, 2026-12-15**: a moon's id among the bodies, its sphere (space.ts `moonSphere`: Moon b's 15.7 of its radii); the eye handed with the ship
     (`Following.seen`, its exposure times its adaptation: the page ahead holds it till it takes the ship, then eases to its own reading). Seen in the
     browser (free camera, `&roam`): from World 3000's page 10 of Moon b's radii out, Moon b's page made and taking the ship where it was (16,380 km
     over it, under World 3000 as it should be); from 1.2 of its sphere out, World 3000's page taking it back (160,191 km over World 3000), Moon b's
     not made again going away.
   - **Measured, then made alike** (2026-12-15, both pages at the edge of Moon b's sphere at the same moment, `?moment=`, the eye held as open on
     both, `&eye=`). Before: Moon b's land from there 1.4 times as bright as the ball World 3000's page draws (its land lit by the painted bands of the
     ground on foot, the ball by its dust's law: Lommel and Seeliger's and its phase's, as from the ground and the rocks); World 3000 at a crescent (148
     degrees from full) its land some 3 times as bright as the ball Moon b's page draws, and blue where the ball was grey; the eye 1.19 times as open on
     Moon b's page (each page metering its own world's day side, not the other's disc). **Done**:
     - A moon's land from high up lit by its dust's law, as its ball (globeGlsl.ts `dustLit`, its law by world.ts `homeDust`; faded in from 0.05 to 0.5 of
       its radius up, on foot as before): Moon b's disc now mean (127, 119, 109) where the ball is (127, 118, 108).
     - A planet with air by its phase as its own air lays its light (world.ts `airPhase`: planetAir.ts spreadOf over its full's), not Lambert's: at 148
       degrees 0.11 of its full where Lambert's had 0.018, as bright as its own page's land from there (median 94 to 93). Half lit, as before (0.30
       to 0.32). Every planet with air at a crescent in every sky is so much brighter now.
     - The eye handed with the ship settles to the page's own reading over seconds once let go (glSky360.ts `SETTLE`: 6 s), not one.
     Left: World 3000's crescent a little bluer as its land (mean 96, 98, 107) than as the ball (101, 103, 101).


## For the owner to choose

- How a ship goes over between a planet's page and its moon's: settled, 2026-12-14 ("Option A": phase 5 above).
- Every moon made, the small ones as asteroids, the big ones worlds: settled, 2026-12-14 (the owner, above); the asteroids first (phases 3 and 4), then
  the big ones (phase 5).
- The bound between them: some 300 km of radius proposed (the smallest dwarf planet's, the smallest world a page is made for today); the gate's world's
  moons are some 150 to 2,200 km, so its smallest would be rocks too.

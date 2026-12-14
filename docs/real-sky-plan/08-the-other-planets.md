# The other planets of a system (Play in 3D)

The owner, 2026-12-14: "make every planet in a star system use our planet generation, so it can have its real texture in the sky (and atmosphere and
eventually just let us go to them like we currently do on the gate's world)". Part of [the real sky](../REAL_SKY_PLAN.md), its item 6 (the rest of the
sky): the other planets were still left out of Play in 3D's sky. Play in 3D only (`web/src/tuner/camera/`): the 2D game keeps its own sky and its own
star map.

## What there was

- **The system** (shared): `starSystem(env, seed)` lays out the gate's world's planets (system.ts `planetsOf`: rocky, dwarf, gas giant or ice giant by
  the light they get, each its distance, light, radius and count of moons). The star system map makes each a world in figures (moons.ts
  `neighbourWorld`: its mass, gravity, warmth, its air of a kind, none, thin, earthlike, thick or hazy, with its gases, its day, its tilt, its rings) and
  its moons (`neighbourMoons`); bodies.ts puts every body where it is at a moment (`systemBodies(...).places`), the gate's world turning in the same frame.
  The 2D sky (sky.ts `systemSky`) shows the neighbours as points, a colour and an albedo of 0.3 by kind (`neighbourLook`).
- **Play in 3D's sky** (heavens.ts `heavensAt`, from that same frame): the sun, the moons, the giant the world goes round, the other suns. No other
  planet. Drawn in one pass over the view (glSky360.ts FS: the giant and the moons as balls lit from where they are, the stars as points by their
  magnitudes), through the air and the eye (`asSeen`).
- **Our planet generation** makes one world: the gate's (`seededPlanet(seed)`, then globeMap.ts `globePlan(env, seed, body, age)` off the page, its finer
  levels, its land). Play in 3D's system map (M) bakes the ground of a gate's world by its seed (maps/ground.ts, groundWorker.ts: a cube of 512 a face
  from its map's cells, in workers, once). Nothing made the other planets' worlds.

## The rule: each planet a world of its own

Each rocky or dwarf planet of the system gets an `Environment` and a body from our own generation, deterministic from the gate's seed and its place in
the system, and true to what the system says of it: Play in 3D's own code (camera/neighbours.ts), reading the shared lists, changing none.

- **Its own seed**, for every draw of its own (its land's noise, its plates, its colours): `neighbourSeed(seed, index)`, stream 3100 + its index.
- **Taken from the system**: its star's temperature, the light it gets (`insolation`), its radius (`body.radius`), its air as the system map has it
  (`neighbourWorld`'s `atmosphere`: the same gases, pressure, dust, haze and clouds; none airless), so its warmth is the map's card's (the same
  `surfaceTemperature`); its mass, gravity and iron (the same draw); its day (as long against the gate's as the map's spin is: a day of theirs as long as
  the gate's day is the map's pace) or locked; its axis's tilt; its year (its orbit's, the map's motion); its moons (as many as the map shows, three at most).
- **Chosen from that**, as the gate's world's are from its air: its biome by its air and its warmth: airless, a dead rock, or ice when it gets under a tenth
  of Earth's light (the map's card shows those icy grey); a thin Martian air, a desert or a dead rock; an Earth's air with oxygen (life made it), a living
  biome whose worlds are as warm (environment.ts WORLDS' warmths, copied), a hot one a desert, a frozen one ice; an Earth's air without oxygen, rock under
  an air with its seas (ice cold, desert hot); a thick one, a volcanic hell (a Venus); a hazy one, a Titan (ice). Its variant by its own seed.
- **Its body** (`PlanetBody`), as system.ts makes the gate's (copied, since `bodyOf` is the 2D's): its core molten by its mass and its star's age, its crust's
  regime (geology.ts `regimeOf`), its field, its air's scale height, whether life is there (its biome's). No giant kneads it.
- **Never** `starSystem(env, seed)` on a neighbour's environment: that would make it a system of its own round other stars. What the map's making reads of
  it (globeMap.ts: its orbit's days) is given to it.
- **Giants keep their faces.** The giant the world goes round is drawn as it is (real-sky-plan/05 phase 4). The system's other giants are no worlds of ours
  (no ground): their light by their kind's measured albedo, plain discs of their colour (phase 4, their faces, put off: volumetric clouds, later).

What it reflects, as its light in the sky (heavens.ts `planetAlbedo`, by colour, as the home planet's for its planetshine): its open sea, its ice, its land
and its clouds under its air. Measured to check it against (Mallama, Krobusek and Pavlov 2017, their Table 7, geometric albedos in V): Mercury 0.142,
Venus 0.689, Earth 0.434, Mars 0.170 (B 0.088, R 0.288: red), the giants as GIANT_ALBEDO has them. A Venus's clouds are far thicker than the Earth's
(3.7 on the mean): some 40 thick, such as alone reflect what Venus does over all its light (its Bond albedo 0.76, NASA's fact sheet) by two streams
(Bohren 1987); with its air over them some 0.86 in the visible, where Venus takes less.

## Phases

One at a time, each with the owner's OK before the next. Cheapest first; the last ones go there.

1. **Each a world, and its light in the sky where it is** (done, 2026-12-14). Every rocky and dwarf planet its Environment and its body
   (neighbours.ts `neighbourOf`), what it reflects by colour from them; every planet in heavens.ts (`planets`: its way where the system map has it, as big
   as it is, the way to its sun from it, the light it gets beside the home planet's, whether it is before its sun); in the sky (glSky360.ts) a point as the
   stars are while its disc is under a pixel or two, a ball lit by its sun from where it is once bigger (its phase, Lambert's light over its disc), as bright
   on the whole as its world makes it (its geometric albedo by its phase: with air a Lambert ball's, two thirds of what it reflects; airless, the Moon's law,
   bright ice's for an icy one; a giant, its kind's), hiding the stars behind it, hidden by the moons and the giant, hiding its sun where it crosses it, through
   the air and the eye as all the rest. Its sea's share from its world's water (geology.ts `globeLand`), its ice from its climate by latitude (where its
   summer stays under freezing), its land from its covers' colours (its plants only where life is): an estimate till phase 2. Left out when fainter than
   the faintest star drawn. Over the first 300 worlds' 1,491 neighbours: 37 % dead rocks, 10 % ice, 8 % Venuses, 7 % deserts (the rest giants); an Earth's air
   comes 3 % of the time, nearly always frozen or too hot (the system map's figures), so no living neighbour yet. What they reflect full, against the
   measured: the Martian ones 0.31, 0.17, 0.08 by colour (Mars 0.29, 0.17, 0.09), the airless 0.18, 0.17, 0.16 (Mercury 0.17, 0.14, 0.11), the Venuses
   0.55 to 0.61 (Venus 0.69: its light is not a Lambert ball's near full), the hazy 0.26 (Titan 0.22). Round red dwarfs the inner ones pass a tenth of an
   AU off with hundreds of times the light: some at magnitude -10, as TRAPPIST-1's would be. Seen in the browser pane: seed 8 on day 26 at 18:45, its
   sun 6.7° down, a Venus-like neighbour at -9.7, 8.6° up over the dusk glow, a white point where heavens.ts puts it; at a 2° view a small lit disc,
   lit from below; seed 15 (locked to its sun) from 3,000 km up, a gas giant passing close, 13.9° across, full and evenly lit, a moon of the home planet
   eclipsed before it. Not seen: a rocky neighbour's crescent big enough to judge its shape (the narrowest view is 2°: a 95" world is ten pixels), a
   transit; the frame time. A close giant is a plain disc of its colour (phase 4 put off).
2. **Its ground** (done, 2026-12-14). Its map made off the frame, in a worker, after all else (maps/ground.ts `neighbourGroundOf`: the sky's asked for
   once the land round is loaded, with the system map's; groundWorker.ts): `globePlan` with its own Environment, body and seed, what it reads of its
   system given (globeMap.ts `MapOrbit`: its year, its moons and its sun raising its tides), no giant of its own (`giant: 'none'`: its own seed would roll
   it one); its ground baked as the system map bakes a gate's world's (surface.ts), laid from where one would stand on it (`neighbourPlace`: on its equator,
   its sun overhead there if it is locked), a cube of 128 a face and its smaller copies, kept for the visit: some 1 s its map, 1 s its faces, one planet
   at a time (seed 8's six 41 s after the page opened, the gate's world's first). What it reflects then from its ground's mean (linear, each texel by how
   much of the ball it covers) under its air and its clouds (heavens.ts `planetOver`): seed 8's Martian one 0.31, 0.15, 0.09 full (Mars 0.29, 0.17,
   0.09). On its disc (glSky360.ts): six layers of one picture a planet, read where its disc is drawn, as fine as a pixel covers of it, through a turn
   from the gate's land onto its map (neighbours.ts `groundTurn`, its axis and meridian as the system map turns it); its light at a place by what its
   ground reflects there beside its whole, to first order through its air (`veil` + `seen` g): airless all its ground, a Mars's thin air most, a Venus's
   deck none. On its ball in the system map, as a gate's world's (glMap.ts; a world the map draws by its clouds, a Venus, a Titan, keeps them), asked
   for once it is drawn 6 px across. New to the land's rules: an airless world of ice has ice on its coldest ground, a share of its own, 30 % to all
   (kit.ts `ICY`: Callisto to Europa); it was a dark rock (no gate's world is one). Seen in the browser pane: seed 8's planet VI in the system map,
   orange, dark lowlands, pale uplands, a white polar cap; its planet I, a Venus, its clouds kept; seed 506 from 3,000 km up, its desert neighbour 1.7°
   across 25° from full, dark markings on an orange disc, its limb shaded away from its sun; seed 15's icy one, nine tenths ice, an even disc in its red
   sun's light. No error in the console, 60 frames a second there. Not seen: a crescent's ground; the frame time in a heavy view.
3. **Its air** (done, 2026-12-14). Each rocky planet's air as the sky draws it far off (planetAir.ts; neighbours.ts `airOf`), from its own layers (air.ts
   `airLayers`: its gas's scattering, its dust's and haze's and their g, all it takes, its scale height by what scatters; its clouds' share, their deck by
   two streams), its heights as they are; a thick air's only what is over its deck, which tops at some 40 mbar (Venus's at some 70 km). On its disc
   (glSky360.ts; a row of five texels a planet in a small float picture): its ground or its clouds seen through its air by two streams (what it scatters
   goes on, bounced between them), its air's own light once scattered in a flat layer (Chandrasekhar's: Rayleigh's blue, its dust's and haze's colour
   forward), each lit as it is there: past its terminator the air over its shadow lit through the air the light grazed, the terminator soft; round its limb
   what a way grazing it meets, to nine scale heights; an airless one as the Moon's (Lommel and Seeliger's, as bright to its rim). How bright it is on
   the whole stays phase 2's: that light laid over its disc by its phase (`spreadOf`, once a phase step: world.ts), so its point and its disc agree. Seen in
   the browser pane from 3,000 km up: seed 410's Venus at 109° from full, its deck smooth, its terminator soft into a faint twilight; seed 741's Earth-like
   air over a hot desert at 110°, its ground veiled, paler towards its lit limb; seed 42's Titan-like haze near full, tan-orange, a thin bright rim at its
   limb, its ground still showing (the system map's haze thinner than Titan's); all in their red dwarfs' light; no console error, 8.3 ms a frame there.
   Not seen: a crescent near its sun (its ring lit from behind), a Mars's dusty limb big enough; the frame time in a heavy view. Not done: its clouds where
   they are (a veil by their share), more than once-scattered light in its twilight, its dark side's light.
4. **The other giants' faces**: put off (the owner, 2026-12-14: gas giants are to have "proper volumetric clouds, that's for later, so let them keep
   their current visual for now"). The giant the world goes round keeps its face as it is (real-sky-plan/05 phase 4); the system's other giants stay plain
   discs of their kind's colour, as bright as their kind is measured (phase 1); no faces of their own from shared giant.ts by seed. Their real look will
   be volumetric clouds, later (docs/backlog/03).
5. **Their light, both ways** (done, 2026-12-14). Each other planet one more body lighting the air and the land (world.ts `bodyLightsOf`, kind
   `planet`: its light as the sky draws it, neighbours.ts `neighbourLightsOf`; the brightest of all the bodies first, as many as the land takes), on the
   land, the trees, the gate as the moons' is, and in the eye's meter, its disc in the sky's as the giant's. The planet's own light on each one (planetshine,
   as on the moons: what it reflects, by its phase seen from there, as big as it is from there), its dark side lit from where the eye nearly is (glSky360.ts,
   its row's sixth texel). Over 1,500 worlds the brightest at night are outer giants at opposition near red dwarfs: seed 559's (no moon) some -13.3, a
   little more than a full Moon; seed 418's -18.8 (its world a giant's moon, its own giant brighter still); a tight system's inner rocky ones some -10, at
   dusk and dawn only. Seen in the browser pane: seed 559 at day 54, 0 h, its sun 38° down, its giant neighbour 37° up, a small bright disc, the air round
   it lit, the land under it lit as by a moon where the night's own light alone leaves it near black. Not seen: a crescent's dark side in the planet's light
   (seed 741's, 3.3° across, was against the planet's own bright twilight limb, where it cannot show); the frame time.

The owner's choice for going there, 2026-12-14: "Fly there through space, no gates, only accessible with ships through space travel. Make it efficient
(only load a planet that's big enough to show details, else just keep a colors dot representing the planet from afar)". So a planet is never loaded for
being in the system: a dot of its colour while it is a dot (phase 1), its disc with its ground and its air once it shows a few pixels across (phases 2 and 3),
a finer ball near it (phase 7), the whole world only to land on it (phase 8). Each stage made only when it shows, and let go once it no longer does.

6. **Space as it is, in the system's frame** (REAL_SKY_PLAN item 7). The camera (the free camera's now, the ship's once it flies) out of the home planet's
   sphere into the system's: where it is kept on the processor in metres from the system's middle (doubles), and everything drawn from where the eye is
   (each body by its way and distance from the eye: the card's single floats never meet an astronomical unit); the stars still, the planet turning under
   it; the home planet drawn from space as now while it is big, a disc and then a dot as it falls behind (the same stages as its neighbours'); its moons,
   its giant, its suns where they are from there. Phase 2's ground then asked for only once a planet's disc is drawn a few pixels across (its dot's colour
   and light its estimate till then), from the home planet as from space: most worlds bake nothing for their neighbours. Nothing else loaded.
7. **A neighbour near**. As one comes up to it its disc grows: its ground of 128 a face carries it to some 250 pixels across; past that a finer one baked
   from the same map (512 a face, as the gate's world's for the system map, some 2 s in workers, made as it nears and let go as it falls behind), and it is
   drawn as a ball in the scene as the home planet is from space (globeGlsl.ts: its air over it, its night side, its clouds' veil; its moons round it), its
   land's levels not yet. Still no world loaded: a map and a picture.
8. **Down to it: loaded as the world**. Within a few of its radii (where the home planet's own land's levels begin to show from space), its own page made
   under cover as the wormhole hides the next world (voyage.ts: a frame inside this one; here its air's glow as one comes into it, or a fade over an
   airless one): planet.ts takes its world from the gate's world's seed and its place in the system (neighbours.ts: its Environment, its body, its seed;
   its map with what it reads of its system), its map off the page, its levels, its land; its sky the system seen from it, the gate's world among its
   planets (heavens.ts from any planet of the system); the ship handed over where it is and as it moves. No gate on it: one lands where the ship sets down,
   its ground made under it as one comes. Leaving: up out of its sphere, the same the other way, the home planet's page made again as one nears it.
9. **Only by ship**. In play the free camera stays within its planet's sphere (out past it only as a tool, an address's word); the other planets reached by
   flying a ship there (the puddle jumper's flight, jumper-plan/09, its own phases in another branch), what is seen and heard handed with it.

**How a ship goes fast between them** (the owner, 2026-12-14: "We'll have the ships go fast in a similar way Supercruise does in Elite Dangerous"). Elite
Dangerous's Supercruise, as its wiki has it: at most 2,001 c, out of reach of any body, some 57 minutes to get there; how fast one may go set by how near the
bodies are and whether one heads towards or away from them (towards, slower; away, faster). Ours the same in kind, its numbers ours, set to our systems on
the owner's word:
- **Into it** clear of a planet's pull (some radii out, over its air), from the ship's own flight; never near the ground.
- **Its speed** grows on its own as one keeps going, faster the faster one goes, up to its most in open space; at each place a most it may go, by its distance
  from every body of the system and their masses (a planet's, a moon's, a giant's, a sun's), lower heading towards one: so one slows of oneself coming up to
  a planet, and goes on fast past it or away from it. In a tight red dwarf system its neighbours seconds to a minute apart, a wide system's a few minutes.
- **Out of it** near the one aimed for, slow enough there: one drops out at its edge, on the ship's own flight, whence phase 8 lands it; too fast, one goes
  past and comes round. Where it is drawn: phase 6's frame (each body from where the eye is), the stars among which one goes still, each planet by its
  stage (its dot, its disc, its ball) as it comes.
- In phase 6 the free camera goes by it out in space (to try it before the ship flies); in phase 9 the ship alone.

## For the owner to choose

- Phase 4's giants: settled, 2026-12-14 (the owner): plain discs of their colour for now, no faces by seed; their real look volumetric clouds, later.
- Going there: settled, 2026-12-14 (the owner): flown there through space, by ship only, no gates; each planet loaded only once it is big enough to show
  its detail. Where one lands: where the ship sets down.
- How long a trip takes: settled, 2026-12-14 (the owner): as Elite Dangerous's Supercruise ("How a ship goes fast between them", above); its numbers to
  set by trying them.
- Phase 6 before the jumper flies: the free camera carrying the eye out there till the ship can (phase 9 then shuts that to play).

## Rules it keeps

- The 2D game is a separate game: neighbours.ts reads `neighbourWorld`, `neighbourMoons`, `landCover`, `globeLand` and the rest; nothing in
  `packages/shared` changes. The 2D star map's card and Play in 3D's world agree because the one is made from the other.
- No world's own number in a shader's text: the planets through uniforms (`u_planets`, `u_planetSun`, `u_planetLight`, `u_planetCount`; PLANETS a fixed 10, the
  most a system has besides the gate's world).
- What is unseen is not drawn: a planet fainter than the faintest star is left out before the frame; a pixel far from every planet and its air costs a
  test each; its air and its ground read only while its disc shows.
- A planet's map is made once, off the frame (a worker, kept for the visit, one planet at a time after all else), never per frame; its ground read on
  its disc alone, the sky worked out again as it comes (CameraTrial.tsx).
- Its land may change freely while the game is in development; the gate's world's draws are untouched (its neighbours draw on streams of their own; a gate's
  world's map is the same given its own `MapOrbit` or not).

## Sources

- Mallama, A., Krobusek, B. and Pavlov, H. (2017), Comprehensive wide-band magnitudes and albedos for the planets, with applications to exo-planets and
  Planet Nine, Icarus 282, 19 (arXiv:1609.05048): the planets' geometric albedos by band, Table 7.
- NASA's planetary fact sheets: Venus's Bond albedo 0.76 to 0.77, geometric 0.689.
- Bohren, C. F. (1987), Am. J. Phys. 55, 524: a layer's two-stream reflectance; Russell, H. N. (1916), ApJ 43: the Lambert sphere's phase law;
  Allen's Astrophysical Quantities: the Moon's (as in [05](05-the-light-from-the-star.md)).
- The Elite Dangerous Wiki, Supercruise (https://elite-dangerous.fandom.com/wiki/Supercruise, as a search quoted it, 2026-12-14; the page itself refused us):
  its most 2,001 c, some 57 minutes to reach it, how fast one may go set by how near the bodies are and one's heading.
- Patterson, G. W. et al. (2010), Global geological mapping of Ganymede, Icarus 207, 845: its light terrain some two thirds of it (kit.ts `ICY`).
- Chandrasekhar, S. (1960), Radiative Transfer (Dover): single scattering in a flat layer (planetAir.ts `faceAir`); Lommel and Seeliger's law for a dusty
  ground.
- Seiff, A. et al. (1985), Models of the structure of the atmosphere of Venus from the surface to 100 km altitude, Adv. Space Res. 5 (11), 3 (the Venus
  International Reference Atmosphere): its cloud tops at some 70 km, some 40 mbar (neighbours.ts `DECK_TOP`).

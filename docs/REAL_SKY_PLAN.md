# The real sky (Play in 3D)

The owner's request, 2026-12-10: "Make the planet orbit its real sun, don't fake it in the sky, same for moons, make the sky from the ground
realistic." Play in 3D (src/tuner/camera/) had taken its sun, its moons and its stars from the 2D game's sky clock (shared environment.ts
`skyClock`): the sun placed by its hour and the calendar's declination, each moon at a fixed declination of its own and a size picked by seed, the
stars a field turned once a planet day; from space the moons were put along those directions at the star map's distances. Its sky from the
ground was the 2D game's painted gradient (five stops by height, a glow round the sun); only above some 500 m did the real air (globeGlsl.ts
airAlong, the one seen from space) take over. The 2D game keeps its own sky: nothing here changes it.

## What is real now

1. **The bodies where they are** (done, 2026-12-10; web/src/tuner/camera/heavens.ts, test/heavens.test.ts). The planet goes round its star on its
   orbit and turns on its leaning axis (shared bodies.ts, the star system map's model, on the game's year and day): the gate's ground, its up,
   north and east, are worked out in the system's frame at each moment, and every body is seen from there. The sun's path through the day is the
   game's hour (the same as the 2D's), its height through the year the real one's (its declination asin(sin tilt · sin λ), the 2D's a sine of it:
   up to a degree or two apart on a steeply leaning world). The moons go round the planet on orbits of their own: as far off and as big as the
   star map has them, new and full at the moments the 2D's sky has them so (their phases the same), each in its Laplace plane (Tremaine, Touma and
   Namouni 2009: near the equator for a near moon, near the planet's orbit for a far one) tilted up to 6° off it about a line of its own (stream
   2050). Seen from where one stands: a near moon is a little bigger overhead than on the horizon, and not quite where it is from the gate. The
   stars stay still among the bodies: the planet turns under them, a sidereal day.
2. **What the sky shows of them, as it is** (done). The sun and the moons at their real sizes from the ground as from space (the 2D's are drawn
   some 5 times as big); the moons lit from where they are; eclipses as they come: a moon in its world's shadow darkened by how far into it,
   lit a dim copper by its world's air (none without air: `umbra`); a moon before the sun hides it as their discs meet (`covered`), the sun's
   light on the land, in the air and in the glare cut as much. With this world's three moons, the near one goes through the shadow every few
   days; two solar eclipses in two years are seen from the gate (days 88 and 335 from 2026-12-10).
3. **The air from the ground** (done). The sky seen from the eye is its planet's own air (globeGlsl.ts AIR_GLSL airAlong: its gas and its dust by
   their scale heights, the sun's light left at each height by the planet's shadow), worked out each beat from where the eye is into a picture all
   the way round (glSky360.ts `see`, SKY_VIEW: 256 by 128, finer near the horizon), which the sky and all that fades into it read (SKY_GLSL
   `skyAlong`): one air from the ground to space, the 2D's gradient gone from the 3D sky. What shines beyond (the sun, the moons, the stars) is
   seen through all of the air that way. The air between the eye and the land (glsl.ts `airAt`) is Beer's law along the way, each of the gas and
   the dust as thick as it is at each height, so the land is hazier near the ground than from above it, and the far land bluer as the air takes
   its red less.
4. **The sky as the eye sees it** (done; the owner's request of the same day: "realistic looking scattering, on par with our 2D version, and
   better if able"). The air in layers (air.ts, test/skyAir.test.ts): its gas, its dust low (as high as the gas on a dusty world: Mars's), its haze
   higher the thicker it is and of what makes it (Titan's orange under methane, else pale droplets), its ozone in a layer at 25 km (on Earth's
   scale; what it takes of each colour averaged over what that colour sees, so the dusk overhead stays blue), its own glow at 95 km. The light
   scattered many times, a table made once a world (glSky360.ts MANY_FS, Hillaire 2020: 64 ways round, the ground's light sent back): twilight
   keeps its colours, the horizon its whiteness. The air lit by the sun and the brightest moon, each by its phase (Rayleigh's; Cornette and
   Shanks's for the dust and the haze), the sky's picture kept in floats. The sun a real disc, darker to its rim (Hestroffer and Magnan), flattened
   and raised on the horizon by the air's refraction (Bennett's), with the glare a camera has round it (CIE's, Vos 2003, some of an eye's). The eye
   (`eyeFor`, test/skyEye.test.ts): its meter reads the sky's picture every few beats, and from high up the planet under it and the sun in view;
   it opens at dusk and at night (not all the way: a night stays dark), quickly as the light grows, slowly as it fades, and closes from space over
   the bright day side (clouds white, seas dark under their blue air, as in photographs of the Earth). In the dark its rods take over (globeGlsl.ts
   `asSeen`, from some 3 cd/m² down to 0.003): the colours fade to a grey-blue, as the 2D's nights are. The airglow is the length of the way
   through its layer, never sampled. The stars by their magnitudes (Pogson's), as many as the eye sees, points, their colours faint. The 3D's
   exposure is 0.55 of the 2D's (world.ts `EYE`): its curve keeps a bright blue blue where the 2D's whitens it, and the same exposure had run it
   into its shoulder.

8. **Its clock running** (done, 2026-12-13; the owner's request: "Make the day/night cycle active, by planet rotation (physically accurate with
   the star map)"; web/src/tuner/camera/dayClock.ts, test/dayClock.test.ts). The moment Play in 3D shows runs by itself; everything above follows
   from it. Live (as it opens) it is the server's moment: every player's, the 2D game's sky's and the star map's "Live", the planet turning once in
   its day as the map's card says ("Its day: 16 min in the game": `env.day.minutes`, the game's own pace, 12 to 60 minutes of ours for a seed's
   world, Earth's 24, `EARTH_PACE`), its seasons going by in its year; one arrives at a world at its own hour, by night too. The panel's World:
   Time held, its own pace, or 10, 60 or 300 times faster, a day never in under 4 s (`DAY_LEAST`, as the scene viewer's: on a world of
   2-minute days 300 becomes 30); Now back to the live moment; the Hour and the Day set by hand go on from there at the pace picked. Held by the
   address (`?hour=`, `?day=`, `?now=`, `?shot`: the bench's pictures see the same sky each time; `&pace=` runs it from there). Through the gate
   the same moment goes on, at the pace picked as the days of the world come to allow it (Kept `clock`). A world locked to its sun keeps it where
   it stands (skyClock's phase is fixed: its hour too), its moons and stars going round. Play in 3D's maps read the same clock as they draw
   (maps/StarMap.tsx `at` a function: its pace 1 follows it). The sky is worked out again each time the sun has moved a quarter of a pixel
   (`skyEvery`, a twelve-thousandth of a day, every beat at most; since 2026-12-15 its bodies and the day's edge every beat, `skyPlaced`); the light's table by the sun's height only every 30 s of its time
   (world.ts `DAY_TABLE_EVERY`: it takes 4 ms, the rest 0.3).
   **Since 2026-12-17, 1× is real life** (the owner: "a day on Earth lasts a real day, and every other world's day follows in proportion"): its live
   moment is the real date's (`realMoment`: the Solar System as it really is now), gone through `REAL` (1/60) as fast as the 2D game's clock; the paces
   are Held, 1× (real), 10×, 60× (the 2D game's) and 300×, all times real life. The 2D game's clock and `EARTH_PACE` are as they were.

The panel's World has a Day slider (so many of its days from today, `&day=` in the address): the year's sun, the moons' month, the eclipses.

## To come

Each in docs/backlog/02-the-worlds.md until it starts.

5. **The planet lit by its star through its own air** (done 2026-12-14, all six phases; the owner's request: "No fake light on the planet or simplified
   version of it"; its plan: [real-sky-plan/05](real-sky-plan/05-the-light-from-the-star.md)). Before it the land was lit by the 2D's look (light.ts
   lightOf, lib/atmosphere.ts), the far land and the planet from high up by two 2D rows (`dayAt`), each switched into the other (the disc seen
   from space); in six phases: the sky's light per world from its air, the near land by it, the far land and the planet by it, the other
   bodies' light, the night, the air between the eye and the land (its own aerial perspective, TERRAIN_RULES 3.12). Phases 1 (the sky's light
   per world), 2 (the near land lit by it, one eye for land and sky, the screen's sRGB) and 3 (the far land and the planet by the same light,
   at each place its own: no disc), 4 (every moon, the giant and the other suns lighting the land), 5 (the night's own light, the flashlight
   and the gate's light as lamps) and 6 (the air between the eye and the land as it is, the weather's fog and dust in it) done, 2026-12-14. The aurora, in the night's phase, done the same day: [real-sky-plan/06](real-sky-plan/06-the-aurora.md).
   Where it began, and the light it was to be: [real-sky-plan/07](real-sky-plan/07-the-light-where-it-began.md). One light for everything drawn (the place's
   lamps in every program, the gate's own light redone as lamps, the puddle jumper in the scene's light), done the same day: [real-sky-plan/09](real-sky-plan/09-one-light-for-everything.md).
6. **The rest of the sky**: the other planets as the bright points they are (shared sky.ts systemSky has them), a close pair's second sun and a
   far companion, a gas giant the world goes round (the stars by their brightness came with phase 4). A close pair's second sun, a far companion and the gas giant the world
   goes round drawn and lighting it, 2026-12-14 (docs/real-sky-plan/05 phase 4). The other planets, each a world of our own generation (the owner: "make
   every planet in a star system use our planet generation, so it can have its real texture in the sky"), in nine phases, the last four going there by ship:
   [real-sky-plan/08](real-sky-plan/08-the-other-planets.md), and its phases 6 to 9 [real-sky-plan/10](real-sky-plan/10-going-to-the-other-planets.md); its phases 1 to 8 but 4 done, 2026-12-14 (each a world, its light in the sky where it is; its ground baked, on its disc and its ball; its own air on its disc;
   their light on the land, the planet's on them; the eye out in the system, everything from where it is, Supercruise; a near one finer, its moons round it;
   going down to one, its page made ahead unseen and the ship handed over).
   A giant's other moons, and every planet's wherever they could be seen, drawn since 2026-12-14 (the owner's rule "In the sky, every possibly visible bodys should be visible": [real-sky-plan/12](real-sky-plan/12-every-body-in-the-sky.md), with what the night sky lacks, for the owner to choose). The moons as the planets became, in five phases: [real-sky-plan/11](real-sky-plan/11-the-moons.md) (2026-12-14): each a world, drawn as it is, its turning matched; the small ones as asteroids, landed on (phases 1 to 3 done), walked on (phase 4, put off to the backlog); the big ones worlds of their own pages, flown over to by ship, each world drawn alike by both pages where the ship goes over (phase 5, done 2026-12-15).
7. **Space as it is**: from high up the camera turns with the planet (it is drawn in the planet's frame); far out, it would keep still among the
   stars and see the planet turn under it. Done as the other planets' phase 6, 2026-12-14 ([real-sky-plan/10](real-sky-plan/10-going-to-the-other-planets.md),
   space.ts): past 30 radii the eye kept still among the stars, from the body whose pull holds it; everything drawn from where it is; the planet a disc
   past 200 radii.

# Phase 5: the planet lit by its star through its own air (Play in 3D)

The owner, 2026-12-14, after a video from space to the ground on P3W-451: "Light should come from the star(s) and planetshine from
moons/giants/other bodies only. No fake light on the planet or simplified version of it. Make the planet light up properly according to its
atmosphere, and the light from space reaching it realistically, scattered through the atmosphere depending on its composition etc."
Part of [the real sky](../REAL_SKY_PLAN.md) (its phase 5, with the bodies of its phase 6 that light the land).

## What there is (2026-12-14)

Mapped from the code; the sky is real, the land's light is not.

- **The sky** is the world's own air (air.ts layers: gas, dust, haze, ozone, by their scale heights and colours), its light the star's
  (`u_star`: the star's colour times its light at the planet, the Sun at the Earth 1) and the brightest moon's, scattered once along the way and
  many times by a table made once a world (glSky360.ts MANY_FS, Hillaire 2020), seen through the eye's exposure and adaptation (`asSeen`).
- **The near land and what stands on it** (terrain, rocks, trees, grass, the gate, the DHD, the character) are lit by the 2D game's look:
  world.ts `skyAt` runs the 2D `skyLook` and `weatherLook` (lib/atmosphere.ts `groundLight`: one slab of air, nine samples of a dome; compressed
  as y^0.4 for the screen, moonlight times 150, a night hue), light.ts `lightOf` splits it into the sun's and the shade's (the shade 0.44 of it,
  the 2D's), `shadedBy` gives the shade the real sky's colour, `withoutSky` an airless world's (8 % bounce). Uniforms `u_direct`, `u_ambient`,
  `u_wash`. Already squeezed for the screen: no exposure, no `asSeen`; the land and the sky are not in the same units.
- **The far land and the planet from high up** (globeGlsl.ts `litGround`): its colour times `dayAt(sun height)`, a table of two 2D rows
  (`weatherLook` light, and `plainLight` with its own twilight, world.ts `dayTable`), its slopes in bands. Where the near land meets it, glTrial.ts
  mixes the one light into the other (`planet`: 210 to 400 km from the chart's middle, under the sea's level, pixels over 300 m): the disc seen
  from space, the "terrain shadow square" seen near the ground at a low sun.
- **Moonlight, other bodies**: the land has the 2D's moonlight; no second sun, no giant's light, no other planets in the 3D's light.

## What it will be

One light, physical, the same for every pixel near or far, in the sky's own units, through the same eye:

- **The star's light** at a point: `u_star` (dimmed by an eclipse) times what the air leaves of it on its way down to that point
  (`sunThrough(height, sun's height there)`, the air-mass table on unit 7: by its composition, so reddened low on the Earth, little changed on a
  thin dry world), times how the ground faces it, times what stands in its way (the shadow maps, the land's own). Gone below the horizon as the
  star's disc sets (no twilight of its own: what light is left is the sky's).
- **The sky's light** at a point: the light the whole sky sends down to it, worked out once a world from the same air into a table by height
  and the star's height there (Bruneton and Neyret 2008's irradiance, from the many-scattering's directions already summed in MANY_FS): blue
  under the Earth's air, butterscotch under Mars's by day, the twilight's own after sunset, none at all without air. A slope gets the sky's share
  it faces and the ground's light from below for the rest (the ground's colour round it, lit as it is).
- **The other bodies**: each moon and a giant the world goes round as a Lambert sphere (Russell 1916: its light at full phase its albedo times
  (radius / distance)^2 of the star's, less by its phase), each through the air the same way; a close pair's second star and a far companion as
  stars. Worked out: Jupiter from Europa at full phase is 0.6 % of the sunlight there (albedo 0.54, 71,492 km at 671,000 km); the full Moon from
  the Earth some 2.5e-6 of the Sun (0.25 lux against 100,000).
- **The night**: the airglow (already in the sky) and the starlight, some 0.002 lux on a moonless Earth night, as light on the land too.
- **One eye**: the land's light in the sky's units, through the same exposure, adaptation and `asSeen`; the meter reads both. Nothing calibrated
  to the look before (the owner, 2026-12-14: "Don't calibrate to world's 3000 light of before, it wasn't a reference, I just want REALISTIC light
  behavior"): the land's colours taken as what they reflect (sRGB made linear), the light's radiance off them, the eye's curve, then the screen's
  own encoding (sRGB), for the sky as for the land; the meter aims the view's mean at mid-grey, as a camera's does.
- **The art kept**: the land's bands (docs/land-up-close-plan/10 R2: one light in bands, the owner's) shape how a slope takes the light, not how
  much there is: no more "level ground has the light as it is" (its division by the sun's height); a low sun lights level ground little and the
  eye opens for it, as for the sky.

## Phases

One at a time, each with the owner's OK before the next.

1. **The sky's light, per world, from its air** (done, 2026-12-14: skyLight.ts, test/skyLight.test.ts; its table on unit 8 since phase 3). Its twin, light on level ground per unit of the star's: on the Earth's air 9 % of it the sky's with the sun at 60°, 18 % at 20°, 55 %
   at 5°, blue; under Mars's 36 % at 60°, reddish; nothing without air. The card's table on world 3000 agrees with its twin on that air within
   2 to 18 % by day, blue for blue; past sunset the card's is darker (the twin's many-scattering in eighths of the star's height smears the day
   into it): 3e-4 of the day at -3°, near the measured 40 lux in 100,000. On P3W-451 all of it 0. The table of the light the sky sends down, by height and the star's height there (RGB; with
   what the ground sends back), made on the graphics card once a world beside MANY_FS, on unit 8 in place of the 2D's `dayAt` rows (doc 10:
   the far land's program has no unit free). Its twin in TypeScript at a low resolution for the tests: on the Earth's air at a high sun the sky
   some 10 to 20 % of the light on level ground (Iqbal 1983), its colour blue; under Mars's air reddish by day; at the star's setting the sky's
   light alone; none without air. Nothing drawn changes yet.
2. **The near land and what stands on it lit by it** (done, 2026-12-14). light.ts `starLight`: the star's light at the planet (less an eclipse)
   as the air leaves it where the eye is (air.ts `sunLeft`, its exact path), the sky's from phase 1's table (read back once), the brightest moon's
   the same way (its way where the eye is: world.ts `moonLightOf` says which), the shadows the stronger's; as a white matte ground gives it off
   (over pi), times the eye's exposure and adaptation. Every program that lights with it (the terrain, rocks, grass, the character, the trees,
   the gate and the DHD) takes what its colour reflects (light.ts `reflects`: sRGB made linear) and shows it through the eye's curve (`asSeen`),
   now ending in the screen's sRGB, the sky's too. The gate's stone and the DHD and the character in the shade by the sky's light alone (the 2D's
   lit it by all of it, tinted blue by hand); level ground lit as it faces the light (no more "level ground has the light as it is"). The eye
   meters the land round it on foot with the sky (glSky360.ts `eyeFor`, `LAND_IN_VIEW` 0.5: its light times what its colours reflect), the
   view's mean to mid-grey (`ADAPT.from` 0.2), closing over a bright day as from space. The far trees' dots take the eye's curve once a dot
   (their vertex shader), at their crown's mean light: at each pixel it had doubled the trees' time. Gone: light.ts `shadedBy`, `withoutSky`, the
   2D's wash (`u_wash`), the 2D's light and moonlight on the land (`lightOf` is left only for the torch, phase 5). Seen on world 3000 at the
   gate at noon (sun 66°): the star's light 0.82 of it, the sky's 0.15 (the shade 19 % of the sunlit ground's light, the 2D's 58 %); the eye
   closes to a tenth of its old day's; 7 to 8 ms a frame, the trees 1.8 ms as before (tests: test/skyLight.test.ts, test/skyEye.test.ts,
   test/cameraRig.test.ts). What the land reflects, measured over 200 worlds' tones in every season (sRGB made linear, their luminance) against
   what such ground reflects ([S249]): plants 0.16 (grass 0.16 to 0.26), woods' canopy 0.09 (broadleaves 0.15 to 0.20, conifers 0.05 to 0.15),
   soils 0.15 (0.05 to 0.40): already as measured. Only the sandy grounds were dark, a desert's 0.14: raised to sand's (cover.ts `SAND_ALBEDO`,
   0.35 to 0.4, `atLeast` keeping their hue). The far woods' glow seen from high up was the far trees' dots: each took the eye's curve as if it
   reflected a fixed dark crown's light, its share over that a brightening of 1.6 to 3; now each takes it at what its own pictures reflect times
   its leaves' tint now (canopy.ts's means), linear, and the screen's encoding at each pixel colour by colour. The gate's worn edges take the
   eye's curve at a mean grey (close to it). The eye meters the land by the world's palette on the whole, not the cover under it.
3. **The far land and the planet from high up by the same light** (done, 2026-12-14). globeGlsl.ts `starLitAt`: light.ts starLight's at each
   place, its own height and its own star's and moon's height there (the chart's axes carried there: some 2° apart 200 km off, much of the
   light at a low sun): the star's through the air (`sunThrough`, gone as its disc sets), the sky's from phase 1's table (now on the unit the
   2D's day table had, an old card's twin worked out once an air), the brightest moon's, the stronger's down its way, for the eye as it is open
   (`u_eye`, an eclipse's `u_sunShows`, set on foot too). `litGround` lights the planet's land by it in the near land's bands, returns it before
   the eye's curve; the terrain near is lit by it pixel by pixel too, its woods and stones with it (glsl.ts and canopy.ts read `LIGHT_DIRECT`,
   `LIGHT_AMBIENT`: the terrain's own there, the eye's `u_direct` elsewhere). The `planet` mix chooses only which land's colours and relief are
   drawn, before the curve, both as lit. From high up the land, what the air lets through of it and the air's own light go through the eye's
   curve at once (`asSeen(land * through + light)`); the sea's glint a rough mirror's (Blinn's, Schlick's share). The far trees' dots take the
   eye's night sight at their mean light (they had stayed green under the moon). Gone: the `dayAt` table and world.ts `dayTable`, `TWILIGHT`,
   `landSeen`, the greyed transmittance over the land and over the dots. Seen in the browser pane: world 3000 from 6000 km at noon, its
   continents, seas and glint, softened by its air, no disc round the gate; from 40 km its evergreen forest veiled blue-grey by its hazy air
   (its haze 0.17 of optical depth in green over the gas's 0.1: the twin gives the air's light a top-of-air reflectance of 0.07 in green, 0.14
   in blue, the forest's own some a third of what reaches the eye); P3W-451 from 1000 km, its terminator sharp and ragged with relief, no blue
   band, no disc; at the backlog's place of the straight shade edge (60.48° N 134.53° E, the gate's hour 10) no edge left with the land's own
   shadow off, its ridges' real shadows with it on; world 3000 at a 5° sun from 300 m and by moonlight from 2 km, near and far one light. The
   terrain 2.15 to 2.4 ms a frame at 60 m (2.17 to 2.26 before), 6.9 ms from 2 km by day and by night (tests: test/skyLight.test.ts,
   test/skyAir.test.ts, test/terrainCoasts.test.ts). Then phase 2's two left over (the owner: "Fix them first"): what the land round the eye reflects, worked out
   each beat from its covers there (glTrial.ts `landAround`: each cover's ground as the land draws it, its woods' canopy over as much as they cover),
   is what the eye meters the land by (Abydos at noon: the eye 2.25 open, 3.14 by the world's palette before) and what its sunlit ground sends back
   into the shade (light.ts `groundLight`: its light on level ground times what it reflects; each face as much as it faces the ground, `LIGHT_GROUND`:
   the gate, the DHD, the character, the leaves' undersides, the terrain's slopes by their own colour round them). On P3W-451, no air, the gate's and
   the character's shaded sides and the rocks' dark faces lit by its ice, bluish, where they had been black; level ground in shade black still, as
   flat ground sees no lit ground. The terrain's and the trees' bounce had taken the colours as shown, some three times what they reflect. Left:
   the many-scattering table's ground reflects 25 % under every air (Hillaire's), a bit much over dark woods; the puddle jumper's shader its own
   look, given a day as the 2D's from this light (glTrial.ts `shipDay`), till it is lit as the land is.
4. **The other bodies' light.** Every moon (not only the brightest), a giant the world goes round, a second star, from shared sky.ts
   `systemSky`; on the land, in the sky and in the eye's meter; eclipses dimming each. Every moon done (2026-12-14): world.ts `moonLightsOf`, up to
   three (`MOONS_LIT`: a world has up to three; over 300 worlds, the second half as bright as the first on most, nine in ten up to 0.9 of it), each a
   Lambert sphere by its phase, none in the planet's shadow; each scattered in the sky (globeGlsl.ts airLight), each lighting the land near and far
   through the air its own way (light.ts `starLight`, globeGlsl.ts `starLitAt`: the strongest of the sun and the moons down its way, the rest as level
   ground has them), each in the eye's meter. Seen on world 3000 at 23 h: its brightest moon set (-13°), the next nearly as bright at 67°, which
   lights the land now (the brightest alone had: the land lit by a moon under the horizon). Then the giant a world goes round and its other suns
   (the owner: "Do both"; over 400 worlds 86 go round a giant, 52 of them ringed; 79 have a close pair, its second sun a median 4.9° from the first,
   at most 17°, its light a median 6 % of the first's, one in ten 67 %; 110 a far companion, a third of a full moon at the median): in the heavens
   where the system map has them (heavens.ts `suns`, `giant`), each sun its luminosity over its distance squared beside the sun's, by colour its star's
   over the sun's (world.ts `sunTint`); the giant's face from the 2D's look, its hue kept, as bright as its kind as measured (`giantFace`,
   `GIANT_ALBEDO`: Mallama, Krobusek and Pavlov 2017, Jupiter 0.538, Saturn 0.499, Uranus 0.488, Neptune 0.442, a Lambert ball's full light 2/3
   of what it reflects). Drawn (glSky360.ts): the giant a Lambert ball of its clouds, its bands by latitude, its storm turning with it, its rings'
   shadow and the planet's on it, its rings in its equator's plane (seen from a moon in that plane, a line through it), the moons before it, the sun
   behind it eclipsed; the other suns as the sun, each with its glare, a nearer one hiding the farther where they meet, a far companion a point.
   Each lights the air and the land near and far as the moons do (`bodyLightsOf`, globeGlsl.ts `u_bodyAt`, `u_bodyLight`, up to six), by day too
   when it is a ten-thousandth of the sun's; two suns within 3° cast one shadow (light.ts `TOGETHER`); the giant's disc in what the eye meters
   (its light over 2 pi: its mean radiance times its share of the sky's half). Seen in the browser pane: seed 11 at midnight, its ringed giant 44°
   across nearly full, banded, its rings a line through it, lighting the jungle as a dim day (some 6,000 lux: 30,000 full moons, as its size and
   albedo make it), the eye closed twice as far once it metered the disc; at noon near new, its dark side lost in the daylit sky; seed 37 at 15 h,
   its close pair's two suns 5° apart with their glare, its blue giant's lit edge through its orange haze. Not seen: a far companion; the sun behind
   the giant; the frame time. Left: the rings' and the giant's own light on each other; a giant's other moons, its siblings, in the sky.
   Then the giant's own air (the owner: "can we improve the look of the giant's atmosphere tho? I remember we worked it out quite well in the 2D
   version, so maybe take some inspiration from that"): the 2D's lib/limbAir.ts model copied (heavens.ts `giantAirOf`: its scale height drawn some
   twenty times a Jupiter's, a crisp rim; its haze's depth, its gas's share, its haze's colour and g, its methane) and worked out in three
   dimensions (glSky360.ts `giantSunAt`, `giantAirAt`): its clouds seen through it and lit through it, its air's light over them, its bands veiled
   towards its limb; past its terminator its high haze lit a while, reddened, a soft terminator; round its limb what a way grazing it meets,
   once scattered (Rayleigh's blue, Henyey and Greenstein's haze), lit as it is there: an arc bright on the sun's side lit from behind, a faint
   blue edge lit from the front, none in its shadow. Its clouds brightened as much as its air dims them at its full disc's middle (`giantAirThrough`),
   none past 0.95: a thick-hazed giant whose colours top out comes darker than its kind (a ringed one tried, three quarters of it). Seen in the
   browser pane: Nem's planet at 1 h, its giant gibbous, its bands veiled to its limb, a thin rim on its sun's side, its glow on it.
   Then the moons as bright as they are and the night as dark as a human eye sees it (the owner: "it has to look close to what a human eye would
   see in terms of intensity"): each moon's light by the Moon's measured phase law (heavens.ts `moonPhase`, Allen's Astrophysical Quantities: 0.026
   magnitudes a degree and 4e-9 times its fourth power; a quarter 0.09 of its full, a crescent a third lit 0.03, where a Lambert ball had 0.32 and 0.15),
   its full as bright as its albedo (0.15 times its colour, heavens.ts `MOON_ALBEDO`, the sky's), and the sky's disc taken to the same law (its Lommel
   and Seeliger shading over its own phase law, `dustPhase`, checked against its disc summed). The eye opens at dusk and at night only as far as its
   threshold of seeing falls (glSky360.ts `seesFrom`: Ferwerda, Pattanaik, Shirley and Greenberg 1996, the cones' Weber law above 10^1.9 cd/m², the
   rods' floor under 10^-3.94): an overcast day nearly as bright as a sunny one, a deep dusk some 11 times darker than noon, a full moon's land some
   15 (Tumblin and Rushmeier's brightness: 13), a starlit one some 300, at the limit of seeing; by day as before. Before, a power of the light alone:
   world 3000's land at 23 h, under a moon 97 % lit (0.07 lux), shown half as bright as at noon; now 21 times darker, grey, its trees' shapes and their
   moon shadows seen. A moonless night's land was left for phase 5.
   Then each moon's ground and the planet's light on its dark side (the owner: "An icy one would be three to five times brighter. The sky has no
   surface type for its moons yet, so the disc would need it too"; "The dark part of a crescent should glow faintly with light from the planet itself
   (earthshine on our Moon). Today it's black"). Each moon's ground from the star system map (heavens.ts: its `surface`, a gate's moon rock or ice),
   what it reflects by it as measured (`albedoOf`: geometric albedos of NASA's fact sheets over the Moon's 0.12, rock 0.15 as before, ice 0.56 between
   Europa's 0.68 and Ganymede's 0.44, 4.7 times rock, dark rubble Phobos's and Deimos's) and how it darkens away from full (`lawOf`: bright ice about half
   as fast as the Moon's dust at 30° to 60°, as fast near 120°, Europa's and Ganymede's light seen by Cassini, Mayorga, Charbonneau and Thorngren 2020, as
   Allen's law fits it, its phase integral 0.92 where the Moon's is 0.63): so an icy crescent at a quarter some 8 times a rock one's, 6 times at 120°.
   Both the land's light (world.ts `moonLightsOf`) and the disc (glSky360.ts, its albedo in `u_tints`' fourth, its law in `u_laws`: no number of a
   world in the shader). The planet's light on each moon (heavens.ts `planetshine`): the planet a Lambert sphere of what it reflects on the whole, by its
   phase seen from the moon (the moon's complement: a new moon sees it full) and its size there; what it reflects (world.ts `planetReflects`, heavens.ts
   `planetAlbedo`, by colour) from its map's open sea, its ice where its summer stays under freezing and its land's colours, under its air (its gas,
   dust and haze from air.ts) and its clouds (the world's share, 3.7 thick as the Earth's on the mean, ISCCP), each layer by two streams (Bohren 1987)
   added over the ground. With the Earth's numbers it reflects 0.26 on the whole (its Bond albedo 0.29 to 0.30, Goode et al. 2001, CERES), bluer than its
   ground, and its light on the Moon a quarter lit is the measured Earth's within 2 % (Robinson 2026: its geometric albedo 0.242, 0.9 magnitudes down
   at 60°): the dark side 2.7 ten-thousandths of the crescent's light on the whole, measured 5.1 (Thejll et al. 2014, mare against mare: the Moon's own
   surge at the tiny angle the earthshine lights it from, not in Allen's law, the rest). Drawn on the disc as its albedo over pi of it (`u_shine`), on
   the face the eye sees, through the same eye. Not on the land: some ten-thousandths of the moon's own light there. Seen in the browser pane: world 181
   (its moons one icy, 1,050 km, one rock, 2,480 km) on day 21 at hour 15, the sun 4.9° under the horizon, both crescents some 30° and 40° from it: the icy one
   small and bright, its dark side an ashen disc a little lighter than the dusk sky; the rock one larger and dimmer, its dark side barely seen. Its
   planet (a dry rocky world, 17 % clouds) reflects 0.26, 0.29, 0.32 by colour; its light on its near moons some 1e-4 of the star's, more than the
   Earth's on the Moon: it looks bigger from them. Frame time not measured.
5. **The night and what lights it besides** (done, 2026-12-14). Starlight and the airglow on the land; the torch and the gate's spill in the
   same units (their light in lumens, under the same exposure, no more the 2D's night factor). The night's own light on the land (world.ts
   `nightLightOf`): its airglow's, a glowing shell sending level ground 2 pi times its
   radiance straight up (Earth's some 1e-4 cd/m², 6e-4 lux), through the air under it, and the starlight's with the zodiacal light's and the Milky
   Way's, 5e-4 lux (Roach and Gordon 1973), a cool star's colour: some 0.001 lux on a moonless Earth night, Kyba's 0.001 to 0.002; an airless world's,
   the stars' alone. Counted as the sky's light everywhere: the near land and the far (globeGlsl.ts `u_night`), the trees, the gate, him (light.ts
   `starLight`), the eye's meter. Seen in the browser pane: seed 8 at midnight, no moon, 0.0009 lux on its land, the eye at its widest: still all but
   black, as a moonless night is below the threshold of seeing (`seesFrom`); the stars and the airglow in the sky. His flashlight a lamp of 8,000
   candela (torch.ts `TORCH.candela`, a tactical light's 600 lumens: 890 lux 3 m off, 20 at 20 m, a full moon's 0.25 at 100, its reach 200 m), its
   light in the scene's units, on what it reflects, before the eye's curve with the sun's and the sky's: no night factor nor cap of its own; its
   pool in what the eye meters (`torchPool`). Seen: world 3000 at 2 h under its moon (0.025 lux), the beam a bright pool on the grass, the eye
   closing 25 times for it, the moonlit trees round it darker. The gate's own light a lamp of 10,000 cd/m², a daylit cloud's (gateWorld.ts
   `HORIZON_CD`, `spillExposure`): some 6,700 lux 5 m before it, 520 at 20 m, its kawoosh and chevrons in the 2D's balance with it, on what it
   reflects before the eye's curve (the land, the trees, the gate, him); by day some 6 % of the sun's light 5 m off, a blue cast plain in the shade;
   its light where one stands in what the eye meters (`poolAt`). Before, the 2D's: 0.2 by day to 1 by night, laid over after the curve. Not seen: a
   lit gate (dialling takes the DHD by hand); its light still ends at 100 m (glsl.ts `GLOWS`, no hill's shadow in it), which a far eye may see at
   night as the edge of its pool. The aurora done (2026-12-14, the owner: "Yes, port it"): the 2D game's, round both magnetic poles on
   the real ball, in its lines' kilorayleighs, lighting the land: [06](06-the-aurora.md).
6. **The air between the eye and the land.** The land's own aerial perspective: what the air takes and what it adds along the way (its
   in-scattered light, not a blend toward the sky's colour), by its composition; the weather's dust in the air's layers.

## Rules it keeps

- No world's own number in a shader's text: the new tables and lights through uniforms or the World_ block (worldPrograms.test.ts).
- What is unseen is not drawn; frame rate kept: the table is made once a world; the terrain reads it and the air's table once a pixel each (twice
  each by night), its frame time unchanged (phase 3).
- The 2D game keeps its own light: lib/atmosphere.ts is the 2D's and stays as it is; Play in 3D stops reading it for the land.
- No clouds in Play in 3D for now (the owner, 2026-12-11): when they come back, their light and their shade from the same air.

## Sources

- Bruneton, E. and Neyret, F. (2008), Precomputed Atmospheric Scattering, Computer Graphics Forum 27(4): the irradiance table by height and the
  sun's angle, the ground lit by the sun through the air and by the sky.
- Hillaire, S. (2020), A Scalable and Production Ready Sky and Atmosphere Rendering Technique, EGSR: the many-scattering table (MANY_FS).
- Iqbal, M. (1983), An Introduction to Solar Radiation, Academic Press: clear-sky diffuse light some 10 to 20 % of the global on level ground.
- Russell, H. N. (1916), On the albedo of the planets and their satellites, ApJ 43: the Lambert sphere's phase law.
- Roach, F. E. and Gordon, J. L. (1973), The Light of the Night Sky, Reidel: the airglow, the zodiacal light, the starlight, their share of a
  moonless night's light.
- Mayorga, L. C., Charbonneau, D. and Thorngren, D. P. (2020), Reflected light observations of the Galilean satellites from Cassini, AJ 160, 238:
  their light by phase angle, 0° to 130° (Europa's phase integral 0.98, Ganymede's 0.87); NASA's planetary fact sheets: the moons' geometric albedos.
- Robinson, T. D. (2026), PSJ 7, 12: the Earth's geometric albedo 0.242 (visual), its light by phase. Thejll, P. et al. (2014), A&A 563, A38: the
  earthshine 8.23 magnitudes under the crescent, a quarter lit. Goode, P. R. et al. (2001), GRL 28, 1671: the Earth's Bond albedo 0.297.
- Rossow, W. B. and Schiffer, R. A. (1999), BAMS 80, 2261: clouds over 0.675 of the Earth, 3.7 thick on the mean. Bohren, C. F. (1987), Am. J. Phys.
  55, 524: a layer's two-stream reflectance (1 - g) τ / (2 + (1 - g) τ). Payne (1972), J. Atmos. Sci. 29, 959: the sea's albedo 0.06. Perovich, D. K.
  et al. (2002), JGR 107, 8044: snow on sea ice 0.8 to 0.9, bare ice 0.6 to 0.7.
- Kyba, C. et al. (2017), Red is the new black, Int. J. Sustainable Lighting: full Moon some 0.1 to 0.3 lux, a natural moonless night some
  0.001 to 0.002 lux.

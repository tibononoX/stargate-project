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
- **One eye**: the land's light in the sky's units, through the same exposure, adaptation and `asSeen`; the meter reads both. The land's colours
  become what they reflect (linear), calibrated once so that the reference holds: on world 3000 at the gate at noon, sunlit level ground and its
  shade come out as they do now, within a few per cent ("the game as it is now is the reference"); everywhere else as its air and its star make it.
- **The art kept**: the land's bands (docs/land-up-close-plan/10 R2: one light in bands, the owner's) shape how a slope takes the light, not how
  much there is: no more "level ground has the light as it is" (its division by the sun's height); a low sun lights level ground little and the
  eye opens for it, as for the sky.

## Phases

One at a time, each with the owner's OK before the next.

1. **The sky's light, per world, from its air** (done, 2026-12-14: skyLight.ts, test/skyLight.test.ts; its table on unit 22 till phase 3 frees
   unit 8). Its twin, light on level ground per unit of the star's: on the Earth's air 9 % of it the sky's with the sun at 60°, 18 % at 20°, 55 %
   at 5°, blue; under Mars's 36 % at 60°, reddish; nothing without air. The card's table on world 3000 agrees with its twin on that air within
   2 to 18 % by day, blue for blue; past sunset the card's is darker (the twin's many-scattering in eighths of the star's height smears the day
   into it): 3e-4 of the day at -3°, near the measured 40 lux in 100,000. On P3W-451 all of it 0. The table of the light the sky sends down, by height and the star's height there (RGB; with
   what the ground sends back), made on the graphics card once a world beside MANY_FS, on unit 8 in place of the 2D's `dayAt` rows (doc 10:
   the far land's program has no unit free). Its twin in TypeScript at a low resolution for the tests: on the Earth's air at a high sun the sky
   some 10 to 20 % of the light on level ground (Iqbal 1983), its colour blue; under Mars's air reddish by day; at the star's setting the sky's
   light alone; none without air. Nothing drawn changes yet.
2. **The near land and what stands on it lit by it.** `u_direct` and `u_ambient` from the star, the air and the table at each pixel's height
   (the terrain, rocks, trees, grass, the gate and DHD, the character); the land's colours made linear and calibrated at the reference; the
   land in the sky's units through `asSeen`. Gone: the 2D's `skyLook` and `weatherLook` for the land, light.ts `lightOf`, `shadedBy`,
   `withoutSky`, `u_wash`, the 2D's moonlight and night hue. The tests that pin them rewritten to the new rules.
3. **The far land and the planet from high up by the same light.** `litGround` takes the same light at each point of the globe (its own star's
   height, its own height): the terminator falls where the star sets, the twilight band is the sky's light, nothing switches between two lights:
   the `planet` mix chooses only which land's colours and relief are drawn, never its light (no disc). Gone: the `dayAt` table, world.ts
   `TWILIGHT`, `landSeen`, the greyed transmittance over the land.
4. **The other bodies' light.** Every moon (not only the brightest), a giant the world goes round, a second star, from shared sky.ts
   `systemSky`; on the land, in the sky and in the eye's meter; eclipses dimming each.
5. **The night and what lights it besides.** Starlight and the airglow on the land; the torch and the gate's spill in the same units (their light
   in lumens, under the same exposure, no more the 2D's night factor).
6. **The air between the eye and the land.** The land's own aerial perspective: what the air takes and what it adds along the way (its
   in-scattered light, not a blend toward the sky's colour), by its composition; the weather's dust in the air's layers.

## Rules it keeps

- No world's own number in a shader's text: the new tables and lights through uniforms or the World_ block (worldPrograms.test.ts).
- What is unseen is not drawn; frame rate kept: the table is made once a world, the land reads it once a pixel (no more reads than `dayAt` had).
- The 2D game keeps its own light: lib/atmosphere.ts is the 2D's and stays as it is; Play in 3D stops reading it for the land.
- No clouds in Play in 3D for now (the owner, 2026-12-11): when they come back, their light and their shade from the same air.

## Sources

- Bruneton, E. and Neyret, F. (2008), Precomputed Atmospheric Scattering, Computer Graphics Forum 27(4): the irradiance table by height and the
  sun's angle, the ground lit by the sun through the air and by the sky.
- Hillaire, S. (2020), A Scalable and Production Ready Sky and Atmosphere Rendering Technique, EGSR: the many-scattering table (MANY_FS).
- Iqbal, M. (1983), An Introduction to Solar Radiation, Academic Press: clear-sky diffuse light some 10 to 20 % of the global on level ground.
- Russell, H. N. (1916), On the albedo of the planets and their satellites, ApJ 43: the Lambert sphere's phase law.
- Kyba, C. et al. (2017), Red is the new black, Int. J. Sustainable Lighting: full Moon some 0.1 to 0.3 lux, a natural moonless night some
  0.001 to 0.002 lux.

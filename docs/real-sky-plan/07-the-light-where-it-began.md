# The light from the star: where it began

The state of Play in 3D's light when its plan began, and the light it was to be: the opening of [the light from the star](05-the-light-from-the-star.md),
cut from it as it grew past 200 lines (its phases, rules and sources stay there). Part of [the real sky](../REAL_SKY_PLAN.md).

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

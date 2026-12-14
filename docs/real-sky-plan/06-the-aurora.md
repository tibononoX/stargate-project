# Play in 3D's aurora

The owner, 2026-12-14, of the 2D game's aurora: "I think we made them pretty accurate and that it'd be easy to port them to our 3d game", then "Yes,
port it". Part of [the light from the star](05-the-light-from-the-star.md) (its phase 5, the night and what lights it), in [the real sky](../REAL_SKY_PLAN.md).

## What the 2D game has (kept as it is)

lib/aurora.ts and lib/glAurora.ts (docs/layout/04): its oval from the planet's field and its stars' wind (shared system.ts), pressed towards the equator in
a storm; its strength by its star's space weather (shared `spaceWeather`), breakups now and then; its colours by the air, as photographed; drawn as light
in a volume, each line of sight stepped through its layer over a curved planet, up to three ribbons winding round the pole; its light on the land in full
Moons. Its view always faces the equator: the oval is hung in front of the gate, as far off as the gate is from it, and its light is tone-mapped on its own.

## What Play in 3D has (done, 2026-12-14)

Copied into camera/aurora.ts and camera/glAurora.ts (CLAUDE.md: the 2D game is separate) and changed there:

- **Where it is**: the planet's own ovals round both magnetic poles (the rotation axis: no tilt of its field yet), on the real ball; their night side as
  the 2D's oval is, their day side nearer the pole by 0.45 of the oval's width (the Earth's some 5°, Feldstein and Starkov 1967); brightest round
  midnight, faint towards noon, where the ring is cut (the discrete arcs are the night's). A giant's moon's at 40° to 52° (Ganymede's, McGrath et al.
  2013). The ribbons fixed to the oval, the planet turning under it: seen from the ground, from a flight, from orbit.
- **When**: the 2D's space weather and breakups, the same moments (test/skyAurora.test.ts checks the copy against the 2D's).
- **How bright**: its lines' own light in kilorayleighs, by the International Brightness Coefficient's classes (Seaton 1954, Hunten 1955: I 1 kR of the
  green, II 10, III 100, IV 1000): a quiet night's arc 3 kR, an active one 18, a great storm 300, its breakup to 1,200 (arcs as measured: 0.2 to 200 kR,
  15 on the mean, Knudsen et al. 2001). A kilorayleigh of the green is 1.93e-4 cd/m²: so in the sky's units, through the eye's curve and its threshold of
  seeing (glSky360.ts asSeen): a faint one grey, a bright one green; by day, under the sky's light, nothing (not drawn).
- **Its colours**: its lines' as a screen shows them (CIE 1931 at each, its luminance kept): oxygen's 557.7 nm a yellowish green (not a photograph's
  blue-green), its 630 nm red over 200 km, nitrogen's ion's 427.8 nm violet-blue with the green (0.29 of it: Steele and McEwen 1990; Feldstein et al.
  2014), a storm's pink lower border; by what the air is made of (no oxygen, no green: a nitrogen world's faint and violet).
- **Its heights**: the 2D's (lower edge some 100 km, tops 230 km quiet to 530 in a great storm), as tall as the world's air beside the Earth's (its
  scale height, as the airglow's).
- **Drawn**: a picture each beat at half the window's size (glAurora.ts AuroraPass), each way from the eye stepped through the layer where it passes by
  the ovals (a coarse look first, then up to 72 steps, the 2D's ribbons, folds, rays and pulses), in billionths of the sky's unit; the sky adds it to its
  own light before the eye's curve (glSky360.ts `u_aurora`); from above its floor all the air and the land lie under it, so it is laid over them
  (the sky's own picture and the land drawn after: glTrial.ts, a screen through the eye's curve, as the sun's glare is).
- **Its light on the land**: worked out over the sky at the gate every two seconds of its time (aurora.ts auroraOnLand: its ribbons smoothed into a
  mean curtain where they wander), one more body among the moons, the giant and the suns (world.ts bodyLightsOf), from where it comes on the whole; its
  light over the sky in the eye's meter. A great one overhead lights the land some 0.1 lux (the full Moon's 0.1 to 0.3: class IV, Chamberlain 1961).

Seen in the browser pane: world 167 in a great storm (0.97), its gate at 30.5° S, the oval's edge at 31.7°: from the ground at midnight a grey-blue veil
over the southern sky, curtains and rays in it, as bright as the moonlit land (about 0.03 cd/m², class III); from 400 km at hour 23 green curtains
standing over the night side's limb, their lower edges sharp, rays rising, a pale veil over the land in front. Not seen: a quiet night's faint arc, a
nitrogen world's, a giant's moon's; the frame time (the page in a hidden pane).

## Left

- From far out (over some 100 km up the eye's meter takes the planet's day side on the whole, glSky360.ts `metered`), the eye stays closed over the
  night side: from 3,000 km the aurora is too faint to draw. A meter of what is in view would show it.
- The eye's colours fade at night from 3 cd/m² down (glSky360.ts asSeen): a class III aurora (some 0.02 cd/m²) is drawn mostly grey, where observers
  see it plainly coloured (WMO's cloud atlas). The fade is the light plan's, for all the night's light.
- Laid over the land from above its floor as a screen of what is already through the eye's curve: a little brighter than added light would be where
  the land is lit too (a moonlit night).
- Its field's own tilt, its sounds (the 2D's crackles), its light on the land away from the gate.

## Sources

- Seaton, M. J. (1954), J. Atmos. Terr. Phys. 4, 285; Hunten, D. M. (1955), J. Atmos. Terr. Phys. 7, 141: the International Brightness Coefficient.
  Hunten, Roach and Chamberlain (1956), J. Atmos. Terr. Phys. 8, 345: the rayleigh. Chamberlain, J. W. (1961), Physics of the Aurora and Airglow: class IV
  lights the land as the full Moon. WMO International Cloud Atlas (2017): the classes' colours to the eye.
- Vallance Jones, A. (1974), Aurora, Reidel: a class III's lines. Steele, D. P. and McEwen, D. J. (1990), JGR 95: nitrogen's blue for the green.
  Feldstein, Y. I. et al. (2014), Hist. Geo Space Sci. 5, 81: the green by the electrons' energy, the red by height. Shemansky, D. E. and Vallance
  Jones, A. (1968), Planet. Space Sci. 16, 1115: the type B lower border. Whiter, D. K. et al. (2023), Ann. Geophys. 41, 1: the green's peak some 114 km.
- Feldstein, Y. I. and Starkov, G. V. (1967), Planet. Space Sci. 15, 209: the oval's day side nearer the pole. McGrath, M. A. et al. (2013), JGR 118,
  2043: Ganymede's ovals. Knudsen, D. J. et al. (2001): arcs' brightness.
- CIE (1931): the colour matching functions; IEC 61966-2-1: sRGB.

# The shapes of orbits (2026-12-22)

The owner noticed that orbits on the star map's true scale looked flat. They were: every seeded planet went round on a circle, all in one plane, and so did a
close pair of suns. The climate map drew its own eccentricity and season of nearest approach from the seed (stream 2014), which the map never showed. Now one rule
draws each seeded orbit's shape and lie (`rules/src/orbits.rs`, `orbits_of`). The bodies go round on it, and every world's climate reads its eccentricity and
nearest season from it (`SystemBodies::round_of`). The Sun's planets keep their real elements (`ephemeris.rs`).

## What real systems show

- **Eccentricity falls as a system has more planets.** The median of radial-velocity planets is about 0.584 n^-1.20 for n of 2 and more, and the Solar System's
  eight fit that "rather precisely" (median 0.048 at n = 8; theirs, from Mercury's 0.206 to Venus's 0.007, median 0.047). Limbach and Turner 2015 [O1].
  Kepler's compact systems give the same fall, -1.74 (He et al. 2020 [O2]); Kepler planets with siblings are near round (Rayleigh σ 0.049, Van Eylen and
  Albrecht 2015 [O3]); lone ones are more oval (half-Gaussian σ 0.25 to 0.32, He et al. 2020 [O2], Van Eylen et al. 2019 [O4]).
- **Their planes lie within a few degrees of each other.** Kepler's multi-planet systems: mutual inclinations typically 1 to 2.2° (Fabrycky et al. 2014 [O5]);
  the median falls with multiplicity as eccentricity does, n^-1.73 (He et al. 2020 [O2]). The Solar System's planets lie from 0.32° (Jupiter) to 6.3° (Mercury)
  off its invariable plane, the plane of its whole spin, median about 1.3° (Souami and Souchay 2012 [O6]). A swing out of the plane about half as big as the
  oval, i ≈ e / 2 in radians, is the share planets stirred by each other settle into (Ida and Makino 1992 [O7]): with the Solar System's median e, 1.4°.
- **Neighbours never cross.** Of the gap between two neighbours' distances (the share they differ by of their sum), the Sun's planets' eccentricities take at most
  Mercury's 0.68 (to Venus) and Mars's 0.45 (to the Earth), the rest under 0.25.
- **A close pair of suns**: those that go round in under some 12 days are made round by their tides; above it, eccentricities fall anywhere from 0 to about 0.6
  (Raghavan et al. 2010 [O8]). Planets round both lie within about 2° of the pair's plane (Kepler-16, 34, 35: Welsh et al. 2012 [O9]); the nearest a planet may go
  round them grows with their eccentricity (Holman and Wiegert 1999 [O10]).

## The rule

Drawn from the seed's stream 2014, four draws a planet in the system's order, then four for a close pair; nothing else reads it.

| Of each planet | Drawn |
|---|---|
| Eccentricity | Rayleigh, median 0.584 n^-1.20 (n planets; a lone planet's 0.17), kept softly under 0.75 of the gap to each neighbour (the share their distances differ by of their sum); the innermost of a close pair under 0.75 of its way out of their reach (Holman and Wiegert); the outermost under a far companion's reach; never over 0.9 |
| Inclination | Rayleigh, median half the eccentricity's median, radians, from the system's invariable plane; kept softly under 20°, so that no two lie more than 39° apart, past which one swings the other's eccentricity (Kozai-Lidov) |
| Node, periapsis | Any way round, evenly |
| A close pair's | Round under 12 days; else even from 0 to 0.6, held under what keeps its nearest planet; its inclination Rayleigh with a median of 1° |

All are then turned together so that the gate's world's orbit (or its giant's) is the plane the map is laid in, as the Earth's is the ecliptic: the gate's world
stays at the angle its clock gives it, so its sun, its seasons and its day are as they were. Another planet's pole leans its tilt from its own orbit's plane.

What it gives, 4,000 seeds (`rules/tests/orbits.rs`): from 4 planets up, the medians within some 25 % under the rule (8 planets 0.043, the rule's 0.048);
in systems of 2 and 3 they are held well under it by their neighbours (0.14 for 0.25, 0.11 for 0.16), our systems' planets lying closer together (1.45 to 2.1
times farther each) than the radial-velocity pairs the rule was read from. The median tilt from the gate's world's plane 2.2° (the Sun's planets from the
ecliptic, 1.8°); no system flat.

**Kepler's pace** (the owner, 2026-12-22: "Do Kepler's pace", the gate's calendar free to move as every gate will be reseeded): every body goes round its
ellipse quicker near its sun, by Kepler's equation (`orbits::ahead_of_even`), sweeping equal areas in equal times. The gate's world too, its sun where that
puts it (`Sunward`), and its calendar with it: a year carries its orbit (`Year::round`), its phase the sun's true place along its year, so its seasons, the
sun's height and the sky's tones follow the sky to a millionth of a radian, where an even calendar would be up to twice its eccentricity off (radians). Its
summer is short where it comes near its sun. Another world's year too, by its own orbit. A world that keeps one face to its sun goes round on a circle: the
tides that held it have made its way round.

The gate's sky as a card tells it (`GateSky`: heights, bearings, magnitudes, rise times) reads the same: its sun, its planets and its other suns from their
bodies' places, in the frame the scene's sky turns them by (the gate's world's pole and meridian; a giant's moon's toward its giant), a planet's light by
where it is now; 642 planets as the scene shows them, to 1e-11°. Bodies laid as today's keep today's card.

The climate's nearest season is where the world's sun stands over its northern tropic (the axis's lean along the orbit's plane), walked round to the orbit's
nearest point; the Earth's comes out 193°, its perihelion of 3 January after its June solstice.

## A giant in its moon's sky (2026-12-25)

The owner: "the planets drawn in the sky should be their real size based on orbits etc". Every other body was; the giant a gate's world goes round was not: its width was
rolled in pixels (45 to 620 from its middle to its edge, up to 80 degrees), and its moon put as near as that takes. 1.6 % of all worlds stood inside their giant so, and a
jumper leaving world 114 was thrown into its own (ticket 145).

- **How long**: as the seed already told it for the moon's own day, 1.5 to 20 days by how near it goes (`geology::moon_days`).
- **How far**: Kepler's third law, by the giant's own mass (`giant::moon_round`).
- **How wide**: the giant's radius over that distance (`real_size`). Its light, its eclipses, its belts and the sky's card read the same number.
- **Held**: a moon stays within 0.42 of its giant's Hill radius; as a share of the giant's year that is 0.157 whatever its mass, so a moon whose giant is near its star goes
  round quicker, and nearer. Never within three of the giant's radii: outside its rings and the tides that tear a moon apart.

Of 4,000 seeds, 781 giants, 2.8 to 38.9 degrees wide, the middle one 8.3 (the Moon is 0.5), one in ten over 29. World 114's: 14 degrees, 2.3 days. A width set by hand is
kept, no nearer than the three radii.

**Left, for when the gates are reseeded**: 53 of the 781 (7 %) go round a giant so near its star, a year of some six days or less, that it could hold no moon at all; theirs
stand at the three radii. The seeds to leave out. And a moon that does not keep one face to its giant still has its round as the length of its own day (`spin_of`).

## Sources

- [O1] Limbach, M. A. and Turner, E. L. (2015), PNAS 112, 20: exoplanet orbital eccentricity, multiplicity relation and the Solar System.
  https://arxiv.org/abs/1404.2552
- [O2] He, M. Y., Ford, E. B., Ragozzine, D. and Carrera, D. (2020), AJ 160, 276: architectures of exoplanetary systems III, eccentricities and mutual
  inclinations of AMD-stable systems. https://arxiv.org/abs/2007.14473
- [O3] Van Eylen, V. and Albrecht, S. (2015), ApJ 808, 126: eccentricity from transit photometry, small planets in Kepler multi-planet systems.
- [O4] Van Eylen, V. et al. (2019), AJ 157, 61: the orbital eccentricity of small planet systems. https://arxiv.org/abs/1807.00549
- [O5] Fabrycky, D. C. et al. (2014), ApJ 790, 146: architecture of Kepler's multi-transiting systems II.
- [O6] Souami, D. and Souchay, J. (2012), A&A 543, A133: the Solar System's invariable plane.
- [O7] Ida, S. and Makino, J. (1992), Icarus 96, 107: the velocity distribution of planetesimals, the ratio of inclination to eccentricity near 1/2.
- [O8] Raghavan, D. et al. (2010), ApJS 190, 1: a survey of stellar families, its eccentricities against periods.
- [O9] Welsh, W. F. et al. (2012), Nature 481, 475: transiting circumbinary planets Kepler-34 b and Kepler-35 b.
- [O10] Holman, M. J. and Wiegert, P. A. (1999), AJ 117, 621: long-term stability of planets in binary systems.

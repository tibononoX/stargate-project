# Every body in the sky, and the night sky

The owner's rule, 2026-12-14: "In the sky, every possibly visible bodys should be visible" (with "get the other moons of the gas giants sorted out", and of
another plan they had in mind, "I was thinking of the night sky and the milky way"). Part of [the real sky](../REAL_SKY_PLAN.md); its rule in
[LOOK_RULES](../LOOK_RULES.md), "The sky in 3D". What it means: every body of the system bright enough to be seen from where the eye is (from the faintest star
drawn, magnitude 7.5: world.ts `FAINTEST`) is drawn there, as big and as bright as it is; none left out by the drawing's own shortcuts.

## Every body of the system, checked (2026-12-14)

| Body | Drawn | How |
|---|---|---|
| Its sun | Yes | As big and as bright as from where the eye is (space.ts sunFrom), its glare as its disc is seen |
| Its other suns (a close pair's second, a far companion) | Yes | heavens.ts `suns` |
| The other planets | Yes | Each a world of ours where it is, its light by its phase (docs/real-sky-plan/08); one fainter than the faintest star left out, as the eye would |
| The giant the world goes round | Yes | Its face, bands, storm and rings (docs/real-sky-plan/05 phase 4) |
| The other giants | As discs | Their kind's plain colour, no rings: kept so by the owner for now (backlog, "Gas giants with volumetric clouds") |
| The world's own moons | Yes | From the ground the sky's moon program; from space each a ball with its ground (docs/real-sky-plan/11 phase 1) |
| The giant's other moons, the world's sisters | Yes, since 2026-12-14 | heavens.ts `giant.moons`; bodies to fly by too (space.ts `giantmoon`), the small ones rocks up close |
| Every other planet's moons | Yes, since 2026-12-14 | Before, only those of the planet whose pull holds the eye (or the nearest within 3,000 of its radii): now every planet's, as bright as they are there (world.ts planetsFrom) |
| The small moons up close | Yes | The rocks they are (docs/real-sky-plan/11 phase 3) |
| The page's own world from far out | Yes | A disc past 200 of its radii, as the others draw it |
| Asteroids, comets | None made | The system has none (shared system.ts): nothing to draw |

One limit left: the sky's planets program holds 17 bodies at once (glSky360.ts `PLANETS`: ten planets, the page's own world, six moons), the six moons the
largest-looking. Near a giant with many moons, a seventh would be left out (from the ground, the world's own moons are the moon program's, and the six
places are all for the others'). More places would cost uniforms the sky's shader may not have.

## The night sky: what it lacks

Chosen by the owner, 2026-12-15 ("1. / 2. / 3."): the first three, in that order, after the big moons' handover (real-sky-plan/11 phase 5,
Option A); 4 to 7 not chosen.

The night sky beyond the system is the same on every world: no plan for it existed (the merging session looked, 2026-12-14). What it could have:

1. **Its stars where the galaxy has them.** The game places each system in its galaxy by its address (lib/galaxy/places.ts: light years from the galactic
   centre, the Earth at x -26,700). The sky's stars are a hashed field, the same on every world (glSky360.ts `starsAt`). The nearby systems' suns could be
   where they are seen from here, as bright as they are; the field the faint background behind them.
   **How** (2026-12-15): the system's place from its gate's address, as the galaxy map has it (lib/galaxy/places.ts addressPlace, read as it is). Round
   it, the galaxy's stars the same for every world (camera/galaxyStars.ts, pure): its space cut into cubes, each one's stars from its own place's
   seed, as many as the galaxy's density there (lib/galaxy/system.ts starsAt), of each kind by its share of all stars (M dwarfs three quarters, the
   rest K, G, F, A, B and O stars, giants and supergiants), each as bright and as coloured as its kind; seen as bright as they are from there, dimmed
   by the disc's dust, those down to magnitude 7.5 kept (the faintest the sky draws; some 25,000, as the Earth's sky has). Each kind looked for as
   far as it could be seen, so a world near the galaxy's middle or out at its edge sees another sky. The canon worlds' own suns among them where
   their addresses put them. The galaxy's ways turned into the system's by a turn of its own (its seed). Drawn as the sky draws its stars now, a
   star a cell at most, the cells' stars baked once a page (glSky360.ts starsAt reads them); a world of no address in the Milky Way, as before.
   **Done, 2026-12-15.** Kinds' shares times 1.5 (`NEAR_SUN`: the game's galaxy is thinner by the Sun than ours, 0.00095 stars a cubic light year to
   some 0.004), the young ones (O, B, A, supergiants) kept to the disc's thin middle: from the Earth's place 9,041 stars down to the 6.5th magnitude
   (the Earth's sky some 9,100), 127 brighter than the 3rd (some 170), the brightest -1.8 (Sirius -1.46), 31,500 to the 7.5th, a quarter of them
   within 10 degrees of the galaxy's plane (17 % of the sky); worked out in a quarter of a second. Where the galaxy is thicker its sky is fuller:
   World 3000, 17,900 light years from the middle and 1,800 over the plane, where the game's galaxy has ten times the Sun's stars, some 82,000 down to
   the 6.5th, three quarters of the sky's cells with a star (the faintest of a cell's left out). Seen in the browser at night on World 3000: its stars
   from the cells (each cell's lit, to see them all), no console error.
2. **The Milky Way as seen from where the system lies.** Now a band about one fixed axis (glSky360.ts `MILKY`), the same on every world. Its plane's way
   could be the galaxy's as seen from the system's place, its brightest part and its dust lanes towards the galactic centre.
   **How** (2026-12-15): the galaxy's own light along each way from where the system lies, its stars' (lib/galaxy/system.ts starsAt) summed out to
   its edge through the disc's dust (galaxyStars.ts, as the stars dim: patchy, in clouds and lanes a few hundred light years across, reddening what
   it dims), the bulge's older light warmer than the disc's. Its plane the stars' (galaxyTurn), so the band runs where they crowd. From the Earth's
   place, at its brightest as bright as the band was (some 20.5 magnitudes a square arcsecond); from elsewhere as much brighter or fainter as the
   galaxy makes it: near the middle the bulge a glow over much of the sky, from over the disc a wide band, from its edge a faint one. Baked once a
   page in rows of the stars' own picture (glSky360.ts milkyAt), no texture more for the sky's program; a world of no place in the Milky Way, as before.
   **Done, 2026-12-15** (galaxyStars.ts milkyFrom, dustAt; a picture of 128 by 64, each way summed in 72 steps out to 90,000 light years, 0.15 s). From
   the Earth's place its brightest towards the galaxy's middle (6 degrees off it), a dark lane along the band's middle there, the band ten times its
   poles square to the middle; from World 3000, 1,800 light years over the disc, a glow over the half of its sky the disc lies in, 3.7 times the
   Earth's brightest; near the middle the whole sky aglow, the poles some forty times the Earth's; from the edge a faint band, a quarter of the
   Earth's. A fine grain of star clouds over it in the sky's shader. Seen in the browser: the sky reads it (shown false-coloured to check, then as it
   is: on Abydos at night a faint warm glow), no console error.
3. **Other galaxies.** Faint smudges, as Andromeda and the Magellanic Clouds are from the Earth. From a world of another galaxy (shared lore.ts: Pegasus,
   Ida, Destiny), the Milky Way seen from outside, and that galaxy's own band.
   **How** (2026-12-15): the galaxies near enough to be seen, each where it is from the Milky Way (camera/galaxies.ts, pure): Andromeda, the
   Triangulum, the two Magellanic Clouds where ours are (their distances, their places in our sky, how much they lean, how bright they are on the
   whole), and the show's own: Pegasus some 3 million light years off (as the show has it), Ida farther, Destiny's worlds' galaxies too far for any
   other to be seen. Each a smudge as wide as it is from there, its disc's light falling off from its middle, a bulge in a spiral's, lumpy in an
   irregular one's, leaning as its disc does, as bright as its light at that distance makes it, dimmed by our disc's dust behind the plane. A world of
   another galaxy (shared lore.ts) has a place of its own in its galaxy (seeded, as far out as the Sun is in ours), its own stars and band as the
   Milky Way's are made (its galaxy made as ours is), and the Milky Way among the smudges, seen from outside. A few at most in the sky's program, each
   by its way, size, lean and light (uniforms).
   **Done, 2026-12-15** (galaxies.ts; glSky360.ts galaxiesAt, eight at most, the brightest). From the Earth's place the Large Magellanic Cloud at
   magnitude 0.8 (ours 0.9), the Small at 2.5 (2.7), Andromeda at 3.6 (3.4) and three degrees long, leaning as ours, the Triangulum at 6.2 (5.7);
   their middles about as bright as the band. From a Pegasus world the Milky Way a smudge of the 4th magnitude, a degree wide; from Destiny's, none.
   Seen in the browser on Abydos at night: two smudges where they are (a leaning spiral with its bright middle, a lumpy cloud; shown a thousand times
   as bright to find them), too faint to see in its bright moonlit sky as they are, as ours would be; no console error.
4. **Zodiacal light and the gegenschein.** The system's dust lit along its plane: a faint cone after dusk and before dawn, a glow opposite the sun.
5. **Meteors.** Shooting stars now and then; showers where a comet's stream crosses the world's path (none made: 6).
6. **Comets.** None in the system yet: a bright one now and then, its tail away from the sun.
7. **The other giants' faces and rings.** In the backlog already ("Gas giants with volumetric clouds").

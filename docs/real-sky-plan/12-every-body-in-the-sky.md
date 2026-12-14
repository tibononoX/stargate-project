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
2. **The Milky Way as seen from where the system lies.** Now a band about one fixed axis (glSky360.ts `MILKY`), the same on every world. Its plane's way
   could be the galaxy's as seen from the system's place, its brightest part and its dust lanes towards the galactic centre.
3. **Other galaxies.** Faint smudges, as Andromeda and the Magellanic Clouds are from the Earth. From a world of another galaxy (shared lore.ts: Pegasus,
   Ida, Destiny), the Milky Way seen from outside, and that galaxy's own band.
4. **Zodiacal light and the gegenschein.** The system's dust lit along its plane: a faint cone after dusk and before dawn, a glow opposite the sun.
5. **Meteors.** Shooting stars now and then; showers where a comet's stream crosses the world's path (none made: 6).
6. **Comets.** None in the system yet: a bright one now and then, its tail away from the sun.
7. **The other giants' faces and rings.** In the backlog already ("Gas giants with volumetric clouds").

# The planetary model (the owner's request of 2026-12-05)

The owner's request: planets of different sizes, the size deciding the planet's conditions (gravity, its air, its
life...), in one coherent model whose data flows down to the details, as Elite Dangerous' Stellar Forge or Space
Engine do. Storm statistics with it, varied from star to star (not always Earth's). And a note: **a star system map
comes later**, so the model is laid out as a system from the start.

One phase at a time, each with its OK (the working rules).

## What there was

- Every planet was Earth-sized without saying so: the aurora's horizon and oval, the sunset on the cloud decks all
  used Earth's radius (6,371 km) and Earth's magnetic field; gravity appeared nowhere.
- A planet's world (`seededWorld`) rolls its biome's air, its star's colour, its warmth (the starlight solved to
  reach a temperature), its day, its moons; `calendar.ts` its year; `giant.ts` the gas giant some orbit.
- Aurora storms: one in four three-hour slots, 0.5 to 1 strong: mid-latitude aurorae every few days.

## The model as phase 1 built it (pure, `packages/shared/src/system.ts`)

(Phase 2 turned it top-down: the seed's stars come first, see phase 2 below. What follows still holds for the
planet's body, and for a world set by hand.)

A **star system**, derived from what the planet already is (its stored or seeded environment), so no existing
planet changes its air, star or look, and every number below is consistent with them:

- **The star**: its temperature is the planet's; from it, as a main-sequence star, its mass, luminosity, radius
  and spectral class (M, K, G, F, A). Its age by seed (1 to 9 billion years). Its **activity**: how often it
  storms and how hard, by class (red dwarfs flare most) and age (young stars more), varied by seed; an activity
  **cycle** (Earth's sun has eleven years: here a few real days to a few weeks, by seed) modulating it.
- **The orbit**: the distance from the star (AU) from the starlight the planet receives and the star's
  luminosity; its physical period (days) for the map. The game's year (`calendar.ts`, 8 hours to 5 weeks of real
  time) stays the clock the seasons run on: a game time, as a day is. Never nearer than 1.25 times the star's Roche
  limit (`rocheLimit`, `ROCHE_MARGIN`), where its tides would tear the planet apart (the owner's call, 2026-12-06):
  round a dim brown dwarf or a cool white dwarf the light a world's warmth needs would put it there (about one world
  in a hundred), so it is set back past it, its land and warmth kept, its star's tides warming it the rest of the way
  (`orbit.starlight`, the light it really gets; `orbit.tides`, the tides' share of its warmth; shown in the planet
  info and the story). No other planet of the system lies within the limit either.
- **The gas giant** (a moon's), as `giant.ts` has it, and the moon's distance from it.
- **The planet's body**:
  - **Radius** (Earth radii) by seed, within what its air allows: an airless world 0.15 to 0.6, a thin air 0.3 to
    0.75, Earth-like air 0.7 to 1.6, a thick one 0.85 to 1.9; a giant's moon at most 0.9. Then made able to hold
    its own air (escape velocity at least six times its main gas's thermal speed: Jeans escape), growing if not.
  - **Composition**: its iron share by seed (0.15 to 0.45, Earth 0.32) gives the density, compressed in bigger
    worlds; so its **mass**, **surface gravity** and **escape velocity**.
  - **Its core and magnetic field**: a molten core if it is big enough to keep its heat, young, or kneaded by its
    giant; the field from the core, the iron, the mass and a seeded spin; none from a frozen core (a Mars).
  - **Its air's scale height** (how fast the air thins with height: temperature, molar mass, gravity).
  - **Tectonics** (a molten, big enough world, or a volcanic one).
  - **Habitability** (0 to 1: liquid water, enough air, a shield from the star's wind, a gravity life can stand)
    and **life** (none, microbial, complex: from its biome).
  - **Its auroral oval**: from the field and the star's wind, as on Earth (the oval lies where the field lines
    from the magnetopause reach the ground): a strong field puts it near the pole, a weak one towards the equator;
    no field, no oval (a giant's moon is in its giant's magnetosphere instead).
- **Ids**: the system's and its bodies' ids are seeded and stable, for the map to come.
- **Chosen worlds** (the full editor, the viewer) may set the radius by hand (`environment.body.radius`); the rest
  follows from it.

## What reads it (downstream)

- **Aurorae**: the oval from the field (its latitude) and the planet's size (km per degree), the horizon's curve
  from the radius; storms from the star's activity and its cycle.
- **Storm statistics**: most nights quiet; storms in three-hour slots, how often by the star's activity and cycle;
  their strength heavy-tailed (most minor, great ones rare): about Earth's for a Sun-like star in an average
  cycle, but a red dwarf's planet storms far more often, an old quiet star's rarely.
- **Cloud decks**: their heights by the air's scale height (low gravity, high and tall clouds); the sunset's colour
  on them by the planet's radius.
- **What falls**: rain and snow fall slower under low gravity, faster under high.
- **The land**: mountains rise higher under low gravity (Mars' Olympus Mons), lower under high (the far ranges'
  relief, within limits).
- **Plants**: trees grow taller under low gravity, shorter under high (within limits).
- **The world's facts** (the editor) and the **viewer** (the radius set by hand).

## The owner's decisions (2026-12-05)

- **Pyramidal, in how it works and in the UI**: the seed makes the star system; the system's conditions make its
  planets; the gate's planet has its own settings (its body, its air, its day and year, its landscape) under it.
- **One gate per star system**: one system per seed.
- **Gates are mostly on worlds people can survive on** (breathable air, a bearable pressure and gravity; the cold or
  the heat may be extreme, as long as it is survivable); now and then (rarely) a gate on a world that lost its air or
  turned hostile: a thin Martian air, a Titan, an airless rock, a volcanic world's carbon dioxide.
- **Every planet whose world is rolled by its seed is re-rolled**, its biome included (worlds set by hand by an admin
  stay as they are).
- **Every kind of star, several stars, odd objects**: main-sequence stars of every class (O, B, A, F, G, K, M),
  brown dwarfs (L, T, Y), white dwarfs, giants and supergiants, Wolf-Rayet stars; systems of two or three stars (a
  planet round both of a close pair, or round one with the other a bright star in its sky); neutron stars (pulsars,
  magnetars) and black holes (with an accretion disc, or quiet with a companion star lighting the planet).
- **Who edits what**: a player rolls their planet's seed at sign-up (as many times as they like, each roll
  previewed) and names it; once the planet is made its seed is final (decided later the same day: "once a player has
  chosen its seed he can't change it anymore", a confirmation at sign-up), and with it everything the seed makes,
  its gate address included; only the super admin moves a seed. The biome, its look, the bedrock, the gate's mount
  and the detail come from the seed. Admins and the super admin edit star systems directly, and may lift the limits
  (kept by default: shared limits.ts).
- **Gate addresses come from the seed**: six glyphs and a point of origin (shared address.ts `seededAddress`), drawn
  again while another planet has the address; existing planets were given theirs (server migration 5), the built-in
  ones (Earth, Abydos, Tollan) keeping their canon addresses. The franchise's canon planets are to come natively,
  their canon addresses reserved (a dataset from GateWorld, gathered in a parallel session).
- **Seeing it as a player**: admins and the super admin have a button at the top right of the menu that toggles
  the player's view (what a normal player sees and may do), and back.
- **The system map**: the system's structure at a glance (the owner's reference: a game's system view), in the
  game's look: the stars in the middle, the orbits, the planets with their rings and moons, the gate's world marked.

## Phases

1. **The model and its first readers** (done, 2026-12-05): `system.ts` (star, orbit, body, oval) with its tests; the
   storm statistics (`spaceWeather`); the aurorae (oval by the field, the planet's size and curve; their light on
   the land, `auroraGlow`), the cloud decks (heights by the scale height, the sunset by the radius), what falls
   (by gravity), the far mountains' and the plants' heights (by gravity), reading it; the world's facts in the editor
   and the sign-up; the radius set by hand (the full editor, the viewer); the limits (`limits.ts`: gases held to
   their saturation at the planet's warmth, no clouds without air, a radius that holds its air), kept by default in
   the full editor and the viewer, a box to untick; the settings' sections nested, open or closed as last left
   (`web/src/lib/sections.ts`, on /legal).
2. **The pyramid** (done, 2026-12-05): `stars.ts`: the seed's stars first, from a population weighted towards a
   gate's builders' taste (on 2,500 seeds: K 26 %, M 23 %, G 23 %, F 11 %, A 4 %, B and O 1 %; giants 4 %, white
   dwarfs 3 %, brown dwarfs 2 %, pulsars and black holes 1 % each, supergiants, Wolf-Rayet stars, neutron stars and
   magnetars under 0.5 %), alone (62 %), in a close pair (13 %, the planet round both), a wide pair (18 %, the other
   a bright star in its sky) or a triple (6 %); a quiet black hole or neutron star far off, the planet round a
   companion; each with its mass, light, size, age, activity (pulsars and magnetars rage), the planet's light (its
   colour as the scene can draw it, 2,000 to 15,000 K). Each kind as real physics has it (the owner's request,
   2026-12-06; checked over 100,000 seeds, `pyramid.test.ts`): a star's light its surface's (Stefan-Boltzmann), under
   its Eddington limit (`EDDINGTON`), no star older than the universe (`UNIVERSE_AGE`); the main sequence's
   lifetimes flattening for the heaviest (`mainLifetime`), a star no older than its own; a giant past its main
   sequence (0.9 Suns at least), as big as the giant branch makes it at its temperature; a supergiant's light by
   its mass, its radius from that light, a K or M class by its temperature, near the end of its short life; a
   Wolf-Rayet star a few million years old; a white dwarf as small as degenerate matter makes it
   (`whiteDwarfRadius`, Nauenberg), a mass it can have at its temperature within the universe's age, its age its
   forebear's life (Cummings et al.'s initial-final masses) and its cooling since (Mestel); a brown dwarf's mass and
   age its temperature's (it only cools: Burrows and Liebert); a magnetar young (1,000 to 100,000 years) and hot;
   an old neutron star's temperature from its glow, an old pulsar a millisecond one, spun up by a companion; a
   close pair's stars apart enough to keep within their Roche lobes (`detached`). Every draw of the seed is kept, in
   its order: the stars' colours and the worlds round them stay; some 600 worlds in 100,000 change, round
   magnetars (no longer tidally locked: too young), white dwarfs (smaller, so nearer: locked) and a few brown
   dwarfs. The main sequence's own law (T ∝ M^0.505, L ∝ M^4 or M^2.3) still makes its coolest red dwarfs (under
   3,200 K) too big and bright: a 2,400 K one 0.38 Suns' radius, the real ones 0.1; their fix is in the backlog
   (docs/BACKLOG.md: it would change some 17,000 worlds in 100,000). `system.ts`: the system read from the planet (the seed's
   stars when it lives by their light; a world set by hand with another light: one star of its colour), its planets
   (`planetsOf`: spaced by a seeded ratio round the gate's orbit, rocky worlds within the frost line, giants mostly
   beyond, kept outside a close pair's orbit and inside a wide companion's reach). `environment.ts` `seededPlanet`:
   the gate's world wholly from the seed: hostile as often as its star makes it (4 % round a quiet star, 90 % round a
   pulsar), its biome one its light suits (the biomes' star ranges a preference, ice only under white stars), its
   world for that biome (`seededWorld` with the star's light and the hostile choice; rocky, volcanic and crystal
   worlds have breathable forms), its look, bedrock and mount by seed. 89 % of gate worlds can be lived on
   unprotected (`limits.ts` `survival`: an air to breathe, −60 to 50 °C (less in a damp heat), 0.15 to 2.5 g; at a gate, `gateSurvival`, the owner's, 2026-12-07: the warmth where it stands, its giant's belts, its stars' radiation and what stops it, `starDangers`: nothing a magnetar's; a pulsar's, a field and air together, a cave's rock or the planet itself; the others', any air one could breathe), shown in the facts as
   "Can live here unprotected" or "Need a suit: ..." `resolveEnvironment` and `deriveEnvironment` give every world
   not set by hand wholly its seed's (players' biome picks no longer kept: the server ignores them). The editor
   and the viewer in the same order: Star system (the seed, the map, the stars, the star's controls, the gas giant)
   › Planet (its body, its air, its day, year and moons, its landscape); players see facts, the full editor
   controls.
3. **Many suns and odd skies** (the drawing; done in a first form, 2026-12-05): `packages/shared/src/sky.ts`
   `systemSky`: what the gate's world's sky holds of its system, from the seeded values: the sun's apparent size (its
   radius over its distance: for a blackbody it goes with its colour and the light it gives, so a cool white dwarf
   looks as big as an orange star; a pulsar's is a point, a black hole's its disc); a close pair's second sun
   swinging round the first as far as their separation over the planet's distance, on the pair's own period (scaled
   as the year is); a wide companion fixed among the stars, the sun passing it once a year, brilliant by day when
   near; the other planets at their real elongation (the inner ones never far from the sun), as bright as their
   size, light and phase make them (magnitudes), a near neighbour of a tight system shown as a disc. The scene
   (PlanetScene): the sun's size from it (`sunRadiusOf`), the extra lights in a layer of their own (a second sun's
   disc and glare in its colour; points with glare; by day only what is brighter than magnitude −9; a quiet black
   hole a thin ring at night), a black hole's sun (its disc nearly edge on, the shadow, the photon ring), a
   pulsar's flicker (a CSS animation on the beat), a far companion's light on the night land (in full Moons, as the
   aurora's). Every light lights the sky and the land from where it is (the owner's question: "make sure all
   stars and bodies light up the sky, or is it too costly?" Not costly: the sky's light is summed once per moment,
   each light a term and a glow layer): a close pair's second sun from its own height, in its own colour and
   share (`skyLook`'s `second`: day while either is up, the eye adapting to the one that lights most, its own glow
   round it); a far companion and a near neighbour planet brightening the night sky as well as the land (as a
   moon's light does). Then (2026-12-05): the air round the giant's and the near planets' limbs, lit by their sun and
   scattering as their air does (web `lib/limbAir.ts`: the gas's blue, the haze's colour forward, a ring when lit
   from behind, reddened where the light grazed through; shared sky.ts `neighbourLook`: each neighbour's air and
   colour by its kind, size, light and seed, its phase), on the graphics card and in SVG alike; the system's other
   lights hidden behind the giant and the moons; a black hole sun redrawn as light only (its shadow the sky's own),
   seen edge on (after NASA's visualisation: the arch of its far side, the ring of its underside, the photon ring)
   or face on (a vortex, after the series), by the star (`view`, set by hand in the star editor), softened by the
   air; the air's turbulence over every body (web `features/AirShimmer.tsx`: flattening by refraction, as big as
   it is, and a sway of a pixel and a half at most near the horizon, by density, wind and heat). Then its last parts
   (2026-12-06, the owner: "go for the scene's sky last part"): one sun of a close pair passing in front of the
   other on the near half of its round (shared sky.ts `front`), as drawn (the same places and sizes): the one in
   front hides the other's disc in the sky's canvas (lib/glSky.ts `cover`), the hidden one's light cut by as much
   (the first's as an eclipse cuts it, the second's by atmosphere.ts `SecondSun.hidden`, a trace left), the giant
   and the moons cutting the second's light too; both suns lighting the land's faces, each by its share of the light
   on flat ground and in its own colour (terrain.ts `pairFaceLight`, the sky's `pair`): a face turned from one is in
   its shade and the other's light (the scene casts no shadows of things, so their two shades are the faces');
   a near gas giant's belts and zones on its disc, an ice giant's faint, its poles tilted by its seed (glSky.ts
   `skyBands`, the graphics card only); the aurora by the stars' winds (system.ts `starWinds`: each star's activity
   over its distance squared, a close pair's two, a wide companion's): its storms by the strongest, its oval pushed
   in by them together (a close pair's oval 1 to 2.5° further from the pole, a wide pair's by hundredths: 19,317
   worlds of 100,000, their land, air and sky unchanged). The gas giant's own air (2026-12-06, the owner: "improve
   the gas giant's atmosphere look, so it can have varying thickness, colors depending on the giant's composition"):
   shared giant.ts `giantAtmosphere`, from a seeded stream of its own (no world changes): its mass by its kind (0.4 to
   3 Jupiters, a Saturn's 0.15 to 0.6, an ice giant's 0.035 to 0.09), its radius from it, so its gravity; its warmth
   from its sun's light at its orbit and its own heat (Jupiter's 124 K where Jupiter is; a giant in a habitable zone
   some 200 K); its clouds by the light it gets (Sudarsky: ammonia, water, none), its warmth then by their brightness;
   its scale height from the warmth, the gravity and its gas's weight, against its size (a heavy Jupiter's air the
   thinnest, an ice giant's reaching highest); its methane by kind (ten times a Jupiter's in an ice giant); its upper
   haze made from it by its sun's ultraviolet (thick and brown round a hot star, thin and pale round a red dwarf); now
   and then a haze layer floating above the rest (more often under much ultraviolet). Web limbAir.ts `giantAir`: its
   glow as thick as that height (squeezed: a crisp rim a few pixels thick on a big giant, some twenty times a
   Jupiter's real air), the haze's colour over its white cloud tops, the gas's blue, its methane swallowing the red
   (an ice giant's ring cyan); the graphics card's alone: its lit edge veiled in its haze's colour (`limbVeil`), the
   floating layer a thin ring above the glow (`layerProfile`). The planet details say it ("The giant's air"). Lit from
   behind (2026-12-06, the owner, with screenshots of Elite Dangerous and others: "the kind of 'atmosphere lit up by
   the star behind it' result I'd expect, just put in the real math"): its light worked out per pixel on the graphics
   card (`rimLight`: the sunlight scattered once by its gas and its haze, reddened through the air on its way, redder
   at the rim's foot, far brighter than white by the sun behind it, averaged over each pixel), its brightest part a
   light for the bloom (a halo by the sun, spilling a little over the dark disc), the rings' near half in front of it.
   Seen from its moon, the limb we see is on our side of the giant, tilted towards us by its angular radius (shared
   giant.ts `giantAngularRadius`, 6 to 80 degrees in the game): with the sun behind it, the air there is on its night
   side too, and a line of sight grazing it only meets sunlit air beyond, higher up the deeper the sun (`shadowShare`,
   by the air as drawn). So a small far giant wears a full ring with the sun right behind it; a close one an arc by
   the sun, thickest and white-hot there, fading round the edge, shorter and dimmer as the sun goes deeper, dark with
   it well behind. Near the giant the glow goes by the sun as drawn (`drawnLit`: the sky's drawing squeezes its
   height, so the drawn eclipse and the true angles can be some degrees apart).
4. **Who edits what** (done, 2026-12-05): players roll their planet's seed at sign-up (previewed, then confirmed: it
   is final, its address with it) and name it; only the super admin moves a seed, the address following (`access.ts`
   `seed`, the router); admins (on their own planet) and the super admin (on any) set the star
   system and the planet by hand, the limits a box they may untick. The star system by hand: `stars.ts`
   `chosenStars` (`environment.stars`: the layout, each star's kind, a main-sequence star's temperature, a black
   hole's disc, the separation; the rest of each star as such stars have it, by seed; `starChoiceOf` what the editor
   starts from), the planet's light set to their colour. **One editor** (the owner's request: "unify the editors ...
   so we have less to maintain and that changes can spread to both"): the old planet designer is gone; the game's
   editor and the sign-up are the scene viewer in a light version (`web/src/features/world`: `WorldPanel` the
   panel, the viewer's too; `WorldStage` the render, kept in sight at the top as the panel scrolls, or on sign-up laid out as the viewer, the
   render filling the left of the screen and the form a panel on the right; `WorldEditor`
   the two with the seed and the rights; `controls.tsx`, `facts.tsx`, `world.css`). By rights: a player sees the
   facts and rolls the seed, an admin every control (the viewer's, plus a painted sky, the local time and "Roll it
   all from the seed again"). The viewer's short links carry the stars set by hand. **Seeing it as a player**: an
   eye at the top of the menu's right column (admins and the super admin), `lib/rights.ts` `seenAs`, the store's
   `asPlayer` (this page only, kept nowhere): the settings, the editor and the DHD's iris then treat the account as
   a player's; the server's rights stay theirs.
5. **Life and habitability downstream**: how much grows (density of plants, fireflies) by habitability; the
   editor's realism hints from the body (an air too heavy for its world to hold, a field too weak to shield life).
   Seen while doing phase 4: `system.ts`'s habitability counts no liquid water under a −5 °C mean, so a cold taiga
   or tundra world reads "Habitable at 0 %; plants and more": the two must agree here.
6. **The star system map** (since 2026-12-07 the galaxy map is over it in the game, one zoom from the other: docs/GATE_SYSTEM.md, section 3) (reworked 2026-12-06, the owner's request: "better visuals, live visualisation of bodies
   positions, ability to click on a planet (including moons) to visualise their specific informations, and other QoL").
   One map, `web/src/features/StarMap.tsx`, in the game's star system panel, over the scene viewer's stage and in the
   planet editor's and sign-up's preview; a still of it (features/StarMapStill.tsx) in the world panel opens it: a plain,
   flat diagram (the owner, 2026-12-06: "flatter, better to understand ... always keep the main star centered"; lib/
   starMapScene.ts `stillFrame`), its star in the middle, a far companion left out, every world's colour showing.
   - **Where everything is**: shared `bodies.ts` (`systemBodies`): every star, planet and moon at the server's time, the
     same for everyone, on the gate's sky's own clocks (sky.ts `systemMotion`, giant.ts `giantPlace`, the calendar), so the
     map and the sky agree: tested. `skyOf` says where a body is in the gate's sky; `nextHorizon`, `nextNearest`,
     `nextEclipse`, `nextFull`, `inShadow` what comes next. What the sky doesn't show (the neighbours' moons, their
     spins) goes at the gate's days' pace.
   - **The neighbours and their moons**: shared `moons.ts`, on seed streams of their own (800 and up), so no world
     changed: past the Roche limit, within 0.42 of the Hill sphere, one face to their planet, sized by it; five shown at
     most, the rest counted. The gate's world's moons are its sky's.
   - **The Solar System** is the real one: shared `ephemeris.ts` (JPL's approximate elements, the Moon by Meeus's main
     terms; Mercury, Venus, Saturn and Pluto checked against JPL Horizons) and `solarBodies.ts` (the planets' big moons:
     Jupiter's checked against Meeus, the others good to a few degrees). Earth has its real land
     (`web/src/lib/earthMap.ts`), the right side lit.
   - **Earth everywhere** (2026-12-06, the owner: "make earth system realistic", then "for earth's skyclock, make it inline
     with the 'gamified' duration of the other generated planets"): `EARTH_ENVIRONMENT`'s `world: 'earth'` makes the sky over
     its gate the real one in the scene viewer and the editor's preview too (they showed its seed's heath round a white
     dwarf): the Sun, the Moon and the planets on their real paths over Cheyenne Mountain, the forest above it in its
     season. All of it runs sixty times as fast (`EARTH_PACE`, `solarTime`): a day 24 minutes, the Moon's month half a day,
     a year six days; it is at the real date on 1 January 2027. In the viewer Earth stays Earth while its Sun, size, Moon,
     day and year are its own (`earthOrNot`); in the editor there is nothing of it to set. The server stores no such world.
   - **How it is drawn**: WebGL2 (`lib/glMap.ts`, six small programs), flat tones, every ball, ring and shadow per pixel,
     lit from where its star really is; looks in `lib/starMapLooks.ts`, from what each body is and its seed. Two scales,
     one turning into the other: readable (each orbit a step out, its moons in a space of their own) and true.
     `lib/starMap.ts` lays it out, holds the camera and the names, `lib/starMapCards.ts` writes the cards. Drawn only when
     something moved by a third of a pixel: once or twice a second while live.
   - **Using it**: drag or a finger turns it, the wheel or two fingers zoom, a click goes to a body; Esc goes up a step, the
     arrows from body to body; its clock runs faster or backwards and comes back to now; "Enlarge" opens it over the
     window. Nothing of it is kept in the browser.
   - The viewer's gas giant chosen by hand is the system's too (`withGiant`): the gate's world its moon on the map.
   - **Orbits that hold** (2026-12-06, the owner: "disregard current worlds, fix the 3%"): 3 % of seeds circled two suns from
     nearer than the suns were apart, 7 % too near them to last, 0.3 % beyond their "far" companion. Now every planet keeps
     to Holman and Wiegert's limits (system.ts `aroundBoth`, `aroundOne`, 15 % to spare): a pair too wide is brought together,
     a companion too near moved out, the neighbour planets kept within both; a pair set by hand too. Of 40,000 seeds 3,969
     changed: how far apart their suns are, their neighbour planets, in 180 how far their aurorae reach; no gate's world's
     land, air, stars, day, weather or distance. The canon worlds' seeds still fit them. Tested (test/orbits.test.ts).

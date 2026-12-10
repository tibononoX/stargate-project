# The planetary model (the owner's request of 2026-12-05): What there was

A part of [PLANET_PLAN.md](../PLANET_PLAN.md), its index.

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


# Stargate React — project notes

Hand-coded Stargate SG-1 dial simulator (multiplayer). Live: https://stargate.tibuntu.fr (VPS shared with Questline, CapRover).
A clean rebuild is under way on the `rebuild` branch, following `docs/REBUILD_PLAN.md`. The old app is kept in `legacy/` for
reference until cutover. **`legacy/` is branch `main`, but production runs branch `dev`** (14 more commits: animated iris, SGC
sequence display, EARTH auto-dial). For how the live app looks or behaves, read `git show origin/dev:frontend/...` or the
site itself, not `legacy/`. Visuals must match the live app exactly (owner's rule): never simplify the art. The owner-made
exceptions: the planet landscape was reworked (biomes, atmosphere, day/night; plan section "Planet environments"), and
its land redone from the far ranges to the near hills, the old seeded hills and colours gone (plan section "The land
behind the gate, redone"; no buildings in it: ruins and civilization will be a layer of their own, later); and the event
horizon ripples (plan section "Event horizon"), drawn over the art's own flat gradient, which stays as the fallback;
and the SGC's ramp stands in front of Earth's gate, with the clamps that hold it (docs/CHARACTER_PLAN.md, 2026-12-06);
and no text stays over the gate: the planet's name and time are small in the window's bottom right corner (2026-12-08, features/Dhd.tsx `whereabouts`), and what the player must know (a gate dialling in,
a wormhole open, an abort, the connection lost, a planet to make) comes in a slim strip, then stays in that corner (lib/gateAlert.ts, features/GateAlert.tsx); while a gate dials Earth a red warning light turns in the room
(lib/glWarning.ts, features/SgcWarning.tsx), in step with the alarm: only its hue moves, never its brightness (photosensitive players);
and the planets that dial with a DHD have the show's, its proportions the owner's pictures' (docs/DHD_PLAN.md, 2026-12-07),
Earth and those that dial as it does the SGC's keyboard, an old PC's with the symbols on its keys, as in the owner's photographs;
and the wormhole opens and closes as in the show, its unstable vortex bursting out (plan section "The wormhole opening and
closing", 2026-12-07). The gate itself is our own 3D one (the owner's switch, 2026-12-08; docs/GATE_PLAN.md); players whose graphics card doesn't draw the scene
keep the SVG's, unchanged, for now.
Seasons: a biome shown in one season is shown in all of its seasons (the owner's rule).
Rare gates (the owner's rules, 2026-12-05): under the sea (`undersea`: coral, kelp, abyss) and underground (`cavern`;
`icecave` where the ground is frozen where the gate stands, shared `gateTemperature`) are very rare (UNDERSEA_ODDS,
CAVERN_ODDS: about 1 world in 500 each); about half the caves are tight chambers (web realms.ts caveCloseness). Things
standing on the ground never have a ruled flat bottom (shapes.ts `footBack`/`grounded`: their foot curves down) and
never stand on one another (mount.ts and scene.ts keep solid things clear of each other: `reach`). A cave's shaft of
daylight fills its hole and follows the sun, fading (never stopping) as the sun gets too low for the shaft's depth,
and dimmed to the sky's diffuse light when the clouds over the cave hide the sun (realms.ts shaftBeam `sunShows`;
drawn by lib/glBeam.ts).
The kawoosh (the owner's rules, 2026-12-07): it goes forward as a flux of bubbles coming over one another, never one shape
pushed along; no splash, no turning; nothing on its front runs to its tip (streaks on its sides only); its look is the owner's settings (vortex.ts VORTEX_DEFAULTS); no two openings alike, each the same for every
player; one rise of light, never a flicker. Its flecks are clusters that appear at the ring, then further and further in, up to the middle, as the white does after them, starting a little before the gate's
sound (TIMINGS.openSound); when each thing happens is the owner's, set by hand along the sound (vortex.ts WHEN); the white disc
fades from the rim to the middle and what is left of it there is the kawoosh, the event horizon stretching out, never a shape
that appears on it, the disc's fabric, held by the ring, drawn to the middle as it grows (`pullAt`: hardly at the rim), let go as it is sucked back; it goes
back looking reversed, sucked inward, but by other movements than those of its way out (each puff its own), its form kept, never spiky, into flakes that thin out into the calm surface's own glints, with a wave over it,
out to the rim and back (the surface at rest never changes for it). Its outline is a little blurred, its inside crisp (lib/glBlur.ts).
The open event horizon (the owner's request, 2026-12-07; eventHorizon.ts): water lit from behind its middle, as in the show: solid white glints scattered over it, merging in the middle, small and close along the ring, where it curves away; soft steel blues measured from the clips, the flakes' own. Calm, no rings: only what touches it makes some.
Its bubbles are merged into one mass, one pattern running over them all (vortex.ts `merge`), detailed as the open surface is, of the same fine water (`SLOPED`) catching the light inside it. It gives off its own light, as the event horizon does: never see-through, never lit from outside.
In 3D, the same from every side, after the owner's picture and clip of the show (2026-12-09; vortex.ts "Its length and width", "Bubbles on its body", "Foam and spray"): an even column that boils all along, a steel grey-blue cloud, pale on top and at its front, soft and dark below, its edges frayed into tufts that never leave it, its foot the disc's own water drawn out, solid, lying down on it; going back, drawn out into streaks;
the disc behind it deep blue water churning with torn foam, never rays, one pattern in space with the foot (`behindAt`, eventHorizon.ts `DEEP_WATER`), without flecks, there from the moment the disc is all white, under that white, which tears into its foam from the ring to the middle, until it calms into the open surface: no fabric any more, in the 2D game too (the owner's request; "Deep water" at 0 gives back the flakes, flecks and fabric described here, their sliders gone). The 2D game keeps its own look (glVortex.ts `aside`, "In the 2D game too").
In 3D the event horizon is a little see-through from behind once calm, never while it is deep water (`seeThrough`, `clearAt`), its back deadly as in the 2D game; it is a real sheet held by the ring (gateWorld.ts `SHEET`, vortex.ts `bendAt`): drawn out to the kawoosh, then, as in the movie, sucked out through the back of the gate in a twisted funnel (`whirlAt`; `spiralWater`: the movie's flecks, or the black hole episode's smooth cone and misty tail; off since the owner's numbers of 2026-12-09, `spiral` 0, kept for later), swinging back, its ripples and its wave standing on it; the deep water's moments are offsets from the opening's (`DEEP`), on the timeline too.
Spikes (2026-12-09): crests of foam on its sides (`crests`), a torn front (`spiky`); the owner's saved numbers are the most, each kawoosh anywhere from none to that (`spikyVaries`). It is drawn in two passes (`u_pass`: which of its hundreds of layers shows, then the colours of that one alone): keep it so, the owner's graphics card froze.
Behind it the disc is never still: its flakes churn, its fabric trembles, and the flecks it began with are back, dense, denser at the ring, the tops of the surface's own waves (`stirAt`), from the moment the disc is all white.
Closing, as in the owner's clip of the show (`whitenAt`): its glints gather, in arcs round the middle, the light there overexposes, and its white runs out to the ring, its edge uneven, its light spilling over a paling, crinkling blue; all white, then it tears. No flecks, no turbulence before the white (tried, refused).
The gate lights what is round it (the owner's request, 2026-12-08, with a clip and pictures of the show; lib/gateSpill.ts): the event horizon both ways, throwing its own waves out of focus, soft drifting patches, the whole evenly lit;
the kawoosh floods the place blue, once up and once down; the chevrons warm what is by them; violet-blue, strong at night, faint by day. Never a flicker of the whole view (photosensitive players).
**No light comes from nowhere** (the owner's rule, 2026-12-08): the land, the gate, the DHD and its panel, the characters, the clouds and the rain have only what shines there (the suns, the moons, a giant, the aurora, the night sky as it is drawn,
the gate's lamps): never a minimum, though a night without a moon or a dark cave be pitch black; the clouds and the weather keep their look.
It kills the character it catches, and only their smoking boots are left there;
nobody steps through until it is back in (4 s). Its sound stays in step with its picture: both by the server's clock (`CueMessage.due`, web lib/soundDelay.ts), 150 ms after the button so that every page has it ready. Its tool keeps a few sliders a phase, folded, the opening's and the closing's (vortex.ts PHASES), and the moments as keys dragged along the spectrum of the sound (src/tuner/SoundTimeline.tsx).
Weather and ground (the owner's rules, 2026-12-06): flat, crisp, one coherent art style, never photographic; no flat
ovals on the ground. Water is a mirror only in a dead calm; a hurricane blows the puddles away as a faint mist, and none
fills until it calms down. The wind strikes plants in sudden fronts and lets go slowly, never springy. Clouds move only
with the wind and change gently, never in steps; towers as in photographs (a broad heaped skirt, a waist, a swelling
leaning head, one side white and the other blue-grey, flat tops flaring into anvils), their bases uneven and soft, never
a straight cut. Every real sky must be believable, not a scene set by hand: judge clouds on `web/skies.html` (dozens of
worlds, their own weather). At dawn and dusk the sky lights the land in its colours. What lies on the ground (hail, snow,
ice, puddles) gathers and goes gradually, by the heat it gets.

## Working rules (the owner's, same as Questline)

- One phase of `docs/REBUILD_PLAN.md` at a time; don't start the next one without an OK. Mark a phase done in the plan when it is.
  Work planned but not started, or put off by the owner, is in `docs/BACKLOG.md` (what it is, where it was planned,
  why it waits); an item leaves it when its work starts.
- **The journal** (the owner's request, 2026-12-08): at the end of each day, its highlights go in `docs/JOURNAL.md`, at the bottom, in plain words; a day left out is
  written first thing the next one, from the git history of every branch.
- Ask before adding any dependency outside the plan's stack (TypeScript, Express 5, zod, helmet, express-rate-limit, argon2,
  better-sqlite3, socket.io, React 19, Vite 8, zustand, Vitest, supertest, tsx).
- `npm run check` must pass before saying work is done. Every rule and route comes with tests.
- Report honestly what was verified and what wasn't. Commands for the owner are PowerShell (`npm.cmd`).
- The SQLite file is the only copy of the data: migrations are append-only, queries use `?` parameters.
- **WebGL only for new things** (the owner's rule, 2026-12-05): the SVG and CSS drawing of the scene is being dropped
  (docs/GL_PLAN.md: phases 1, 2 and 3 done (one canvas, the gate, bloom), 4 to come); anything new in the scene is drawn with WebGL2 and
  gets no SVG fallback.
- **Every animation respects the player's frame rate limit** (Settings > Display, 60 fps by default; the owner's
  rule, 2026-12-04). `web/src/lib/frameClock.ts` is the game clock: App holds every CSS animation and transition
  of the page to its beat on its own, so new CSS animations need nothing more; code that animates (canvas, WebGL,
  JS-driven styles) runs on `onBeat(...)`, never on its own `requestAnimationFrame` (a one-off frame wait says
  `// Not an animation: ...` on the line above; `web/test/frameRate.test.ts` fails otherwise). Steady CSS
  animations of two keyframes step with `paced(seconds, px, step, settings.fpsLimit)` (`lib/pace.ts`): as often
  as they visibly move, never above the limit. New layers stay boxed to what they hold (`lib/bounds.ts`).
  One exception the owner chose (2026-12-04): a player may let the browser run the CSS animations itself
  (Settings > Display, "Let the browser run the animations", off by default): App then doesn't hold them; what
  moves on `onBeat` keeps the limit. Firefox repaints the whole page for each animation moved from code (Chrome
  doesn't), so on a slow processor this is much lighter there.
- **Every sound depends on its medium** (the owner's main rule, 2026-12-07): the planet's air, the sea, a cave's or a room's walls,
  none without air (but through one's own body); nothing new is heard that doesn't go through the place as the rest does.
- **The legal page stays true** (the owner's rule, 2026-12-04): any change to what the site keeps (on the server or
  in the browser), shows to other players, loads, credits or asks of players updates /legal's privacy, terms or
  credits in the same change (`web/src/pages/LegalPage.tsx`). `web/test/legal.test.ts` lists every key kept in the
  browser and every file that uses browser storage: a new one fails there until the privacy section says it.
- **Every tool ends up in the hub** (the owner's rule, 2026-12-07): the site's home page, `/`, lists every tool ever made; the game is
  at `/play`. A new tool (a tuner, a tester, a bench, an explorer) gets its line in `web/src/hub/tools.ts` in the same change, in the group it
  belongs to, its description two lines at most (`ABOUT` characters, the owner's request, 2026-12-09)
  (`web/test/hub.test.ts` fails for a `web/*.html` page that has none), works under the site's CSP, and what it keeps in the
  browser is on /legal. Tools are for admins and the super admin only: the server sends anyone else to `/play` and gives them
  none of the tools' code. Shared `tools.ts` says which addresses are tools (server `app.ts` `guardTools`); the web build puts
  what lies in `src/hub`, `viewer`, `galaxy`, `tuner` and `bench` in `assets/tools` (`web/toolsApart.ts`; it fails if the game
  imports from there): a tool made in another folder is added to its list. In development nothing is guarded.
- **The owner's saved defaults** (their request, 2026-12-08): every editor of the game's numbers has "Save as new defaults" (web `features/SaveDefaults.tsx`; in development only, `web/saveDefaults.ts`),
  which writes them to `web/src/defaults/*.ts`, read over the code's own (`lib/saved.ts`): those files win, so a number is changed there once it is in one; never reset them, commit them with the rest.
  A new editor gets the button, its file and its name in `EDITORS` in the same change.
- **The "?" descriptions stay true** (the owner's rule, 2026-12-06): any change to what a setting does, to what a section
  holds or to how the game behaves updates the "?" texts about it in the same change (`<HelpTip>` in the settings window;
  `tip` on `Group` and `Pick`, and the `note`s of `features/world/WeatherEditor.tsx`, in the viewer and the planet editor). Figures
  in them come from the code, not typed in. `web/test/tips.test.ts` lists the settings they are about: one added, renamed or
  taken away fails there until its text is read again; a change of behaviour alone it can't see, so search the texts for it.
- **Branches:** work goes on `rebuild`, which the owner OK'd pushing to GitHub on 2026-12-03 (the repo is public, so nothing
  private goes in it: no dump data, secrets or emails). Never touch `main` unasked: a push to `main` deploys production
  (CapRover webhook, which ignores other branches), and a build on that small VPS can take Questline down. **Nothing is built on the VPS** (the owner's request, 2026-12-08, after a build froze it:
  1.9 GB of memory): a push to `rebuild` has GitHub build the image, check it and publish it (ghcr.io/tibononox/stargate), then name it in the branch
  `rebuild-image`, written by GitHub alone, which the CapRover test app follows: it only downloads it. Never set that app back to `rebuild`.

## Rebuild layout (npm workspaces, Node >= 22, ESM)

```
package.json          workspaces; dev (scripts/dev.mjs: server + Vite), build, check (shared built, each workspace's `typecheck`, then
                      one vitest run), test
vitest.config.ts      the three workspaces' tests side by side in one run (`projects`), each file still in its own process
                      (`isolate`); `npm run check -w <workspace>` runs one alone. Tests stay fast: a loop of thousands of steps
                      checks each with plain code and expects the worst (an expect a step was most of some tests' time); an
                      expensive fixture (a planet's map, a rendered sound) is made once a file
tsconfig.base.json    strict, noUncheckedIndexedAccess
packages/shared/      @stargate/shared: pure rules, no IO. exports: "development" -> src (tsx, Vite, Vitest, typecheck),
                      default -> dist (production; `npm run check` builds it first)
                      (and "./random": seededRandom alone, for the web's render worker)
                      src: glyphs, address (rules), timings, gate (engine), color (CSS colour parsing), palette (the
                      hills and ground colours of each biome, plants by the light they can use: `plantColor` from the
                      star's type (violet under M, red under K, green under G) and `usableLight`, dark when scarce, paler
                      when plentiful; alien pigments), environment
                      (biome/bedrock/atmosphere/star/day schema, derived default for planets without one, rockOf, skyClock, climate),
                      weather (systems by biome climate, season and server time: a severity of seeded waves through
                      the season's bins, `layers` (high, mid, low, convective) and the `front` from its course, fog,
                      mist, dust, ash at their hours, rain, snow or sleet by the temperature, an eclipse's chill over
                      minutes, a hot moon's ash; the flash rate by the planet's own hour and the warmth
                      (`lightningDrive`: most in the late afternoon and evening, a third near freezing); lightning.ts (the
                      flashes themselves, the owner's request, 2026-12-06: one alone, or a whole cell breaking out, 3 to 14
                      seconds apart within a km or two, then a lull; three cells at a time drifting with the wind, a weak
                      storm's far off upwind; `stormFlashes`, `flashesOf`, `outbreak`; a third of a weak storm's flashes
                      strike the ground, a tenth of the strongest's; never two within 900 ms, `FLASHES_APART`: safe for
                      photosensitive players, keep it);
                      the wind at the gate in m/s with seeded gusts and its way (`windAt`, `windSpeed`, `gustFactor`,
                      `gustIntensity`; the scene's plants and rain take the same gusts); each world's own strength, `stormPower`,
                      0.4 to 5 times an ordinary one's: `rainRate` in mm an hour, `galeFactor`, lightning, hail, floods; a storm
                      moving off leaves its `anvil`; worked out every 30 s and drawn between (a cubic B-spline), so nothing in it
                      jumps, and only what goes together comes together: rain from a closed sky, dust in the dry; plan:
                      docs/WEATHER_PLAN.md);
                      ground (what lies on the ground and what becomes of it: wet, puddles and their ice, snow, hail, floods, from
                      the heat it trades with the sky and the air: `sunlightOn`, `groundHeat`, `groundAfter`; `groundWetness` follows
                      it from ten spells back, kept per world, the same for every player);
                      calendar (each planet's year: 8 h to 5 weeks by seed, axial tilt, `environment.year` when set
                      by hand; the sun's declination through the year, so its height at the gate's latitude; the
                      warmth's lag, seasons, `withSeason`: forest, taiga, tundra, savanna in their season's look, no
                      pick, one turning into the next over three of its days: `seasonTurn`, the land, trees and stars the same all year; a gas giant's moon on its giant's year; tidal heat; plan: docs/WEATHER_PLAN.md);
                      giant (the gas giant some planets orbit, by seed: kind, bands, rings, phase from the sun;
                      planetGiant: the one a world set by hand chooses, part by part, the rest from the seed; its air,
                      `giantAtmosphere`: mass, gravity, warmth, clouds, scale height, methane, a haze by its sun's
                      ultraviolet, a floating layer, seeded on its own; `giantAngularRadius`: how big it looks);
                      stars (the seed's stars first: every kind, main sequence O to M, brown and white dwarfs, giants,
                      supergiants, Wolf-Rayet, neutron stars, pulsars, magnetars, black holes; alone, close or wide pair,
                      triple; `seededStars`, `starName`; each kind by its physics: Stefan-Boltzmann, under `EDDINGTON`,
                      ages its kind allows (`mainLifetime`, white dwarfs' cooling, young magnetars, millisecond old
                      pulsars, brown dwarfs that only cool), `whiteDwarfRadius`, close pairs `detached`; every seed's
                      draws kept in order); environment `seededPlanet`: the gate's world wholly from the
                      seed (hostile as often as its star makes it, a biome its light suits, `seededWorld` for it), what
                      `resolveEnvironment` gives every world not set by hand;
                      sky (`systemSky`: the sky's share of the system: the sun's real apparent size, a close pair's
                      second sun (in front of the first or behind it, `front`), a wide companion, the planets at their
                      elongation and magnitude);
                      solar.ts (Earth's world and the real Solar System, `EARTH_ENVIRONMENT`, `SOLAR_SYSTEM`: Earth's
                      planet info and star system, never its seed's; `SystemPlanet.name`/`ringed` for a real system;
                      its `world: 'earth'`, never stored by the server, makes the sky over its gate the real one in the
                      viewer and the editor too, nothing of it to set in the editor; the owner's requests, 2026-12-06);
                      ephemeris.ts (where the Solar System's planets and the Moon really are, JPL's elements and Meeus's
                      Moon; everything that shows them goes through `solarTime`: 60 times as fast, `EARTH_PACE`, a day
                      24 minutes, a year six days); vec3.ts;
                      system (the planetary model, docs/PLANET_PLAN.md: a star system from the planet's environment:
                      the seed's stars when the planet lives by their light (else one of its own colour), the orbit
                      (AU, its physical year; never within 1.25 times the stars' Roche limit, `rocheLimit`: a world
                      too near a dim dwarf for its light is set back, its star's tides giving the rest of its warmth,
                      `orbit.starlight`, `orbit.tides`; with two suns about, every planet keeps to an orbit that lasts,
                      Holman and Wiegert's limits: `aroundBoth`, `aroundOne`, `STABLE_MARGIN`, test/orbits.test.ts), the body (radius by seed held to its air by Jeans escape or set by hand
                      `environment.body.radius`, mass, gravity, escape, core, magnetic field, auroral oval, the air's
                      scale height, habitability, life, its crust's `regime` and its real spin `dayHours`), its planets (`planetsOf`, `SystemPlanet`); `spaceWeather`: aurora storms by the strongest of the stars'
                      winds (`starWinds`: activity over distance squared; the oval pushed in by them together), its
                      activity and cycle, heavy-tailed); limits (what a world can be: each gas held to its saturation at the
                      planet's warmth, its vapour by its warmest part and never chasing its own cooling (`dampest`), a seed's own
                      world always possible, no clouds without air, a radius that holds its air: `worldLimits`,
                      `withinLimits`, kept by default in the full editor and the viewer, a box to untick; `survival`:
                      whether people can live there unprotected, and why not; `gateSurvival`: a gate's world, its warmth where the gate
                      stands, its stars' radiation and what shields it, `starDangers`, nothing from a magnetar; the owner's rules, 2026-12-07: a world
                      that needs a suit says so everywhere it is described (web lib/survivalWords.ts, planetStory.ts), and each danger is judged by what
                      really kills and what can stop it);
                      geology.ts (what shapes a world's surface, docs/TERRAIN_RULES.md, the owner's request, 2026-12-09: its inner heat
                      (`innerHeat`, a giant's tides `tidalFlux`: Io's, `IO_TIDES`, only on a volcanic hell), how its crust moves (`regimeOf`:
                      plates only with water, a lid, Venus's, Io's, ice, dead), which rocks it can have (`rockPossible`: no water no granite;
                      environment.ts `rockOf` keeps to them), how high its ranges stand (`peakHeight`: 1 over g), how fast its air cools
                      with height (`lapseRate`), its real spin apart from the game's day (`spinOf`), its water and sea (`waterLayer`,
                      `seaShare`), young or worn ranges (`youngRanges`), and the whole globe's inputs (`globeLand`); streams 2000 and up);
                      history.ts (a world's history as its land shows it, docs/TERRAIN_RULES.md 3.9, docs/TERRAIN_PLAN.md phase 1: its climate's age, a greenhouse,
                      an icehouse or frozen for good, by its water, its warmth and the map's land near a pole; its ice ages, stream 2012, a step stronger without a
                      big moon, `BIG_MOON`; its sea's fall at the last; its seas' long phase, stream 2013, high or low; a sea that may have dried; its tides from its
                      moons and its sun, `tidesOf`, `raisersOf`);
                      bodies.ts (every body of a system at a moment, for the map: the gate's sky's own motion, `systemMotion`);
                      moons.ts (what the neighbour planets are, every planet's moons, each from a seeded stream of its own);
                      solarBodies.ts (the Solar System's bodies for the map, the planets' big moons with them);
                      lore.ts (the canon worlds' data), loreWorlds.ts (which the game shows: the Milky Way's, Earth
                      aside; their addresses as the game takes them, `loreAddress`; `LORE_BUILT` what canon builds there,
                      for the civilisation layer to come; `LORE_GONE`; `LORE_SKIES`), loreFit.ts (whether a seed fits a
                      canon world), loreSeeds.ts (generated by scripts/lore-seeds.ts); docs/LORE_PLANETS.md;
                      environment `gateTemperature`: the mean warmth where the gate stands (latitude, a locked world's
                      place towards its sun); tidal locking: system.ts `tidalLock`, environment `day.locked` (the
                      gate's longitude from the point under the sun; environment `lockedPlace`), the sky clock's sun still;
                      environment `variant` = one of the biome's looks (`VARIANTS`; absent: by seed, `variantOf`); a
                      seasonal biome's is its season's (calendar.ts `withSeason`), never stored;
                      environment `world: 'chosen'` = air, sky, star, day, moons, giant set by hand (admins' full
                      editor), kept by resolveEnvironment; offsetForHour sets a planet's local time;
                      address.ts seededAddress: a planet's gate address and point of origin from its seed;
                      sky.ts neighbourLook: a neighbour planet's air and colour; stars.ts holeViewOf: a black hole's
                      disc seen edge or face on;
                      tests in test/ (fake clock: Sim in test/fixtures.ts)
                      tsconfig.json = typecheck src + test, tsconfig.build.json = emit src to dist
server/               @stargate/server: Express 5 + helmet (strict CSP), /api, serves web/dist; tests in server/test (supertest)
                      tsconfig.json = typecheck (development condition), tsconfig.build.json = emit to dist (dist .d.ts of shared)
                      src/db: migrations.ts (append-only; 2 = planets.environment JSON, NULL = derived; 3 = password_resets;
                      4 = unique seeds, shared ones re-rolled on the newer planet; 5 = every planet but the built-in
                      ones given its seed's gate address: a migration may `run` code after its SQL), database.ts
                      (openDatabase: WAL, FKs, migrate), repositories.ts
                      src/db/hidden.ts: the hidden worlds (the owner's request, 2026-12-06; REBUILD_PLAN "Hidden worlds"): 21,376 gates
                      in the Milky Way, canon's among them; each server draws its own at startup into `hidden_gates` (migration 7), never
                      from the code (the repo is public); dialled, one becomes a planet (`planets.hidden`), listed only for the
                      accounts in `discoveries`; silent until the 7th glyph (gate.ts `findHidden`), wrong addresses limited by IP;
                      any route that gives out a planet goes through `listKnown` / `knownPlanet`
                      src/db/lore.ts: ensureLorePlanets, the canon worlds added at startup (and by seed-dev) once the
                      built-in planets exist (migration 6: planets.lore, planets.gone; a gone gate can't be dialled)
                      src/import: mysqlDump.ts (reads a mysqldump file), legacy.ts (importer + report, ids only)
                      src/cli: import-legacy, verify-password, hash-password (a new password at a hidden prompt -> its
                      hash, and with --id the old live app's MySQL UPDATE), seed-dev (npm run <name> -w @stargate/server)
                      src/api: router.ts (REST under /api, rate limits, same-origin writes; PUT /planets/:id = planet
                      editor; GET /accounts, PUT /accounts/:id/role = the super admin's), schemas.ts (zod), views.ts
                      (planet views carry the resolved environment)
                      src/access.ts: who may do what. Players: their planet's name; its seed, rolled at sign-up, is final,
                      and with it its world (the pyramid) and its gate address (shared address.ts seededAddress, drawn by
                      the server, never sent by the client). Admins
                      (role 'admin', made in the game by the super admin: Settings > Accounts): on their own planet the
                      full editor, its name, an iris only they work. The super admin (SUPER_ADMIN, an account id set in
                      CapRover, not in the database): everything on every planet, every iris, making admins. A planet's
                      seed is unique and its own for good: only the super admin moves one
                      src/auth: passwords.ts (argon2id, rehash of old hashes), sessions.ts (cookie sg_session, sha256 in DB),
                      recovery.ts (password recovery: POST /api/auth/forgot emails a one-hour, single-use link
                      PUBLIC_URL/reset#<token>, sha256 in DB, same answer for any address, 3 links an hour per account;
                      POST /api/auth/reset sets the password, ends every session and link of the account, logs in)
                      src/mail: smtp.ts (a small SMTP client on node:net/tls, no package: STARTTLS or TLS, AUTH PLAIN/LOGIN,
                      certificate checked, nothing in clear except to this machine), mailer.ts (SMTP, or the console in
                      development without SMTP_HOST); SMTP_* / MAIL_FROM / PUBLIC_URL set in CapRover (.env.example)
                      createApp(config, { repos, now?, limits?, onPlanetsChanged?, onSignedOut?, mailer? }); tests build it with
                      test/helpers.ts testApp() (its emails in `mails`); test/fakeSmtp.ts is a local mail server for smtp.ts
                      (test-only certificate in test/fixtures/smtp-localhost.*)
                      src/realtime: server.ts (attachRealtime: socket.io, players, rooms `planet:<id>`, travel, chat
                      notices; signOut(userId) cuts an account's sockets after a new password), gateRuntime.ts (engine +
                      one timer), chat.ts, rateLimit.ts (token bucket)
                      test/realtime.test.ts: real server on port 0 + socket.io-client, timings scaled 1/100
packages/shared/src/protocol.ts  socket events: zod schemas for client intents, types for server messages
                      DATA_DIR/stargate.db is the database; the server opens (and migrates) it at startup
                      The production dump (personal data) is never copied into the repo or a test fixture
web/                  @stargate/web: React 19 + Vite 8; dev on :5180, forwards /api and /socket.io to the server on :8000
                      src/lib: state.ts (pure page logic, tested), store.ts (zustand), socket.ts, api.ts, router.ts, landscape.ts,
                      gradient.ts (signup picker), sounds.ts (what plays when, tested), audio.ts (Web Audio manager:
                      the player's master volume over the gate's bus (its sounds at GATE_LEVEL 0.2, the owner's), the
                      page's own (the chat's bell) and the ambience's; the master the settings' `volume`, a gain as the
                      live app kept it; `GatePath`: the gate's bus through the place (its echo, its air) and the
                      wormhole's hum through the iris; `setGatePlace`, `setGate`), volume.ts (the volume sliders' audio taper, the owner's request: a slider's
                      place a level in dB, -20 dB halfway, TAPER_DB end to end, fading to silence over its last tenth;
                      `gainOf`, `positionOf`: what is kept and played stays the gain), ambience/ (the planets' soundscapes,
                      docs/SOUND_PLAN.md: world.ts what a planet is to the ear (where the gate stands, what the rain falls
                      on and the wind blows through, its echo, its air: airOf, absorbOf, speedOfSound, its sky's low cloud
                      deck: cloudBase; the land round the gate: landOf, each range lib/terrain.ts draws within 9 km its
                      echo, and how much it closes in, `enclosure`; what covers the gate: shelterOf, SEA_DEPTH; a cave's
                      echo by its look and size, CAVE_SPACES; under the sea the water carries it; auroraOf: its aurora's
                      system where it has one),
                      score.ts what plays when
                      (pure: the beds and their levels, the hits at their moments, thunder after each flash, seeded so
                      every player hears the same; thunder's loudness by distance from the owner's baselines, thunderSpl,
                      squeezed by gameLevel, and by the air, thunderAir; the land's roll by its enclosure, landRoll, and
                      the wind on its echoes, landInWind; the aurora over the gate, auroraAt; a giant's eclipse hushing
                      life as at nightfall, lifeMoment; a thunder through the sea or a cave's rock, thunderThrough:
                      Snell's window, an opening, the rumble through the rock; none in the gate room), thunder.ts (thunder as it is made: each
                      flash's channel from its seed, every piece's N-wave arriving after its own distance through the
                      air it crossed (airAbsorption: ISO 9613-1; airCutoff), each flash its energy, its rip near the ground and
                      now and then a spider flash's far runs, rendered per flash; limitThunder,
                      thunderLoudness, thunderEnvelope; THUNDER_TUNING fitted to the owner's recordings),
                      textures.ts (noise, drops, hailstones by what they land on, an echo's impulse, made by code:
                      nothing recorded), waterDrops.ts (rain on open water and in puddles, the leaves' drips, hail in water (`hailPlunge`), drop by drop:
                      a trapped bubble's pitch, damping and rise by its size; loops played at the context's own rate:
                      resampling a dozen doubled a storm's cost in Firefox), liquids.ts (every other water of those same
                      parts: lapping, marsh gas, springs, undersea bubbles, cave drips, meltwater; a torrent, the far surf; and
                      the events made whole in the worker, Strike `made`: a wave, a geyser, the gate's rush of bubbles under the sea), render.ts (phase 6: every buffer made by a job, pure), renderWorker.ts + renderer.ts
                      (who runs them: a worker, off the page's thread, in place where there is none; never render on the
                      page's thread), convolve.ts (a thunder's roll worked out with it by FFT), kit.ts (the kit of shared buffers, a planet's own kept: Kit.rendered; the graph a
                      voice is built of; `Part`: a part of a voice built only while heard; `held`: silent until its buffers
                      come; `byBlock`; no setValueCurveAtTime: some lengths hang Firefox's sound), voices.ts (the synthesisers on Web Audio nodes), life.ts (phase 2, pure: the
                      planet's life, lifeOf: singers (birds, far animals, alien calls; under the sea a reef's fish and the
                      deep's far moan) and choruses (insects, frogs, alien; a fungal cave's crickets) by seed and biome,
                      only where life is complex; songOf, callOf; activity by the sun's height, the
                      season, the warmth, the weather; chorusPace: Dolbear's law), vocal.ts (every creature's
                      phrase rendered whole in the worker, as animals make sound: a syrinx's tones, vocal folds through a mouth,
                      pulses ringing a body, breath; a species' own syllables and motifs, three takes of each song, alarm calls;
                      birds taking off), creatures.ts (a chorus rendered into two loops, near and far, in bouts, at the warmth's
                      pace but hardly higher: `warmedCall`; the bees' and the bladders' loops; loudestTenths), lifeVoices.ts
                      (the chorus bed, the drones, songHit), plants.ts (what the wind blows through, plant by plant, the
                      owner's request, 2026-12-06: `PLANTS` each kind's nature; two loops of leaves touching, `stir` a
                      light air and `rush` a wind; the sough off needles and twigs, its pitch by Strouhal; the air's own
                      loop `airLoop`; wood: trunks creaking, branches, dead fronds, dry leaves scuttling, `woodEvent`;
                      world.ts `plantsOf` what grows round the gate by biome and season, `Relief` what the land does to
                      the wind; score.ts `plantLevel`: a wood is louder than the wind itself from a fresh breeze up),
                      caves.ts (what makes one cave
                      sound unlike another: `caveWater` dry, damp, wet or with a stream, by seed and its world's water: not
                      every cave drips, the owner's; its events: a lone drop, pebbles, hot rock, frost), undersea.ts (the sea with one's head under it, the
                      owner's request, 2026-12-06: `seaLoop` its murk, `blub` its dull bubbles; world.ts `MURK` what the water
                      lets through, steeply, the mixer's filter twice over; at water's speed, `WATER_SPEED`: score.ts
                      `inWater` a strike on the sea, no telling where a sound comes from), plantVoices.ts (a plant live: the gust upwind first, here, then gone by), tempest.ts +
                      tempestVoices.ts (the violent worlds' storms, the owner's request, 2026-12-07: squalls that strike (shared weather.ts `squallsBetween`), heard coming, then landing; an ordinary thunderstorm is as loud and heavy as the
                      owner's clip, the baseline (score.ts `thunderstorm`), a violent one far scarier, docs/SOUND_PLAN.md; only past an ordinary world's worst, score.ts `furyOf`; a shore's storm waves very loud, `seasOf`; a plain
                      rain and a gale stay as the owner likes them), ground.ts (phase 3,
                      pure: the water and the ground, featuresOf: textures (lapping, marsh gas, springs, lava, shrimp, a
                      salt crust) and events (surf, geysers, far eruptions, the ice, shards, the glass plain, snow off
                      branches) by biome, look and seed, tidalHeat erupting oftener; the strikes, textureLevel,
                      eventsPerMinute; phase 4: under the sea (the water's drone and swell, bubbles, shrimp, kelp), the
                      caves' drips by look (crystals ringing, magma, a shaft's or a moulin's breath, an ice cave's ice and
                      meltwater, falls, steam), tidal tremors, the aurora's crackles and claps), groundTextures.ts (a
                      texture's loops; a drip point's drops evenly spaced), groundVoices.ts (the texture bed with a lava
                      lake's roar, the surf's wash, the sea, steam, falls, a cave's breath, strikeHit), engine.ts (the mixer: a voice only while
                      heard, hits on the audio clock, the beds dipped under each thunder by its loudness (dipCurve; duckUnder:
                      overlapping thunders dip them as the deepest does), the limiter only on the loud tracks (LOUD, LIMITER_GAIN),
                      thunder's, the base's, life's calls and the ground's events on their own tracks, each range's echo of a thunder (LAND_PARTS: its buffer again when due,
                      delayed by the speed of sound, dulled by the air, weakened and fluttering in the wind, setLand each
                      second), all taken down on leaving; the gate's (setGate): its hush, the startle and the kawoosh
                      played, the soundscape dipped under the alarms and the kawoosh (Chain setDuck, dip), a new world
                      faded in after the wormhole's whoosh (at once when a page switches: Place `prompt`, the viewer, the
                      tester); another key takes the last place down whole, its thunders with it; audio.ts `replace`: a
                      hot reload's new manager closes the old, which played on under it; planetPlace), gate.ts (phase 5, pure: the gate in its
                      place: gatePlaceOf (its sounds' echo, air, level), IRIS_MUFFLE, stirring, hushOf (the wildlife
                      silent from the first chevron, back over two minutes once idle), gateEvents, startleHits (wings
                      and alarm calls), kawooshHits (its gust), DUCK, alarmSounds);
                      foley.ts (the characters' sounds, the owner's request, 2026-12-07; pure: what each cue of lib/character/cues.ts
                      sounds like: `underfoot` the ground by wet and cold, `whereOf`, WALK_LEVEL under a light wind, BODY without air;
                      engine.ts `cue`, a track of its own, MAX_FOLEY; audio.ts listens), foleySounds.ts (each a strip of takes made in
                      the worker: GROUNDS; a new SurfaceKind needs its sound there; every ground and what it does, for the procedural
                      generation's rework: docs/GROUNDS.md);
                      features/useAmbience.ts; the viewer's Sound group, features/AmbienceMixer.tsx (beds and tracks,
                      levels, mutes); the sound tester web/sound.html (src/tuner/sound/, /tools/sound on the hub; the owner's tool, its choices kept in
                      the browser: SoundTester.tsx the page, scenes.ts its ready-made scenes, setup.ts a planet and its weather by hand or
                      by seed as a Place, MixTab.tsx + mix.ts the mix by hand (a fader a family of sounds, far thunder, how far the rest
                      dips under thunder and the gate, one strike over a steady rain, that mix and the game's in turns), copied
                      out as notes to act on (mixLines), Thunder.tsx a map to strike, Gate.tsx the gate dialled over it, Character.tsx + walks.ts the character on every ground, library.ts
                      every sound one by one, Mixer.tsx; the engine's hooks for it, never set by the game: `Place.beds`, `setByHand`
                      (MixByHand); test/soundTester.test.ts: a new sound needs its name, its family and its place in the library);
                      src/tuner/thunderCompare.ts measures
                      the thunder against a recording, compare, texture (third octaves, clicks, width), fitTexture, a steady
                      sound's (rain, hail) steadyTexture, its bursts bursty, a ground texture's groundTextureCheck, a strike's rip ripOf, and in
                      the game's mix, mixCheck, from the console);
                      tests ambience*.test.ts (ambienceLife.test.ts: phase 2, ambienceGround.test.ts: phase 3,
                      ambienceRealms.test.ts: phase 4, ambienceGate.test.ts: phase 5, ambienceRender.test.ts: phase 6), thunder.test.ts); what the sound costs and
                      whether a change of its code changes it: src/tuner/soundBench.ts (web/soundbench.html, on the hub; run
                      in a throwaway browser by scripts/bench/sound.mjs)),
                      atmosphere.ts (sky colours by scattering; the land's light: the sun's, the night's, and at low sun the whole
                      sky's as drawn, `skyOver`, `litBySky`, and its `wash` over the ground, the stone and the gate; a close pair's suns add up, never one or
                      the other, the owner's rule, 2026-12-07: `risen`, `bothSuns`, test/twoSuns.test.ts), scene.ts (biome geometry from the seed), terrain.ts (the
                      land behind the gate: ranges in depth by landform, zones by height from the climate, faces lit
                      by the sun's place (a close pair's two, each by its share and colour: `pairFaceLight`), textures, a lava world's rivers; its colours `landCover` in shared palette.ts),
                      lava.ts (a lava world's channels and lakes, laid out on the ground in metres and seen in
                      perspective: levees, crusted edges, hot core, Voronoi crust plates, lakes' seams and fountains;
                      onLava: where nothing may stand), flora.ts (mangroves, hoodoos, ice ridges, floaters, banded spires, geysers, flowers), alien.ts (the
                      alien worlds' flora: Prototaxites, real-sized mushrooms, fronds, tubes, lantern stalks, pitchers),
                      fireflies.ts (species by seed, only where life could live), shapes.ts (trees, rocks, shrubs,
                      pebbles, grass, species such as acacia or cypress, stones by bedrock as SVG paths), mount.ts (the
                      platform or buried foot under the gate, cut at GROUND_LINE, placed by features/useGateBox.ts),
                      skyProjection.ts (where the sun, moons and giant are drawn: stereographic, a wide-angle camera
                      facing the equator, so daily paths turn about a point below the horizon and what goes behind
                      the view leaves by the side; the star pole below the horizon in front; litToward: which way a
                      moon's or the giant's lit side faces), bounds.ts (path and layer boxes: every SVG layer is only as
                      big as what it holds), pace.ts (steady animations stepped as often as they visibly move, at most
                      the limit), frameClock.ts (the game clock: the frame rate limit, every animation on its beat),
                      fps.ts (the scene's fps counter, its own toggle), sessionLog.ts (the performance log, off by
                      default: frames, page work, clock work by beat name, scene, layers, the game's state (no name,
                      email or chat), page, browser and device each second; events, snapshots; pure, tested),
                      sessionRecorder.ts (its browser side), sessionStore.ts (IndexedDB `stargate-log`: the last 5
                      sessions, 2 h each, a piece every 10 s; a session is kept from its first piece);
                      features/StarMap.tsx (the star system map, the owner's request, 2026-12-06: every star, planet and moon where it
                      is at the server's time, on the gate's sky's own clocks (shared bodies.ts), each clickable, its card in plain
                      words (lib/starMapCards.ts); a clock, readable or true scale, the whole window; in the game's star system
                      panel (features/StarSystemPanel.tsx: the left column's third button, layout key `starSystemOpen`), over the
                      viewer's stage, in the editor's and sign-up's preview; features/StarMapStill.tsx at a glance in the world panel, a flat diagram),
                      lib/mapRenderers.ts (the maps' renderers, kept for the visit; one made ready in the background, `prepareMap`),
                      features/SceneStage.tsx (the scene and its gate in the viewer, the editor and sign-up, kept loaded, hidden and
                      asleep behind the map: `away`, glCompositor.ts `sleep`),
                      lib/starMap.ts (layout, camera, names), starMapLooks.ts (each body's look), starMapScene.ts, glMap.ts (drawn
                      on the beat, only when something moved), earthMap.ts (Earth's coasts); nothing of it kept in the browser; planetDetails.ts + features/PlanetDetails.tsx (the planet info
                      panel: About first (a canon world's description, then planetStory.ts: the planet in plain words,
                      its land, air, sun and sky, days and seasons, size, aurorae, life, what is unusual), then the
                      overview, the world, the air, the star system, the gate; `worldOf`: Earth's from solar.ts; on the open DHD's right, `PlanetSide`, the picked address's world a tab beside it; in the menu where there is no room,
                      the store's `planetDocked`; over it the weather now and to come, the owner's request, 2026-12-08: forecast.ts (pure: spells from the
                      server's time, so it comes true; short ones told together, never a storm), features/Forecast.tsx, WeatherIcon.tsx); sections.ts + features/Section.tsx (the settings' sections, nested, open or closed as last left in
                      this browser: key `sectionsOpen`, on /legal); features/SessionLogPanel.tsx (Settings > Display: on/off, mark, save/delete each kept session),
                      features/PerfOverlay.tsx (the log's figures and a minute's graph in the counter's corner);
                      scripts/bench/sessionlog.mjs reads a saved log; svgImage.ts (shapes drawn once as a data:
                      image: the star field's layers, turned whole; Firefox redrew an inline SVG at every step);
                      realms.ts (under the sea and underground: the water column's or the cave's look from the sky's,
                      no weather there, `caveCloseness`, `shaftBeam` and `beamOutline`; test/realms.test.ts),
                      glBeam.ts + features/GlBeam.tsx (a cave's shaft of daylight: one shader, the opening's ellipse
                      swept to the sunlit patch on the floor, streaks, dust; its SVG fallback PlanetScene's CaveBeam),
                      puddles.ts (the near ground's relief,
                      filled from its lowest hollows: puddle shapes, floods, rain rings), groundCover.ts + glCover.ts (what lies on
                      that relief, on the graphics card: ragged patches of soil, water that mirrors what is behind it
                      (glCompositor.ts's mirror), ruffled by the wind (its ripples the sea's strokes, each in the colour it sends back), blown away by a hurricane (`holdNext`), frozen from its shores
                      in, snow, hailstones), sea.ts + glSea.ts (a beach's sea, the owner's request, 2026-12-06; REBUILD_PLAN "The sea":
                      its waves are the soundscape's, ambience/ground.ts `surfWave`, each breaking as it is heard to; their height by
                      the swell, the wind, the gravity; in metres from a low eye, `EYE`; its edge `coast`, terrain.ts `groundEdge` of a
                      beach, laid out for at most `seaHeight`: on a tall window the horizon stays with the gate; nothing stands within
                      `SEA_REACH` of it; the sky as drawn mirrored in it, and the land on its horizon, `islesOf`; lit from overhead,
                      `underLight`; one shader into a picture kept `SEA_EVERY` 40 ms; no backticks in a shader's comments: they end
                      its string), snowCaps.ts (snow piled on what stands there, Shape `cap`; never on the gate), drops.ts
                      (rain, snow, sleet and hail drop by drop, as many, as big and as fast as fall; splashes, spray, `rainVeil`) + glDrops.ts (each
                      a small quad of its own, never worked out at each pixel: that was most of a storm's cost),
                      debris.ts + glDebris.ts (what a violent world's squalls throw past),
                      gusts.ts (each gust crossing them as a front, from the side the wind blows from, as it is heard to),
                      among.ts (what hangs among the ranges, each at its distance, drawn between the land's layers: cloud along the
                      slopes, caps, an overcast on the summits, valley fog, far showers, the clouds' shadows; by the air's damp,
                      `humidityAt`, `liftingLevel`), glide.ts (numbers that follow others gently: the clouds' between two weathers),
                      gateLight.ts (the gate's stone darkened by the hour, `stoneLit` by its own lights at night; without the graphics card, the light cast on the ground),
                      cloudLamps.ts (the moons, a lit gas giant, a far companion star behind the clouds, the owner's request, 2026-12-08: their light through a cloud's thin parts, a rim on a
                      heaped one, a glow in a veil; at night only; drawn by glDecks.ts: in the decks, and over the finished picture),
                      gateLighting.ts (how strongly each of the gate's lights shows on the world and on the gate itself: the owner's numbers, tuned live with the viewer's "Gate light" sliders, src/viewer/GateLightControls.tsx),
                      gateSpill.ts + glSpill.ts (the gate's light on all that is round it, in metres: `discOn`, vortex.ts `plumeLamp`, the waves' picture `Waves`; added to what is
                      already drawn, its own colour found from the light it is in, nothing drawn twice: LandRenderer `spill`, SceneItem `spill`, the `spill` pass; things by where their foot is, FS_LAND u_pass 3),
                      glRoom.ts + features/GateRoom.tsx (the same on Earth's plain wall, which dims a little), glRamp.ts `drawShine` (on the ramp),
                      horizonGlow.ts (the event horizon's light measured from its surface: colour and flicker; none past a shut
                      iris, `irisOver`), gateShine.ts (the gate's lights as lamps in metres, on the characters and Earth's ramp),
                      sunShimmer.ts (the low sun flattened by refraction, its edges rippling and pinched by the air
                      just above the horizon, a small sun shaken whole and fast, a big one at its sides and slowly;
                      PlanetScene's SunDisc moves it on the beat; its figures SHIMMER_DEFAULTS, tuned live on the dev
                      page web/sun.html, src/tuner/SunTuner.tsx, on the hub),
                      weather.ts (fog, rain, snow, dust, ash layers and their tiles; a lightning flash as the thunder
                      has it, `flashLook`: dimmer far off, a bolt only for a ground strike, as tall as its distance
                      makes it)
                      plumes.ts (smoke and steam, the owner's request, 2026-12-05: terrain.ts `PlumeSource`s (a live
                      volcano's crater, hot springs and geysers on the ranges, scene.ts's on the near ground, mount.ts's
                      vents round the gate) made into plumes by the weather: as high as their strength (a spring some
                      metres, a volcano's degassing a kilometre or two, an eruption many), bent downwind by the wind
                      against their rise, widening, an umbrella on a strong calm one; steam shows in the cold, ash
                      darker the harder it blows; veiled as their range is (`rangeVeil`); the crater's light on the
                      smoke alone (no glow of its own in the air, the owner's: a shape of light there looked a blob);
                      drawn by glGround.ts's `plume` pass, after their range's shapes, their billows rising on the
                      beat; WebGL only), springs.ts (hot pools, scene.ts's on the near ground and mount.ts's round the gate (MountGeometry
                      `springs`, laid among its shapes before what stands there), as glGround.ts's `spring` pass: an irregular rim,
                      deep blue water with the sky in it, fingers of thermophile mats where life can live (planet
                      habitability), sulphur and iron where none can, a crust of sinter; still)
                      glPath.ts (paths flattened), triangulate.ts (ear clipping), glLand.ts, glParticles.ts +
                      features/GlLand.tsx (+ features/GlScene.tsx, lib/glGround.ts: GL plan phase 2, the ground and the
                      weather as passes between the land's layers in one canvas, LandRenderer.setItems: the near ground,
                      snow, the wet sheen, puddles and rain rings, the sea, fog, rain/snow/dust/ash tiles, lightning, the
                      gate's light on the land as screen, a light's ground and platform as one group, its glows in thick
                      air; the overcast's veil in glDecks.ts): the land on the graphics card (WebGL2: PlanetScene's `gl`, on in the game
                      by the player's setting, SVG in the previews; the bench's ?gl, land.html's &gl or &compare): the
                      same shapes as triangles in a buffer that never changes, a paint table and a palette (a change
                      of light is one upload), two draws a frame (opaque front first, the rest back first), masks and
                      halos made once; particles in the vertex shader; the plants in the wind (lib/sway.ts, every kind by its own
                      build, `BUILDS`: a plant's foot and top marked in its path, `rooted`; `Swaying` moves them, sudden fronts
                      crossing the view, `sweepsAt`; the vertex shader bends them, as often as they visibly move, `SWAY_PX`), the rain
                      and the snow slanted by the gusts and the way the wind blows; GlScene's `wind` (PlanetScene from
                      shared `windAt`), its gusts worked out at each beat;
                      skyDecks.ts (every cloud of the sky, from the weather's layers: three decks, low, mid, high
                      (heights by the air's scale height), their cover, cells, winds, the halo; the clouds that rise
                      from the low deck's height, `Convection`: cumulus, congestus, cumulonimbus by the weather
                      (`risingShares`) and each biome's leaning (`CONVECTIVE`); `Lenses` over the mountains; a smog's
                      amber bands; the owner's request, 2026-12-05: they replaced the first weather's puff sprites,
                      clouds.ts and glClouds.ts, gone; `Air`, `airOf`, `airThrough`: the air between the eye and a
                      cloud, from the sky's own optics (gas and haze by the scale height, dust low) and the weather's
                      fog, rain, snow, dust and ash near the ground, along each cloud's slant path, `FAR_AIR` of it:
                      the far clouds fade into the far air, the owner's request) + glDecks.ts, features/GlDecks.tsx
                      (one shader over the sky:
                      each pixel's line of sight meets each deck, a noise field cut at its cover, in perspective, a
                      few flat tones, the sunset's undersides; in two passes, the clouds that rise between them: behind,
                      the mid and high decks, the lenses (smooth discs within their cells, lib/cloudCells.ts: two that
                      overlapped cut each other off; their surface found between the march's steps, every line of sight going in
                      through the underside, the rim alone fading; a crystal world's iridescent by the angle from the
                      sun on their thin edges, `IRIS`, `iridescence`), the halo; in front, the low
                      deck at their bases and the overcast's veil; a storm's anvil moving off hangs in `pouches` (mammatus); at half
                      resolution, a picture each time they have moved a pixel (`deckSpeed`, `pictureMs`), each fading into the next
                      on the beat, their numbers gliding after the weather's, at once only when something is `picked` by hand; as the time is
                      moved by hand (the viewer's) they go along, on or back, no faster than the eye follows: rush.ts; each
                      pixel of a cloud, deck or heap, lit by the sun only above the planet's shadow where it is (a
                      cloud's top keeps the sun after its base, one towards the sunset after one away from it: `sunOn`,
                      the planet's radius in DeckFrame), and faded into the sky's horizon colour by `through`) +
                      heaps.ts (the clouds that rise as sprites, the owner's choice: endless hashed fields of cells
                      on the low deck's plane, of fixed sizes (`HEAP_CELLS`: a cloud's place never depends on the weather, or it
                      races across the sky), the weather's share of them formed, each growing from a wisp where it is, placed by the
                      sky's projection, as wide as its distance makes it, upright, seen from below overhead, far to near; its
                      proportions by how far the weather builds up (`toweringOf`, `builtOf`: a fair day's lie flat, on every world);
                      made of parts (three levels of detail by its size on the screen, a speck one shape): a fair day's of a few
                      domes on one base (`heapLobes`), a tower of heaps (`towerLobes`), one of seven builds (`TOWERS`), its own
                      width and height (`buildOf`), in groups (`gathered`), younger towers beside it, rain under some; hidden as
                      the low deck closes; glDecks.ts's second program draws each shape from its seed: puffs
                      round its outline melted into a core and each other in a noise-warped frame (no repeated balls, the owner's),
                      ragged edges; lit as one mass, a tower's parts as one tower, a silver lining against the sun, the base uneven,
                      soft and grey); aurora.ts (its colours by the air, its storms by the star's space weather, where it hangs: as far off as the
                      gate is from the planet's own auroral oval, a degree of latitude by the planet's size; none
                      without a field; a giant's moon anywhere; its light on the land, auroraGlow, as moonlight is) +
                      glAurora.ts (light in a volume: each line of sight stepped through the aurora's layer over a curved
                      planet, up to three ribbons winding round the magnetic pole in S-curves, 100 to 530 km up: far
                      off a low band, overhead across the zenith; green lower edge, violet-magenta tops; its loops of
                      variable length (a fixed one was unrolled into a compile of seconds that froze the page) and its
                      shader compiled aside (lib/glProgram.ts), kept on the page through the day; 20 redraws a second, steps
                      far from its ribbons skipped: test/glAurora.test.ts),
                      glGiant.ts (the gas giant's light: one shader draw per sky tick, its
                      soft terminator blurred in a small texture; its dark side on the sky's canvas), glSky.ts +
                      features/GlSky.tsx (the sky and its bodies, docs/GL_PLAN.md phase 1: one canvas behind the
                      giant's light: the sky's gradient, the painted sky's CSS read once, the aureoles, the stars as
                      points turning with the day, the other lights and the near planets' discs with their air (a
                      giant's bands, `skyBands`), a close pair's suns hiding each other's disc (`cover`), the
                      sun's glare and its low rippling disc, a black hole sun drawn once into a texture from
                      lib/blackHole.ts's shape, the giant's dark side, the moons; what is farther hidden behind the
                      giant and the moons, the air's turbulence (lib/airShimmer.ts) undone per pixel; drawn as the
                      sky changes and on the beat only while something moves) + features/GlAurora.tsx,
                      GlGiant.tsx; features/useGlCanvas.ts: where each draws (a layer of the scene's one
                      canvas, or a canvas of its own: the tuners, the benches, the previews) on the beat, set up as it
                      is made (`madeWith`: again on a new canvas after a lost context), and the way
                      back to SVG and CSS (no WebGL2, or a renderer's programs that will not compile: `failed`);
                      lib/glProgram.ts (the shader programs compiled without holding the page, the owner's request,
                      2026-12-06: the first load froze 2.7 s in Edge, 4.5 s in Floorp): `requestProgram` compiles
                      without asking how it went (asking waits for the graphics process), one program per sources per
                      context (the scene's canvases share theirs, 54 compiles down to 27, 25 without smoke or
                      springs), handed out once done: where
                      the browser compiles aside (KHR_parallel_shader_compile: Chrome, Edge), at once and asked with
                      COMPLETION_STATUS_KHR; else (Firefox) in waves, those asked for meanwhile (up to `WAVE_CHARS`)
                      after the frame, a fence behind them, all read once it is passed, the scene holding still
                      meanwhile (`compiling`: lib/glCompositor.ts draws nothing, as in Firefox drawing while programs
                      compile waits for them); each renderer draws once its programs are (the land and its ground's
                      passes, the sky, the aurora, the gate, the clouds' decks from their first draw, the heaped
                      clouds, the smoke and the hot springs only when there are some: glGround.ts `lateProgram`);
                      cheap to compile (the owner's request, 2026-12-06; the picture the same): a noise's octaves
                      loop to `N + u_zero` (`ZERO_GLSL`), a bound Windows' compiler can't know, as it copied them
                      out one by one; the lenses worked out before the decks' loop, their pixel's width used at the
                      top too so its derivative is taken there; test/shaderCost.test.ts; 27 programs from 3.3 s to
                      2.2 s in Floorp; the gate's asked for first, as the scene's canvas is made
                      (glGate.ts `prepareGate`), and the page shows the browser's gate until the card's has drawn
                      (GateArt `glShown`, useGlGate `onShown`); one in error said once in the console;
                      test/glProgram.test.ts); lib/glLimits.ts (MAX_SAMPLES asked once a context, before anything
                      compiles); lib/glSurface.ts (a renderer's Surface: its own canvas or a
                      texture of the shared context), lib/glCompositor.ts (the one canvas, GL plan phase 3: every
                      layer's texture laid in its placeholder's page order, `data-gl-z` as a z-index (the scene 0, the
                      gate 2, in front of it 3), its CSS blend and transform; `anchored` layers where their placeholder
                      is (the gate); `setLayerOff`, `setBloomOff` the bench's switches; the bloom, lib/glBloom.ts: from
                      the lights alone (the owner's choice): a layer's own pixels (`emits`: the event horizon, a cave's
                      shaft and its sky) or its lights' texture (Surface.lights: the lit chevrons, the sun's disc, the
                      land's glowing paints, pass 2 of FS_LAND), each hidden by what lies in front, blurred at four
                      sizes, added as light, stronger in thick air; the halos drawn by hand round lights left out in
                      the one canvas, the sky's glare and the glows in the air kept) + features/GlCompositor.tsx (useCompositor:
                      the canvas, made anew when a lost context comes back); PlanetScene's `onCompositor`: the page
                      draws its gate in the scene's canvas (GatePage, the viewer's and the editor's stage, the day/night bench put
                      GateArt under CompositorContext), and what stands in front of the gate joins it; Earth has the
                      canvas for its gate alone; the old SVG and CSS clouds and aurora are gone (the card's only);
                      src/tuner/glCompare.ts compares the land (sweep)
                      and the giant (compareGiant, in land.html's &compare) with the SVG pixel by pixel
                      pages/RecoveryPages.tsx (/forgot asks for the link, /reset sets the new password; the login page
                      links to /forgot when GET /api/auth/recovery says the server can send emails)
                      pages/LegalPage.tsx (/legal: fan-project notice, credits and licences of the gate SVG
                      (CC BY-SA 3.0) and the CAP sounds (CC BY-NC-SA 4.0), privacy, terms; linked at the foot of every
                      AuthFrame page, never from the gate; no game session started there). Its contact email comes
                      from the server's CONTACT_EMAIL setting (GET /api/contact), set in CapRover, never in the repo
                      features/PlanetScene.tsx (the landscape: sky, sun/moons/stars, gas giant (GasGiant.tsx), clouds, hills, details, light,
                      weather; lib/limbAir.ts + features/LimbGlow.tsx: the air round a body's limb, scattering, on the
                      giant and the near planets, the giant's from its own air (`giantAir`: as thick as its scale
                      height, its haze's colour, its methane's cyan; on the graphics card its lit edge veiled,
                      `limbVeil`, a floating haze layer, `layerProfile`, its light per pixel, `rimLight`, its
                      brightest part blooming; with the sun behind it, its air in its shadow (`shadowShare`) but for
                      an arc by the sun (a full ring only round a small one), by the sun as drawn near it,
                      `drawnLit`); features/BlackHole.tsx: a black hole sun, light only, edge on or face
                      on, its shape and seeded streaks and arms in lib/blackHole.ts; features/AirShimmer.tsx: the air's
                      turbulence over every body beyond it, its figures in lib/airShimmer.ts; with the graphics card
                      the sky's layers are features/GlSky.tsx's, the SVG and CSS ones until docs/GL_PLAN.md phase 4),
                      features/world (one editor, the owner's request: WorldPanel.tsx the world panel, the
                      pyramid: Star system (seed, map, facts, the stars by hand: layout, kinds, temperatures, a black
                      hole's disc, separation, light; the gas giant) › Planet (body, air, day and year, landscape),
                      `full` the controls, else the facts; the viewer's panel too; what the viewer has the editor has, of the same
                      parts (the owner's request, 2026-12-07): StageView.tsx the stage of the viewer, the editor, sign-up and the
                      biome explorer (a screen scaled to fit, or filling its box; the map, the time bar, and where asked the
                      volume and soundscape, the character), useMoment.ts its time, TimeBar.tsx + play.ts, Stage.tsx,
                      LookControls.tsx what it is looked at under (weather, aurora, puddles, gate; lib/look.ts, never saved),
                      WeatherEditor.tsx, find.ts the panels' search; WorldEditor.tsx the panel + seed by rights, for signup and
                      features/PlanetEditor.tsx, the editor: Save, Undo and the search kept in sight, what isn't saved in blue
                      (lib/look.ts `editedControls`); the settings' "Your planet" tab (the render on top, the game's own sound) and
                      pages/PlanetEditorPage.tsx at /planet; controls.tsx, facts.tsx, world.css), features/SettingsPanel.tsx
                      (the settings window: Display (frame rate limit, the browser running the animations, the graphics card drawing the landscape (on by default), fps counter, performance log and overlay), Sound (the master volume, every sound under it; the chat's bell, the planets' ambient sound and its volume under the master), Your planet (the super admin picks any planet),
                      Accounts (super admin only: features/AccountsPanel.tsx)); lib/rights.ts: what the editor offers, and
                      `seenAs`: an admin seeing the game as a player (the eye at the top of the menu's right column,
                      the store's `asPlayer`, kept nowhere; store.ts `useMe()` the account as the page treats it)
                      src/assets/sounds: the 40 sounds the live app plays, as mp3 (features/useSounds.ts plays them)
                      src/assets/fonts: sg1-glyphs.ttf (the glyphs of addresses, DHD) and Exo 2 (the site's text, the
                      owner's choice: Fontsource's Latin 400 and 600 woff2, SIL OFL 1.1, Exo2-OFL.txt beside them,
                      credited on /legal; served by the site, as the CSP's font-src 'self' requires)
                      src/features/gate/art: the live gate art copied unchanged from origin/dev; GateArt.tsx drives it (only without the graphics card, and in the tool that compares the gates):
                      the browser's SVG, or with a compositor above it the graphics card's gate (GL plan phase 3; the
                      browser's SVG until the card's has drawn once, in the same tree so it is not drawn again):
                      gate/gateRaster.tsx (the art rendered once hidden, measured, written out part by part, each part
                      drawn by the browser into a picture at the screen's resolution in the pose it rests in),
                      gate/useGlGate.ts (the pictures in turn), gate/useGateMoves.ts (what the gate shows, its motions on the beat), lib/glGate.ts (the parts laid
                      in the art's order, the iris, stone and lights groups filtered by lib/gateLight.ts gateTint, a
                      part on its way turned or slid), lib/gateMotion.ts (the art's CSS transitions: cubic-bezier
                      timing, turned back as CSS does), the art's clickable shapes kept unseen; src/tuner/gateCompare.tsx
                      compares it with the browser's drawing (sweepGate, from the console)
                      lib/eventHorizon.ts + features/gate/EventHorizon.tsx + lib/glHorizon.ts: the rippling event horizon
                      (a WebGL2 fragment shader over the art's wormhole disc, between it and the iris: a layer of the
                      scene's canvas or a canvas of its own; no WebGL2: the gradient);
                      lib/vortex.ts (the wormhole opening and closing, pure: `WHEN`, `SHUTS` its moments, the show's, found in
                      the owner's clips by the sounds; `discAt` the disc's foam, `ownOf(at)` each one's own look from the
                      server's moment it began, `placePuffs` the bubbles, `caught`, `clearOf` an iris in its way) + lib/glVortex.ts,
                      features/gate/GateVortex.tsx (the vortex, a layer in front of the gate, among the characters by depth; WebGL
                      only; its programs, and the event horizon's, made ready one by one from 8 s after the scene, at once as the gate stirs (glProgram.ts `Ahead`), and drawn with once unseen, `warmUp`), FOAM_SHADER in lib/eventHorizon.ts (the disc's),
                      features/gate/useWormhole.ts; with reduced motion none of it;
                      its look is HORIZON_DEFAULTS (grouped in HORIZON_SLIDERS), tuned live on the dev page web/horizon.html
                      (src/tuner, on the hub); web/skies.html (src/tuner/skies.ts, on the hub): dozens of real skies at once, the clouds alone
                      (?from, &count, &kinds, &hour, &towering, &crop); web/seas.html (src/tuner/Seas.tsx, on the hub): real beaches
                      at their own hours and weather, one filling the window, or a sheet of them (?sheet, ?seeds, &ats, &hour, &wind, &sun, &film, &gate, &view, &stage); web/land.html (src/tuner/Land.tsx, on the hub):
                      the biome explorer (BiomeExplorer.tsx, /tools/biomes: every biome and look on real worlds, one or all at once),
                      or many planets' land at once (?biomes, &seeds or &variants, &hour, &gate, &crop, &gl, &compare)
                      /galaxyexplorer (src/galaxy, its own lazy chunk, on the hub, admins only, noindex, no game session; docs/GATE_SYSTEM.md, a draft): the galaxy explorer, how an address names a place
                      (system.ts), where the gates could be (net.ts), measured (measure.ts); the canon worlds in their place by
                      their game addresses (atlas.ts), who holds what, era by era (powers.ts; shared loreFactions.ts,
                      docs/LORE_FACTIONS.md); simulated, never the game's hidden gates
                      web/daynight.html (src/bench/DayNight.tsx, on the hub; web/vite.bench.config.ts builds it into
                      dist-bench): the day/night bench, each biome at its fullest or a planet as it is, its whole day in a
                      minute, the game page with ?ui, a weather x time matrix with ?matrix, a planet's whole year with ?year
                      (&seconds=20&step=1.7), worlds by seed with ?seeds, layers off one by one with
                      ?ablate (&only=stars,giant: those parts), with the processor's load too; scripts/bench/daynight.ps1 runs it in a throwaway browser profile (-Uncapped: no vsync, no limit; ?fps=0), reads the graphics card's
                      load from Windows and writes a summary (scripts/bench/summarize.mjs)
                      /viewer (src/viewer, its own lazy chunk, on the hub, admins only, noindex, no game session): the scene
                      viewer, any planet or seed under conditions picked by hand (biome and its look or season, hour,
                      day, weather (its kind, and Weather by hand, features/world/WeatherEditor.tsx + lib/weatherTweaks.ts:
                      every number of the weather and its clouds, the weather's parts and cloud layers, then each
                      deck, the heaped clouds (cloud base, how many, spacing, height, tropopause, anvils), the
                      lenses, set over what the weather makes; in presets and share links; its soundscape hears
                      them too, ambience/engine.ts planetPlace's `tweaks`), the aurora (the planet's own, none, quiet, a storm), puddles (the puddle tool: how full, flood, rain on them), air, star, moons, gas
                      giant (kind, size, place, tilt, colour, storm, rings: the full editor's parts, via planetGiant),
                      gate, screen size, drawn by the graphics card or the browser (default: the player's setting); a time bar over
                      the render's foot: live or not, the day, the hour, the panel's own settings; the game's master volume
                      over its top, centred, as on the gate page: features/VolumeControl.tsx, with a mute, settings `muted`, `heardVolume`;
                      features/world/play.ts + TimeBar.tsx: its time live, held, or played on at 1, 10, 60 or
                      300 times the real pace, lightning and sound keeping the real time, a day never under 4 s; `roll` and `back`, a
                      new seed at once; features/world/find.ts + lib/find.ts its panel's search; features/SearchSelect.tsx for lists over 12
                      choices; `Group` and `Pick` `tip` a "?"; test/tips.test.ts)
                      lib/character/ + features/CharacterLayer.tsx (the experimental character, docs/CHARACTER_PLAN.md, the owner's
                      request, 2026-12-06; Settings > Experimental, off by default; a man or a woman, settings `figure`): ground.ts (the
                      ground in front of the gate in metres, the ring the ruler, seen as lib/mount.ts VIEW sees it: `eyeOf`,
                      `seen`; what he stands on, `solids`, bumps into, `blocks`, and what hides him, `cover`; `groundFor` someone of
                      another size; 4 m behind the gate, `farAt`, `isBehind`, up to it by steps not drawn, `stepsBehind`), moves.ts (pure: walk, run, sprint, jump, crouch; the ring,
                      `atRing`: round it, or through it while empty; its numbers `MOVES`, tuned live on the dev page
                      web/character.html, src/tuner/CharacterTuner.tsx, on the hub, its first world the test planet: an obstacle
                      course, src/tuner/character/, anything new he does gets something there, test/characterCourse.test.ts), controls.ts (keys by their place, `standard` gamepads
                      only, never while typing), surfaces.ts (what is under a boot or a hand), cues.ts (`sayCue`, `onCue`: every step, landing, grab and
                      breath told to whoever plays or draws it), acts.ts (mantle, over a rail, vault, holding on: the rules),
                      models.ts (assets/characters/man.pack, woman.pack: glTF files on a standard humanoid skeleton, packed (pack.ts: differences,
                      then gzip; a plain .glb is read too), made by our own code: scripts/people.ts, src/tuner/people/; never edited by hand; kept light, the owner's request), rig/ (math, skeleton.ts `BONES`, glb.ts, model.ts:
                      any humanoid .glb, its bones by name; pose.ts `Hold`, `Grip`, `FootAt`: how one is held, by joints or by what the
                      hands and feet are on), anim/ (feet.ts the gait, feet that stay put, each step made in the world, `putDown`; holds.ts; gestures.ts; acts.ts the climbs' keys,
                      `inReach`; motion.ts + recorded.ts walking and running as recorded (assets/characters/motion.pack, made by scripts/motion.ts from
                      CMU's free recordings): the moment nearest his legs and his way picked live, `Ease` from one way of moving to another;
                      footing.ts feet that never slide: down, the part of the sole on the ground still, or in the air (the owner's rule: his feet move
                      him, `driven`); reader.ts the models and recordings unpacked and read in a worker;
                      springs.ts the pack and the hair; body.ts `walked`: all of it, each beat,
                      nothing starting or stopping at once: `FOLLOWS`, `chase`), effects.ts + glEffects.ts +
                      features/CharacterTraces.tsx (boot prints, dust, snow, splashes, breath), glPerson.ts (a layer of the scene's canvas
                      each, in flat tones, in order of depth: Surface `order`; behind the gate, under it), light.ts (their
                      light), glShadow.ts (their shadows under the sun, from a depth map each), crossing.ts (into the open
                      event horizon and out of the next gate at the same place, mirrored, `comingOut`, by the server's `gate:enter`
                      rules: one-way, else he is lost, as into an open one's back, `intoItsBack`, or caught in the vortex; everyone hears the same whoosh and sees the ripple: `gate:touch`,
                      CueMessage `at`, `by`), the near weather drawn over them (PlanetScene `peopled`),
                      boots.ts + features/BootsLeft.tsx (all the vortex leaves of one it catches: their boots, cut out of the model,
                      smoking where they stood, 3 minutes, BOOTS_STAY; the server keeps them in memory and tells whoever is there),
                      others.ts + features/OtherCharacters.tsx (the other players' on the planet, for those who have theirs on,
                      names over their heads: each page tells the server `character:move` when what its own does changes, the
                      others go on from there by the same rules; server realtime/server.ts `characters`, kept in memory only)
                      lib/sgcRamp.ts + sgcMesh.ts + glRamp.ts, features/SgcRamp.tsx (the SGC's ramp and the gate's clamps on
                      Earth, for everyone when the graphics card draws: its perspective is the owner's picture's; drawn once a
                      window size); gl3d.ts (what the two share: the eye, four samples a pixel)
                      lib/dhd/ + features/DhdFace.tsx (the show's DHD as the dialling panel, the owner's request, 2026-12-07;
                      docs/DHD_PLAN.md; features/Dhd.tsx shows it where `dialMode` is 'dhd', the SGC's keyboard where it is 'earth', the live app's grid
                      only where the card doesn't draw):
                      layout.ts (its measures, read off the owner's photograph: `HEAD`, `OVAL`; `dhdKeys`: two rings of 19 as on the
                      prop, `PROP`: each symbol's place and turn; a planet's own symbol in the point of origin's place), mesh.ts (dish, rim and arms `rimAt`, keys, collar,
                      dome, the legs under it, `LEAN`, `STANDS`), view.ts (`panelOf`: the panel shows its dial alone, keys and dome, filling the drawer, the owner's request, 2026-12-08: mesh.ts
                      `dial`; seen standing at it, from above on a phone; `LOWER`: the drawer low enough to see the gate over it; `sideIn` the planet's panel; the buttons' shapes), symbols.ts
                      (`KeySymbol`: a letter or a path; the font's outlines made solid), look.ts (what is lit, its light),
                      glDhd.ts (a layer of the scene's canvas, drawn only as something of it changes); test/dhd.test.ts;
                      place.ts + features/DhdStands.tsx (the one standing in front of the gate, on every world that dials with one: its
                      place `SPOT`, `dhdClear` what keeps clear of it, lib/mount.ts `Clear`: nothing else of the land changes; what the
                      characters bump into; E uses it), link.ts (its light, the panel's too: opened, the panel
                      slides up from the window's foot, the address book part of its drawer, on its left: view.ts `BOOK`), rise.ts (the slide, both
                      panels')
                      lib/gate3d/ + features/gate/GateModel.tsx (our own gate, the owner's request, 2026-12-07; docs/GATE_PLAN.md; the game's
                      since 2026-12-08: features/gate/Gate.tsx picks it, or the SVG's GateArt, a chunk of its own, without the graphics card; web/gate.html, src/tuner/GateTool.tsx, /tools/gate on the hub, shows the two, the SVG's through SceneStage's `art`):
                      layout.ts (its measures, solved from the owner's pictures of the show and of a replica, never from anyone's 3D model, the owner's rule: SGN's
                      screenshots only show angles; in radii of its outer edge; what repeats on it, counted on them; `INSIDE`: the opening's inner side, a thin patterned
                      band; never a dark ring between the rim and the water, the owner's rule; the ring hardly sunk in the frame, 2.7 cm under its lip, theirs too), signs.ts (the 40 signs: the DHD's,
                      redrawn as slim bars with small feet, all as broad and as big as one another; `TURN`: how each lies on the ring), carving.ts (the maze's flat plates beside
                      each chevron, traced on the replica's photographs; the long straight cuts: the owner's rules, no line of it ends in the middle of the stone, never many at the same place:
                      test/openEnds.ts), mesh.ts (a ninth of the frame, drawn nine times; the ring), texture.ts (its stone: the owner's numbers, the warm grey of their photograph; no coloured patches), look.ts (its light, which alone sets how dark its shadows are),
                      glGate3d.ts (`u_own`: its own light on its stone), shade.ts + glCast.ts, features/gate/GateShadow.tsx (its shadow and its platform's on the ground; others' no darker in it); it stands `RAISED` higher than the SVG's (GateBox `raised`);
                      PlanetScene's `onGateSky` tells it where the sun is, or a close pair's two; test/gate3d.test.ts; it moves by the same motions as the game's gate:
                      features/gate/useGateMoves.ts, which both read; its iris is `BLADES`; the tool dials both by the game's own rules (src/tuner/dialler.ts)
                      src/tuner/camera/ ("Play in 3D", next to Play on the hub, /tools/camera, web/camera.html, the owner's request, 2026-12-08; admins only; docs/GROUND_PLAN.md): one world walked all round under a
                      free camera (flight.ts, the owner's request, 2026-12-09: free in space, not tied to the planet: it turns about its own axes, rolls, looks any way, goes straight; staying over the ground, slowing near it and keeping level with the land are boxes to untick; the controller's cross up and down its view's width, 2° to 140°, across its roll; the triggers its speed); world.ts its sky and colours, glTrial.ts its renderer, the whole planet at its real size, flown over and out into space (2026-12-09: globe.ts its sphere and the flight; globeMap.ts its land from its geology (docs/TERRAIN_RULES.md: frozen plates, continents, ranges, its sea, its climates, the gate placed on it (place.ts, phase 6: drawn on stream 2030 among the places it can stand, its biome and latitude its place's, planet.ts `ENV`; its own ground flat within 3.5°, land.ts `APRON`, `FLAT`, and nothing in front where the kawoosh comes out, `KAWOOSH`: the owner's request, 2026-12-09; trees and grass by its climate, `u_here`); its ranges' look, docs/TERRAIN_PLAN.md phase 2: `wedge` steep towards their trench or the plate that dives, `iceCap` and `worn` its glaciers' buzzsaw by its history, `rainUp` more rain up a range; its water, phase 3: water.ts `waterOf`, runoff, rivers, lakes fresh and salt, salt flats, hollows filled into plains by their rivers' rock, the land draining to no sea, kept in the map as `GlobeMap.water`, `WATER` a cell; the viewer's "Its rivers and lakes"; its valleys, phase 4: valleys.ts, beds by the stream-power law from the mouths up, mouths drowned after an ice age, valleys and two levels of tributaries cut in the finer levels, ridges between, every level's mean the same; the viewer's "Its valleys"; its water drawn, phase 5: `GlobeMap.wet` and `tileOf`'s `water`, `WET` a cell, a cube and an atlas of their own on units 12 and 13, read with the land in globeGlsl.ts mapAt, lakes, rivers and salt in groundAt; their shapes, phase 7: shapes.ts, each river's pattern (meandering by valleys.ts `phase`, braided over bare gravel, `WET`'s fourth channel), deltas, estuaries, fans, lake districts, drawn in tileOf; the viewer's "Its rivers' shapes"; its climate, phase 7b: climate.ts, TERRAIN_RULES 4.7 and 4.8, its seasons, winds, currents, rain carried from its windward sea, evaporation and Köppen's classes at four moments of its year, the map's warmth and rain from it, `GlobeMap.climate` a cube on unit 14, the quick biomes by Köppen's thresholds (biomes.ts biomeAt, globeGlsl.ts groundAt), the viewer's "Its climate"; its volcanoes, phase 7c: volcanoes.ts, TERRAIN_RULES 2.12, its big ones with the first level, `bigVolcanoes`: hot spots carried off in chains along their plate's motion, a continent's calderas, a ridge's great island, a still lid's giants on their bulge, Venus's great shields, Io's paterae; its small ones each tile's, `smallVolcanoes`, lattices each place by hash, as many a km² all over: its arcs' strato-volcanoes a band along them, its rifts', seamounts, Venus's small shields; each shaped by its kind, `riseOf`, its volume kept on any level, and standing over its worn, carved land: added after its glaciers and its valleys); its marks of deep time, phase 8: marks.ts, TERRAIN_RULES 3.9, each where its conditions meet: terraces, raised beaches, old shorelines, loess (in its first level's heights too, its ground pale: the water's salt under 0), inselbergs, canyons (only where their river's fall cuts deep: valleys.ts `canyon`), a dried sea's gorges, megafloods; kept in the plan (`MapPlan.marks`, `benches`, `mantle`), drawn by its finer levels on the processor and the card alike, the viewer's "Its deep time", and its finer levels round where one is (2026-12-09, the owner's request: lod.ts, four more, each cell a quarter of the last's, down to some 0.5 km, tile by tile, the same land with finer noise: `tileOf`, every tile that reaches into its reach (`wanted`), read seamlessly across the cube's faces as the graphics card reads its cube map (`cellAround`, a tile's border cells the next face's), its heights to a tenth of a metre, its low coasts rising and falling a metre or two (`LOW_COAST`), each finer size of its noise turned its own way (`turned`), a river mouth's edges never sharper than the cells reading them (shapes.ts `soft`); made with its first level in a worker, mapWorker.ts and mapClient.ts, the trial waiting for it; its tiles made on the graphics card where it can (the owner's request, 2026-12-09; docs/GPU_TERRAIN_PLAN.md: tileSetup the short lists the processor makes once a tile, tileLists.ts those packed, tileGlsl.ts tileOf's loop as a shader, rule for rule: A CHANGE TO ONE IS A CHANGE TO THE OTHER, glTiles.ts `TileMaker` its maker, the same arrays read back; tileCompare.ts `compareTiles`, from the console, how far apart the two are: after any change to a per-cell rule), the processor's where it cannot and while its program compiles; for Firefox, which compiles on the thread that draws its canvases and keeps nothing between loads (the owner's Floorp, 2026-12-09): one canvas and one program a worker for every planet (glTiles.ts `Card`), the map's worker kept from one world to the next (mapClient.ts `spare`), its program never waited for and asked for as the page opens (`prepareMap`, `prepareCard`), and its shader kept cheap to compile (each big routine called from one place, loops to `+ u_zero`, one picture a draw, its land then its water, `u_pass`: two at once were compiled again at the first draw; test/tileLists.test.ts counts them); there the map's worker's card is the page's only one (measured in Floorp itself, 2026-12-09, the bench scripts' way: six more programs held a world 15 s): the baked ground asks it for its tiles (mapClient.ts `bake`), its own workers making theirs on the processor meanwhile, the first to come kept, and never asking for a canvas (`cardsAside`); where the browser compiles aside they have a card each; the land made piece by piece only once its levels are there, `landReady`; read by the same rule in the shaders, globeGlsl.ts mapAt, from glSky360.ts's tiles; ?levels=0 the first level alone, to compare); air.ts its air from the 2D sky's optics; globeGlsl.ts the same land and air in the shaders, the far land's and the sky's), glsl.ts what its shaders share, forest.ts its forest (the trees of src/tuner/trees/), gateWorld.ts its gate, DHD, event horizon and kawoosh (the game's own programs seen from anywhere:
                      a change to glGate3d.ts's, glDhd.ts's or glVortex.ts's sources shows there too), Kawoosh.tsx the same in the event horizon's tool ("In 3D", ?3d; "Spikes side by side", ?spikes: five in step, the least spiky to the most), stands.ts what its gate may stand on there
                      src/tuner/system/ (the star system viewer, web/system.html, /tools/system on the hub, the owner's requests, 2026-12-09; docs/PLANET_VIEWER_PLAN.md):
                      a seed's star system alone, the game's StarMap filling the page, the gate's world's card opening it in the 3D planet viewer (StarMap `onCard`);
                      Back.tsx the way back (one menu up, then the hub), both tools'; and what the 3D planet viewer shows of a world: made.ts its steps (what each does in
                      words, the numbers behind it, its map's colours, what is under the pointer; the quick biomes named by globeGlsl.ts groundAt's thresholds, `biomeAt`: a
                      change to one is a change to the other), draw.ts (flat, or a globe turned and zoomed; `Painter`: a few rows a beat, so the page never waits), surface.ts (its last step, From space: its ground's own colours as the 3D world paints them from space, globeGlsl.ts globeOver's, highAt's, midAt's and groundAt's rules, no light, no air, no clouds: a change to one is a change to the other; `fieldsAt` what it is, `paint` its colour, `RELIEF`), surfaceTexture.ts (its ground baked once a world: 1,024 texels a face from level 1 everywhere, its edges a texel wide, its smaller copies; `Baked` read between them), surfaceWorker.ts + surfaceBake.ts (baked in up to six workers, on loading a world and on Apply, the tiles along each face's edges sent on to the next faces' workers; its tiles the map's worker's graphics card's where they come first, the viewer saying how many), Body.tsx (a cut through the planet), planetDetails.ts for its
                      facts; camera/globeMap.ts `globeSteps` (what the map was made of) and camera/place.ts `placeGate` (where the gate stands, the free camera's too;
                      biomes.ts the quick biomes)
                      src/tuner/planet3d/ (the 3D planet viewer, web/planet3d.html, /tools/planet3d on the hub): a world's 3D map step by step as it is made,
                      ?seed=&step=&view=globe and what is set by hand; Tuning.tsx its panel in the 2D viewer's look (features/world/controls.tsx), each number the map is
                      made from its seed's until set (camera/tuning.ts `Tuning`, `tunedWorld`: its body, spin and orbit, warmth and air, water and age; the shared
                      sea share and history take theirs: geology.ts `seaShare` `water`, history.ts `HistoryFacts`), made in the worker the same
                      (camera/worldMap.ts, MapClient's `tuning`); the game and Play in 3D never set any, made into the planet only on Apply (`changesOf`); its globe square, the wheel towards the pointer, a double click to centre, its scale, small from its first level while turned (docs/PLANET_VIEWER_PLAN.md phase 3)
                      src/tuner/models/ (the 3D model viewer, web/models.html, /tools/models on the hub, the owner's request, 2026-12-07): our gate all round, the DHD, the
                      keyboard, the characters, each by its own renderer; orbit.ts (the eye going round a model; ?eye= a view of one's own), gateBack.ts + backCarving.ts (the gate's
                      edge and back, which only it shows: two chevrons one behind the other, the back one dark, pairs of shoulder blocks, a collar of plates between, as wide as between their rails; a slanted panel of bars for the symbols; of the front's stone),
                      the forest's trees (src/tuner/trees/, the owner's request, 2026-12-10: the spruce, oak, beech and birch they chose, in the Witness's
                      painterly way, each in three shapes (the one chosen and two variants, make.ts `VARIANTS`, the owner's request, 2026-12-10): make.ts each from its seed, its wood one smooth surface simplified, its crown clumps of leaf cards; grown in treeWorker.ts;
                      glTrees.ts its shaders, the bark painted in 3D along the wood; each tree at three levels: in full, its middle level (coarser wood,
                      every limb holding leaves kept, three leaf cards in seven, bigger), and an octahedral impostor baked on the graphics card from the full tree (docs/RENDER_TRICKS.md
                      section 9), lit live, the levels fading into each other by a dither (`levelsAt`); the viewer's "Drawn" shows each, the three side by
                      side, or by distance; Play in 3D's forest, camera/forest.ts: they stand for its firs and leafy trees, thinned for their broad crowns
                      (`plantedOf`, no crown over the gate or in front of it: land.ts `inKawoosh`, the kawoosh's room and 2 m more, `KAWOOSH_MARGIN`), in its light and shadow maps, the far woods' trees impostors too),
                      Textures.tsx (the texture tool, /tools/textures, its changes kept in the browser; "Copy changes" pasted by the owner become texture.ts's), WorldLight.tsx (a real world's light on the gate)
                      lib/keyboard/ + features/KeyboardFace.tsx (the SGC's keyboard, the owner's request, 2026-12-07; docs/DHD_PLAN.md): layout.ts
                      (`boardOf`: the symbols from Q in the ring's order, as on the owner's; Enter is the red button, the last
                      row's last key the iris's; whole, its main block, or `pad`: rows of eight on a phone), mesh.ts, prints.ts (what is printed
                      on the keys), view.ts (`boardPanel`: which one a window has, the address book, how big the SGC's display is over it),
                      glKeyboard.ts (its desk, its light, what lights: a key's edge and symbol, the lamps), clicks.ts (its keys heard, down and up, made by
                      code; audio.ts `keyStroke`: with the gate's own sounds, through the place); test/keyboard.test.ts
                      app.css: the live SCSS flattened (same class names and values, original radii); the game's one look
                      for sliders (`.ui-range` and the editor's `.vw-slider`: grey track filled orange to the thumb,
                      features/rangeFill.ts) and for every checkbox (grey box, orange with a white check), the owner's
                      request, 2026-12-05
mobile/               the Android app: a Trusted Web Activity (androidbrowserhelper 2.8.0, Gradle 9.8.2, AGP 9.4.1, SDK 37,
                      min Android 8): the launcher opens the site (site.json, or -PstargateUrl=...) in Chrome, full screen
                      once the site's /.well-known/assetlinks.json (server: ANDROID_PACKAGE, ANDROID_CERT_SHA256) lists the
                      signing key. Not a workspace, not in CI or Docker. Build: mobile\gradlew.bat assembleDebug
Dockerfile            node:22 multi-stage, non-root via docker-entrypoint.sh, DATA_DIR=/app/data volume, port 8000; the server's packages a layer of their own
.github/workflows/ci.yml  npm ci, check, build, plus docker build + health check; on `rebuild`, the image published and the test site told to download it
```

# Legacy app (`legacy/`)

Everything below describes the old app. Its paths are relative to `legacy/` (for example `backend/` is `legacy/backend/`).
Originally started from the Wild Code School "template-fullstack" (React/Vite + Express/MySQL); template leftovers are
still around (see "Dead / leftover").

## Layout

```
/                 root package.json: concurrently runs front+back (`npm run dev`), husky (pre-commit lint disabled)
Dockerfile        node:16, pnpm; builds frontend, copies frontend/src/assets -> frontend/dist/src/assets, runs backend/index.js
captain-definition  CapRover -> Dockerfile
backend/          Express + socket.io + mysql2 (CommonJS)
frontend/         React 18 + Vite 2 + SCSS + socket.io-client + axios (ESM, aliases @assets @components @pages @services @styles @contexts)
```

Single process in prod: Express serves `frontend/dist` statically, `/api/*` REST, `/public`, SPA fallback `*`,
and socket.io on the same HTTP server (`backend/index.js`).

## Backend

- `src/app.js` cors (FRONTEND_URL comma list, credentials) + cookie-parser + json + static + `/api` router.
- MVC: `routes/` -> `controllers/` (static class methods) -> `models/` (`*Manager extends AbstractManager`,
  auto-loaded by `models/index.js` into a Proxy keyed by `Manager.table`; same auto-load for controllers).
- REST (`/api`):
  - `POST /users` register (only creates the user row), `POST /users/login`, `GET /users/logout`,
    `GET /users/refreshToken` (re-signs JWT from cookie, returns user incl. `planetId`, `current_location_id`),
    `GET /users` + `GET/DELETE /users/:id` (admin), `PUT /users/:id` (logged in; only updates `current_location_id`),
    `GET /users/userNumber`.
  - `GET /planets`, `GET /planets/:id`, `POST /planets` (no auth).
  - `GET /glyphs`, `GET /glyphs/:id` (frontend doesn't use these; it has its own `services/gateSymbols.js`).
- Auth: JWT in httpOnly cookie `accessToken` (argon2 passwords). Role enum in DB is `"Admin" | "User"`.
- DB schema: `database.sql` (user, glyph, planet), seeds `planets.sql`, `glyphs.sql`.
  `planet`: seed, frontColor/midColor/skyColor (CSS gradients), planetName, gateAddress (6 letters), poo (FK glyph.id),
  dialMode `EARTH|DHD`, userId. API returns `pooLetter` (join on glyph).
  `migrate.js` actually loads `serverdb.sql` (gitignored), not the three files.
- `src/networking/` — all real-time state is **in memory** (lost on restart, single instance only):
  - `main.js` wires every socket event.
  - `userHandler.js` `users[]` = `{ id: socket.id, username, currentPlanet, hosting? }`; join/leave planet, disconnect, host handover.
  - `hostingHandler.js` "host" model: first client on a planet is its host; a later client joining with
    `initial=true` triggers `getGateState` to the host, host replies `sendGateStatus` -> server relays `newGateState`
    (the host's whole reducer state) to the newcomer.
  - `gateSync.js` `busyGates[] = { outbound, inbound, chevLocked, state: dialing|locked|open }`, `blockedGates[]`
    (planet names with iris closed). Relays dialing events between the two planet rooms.
  - `chat.js` `messages[]` (max 1500), every new message re-broadcasts the **whole array** (`updateChat`).
- Socket rooms are keyed by **planetName** (not id).

## Frontend

- `App.jsx`: fetches `/planets` (addressList), `refreshToken`, opens the socket; `UserContext` =
  { audioVolume, notifAudio, guestName, userData, socket, windowWidth, ... }. Routes: `/` & `*` -> StargatePage, `/login`, `/logout`, `/signup`.
- `pages/StargatePage.jsx`: current planet state (`PlanetContext` = { currentPlanet, setCurrentPlanet, hosting }),
  joinServer/join planet, user list, panel open states, volume slider; renders PlanetBackground, Stargate, Menu.
- `components/stargate/Stargate.jsx` (~940 lines) — **the dial state machine**: `useReducer` with ~25 flags
  (inputAddress, chevrons[8], rollData, ringPosition, isRolling, locking, lockChev, destLock, ready, opening, isOpen,
  closing, offworld, offworldIncoming, destinationInfo, irisOpen, ...), async sequences built from `await timeout(ms)`.
  - Input flow: DHD click -> `inputAddress` -> effect -> `handleInput` (EARTH: ring roll + chevron lock anim; DHD: instant)
    -> `handleDestOffworld` (substring-matches typed letters against other planets' `gateAddress`, emits `offworldChev`)
    -> 7th symbol sets `pooActive` -> `checkMatching` (poo must equal current planet's poo, dest must not be busy)
    -> `lockDest` -> red button `openSequence` -> wormhole click `checkGateBlocked` -> `travelGate`
    (PUT user location if logged in, `leave planet`, `setCurrentPlanet(destination)`).
  - Timers: 15 s locked-but-not-opened auto reset, 15.8 s offworld timeout, 30 s idle-input timeout, 38 min wormhole auto-close.
- `components/stargate/Dhd.jsx`: DHD buttons (glyph letters rendered with the `sg1Glyph` font), red button submit logic,
  iris button (Earth only, logged-in only), highlights next symbol of `selectedAddress` from the address book.
- `components/graphics/Stargate/`: `SG1Render.jsx` composes one 800×800 SVG: `SvgDef` (125 gradient defs, 1.3k lines),
  `GateBg`, `Ring` (rotating symbol ring, 1.8k lines, CSS transition duration = roll timing), `GateFrame`
  (**13.7k lines / 2.3k paths** Inkscape export, includes `LockChev`), `Chevrons.jsx` (ChevOne..ChevEight are the
  same shape copy-pasted with different rotate()/gradient ids; ChevNine = top lock chevron), `Wormhole`, `Iris`.
- `services/`: `dial.js` (`rollCalc`: timing = VITE_GATE_ROLL_SPEED × symbols travelled, 360/39 ≈ 9.23° per symbol;
  `handleChev` sets chevrons array + sound), `audio.js` (big switch type -> `new Audio(url).play()`), `gateSymbols.js`
  (40 symbols: id, letter, label, ring position; id 1 "A" = Earth poo, id 40 "n" = Abydos poo, both share position 0).
- `components/graphics/planets/PlanetBackground.jsx`: seeded LCG -> clip-path polygons for 3 gradient layers (not on Earth).
- `Menu.jsx` (nav + panels), `AddressBook.jsx` (filters one-way / unreachable), `Chat.jsx` (Global + per-planet channel), `UserList.jsx`.
- Pages `Login`, `Logout` (both recreate the socket), `Signup` (register user, then `POST /planets`, emit `newPlanetRegistered`, login).
- Asset URLs are built as `${VITE_FRONTEND_SRC_URL}/assets/...` (and a few `./src/assets/...`), which is why the
  Dockerfile copies `src/assets` into `dist/src`. Assets ≈ 25 MB (mostly .wav).

## Env

- backend `.env`: APP_PORT, FRONTEND_URL, DB_HOST/USER/PASSWORD/NAME, ACCESS_JWT_SECRET/EXPIRESIN/SECURE/COOKIE_MAXAGE/SAMESITE (SAMESITE unused).
- frontend `.env`: VITE_BACKEND_URL (`.../api`), VITE_BACKEND (socket), VITE_FRONTEND_SRC_URL, VITE_GATE_ROLL_SPEED.
- Dockerfile passes all of them as build ARGs (secrets baked into image layers).

## Known bugs / smells (refactor candidates)

Backend
- `busyGates.splice(findIndex(...), 1)` everywhere without checking `-1` -> removes the last link (closeGate, offworldFail, disconnect).
- `gateAutoReset`: `if (!gates)` tests the index (0 is falsy, -1 truthy) — inverted logic.
- `handleIrisState`: `blockedGates.pop(planetName)` pops the last entry, not that planet.
- `joinServer`: `users.splice(indexOfUser)` with no count deletes every following user.
- `UserController.read` sends 404 without `return` (double send); `delete` has `.sned` typo.
- Socket events trust the client completely (any client can open/close/iris any planet, chat username is client-provided;
  admin colour is decided by username === "Tibuntu" on the client).
- `POST /planets` unauthenticated and inserts `req.body` with `SET ?` (any column). Registration is 2 non-transactional requests.
- `PUT /users/:id` has no "is it me" check. Login leaks email existence (404 vs 403). Errors return raw `err`.
- Role checks mix `"Admin"` (DB) with template's `"ADMIN"/"SUPER_ADMIN"` (dead `isUserAllowedTo*`).
- `FRONTEND_URL.split(",") ?? default` crashes if unset (`??` never applies).
- `database.sql` (public repo) contains the owner's real email + argon2 hash.

Frontend
- `App.jsx` imports `"socket.io-client  "` (trailing spaces). Resize listeners removed with a new arrow fn (never removed) — also duplicated in Signup.
- Socket listeners registered in effects with `[]` deps -> stale closures (audioVolume, state); others re-register on every
  `gateState` / `chevrons` change. `Chat.jsx` adds `updateChat` listeners without `off` (leak, duplicate notifications).
- Client emits `getGateState` to server (no server handler); listens for `offworldLock` / `offworldClose` (server never emits).
- `StargatePage.leavePlanet` emits `"leave planet", userRoom, callback` but server expects `(planetName, destinationName)`.
- Reducer is 25 copy-paste setter cases; `handleChev` is an 8-case switch; `audio.js` repeats the same block per sound and
  creates a new `Audio` each play (no preload/cache).
- Earth fallback planet object duplicated; Earth/Abydos special-cased by id 1/2 and symbol id 1/40 across files.
- AddressBook: filter logic duplicated for count vs list, 3 near-identical `<li>` blocks, `.sort()` mutates the prop.
- Chat `<li>` without keys; UserList keyed by username.
- Huge inline SVG JSX (GateFrame/Ring/SvgDef/Chevrons ≈ 17.7k lines) — static parts could be a single optimised .svg,
  chevrons one component mapped over 8 angles.

Dead / leftover
- `contexts/GateContext.jsx`, `services/addressList.js`, `services/GenerateBackground.jsx` (empty), `src/synthese.txt`,
  `backend/users.json`, `backend/.pnpm-debug.log`, `backend/public/index.html` ("Hello Wilder"), `backend/README.md`,
  `LISEZ-MOI.md`, `.tours/`, commented-out code in UserController/migrate.
- Tooling: Node 16 (Docker + CI), Vite 2, plugin-react 1, axios 0.27, jsonwebtoken 8; CI uses npm, Docker uses pnpm.

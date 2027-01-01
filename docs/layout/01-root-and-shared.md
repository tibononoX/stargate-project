# The rebuild's layout: The root and packages/shared

A part of [LAYOUT.md](../LAYOUT.md), its index. Moved out of CLAUDE.md (the owner's request, 2026-12-10).

```
package.json          workspaces; dev (scripts/dev.mjs: server + Vite), build, check (shared built, each workspace's `typecheck`, then
                      one vitest run), test
vitest.config.ts      the three workspaces' tests side by side in one run (`projects`), each file still in its own process
                      (`isolate`); `npm run check -w <workspace>` runs one alone. Tests stay fast: a loop of thousands of steps
                      checks each with plain code and expects the worst (an expect a step was most of some tests' time); an
                      expensive fixture (a planet's map, a rendered sound) is made once a file
tsconfig.base.json    strict, noUncheckedIndexedAccess
scripts/made/         the made sounds' fitter (lib/ambience/madeSound.ts): fit.mts fits one to a recording kept outside the
                      repository, cell by cell; check.mts how far and its floor; loop.mjs, stretch.mjs, cut.mjs shape it; write.mjs
                      writes web/src/lib/ambience/craftMade.ts; model.mjs, fft.mjs measure.
scripts/earth/        the real Earth and Mars for the climate map's check (docs/terrain/4.10): fetch.mjs brings their files into a folder outside
                      the repository, each checked by its SHA-256; coarse.mjs makes from them rust/world/tests/given/earth and given/mars;
                      read.mjs reads netCDF, GeoTIFF and netCDF-4 with Node alone.
scripts/mountains/    where the worlds' mountains stand, measured beside the Earth's (docs/terrain/2.15, 2.16): measure.mjs, the one command, prints the tables and
                      draws each planet lit; measures.mjs the measures; ranges.mjs six real ranges beside six of ours, on one grid; near.mjs eight beside eight up close, at 200 m a point; grids.mjs reads what
                      rust/world/examples/heights/main.rs wrote; steep.mjs how much of a window is steep; foot.mjs how high the plains stand by how
                      far off their mountains are (rust-plan/25, ER2); its test beside it
scripts/turn.mjs      turns at the computer for the sessions at work, two heavy jobs at once, a third with room, a timing alone, and their notes (docs/WORKFLOW.md); its test beside it
scripts/issue.mjs     the owner's tickets, for the sessions: lists, opens, answers, gives to review and closes them, with pictures, videos and logs; its test beside it
scripts/tell.mjs      tells the owner's overview (rust/overview) what it can read nowhere: a question, a thing to try, a figure, a notice to act on soon; its test beside it
scripts/turnLoad.mjs  what each turn took of the computer, written with it once it ends; whether one more has room, and the three modes' figures; tested in turn.test.mjs
scripts/turnCheck.mjs whether a job's Rust code compiles, looked at while it waits in line; what does not is told at once (docs/workflow/1); turnCheck.test.mjs
scripts/turnList.mjs a driven copy's list of orders read before its job waits; one not understood, or whose pictures do not say what they must show, is told at once (docs/workflow/1, 18); turnList.test.mjs
scripts/turnReady.mjs whether a job is ready, looked at before it takes its place: its files, its build folder, a build that would fail unseen (docs/workflow/18); turnReady.test.mjs
scripts/job.mjs       a job described in a few lines: makes its script and its list of orders, and asks for the turn (docs/workflow/18); job.test.mjs
scripts/turnCut.mjs   the places in line kept through a power cut, given back to the jobs asked for again (docs/workflow/1); turnCut.test.mjs
scripts/turnRenew.mjs a turn that waits goes on by the turns' own scripts as they change, in the place it has in line; turnRenew.test.mjs
scripts/planTurn.mjs  waits, in the background, until the Claude plan has room for a session told to wait, and wakes it by ending (docs/workflow/9); planTurn.test.mjs
scripts/turnSteps.mjs the steps a turn's scripts are to go through, and those it went through (seen by turnCap.ps1), for the bars of the owner's overview; turnSteps.test.mjs
scripts/turnPictures.mjs  the pictures handed over with a finished piece, copied beside the turns for the overview's page Game (docs/workflow/3); turnPictures.test.mjs
scripts/progress.mjs  what came into the game sent to the friends' page, its pictures as small WebP files (docs/FRIENDS_PAGE.md); progress.test.mjs, the site's tests too
scripts/release.mjs   the 3D game's releases: built from one commit, opened, signed, sent to the site; back to the one before (docs/RELEASES.md)
scripts/players.mjs   the players' runs, brought from the site into stargate-build/release/players/ (docs/rust-plan/17-in-the-browser/07-players-runs.md)
scripts/version.mjs   the game's versions, worked out from git's tags: what is live, the number that comes, what a build of ours is called; version.test.mjs
releases.pub          the public half of the key they are signed with, for the site and the launcher
progress/page/        what the browser gets of the friends' page, /progress on the site (server/src/friends.ts; docs/FRIENDS_PAGE.md)
download/page/        what the browser gets of the game's download page and its privacy page, /galaxy (server/src/download.ts)
lore/game.js          the same lore written as the game's own file, docs/lore/in-the-game.json: written by scripts/loreInGame.mjs, held to the docs by its test (rust/docs/systems/the-encyclopedia.md)
lore/page/            what the browser gets of the lore's page, /lore: our encyclopedia, its words read from docs/lore/ (server/src/lore.ts): page.js (the door, the
                      lists, the search, an entry), times.js (the timeline, drawn), ties.js (what an entry is tied to, where it is told), net.js (the net map), lay.js (where
                      each stands on it),
                      tied.js (who is tied to whom, for the page and the game), icons.js (the drawings), make.js (links, the card a link shows), gate.svg (our gate, by its own measures, as docs/ui-style/terminal.html)
scripts/turnTimed.mjs an ordinary turn that asks for frame figures is not run: they come from a timing alone (docs/workflow/1); turnTimed.test.mjs
scripts/turnClear.mjs a build's own old scraps, cleared as its turn starts (docs/workflow/1); turnClear.test.mjs
scripts/turnSweep.mjs what fills the disks, cleared by itself once an hour as a job starts: the graphics driver's cache, builds unused for days, the checkouts' too, what tests left (docs/workflow/4); `--list` tells and deletes nothing; turnSweep.test.mjs
scripts/turnTold.mjs  what a session is told of the times it tells: by how much its last turns were off as it asks for one, how long it took as it ends; tested in turnTold.test.mjs
scripts/turnTests.mjs how long a turn that runs the Rust game's tests should take, by those very tests' last times, told anew as each ends (docs/workflow/1); turnTests.test.mjs
scripts/turnCap.ps1   holds all that a turn runs to the mode's share of the processor's threads; one beside each turn, started by turn.mjs
scripts/turnBoard.mjs stopped since 2026-12-23, the owner's overview has taken its place: a page that showed them live (turnBoard.html); its test beside it
scripts/mergeDocs.mjs a finished piece that is docs alone, merged into rust-conversion by its own session (docs/WORKFLOW.md, 3), the game's copy of the lore made again where the lore changed; its test beside it
scripts/rustTests.mjs the Rust game's tests, but the programs nothing has changed for since they passed, in any session (docs/workflow/15-tests-not-run-twice.md); its test beside it
scripts/laptop.mjs   the owner's laptop, a fourth place for the jobs that only run the Rust game's tests, or search with no window (docs/workflow/16-the-laptop.md); laptop.test.mjs
scripts/laptopCard.mjs what each test program takes of the laptop's graphics card, measured there, and whether two go together
scripts/laptopAdvice.mjs what a job is told as it is asked for, when the laptop could do it or its tests, asked for another way
scripts/laptopDrive.mjs the game built on the laptop, opened there with no screen and driven by a list of orders, in the place of here (`drive.mjs --build --do=`): its pictures and its words come back
scripts/laptopCargo.mjs what a session's script finds in the place of cargo while its turn is on the laptop: the run is done there, and what it wrote comes back
scripts/laptopThere.mjs its other side, sent there with each job: takes what changed of a checkout, builds and tests it, keeps what it does for the laptop's own overview
scripts/turnShare.mjs the threads a turn may take, as the others come and go, handed out by turnCap.ps1; turnShare.test.mjs
scripts/turnHeld.mjs what a turn runs, held to its share of the processor and stopped where it hangs (starts turnCap.ps1)
scripts/showRef.mjs   references (what the owner sends, pictures and clips of the show) kept in their folder, tagged, found again (docs/WORKFLOW.md, 10); its test beside it
scripts/showSubs.mjs  the show's English subtitles: every episode's lines searched, each with its moment (docs/SHOW_LOOKUP.md); taken out of the owner's videos, each read once, in a second, then kept; its test beside it
scripts/workflowHook.mjs run by Claude Code itself in every session here: the rules given at its start, heavy work outside a turn refused, untold commits told, a feature list too long told, what was in hand given back after a summing up (docs/WORKFLOW.md, 7); its test beside it
scripts/piece.mjs     a file of code or a page in short (its pieces, each with its line), or one piece whole and where it is used (docs/workflow/12-reading-less.md); its test beside it
scripts/docsCheck.mjs what is wrong in the docs: links that lead nowhere, pages no link leads to or too long to be read, days with no journal, a feature list too long; before a commit by hand,
                      at each merge by workflowHook.mjs; its test beside it
scripts/bench/        the benches and shots run in a browser of their own; browser.mjs starts every such browser (`launchBrowser`, or
                      `throwawayProfile` alone), the repo's scripts and one-off ones alike: a throwaway profile in the temp folder, taken
                      away with the browser however the script ends; first it sweeps the `stargate-*` and `gateshot-*` profiles (and any `name-XXXXXX` holding a
                      browser's profile, older scripts' `dhdshot-`...) left over two days ago and open in no running browser (`sweepProfiles`; `node scripts/bench/browser.mjs sweep [--dry]`; the owner's
                      request, 2026-12-11: they filled the C drive, half a GB each). sound.mjs uses it, daynight.ps1 sweeps
                      frameProfile.mjs: where a frame of Play in 3D goes on the graphics card, program by program (a script laid into
                      the page times each span between two useProgram with the card's timer; Graphics as they are, or a list of settings,
                      each in turn at the same view; docs/FRAME_RATE_PLAN.md phase 0)
rust/                 Play in 3D in Rust (docs/RUST_PLAN.md; a Cargo workspace; phase 1, its ground floor, done): its own docs say which file does what, docs/MAP.md
                      first. base/ positions, streams, sums, jobs, caches; tailor/ what makes the person's clothes, run by hand; make/ what runs as the others are built; world/ the rules of land; packet/; draw/ the
                      renderer and its shaders; desk/ the program; tools/ the docs' check (`cargo run -p tools -- docs --check`) and, in today/, the scripts that
                      read today's game. target/, worlds/, out/, answers/ and cache/ are git-ignored.
.github/workflows/    ci.yml the site's checks and its image; rust.yml rust/ alone, when it changes
logs/play3d/          Play in 3D's logs, a file a page opened with its debug panel on, written by the dev server (web/playLog.ts): its
                      errors and its flight each second; kept a week, out of the repository (.gitignore).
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
                      address.ts seededAddress: a planet's gate address from its seed; origin.ts a gate's own point of origin,
                      drawn from its address (docs/GATE_PLAN.md), originGlyphs.ts the 40 glyphs' pictures it must not be
                      like; ring.ts where each symbol is on a gate's ring and its own on the DHD, for the dialling too;
                      sky.ts neighbourLook: a neighbour planet's air and colour; stars.ts holeViewOf: a black hole's
                      disc seen edge or face on;
                      tests in test/ (fake clock: Sim in test/fixtures.ts)
                      tsconfig.json = typecheck src + test, tsconfig.build.json = emit src to dist
```

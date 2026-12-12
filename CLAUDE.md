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
In 3D the sky is real (the owner's request, 2026-12-10; docs/REAL_SKY_PLAN.md): the planet turns on its axis as it goes round its sun, its moons go round it on their own orbits, all at their real sizes; its sky from the ground is its own air, the same as from space; nothing is set in the sky by hand. The 2D game keeps its own sky.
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
In 3D the event horizon is a little see-through from behind once calm, never while it is deep water (`seeThrough`, `clearAt`), its back deadly as in the 2D game; it is a real sheet held by the ring (gateWorld.ts `SHEET`, vortex.ts `bendAt`): drawn out to the kawoosh, then, as in the movie, sucked out through the back of the gate in a twisted funnel (`whirlAt`; `spiralWater`: the movie's flecks, or the black hole episode's smooth cone and misty tail; off since the owner's numbers of 2026-12-09, `spiral` 0, kept for later), swinging back, its ripples and its wave standing on it, and its calm water's waves, the very ones its picture draws (eventHorizon.ts `CALM_WATER`, `TOUCHED`: one function for both; as high as the editor's "Waves in 3D", `relief`; its depth drawn first, then its colour where it is nearest: one layer of it at each pixel where its waves fold over; the owner's requests, 2026-12-10); the deep water's moments are offsets from the opening's (`DEEP`), on the timeline too.
Spikes (2026-12-09): crests of foam on its sides (`crests`), a torn front (`spiky`); the owner's saved numbers are the most, each kawoosh anywhere from none to that (`spikyVaries`). It is drawn in two passes (`u_pass`: which of its hundreds of layers shows, then the colours of that one alone): keep it so, the owner's graphics card froze.
Behind it the disc is never still: its flakes churn, its fabric trembles, and the flecks it began with are back, dense, denser at the ring, the tops of the surface's own waves (`stirAt`), from the moment the disc is all white.
Closing, as in the owner's clip of the show (`whitenAt`): its glints gather, in arcs round the middle, the light there overexposes, and its white runs out to the ring, its edge uneven, its light spilling over a paling, crinkling blue; all white, then it tears. No flecks, no turbulence before the white (tried, refused).
The gate lights what is round it (the owner's request, 2026-12-08, with a clip and pictures of the show; lib/gateSpill.ts): the event horizon both ways, throwing its own waves out of focus, soft drifting patches, the whole evenly lit;
the kawoosh floods the place blue, once up and once down; the chevrons warm what is by them; violet-blue, strong at night, faint by day. Never a flicker of the whole view (photosensitive players).
In 3D one travels to the world dialled through the wormhole (the owner's request, 2026-12-12, after a clip of "The Ark of Truth"; docs/WORMHOLE_PLAN.md): its bends are the
address's own way through the galaxy, as the galaxy explorer draws it (`wormholeWay`); it begins the very moment one touches the surface, and nothing of it ever stands still (no frozen last view); it hides that world's loading: its end never comes before that world is there, and nothing holds its drawing up (a thread of its own,
lib/wormhole/). Never a world's own number in a shader's text (tuner/camera/worldGlsl.ts), or each world is compiled anew, 25 s in place of 5.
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
- **Long docs are an index and parts** (the owner's rule, 2026-12-10, to spare context): a doc over some 200 lines is a short index,
  `docs/NAME.md` (its title, a short opening, a table of its parts: what each holds and its length), its text in markdown parts,
  `docs/name/NN-part.md`, some 100 to 200 lines each, so a session reads the index and then only the part it needs. A shorter doc stays one
  file. Change a part in place, and its row if what it holds changed; a new section or new research is a new part and a new row; a doc that
  outgrows 200 lines is cut so. Section numbers are kept when a doc is cut (code cites them). CLAUDE.md keeps only the owner's rules and a short
  map: the layout file by file is docs/LAYOUT.md's parts.
- **The journal** (the owner's request, 2026-12-08): at the end of each day, its highlights go in plain words in a part of their own,
  `docs/journal/YYYY-MM-DD.md`, and a row at the bottom of `docs/JOURNAL.md`; a day left out is
  written first thing the next one, from the git history of every branch.
- Ask before adding any dependency outside the plan's stack (TypeScript, Express 5, zod, helmet, express-rate-limit, argon2,
  better-sqlite3, socket.io, React 19, Vite 8, zustand, Vitest, supertest, tsx).
- `npm run check` (the full check) runs only when about to push to GitHub, and must pass then (the owner's rule, 2026-12-11; before, at
  each commit): a commit needs none. While working, only the tests the current task needs, when needed. Every rule and route comes with tests.
- Report honestly what was verified and what wasn't. Commands for the owner are PowerShell (`npm.cmd`).
- The SQLite file is the only copy of the data: migrations are append-only, queries use `?` parameters.
- **The worlds' land may change** (the owner's rule, 2026-12-12: "Change every world land IS NOT AN ISSUE for NOW"): a change that moves every world's land (its heights, its
  rivers, where its gates stand) is free while the game is in development, until the owner says otherwise. Never hold one back, ask about it or count it as a
  drawback; only make the stored copies again (`web/test/terrainStored.test.ts`) and say in the commit what moved.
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
- **A session's own Dev app copy carries its name** (the owner's rule, 2026-12-11): a session that opens Stargate 3D Dev to try things in
  (desktop/: `npm run drive -- --who="<its session's title>"`, add `--vulkan` for Vulkan) names itself, so the owner sees whose window is whose:
  its title starts with that name, and dev.js refuses a driven copy without one. Close it (your own process only) when done.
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

In short: `packages/shared/` (@stargate/shared: the pure rules, no IO), `server/` (Express 5, socket.io, SQLite), `web/` (React 19 + Vite 8: the
game, its WebGL scene, its sound, the hub's tools), `mobile/` (the Android app), `desktop/` (Play in 3D in Electron windows: the site, or the dev servers), `scripts/`, `docs/` (the plans). **The full layout, file by file,
is docs/LAYOUT.md** (an index; its parts in docs/layout/): read the part you work in, and keep it current in the same change (a new file or
folder gets its line there). The old app's notes (`legacy/`) are docs/LEGACY.md.

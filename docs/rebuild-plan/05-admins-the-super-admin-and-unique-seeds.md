# Stargate rebuild plan: Admins, the super admin and unique seeds (the owner's requests of 2026-12-04)

A part of [REBUILD_PLAN.md](../REBUILD_PLAN.md), its index.

## The wormhole opening and closing (the owner's request of 2026-12-07) (continued)

### Admins, the super admin and unique seeds (the owner's requests of 2026-12-04)

For a friend of the owner's (planet froid-3): a full planet editor, a name that can change, an iris of his own; and
a way for the owner to give the same to others later.
- **Roles** (`server/src/access.ts`). A player edits their planet's look; its world (air, sky, star, day, moons) is
  rolled by the seed. An **admin** (role `admin`) gets, on their own planet: the **full editor**, everything the scene
  viewer sets that is the planet's (sky computed or painted, air presets, pressure, gases, dust, haze, clouds, star,
  light, day length, latitude, moons, the local time now, and the gas giant part by part: model, size and so orbit,
  colour, tilt, storm, rings of a material, width and openness; or none), its **name** (the address stays), and an
  **iris** if they want one, which only they and the super admin work (Earth's stays anyone logged in's). The
  **super admin** (`SUPER_ADMIN`, an account id set in CapRover: the owner's) can do whatever is
  possible: edit every planet in the editor (a planet picker), every iris, and make accounts admins or not in
  Settings > Accounts (usernames, ids and planets; no emails). Set in the server's settings, so nothing done in the
  game takes it away; shown as an admin to the others.
- **The cycles keep running.** The weather, the puddles, snow and floods, the hour and the days are not set by hand:
  they follow the world the admin made, through the shared rules (`climate`, `allowed`: no weather without air, snow
  below freezing, methane rain on cold Titans), so the water stays coherent. The local time only shifts the day's
  offset; a chosen giant keeps its seed's path in the sky (it rises, sets or sways).
- A world set by hand is marked `world: 'chosen'` in the stored environment and kept wherever it is read; a save by
  someone without the full editor keeps it (their biome, bedrock, mount and detail only).
- **Seeds are unique and fixed.** A planet's seed is its own from its creation: signup refuses one another planet
  has, the editor shows it but can't change it; only the super admin moves one, to a free seed. Migration 4 adds a
  unique index; where two planets already shared a seed (2 pairs in production), the newer gets a new one, at import
  too (drawn from its id, the same at every import, reported as `planet_seed_shared_rerolled`).
- Tested: the rules, every route (admins, the super admin, players), the import's re-roll, the migration on a
  database with a shared seed, the iris in realtime (owner, super admin, others; one added or taken away while
  closed), roles shown at once; tried in the browser on a throwaway database (Accounts tab, the planet picker, an
  admin's editor with its giant, name, iris and fixed seed, the DHD's iris on his planet).


### Performance log (the owner's requests of 2026-12-04)

The night slowdown on a friend's planet shows in the owner's everyday browser but in no bench run in a clean profile,
so the game itself records how it runs, for any player who turns it on.
- **Off by default** (Settings > Display, "Record a performance log"). Every second: frames the browser drew and
  their gaps, what each frame cost on the page's thread (a message posted in the frame runs after its style, layout
  and painting), the game clock's beats and work (holding the animations; each beat subscriber by name, such as the
  event horizon), the scene's redraws and the sky's update cost, animations, elements and layers, inputs (counts
  only), the game's state (planet number, hour, sun, weather, gate, panels, connection, logged in and role, sound),
  and the window (size, position, pixel ratio, focus). Changes become events, with stalls (a frame 150 ms late),
  slow inputs, errors and console errors, CPU pressure, battery and network changes, and the player's marks
  ("it's slow now", with a note); snapshots of the scene's layers (size, shapes, filters, blends, masks,
  animations), canvases, the clock and the sound, every minute and at each change. A header: the app's build, the
  browser and its features, the timer's step, the device (cores, memory, network, battery, storage), the screen,
  media preferences, the graphics card (WebGL, whether it runs in hardware, WebGPU), how the page loaded, and what
  else is in the page (browser extensions' scripts, styles and elements; React DevTools).
- **Kept in the browser, the last five sessions** (the owner's rule), each its last two hours (about 6 MB at most),
  written a small piece every 10 s; a session is kept from its first piece, so a page closed sooner takes no place.
  Never sent; each saved as a JSON file or deleted from the settings. /legal's privacy says so.
- **The overlay** (off by default, offered while the log records): the last second's figures and a minute's graph
  in the frame rate counter's corner, instead of the counter. The counter got its own toggle (on by default).
- Tested: the pure parts (rings, a second of frames, changes, the game's state without personal data, the planet's
  moment, the five sessions and two hours kept, pieces put back together, the saved log), the settings; tried in the
  browser on the built site (on/off, readout, overlay over a scene, marks, saving this and a past session, reloads
  keeping the five newest, the counter's toggle).


### What the first logs found (2026-12-04)

The owner's and a friend's session logs and a Floorp profile, on the friend's planet (Mentula volcanica: a 30-minute
day, a ringed giant, ash): the game made 38 to 45 beats a second instead of 60, each frame 8 to 12 ms of the page's
work; Firefox restyled the page some 1,860 times a second and rasterized SVG shapes 3,500 times a second (37 s of
processor time in 50 s). The bench reproduced it once given the live planet (36 to 57 beats, the graphics card at
44 to 73 %, 2 to 3 processor cores) and found, part by part:
- **The frame clock restyled the page once per animation per beat**: it read each animation's state (which makes
  Firefox bring the style up to date) after moving the one before. It now reads them all, then moves them all, and
  asks each one's end only once (frameClock.ts, tested).
- **The turning star field**: Firefox drew the inline SVG's dim stars again at every step of the turn, most of the
  graphics card's load at night (73 % with them, 26 % still). The star field's two layers are now the same SVG drawn
  once as an image (lib/svgImage.ts), turned whole: 25 %.
- The stepped opacity animations (twinkle, lava pulse, water shimmer) are on layers of their own (`will-change`).
- After: 60 beats in every case measured (scene and game page, ash and few clouds, night and day), the graphics card
  at 16 to 27 %, the processor at about 2 cores.
- **Left: the gas giant's masks** (its blurred terminator and the air's veil), redrawn on the processor at every sky
  update: about one core, day and night (106 % without them, 177 % with). Not changed yet.
- **The friend's second log and profile** (after the fixes; a slower 6-core processor): the clock's own work gone
  (0.3 s in 28 s), but each paint of the page about 10 ms (display list and WebRender's), and Firefox paints the
  whole page whenever an animation moved from code changes: the particles at every beat (about 51 paints a second),
  the lava pulses about 10 times a second each. Chrome paints only the layers that changed and moves `will-change`
  layers without painting, which is why none of this shows there.
- **The owner's choice: a setting**, "Let the browser run the animations" (Settings > Display, off by default):
  the game clock then lets go of the CSS animations, which Firefox runs on its compositor without painting the page;
  what moves on the beat keeps the limit. Floorp, Mentula, game page: 2.6 to 0.7 ms of the page's work a frame by
  day, 3.1 to 1.7 at night (the star field still costs some), the graphics card from about 17 to 33 %.
- Not done yet (proposed): the particles drawn on a canvas on the beat (no paint of the page, the limit kept), and
  the gas giant drawn once as an image.


### The land behind the gate, redone (the owner's requests of 2026-12-04)

**Done 2026-12-04** (`npm run check` passes).

"Redo completely the background layers for more realistic, varied results (in line with the current foreground),
while maintaining decent perfs." The owner's choices: everything between the sky and the near ground is redone (the
far features, both old hill layers, the trees and details on them), and **the old seeded hills and their colours
go**: terrain and colours come new from the biome, bedrock, star and climate. The sky, its bodies, the clouds, the
weather and the foreground (the ground the gate stands on, its platform, plants, stones and puddles) stay as they are.
- **Ranges in depth** (`web/src/lib/terrain.ts`, pure, tested): two to four ranges, each at a distance (a few
  hundred metres for the near hills, a few kilometres, tens of kilometres for the far land), its feet hidden by the one
  in front. Skylines from seeded noise, shaped by a landform: alpine peaks, slate crags, sandstone mesas and buttes with
  their beds and talus, granite domes, limestone towers, volcanoes, basalt escarpments, dune seas, rolling hills and
  downs, plateaus, ice caps with rock peaks through them, islands on a beach's sea, a cliffed headland, stone pillars,
  crystal spires, an airless world's craters. Which ones a planet has comes from its biome and bedrock, and
  their size, roughness and number from its seed.
- **Zones by height, from the climate**: a range's height in metres follows from its distance; the snow line and the
  tree line follow from the planet's temperature (6.5 °C a kilometre, warmer summers far from the equator), so a
  temperate world's far peaks are white above the forests, a desert's never, an ice world's everywhere, and none on a
  world with no water in its air. Forests show as a band up the slopes, and on the skyline as crowns (round, pointed,
  or the alien worlds' own) where they are near enough to see.
- **Light**: each range has faces turned left and right (split by spurs from its peaks and gullies from its cols),
  lit by where the sun is (the view faces the equator, so the sun is mostly ahead: slopes facing us get less than flat
  ground, the side towards the sun more); the far ranges veiled by the air by their distance (the old far and hill
  veils at the ends), mist in the valleys on humid worlds, settled snow whitening them.
- **Colours** (`landCover` in `packages/shared/src/palette.ts`): rock weathered from the bedrock, soil or sand,
  grass, forest canopy and snow, each from the biome and the plants under the star; `biomeColors` (the swatches and
  the stored colours) follows. The near ground keeps its colour (the foreground's).
- **The near ground's edge** is a new gentle line, level under the gate; the trees, stones and the rest the biomes
  drew along the old hills now stand on the near ranges, nearer ones bigger.
- **Performance**: still SVG shapes painted from the scene's colour variables (one layer for the far ranges, one for
  the near hills, each only as big as what it holds), so the light changes them without rebuilding anything, and
  nothing in them moves; textures are SVG patterns (a tile drawn once, repeated). Floorp bench (2518×1298, a day in
  30 s, the hardest case: the light changes all the time), old land against new: 57 to 59 fps by day and 60 at night
  either way, the graphics card 8 to 16 % against 10 to 20 %, the slowest frames a little slower (p95 up to 22 ms
  against 15).
- **Variants** (the owner's requests of 2026-12-04, `VARIANTS` in `packages/shared/src/environment.ts`): every biome
  has two looks or more; a planet may choose one in the editor ("Look"), stored as `environment.variant`, and one
  that hasn't gets one by its seed (`variantOf`, the classic look a little more often). Sand sea or canyon country;
  lowland rainforest or cloud forest; grassland or wildflower meadow; glaciers or a frozen sea; tropical shore or
  cliffed coast; ash and cinders or **a lava world** (volcanoes, rivers of lava down every slope and across the
  ground, glowing at night and still bright by day); barren hills or stone pillars; crystal shards or a glass plain;
  cypress swamp or mangroves; maquis or stone pine woods; fungal columns or lichen barrens (no giant mushrooms:
  the owner's rule); fronds or giant fans; lantern marsh or lantern trees.
- **Seasons** (the owner's rule: a biome shown in one season is shown in all of its seasons): forests, the taiga
  and the tundra in spring, summer, autumn and winter (blossom, autumn colours, golden larches, red tundra; winter
  colder by 16 °C, snow lying all season, the snow line down to the valleys); the savanna in its dry and rainy
  seasons. The weather follows the season (`seasonalTemperature`: winter snows where summer rains).
- **New biomes**: heath (moorland, or a blanket bog), salt flat (its crust, or flooded: the sky and the mountains in
  it), geothermal basin (hot springs, or a geyser field), and two alien ones: floater groves (gas bladders hanging
  in thick air, tied to the ground or drifting free, glowing softly at night) and spire reefs (banded towers their
  builders raise, their tips lit at night). Each with its air, star, climate, clouds, colours and plants. They are
  only chosen: planets that never chose a biome keep theirs.
- **Variety within a biome**: each planet's seed adds two kinds of things to its ground from its biome's own (boulders,
  fallen wood, flowers, mushrooms, lilies, reed mace, termite mounds, hoodoos, shards, steam vents, shells, drifts).
- **The volcano**: smoke rising and leaning with the wind, the crater's light glowing in the air and under the
  smoke, its rim lit from inside, lava thrown up, fresh flows glowing down the flanks over old dark ones.
- **Ice** under white and blue-white stars (snow under a red dwarf read as sand: the owner), fewer orange-haze
  Titans, bluer snow, and the sky's light in every range's shade (blue shadows on snow).
- **Nothing built**: no pyramids, terraces or groves in rows; buildings and ruins will be a layer of their own
  (the owner, 2026-12-04: "civilization/ruins", later).
- A dev page to look at it all: `web/land.html` (src/tuner/Land.tsx, not built): every biome on a few seeds or
  every variant, at an hour, with or without the gate, any part of the scene.


### Lava channels and lakes (the owner's request of 2026-12-05)

**Done 2026-12-05** (`npm run check` passes). The lava world's rivers were straight orange bands with a lighter
edge, and stones lay across them; it had no lava lakes. Now (`web/src/lib/lava.ts`):

- **Laid out on the ground in metres, seen from eye height**: channels wind in bends some ten widths long, narrow
  and flatten with distance, and mostly come towards the viewer (beside the gate, away from its middle). The near
  ground under the gate has its own (in the platform's perspective, `mount.ts` VIEW), the ground beyond has its own
  (in the land's: `terrain.ts` horizonOf, LAND_FOCAL).
- **A channel**: dark levees along its banks, their inner walls lit red, the molten surface cooler and darker at its
  edges, its hot core swinging to the outside of each bend (pulsing), plates of crust riding it (Voronoi cells, more
  of them near the banks and downstream).
- **Lakes** (most lava worlds have one or two beyond the gate, about half one beside it): black crust broken into
  plates with glowing seams, a ragged incandescent margin, a dark ledge round them, a fountain or two spattering,
  their light in the air; some feed a channel from their near shore.
- **At night** their light on the ground round them, in faint steps.
- **Nothing stands in the lava**: stones, pebbles, cracks, the boulders beside and behind the gate and the stones
  along a buried ring's crest all keep off it (`onLava`, with the size of what stands there); none of it crosses the
  way from the gate.
- **The hills' lava**: rivers down the slopes wind gently between banks of dark crust, their core bright on the near
  hills, each spreading into a lobe at the foot.
- Other worlds draw exactly as before (checked against the previous commit: all biomes and variants, three seeds,
  both mounts). The graphics card draws the ground's lava as the SVG does (mean difference 1.6 to 2.9 levels out of
  255 on the near ground, day and night). Tests: `web/test/lava.test.ts`.


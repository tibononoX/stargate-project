# Stargate rebuild plan: The land on the graphics card (WebGL2; the owner's requests of 2026-12-04 and 2026-12-05)

A part of [REBUILD_PLAN.md](../REBUILD_PLAN.md), its index.

## The wormhole opening and closing (the owner's request of 2026-12-07) (continued)

### The land on the graphics card (WebGL2; the owner's requests of 2026-12-04 and 2026-12-05)

**On in the game by default** (PlanetScene's `gl` prop: GatePage passes the player's setting, Settings > Display, "Draw
the landscape with the graphics card", on unless turned off; the previews, the sign-up's, the editor's and the
viewer's, keep SVG, so a page never holds two scenes' contexts; the bench's `?gl`; `web/land.html`'s `&gl`, or
`&compare` for each scene drawn both ways). The owner: "make it run to the maximum, most optimized framerate
possible", everything in our own code, the looks untouched; then "if the webgl conversion works fine just do it for
the whole render, where appropriate". The gate's art stays SVG (it must stay the live app's).
- **The same shapes** (lib/scene.ts `Shape`, nothing redrawn by hand), cut once into triangles: each path flattened
  so that it strays at most 0.2 px from its curves and arcs (`web/src/lib/glPath.ts`), its subpaths cut by ear
  clipping (`web/src/lib/triangulate.ts`: concave rings, holes joined by a bridge, rings that cross themselves; pure,
  tested). Strokes as quads with round caps, and round joins where a line bends.
- **A frame is two draws** (`web/src/lib/glLand.ts`): every triangle of a layer in one buffer that never changes, each
  fill or stroke a "paint" in a table the shaders read (its colour slot, fade, glow, texture tile, clip, opacity and
  what that follows). What is opaque is drawn front first (the depth test skips the land hidden behind nearer land
  before it is shaded), the rest back first; each paint covers a pixel once (its own depth), which is SVG's nonzero
  rule over its subpaths. Antialiased by multisampling (4 samples), resolved onto a canvas boxed to the layer.
- **A change of light is one small upload**: the palette (each colour slot's colour now). The night's own light, a
  glowing plant's step (with app.css's 0.7 s ease) and the glow layer are numbers a frame, as are the lava's pulse
  and the water's shimmer (an opacity and an offset). A layer is drawn again only when one of those changes.
- **Done once, when the scene is built**: clips, and shapes whose subpaths turn both ways and overlap (SVG leaves
  their overlap empty), drawn exactly with the stencil into masks; the glowing plants' and the glow layer's
  drop-shadows (app.css) blurred into textures (a glow path's under its path only, faded with it, as CSS does);
  texture tiles drawn once by a 2D canvas.
- **Particles** (embers, ash, dust, spores, fireflies, snow, rain) on a canvas of their own, where the SVG page has
  them, moved in the vertex shader as app.css moves them (`web/src/lib/glParticles.ts` is the same in JavaScript,
  tested): one instanced draw a frame, nothing uploaded.
- Three land canvases (the far land, the near hills, the near ground's details and glows), so the sea, the fog and
  the near ground's own fill stay between them as before; all on the game clock's beat.
- **The aurora** (`web/src/lib/glAurora.ts`): app.css's two gradients (the curtains, a repeating one at 100 degrees,
  and the glow under them), swayed and skewed as `scene-aurora-sway` does (18 s, ease-in-out, back and forth),
  worked out per pixel in one draw on a canvas boxed to its band of sky. Its CSS version made the browser draw a
  screen-wide gradient again at every step.
- **The clouds** (`web/src/lib/glClouds.ts`, since replaced: docs/WEATHER_PLAN.md phase 3): each cloud's three masks (its body, the shade under it, its sunlit top)
  drawn once, exactly, with the stencil, then blurred as its CSS `filter: blur()` and packed into one texture; each
  frame is then one instanced draw of every cloud at its place in its drift (app.css `scene-drift`, `cloudX`), its
  colours (--cloud, its tint, --cloud-shade, --cloud-lit) and the weather's opacity as numbers. Its CSS version moved
  blurred, masked layers the browser rasterised again as they went.
- **The gas giant's light** (`web/src/lib/glGiant.ts`): its rings behind and in front, the black disc, its bands and
  storm, limb darkening, soft terminator, the air it shines through, the moons in front (an even-odd clip, as the
  SVG's) and the rim, in one fragment shader on a canvas boxed to it, screen-blended as the SVG layer was; drawn
  only after a change. The terminator's blur (a Gaussian of 0.07 of the radius) is done once per change of phase in
  a 149-texel texture. Its dark side is a plain disc: a CSS one, under the same air mask and moon holes. The scene
  redraws its sky at each tick (`nextWait`: as soon as half a pixel or half a colour step has changed, at most 20 a
  second; a planet's day is 12 to 60 real minutes, so the sun moves a few pixels a second): Firefox rasterised the
  SVG's blurred mask and clips again on the processor at each one. Shown as a picture of itself instead (an SVG
  image, made again at each tick) it was worse: Firefox parses a new SVG document each time. Pixel by pixel
  (`compareGiant`): 0.4 to 1.1 levels in 255 on average, by day and night, rings icy, rocky and metallic, with the
  rim; only edges differ.
- **Left as it was: the gate's light on the ground** (CSS layers in boxes whose opacity follows the event horizon's
  flicker, at night nearly every frame). Measured on the volcanic night (Floorp, 144 fps limit, parts off one by one:
  the bench's `gate light: ...` parts): 30 to 90 % of a processor from one run to the next (that share varies that
  much between identical runs), 2 fps at most. Nearly all of it is the flicker (held still, it costs as little as no
  light at all): each step makes Firefox draw again what is in the box, the platform's shapes in its light first, then
  the pool's mask and the ground's clip. Asking Firefox to keep that inside as a layer of its own (`will-change`) made
  it worse (82 fps). Drawing it on the card means drawing the near ground's own fill, which a player may write as any
  CSS, and another context in the front layer: not worth it for that gain, for now.
- **When the card can't** (`web/src/features/useGlCanvas.ts`): no WebGL2 in the browser, or a context it takes back
  (more than it keeps on a page, a driver reset): the scene draws everything with SVG and CSS again, as before, for
  as long as it is shown. The bench's and land.html's pages that show many scenes at once go past the browser's
  limit (16 contexts in Chrome) on purpose only.
- **Looks, measured**: `web/src/tuner/glCompare.ts` (from land.html's console) draws each biome and variant with the
  page's own SVG (colours and drop-shadows resolved) and with the card, and compares them pixel by pixel. Every
  biome and variant, by day and by night: the far land and the hills within 0.2 to 3 levels in 255 on average (what
  differs is the antialiasing of edges: the browser covers a pixel exactly, the card with four samples), the near
  ground's grass and leaves (thin, so mostly edges) 3 to 16; nothing missing or miscoloured. Side by side at full
  size, no difference shows.
- **Measured, 2026-12-05** (the day/night bench: desert, forest, volcanic, a day in 30 s, maximized; the bench no
  longer rebuilt the whole scene at every change of light, which it had done since it was written: that had made
  dusk and dawn slow for both, and the first spike look far worse than it was). Floorp with no frame rate limit
  (frames as fast as it can, `daynight.ps1 -Uncapped`), by day: SVG 70 / 105 / 57 fps, WebGL2 123 / 114 / 101, no
  land at all 124 / 113 / 102. At the 60 fps limit, WebGL2 holds 57 to 60 everywhere (SVG falls to 48 on the volcanic
  world), the graphics card as busy as with SVG. Edge, its main thread's beats a second: WebGL2 as with no land for
  desert and forest, the volcanic world (its pulsing lava redraws two layers a frame) 1,720 against 850 with SVG and
  2,700 with none. The land is no longer what limits the frame rate: the rest of the page is.
- **Measured again, 2026-12-05 night, with the aurora, the clouds and the giant on the card too** (same bench:
  desert, forest, volcanic, a day in 30 s each, day / dusk-dawn / night fps). Floorp at the 144 fps limit: SVG 127 /
  119 / 124, 110 / 96 / 120, 94 / 75 / 114; WebGL2 139 / 139 / 141, 134 / 127 / 139, 127 / 119 / 140. Floorp with
  no limit, WebGL2: 147 / 139 / 138, 136 / 123 / 135, 114 / 103 / 132 (the morning's land-only run: 120 / 117 /
  119, 118 / 113 / 118, 109 / 89 / 115). At the 60 fps limit: 59 to 60 everywhere. Edge with no limit (its main
  thread's beats a second, as it draws no faster than the screen): WebGL2 2,193 / 3,099 / 1,641 by day against SVG's
  1,892 / 2,863 / 792. Firefox's ceiling of about 120 with a canvas drawn every frame (each one is a paint of the
  page) is gone where the giant and the clouds made it. What stays under the limit shows only in the bench's day in
  30 s, whose light changes 24 to 120 times faster than a planet's (each step redraws the sky and the land's colours):
  held at an hour (the volcanic world at 9 h and at midnight, every part off in turn), the whole scene stays at 144.
- The first spike (2026-12-04: still parts cached in textures drawn again at each change of light, 800 to 2,200
  calls, 150 to 250 MB) is gone: it was slower in Firefox.


### The weather engine, rebuilt (the owner's request of 2026-12-05)

**Under way** (the owner's decisions of 2026-12-05; phase 0, the boxed clouds, and phase 1, the calendar, done): the
plan is its own document, `docs/WEATHER_PLAN.md` (a year and its
seasons per planet, the seasonal biomes going through their looks, a gas giant's moons' eclipses and seasons,
weather systems with fronts instead of independent spells, clouds in layers at real heights (an overcast greying the
whole sky), clouds among the ranges, the boxed-cloud bug first).


### The sea (the owner's request of 2026-12-06: "fix and improve the ocean water")

**Done 2026-12-06.** A beach's sea was flat streaks over a mirrored sky: no waves, no surf, grey at a vivid dawn. Now:
- **Its waves are the soundscape's** (`web/src/lib/ambience/ground.ts` `surfWave`): one each swell's period (7 to 14 s by
  seed), the same for every player by the server's time, each breaking at the moment its sound does. Their height is the
  world's own swell and what the wind raises, more under a low gravity (`lib/sea.ts` `waveHeight`, at most 5 m). Each runs
  in as fast as the depth lets it, steepens, breaks where it is over 0.78 of the depth, first where it is highest, goes
  on as a bore of foam, runs up the sand in lobes and drains back, the sand dark where it was.
- **Seen from a low eye, in metres** (3 m up; the still water's edge some 20 m off): near waves stand up, far ones close
  into lines. The shore is a shallow bay or a point by seed, lower than the land's edge elsewhere (`terrain.ts`
  `groundEdge`), and on a tall window the horizon and the shore stay with the gate (`seaHeight`: lower down, the sand in
  front of the gate hid them). Nothing stands where the waves come (`SEA_REACH`); a buried gate stands on a narrower rise, the
  sea on both sides of it; the small palms that lined the water are gone (the big ones stand up the sand).
- **Its colours are the sky's and its own.** It mirrors the sky as drawn, its clouds, aurora and giant; the islands and the
  headlands on its horizon too, upside down under them (copied off the frame as drawn, with their smoke and fog): whole
  in a light air, in dashes in a breeze, gone in a strong wind (the owner: "is the ocean reflecting the island btw?").
  What comes back up from the water is lit from overhead, not by the low sun (a teal sea turned olive at dawn); a wave's
  face takes more of the sky under a low sun (it stood out blue in a red evening). The sun, a second one and, once it is dark,
  the moons lay paths of glints on it, as wide as the wind makes them (Cox and Munk). A mirror only in a dead calm.
- **The weather on it**: ripples in strokes, in groups with calm lanes, closer in the wind; whitecaps from a fresh breeze up
  (Monahan); the rain's pocks; fog and haze by distance; a storm's water piled up the sand; floes as it freezes (-8 to
  -16 °C), and then no wave is drawn or heard.
- **Drawn by one shader** (`lib/glSea.ts`; WebGL alone, the owner's rule: the browser's drawing keeps its old strokes), over
  the band from the horizon to the waves' reach. Where each wave is in a column is worked out once a column, in the vertex
  shader; noises and strokes four at a time. Into a picture of its own, drawn again every 40 ms (its waves move less than a px
  between two) and laid in the frames between. On an RTX 4060 Ti at 1080p: 0.29 ms a draw, 18 to 20 a second (the old one:
  0.15 ms, 20 a second in a calm, 60 in a storm); compiled in some 0.6 s, aside, a plain fill in its place until then.
- Judged on real worlds at their own hours and weather: `web/seas.html` (`src/tuner/Seas.tsx`, not built).
- Not done, ideas: tides from the moons, surf that glows at night on some worlds, foam round the rocks, a line of weed on
  the sand.


### Hidden worlds (the owner's request of 2026-12-06)

**Done 2026-12-06** (the ways to find their addresses aside: docs/BACKLOG.md). The Milky Way has **21,376** stargates that can be
reached, a number the owner had drawn between 20,000 and 25,000 (not every world that could have a gate: that isn't the show's);
the canon worlds that answer are among them, the players' planets on top.
- **Each server draws its own, once** (`server/src/db/hidden.ts`, at startup, into `hidden_gates`): the repository is public, so
  neither a list nor a rule that gives them is in the code. Any seed but those of the sign-up's dice; people can live on nine in
  ten, as on any seed's world; Earth can be dialled back from every one. Put right and filled up at each start.
- **Dialled, not guessed**: the gate says nothing of them until the point of origin is in (`matchDestinations` skips them,
  `checkLock` asks `findHidden`): recognised earlier, as the other planets are, they could be found a few glyphs at a time. One IP
  address gets 60 wrong addresses at once, then one each 6 s (faster than by hand); over that they don't answer it.
- **A planet once dialled** (`planets.hidden`, a designation such as P3X-421), in the address book of the accounts that have been
  there, once each (`discoveries`), whoever dialled; nobody else's, the super admin's too. A guest's finds last as long as the page
  (the owner: intended). Others may see its name in the player list or a notice (no big deal, the owner).
- A hidden world's data comes with the snapshot (`Snapshot.planet`; protocol 2). The address book's "Found" filter.


### The hub (the owner's request of 2026-12-07)

Done. The site's home page, `/`, is the hub: every tool made so far, and whatever tool comes next (the owner's rule). The game is at
`/play`; the other addresses are unchanged.

- **Admins and the super admin only**: the server sends anyone else asking for `/`, `/viewer`, `/galaxyexplorer` or `/tools/...` to
  `/play`, and the tools' code (`/assets/tools`) is a 404 for them, however its address is written (server `guardTools`).
- **After a link on another site** the browser holds back the session's cookie, so the server can't tell who it is yet: it gives the
  page, which holds no tool; the page asks for the tool's code, with the cookie this time, and goes to the game if refused.
- **The build** (`web/toolsApart.ts`) keeps what the game starts with in one file and the tools' code in `assets/tools`, and
  fails if a tool's module would end up with the game.
- The tuners and benches, until then development pages, are built too, at `/tools/<name>`. They need nothing the site's CSP refuses.
- Admins have a "Tools" link in the settings window. In development nothing is guarded.
- **The planet editor up to the viewer's standards** (the owner, the same day): one stage and one set of controls for both
  (`web/src/features/world/`): the time bar, the soundscape and its volume, the character, the weather by hand and the puddles for
  admins, the search, what isn't saved in blue, Save and Undo always in sight. Sign-up has the stage and its time bar, silent.
- **The biome explorer**, in place of the lands' sheet: every biome and look on real worlds found by trying seeds, one at a time
  or all at once. **Seas** shows one beach filling the window, the others at a click.
- **The address book** keeps its filters in the browser; the current planet can be a favourite.


### The puddles' reflections, the rain's band, the cooling worlds (the owner, 2026-12-07)

- **The puddles as the sea** (`glCover.ts` FS_WATER): a breeze cut what they mirror into square blocks and bands. Now a dead calm is a
  mirror, a light air sways it, and from a breeze up each ripple is a flat pointed stroke in the colour it would send back (what is
  higher up, leaning towards the eye; lower, leaning away), coming, drifting and going; the gate shows in dashes, then not at all.
  A dim sky's shades no longer band (a grain under one step of colour).
- **The rain's band**: a gust turned the whole sheet of rain about the view's middle, so a band there stood still while the rest
  swung. What falls now falls at set slants 6° apart, the drops of one going as those of the next come (`slantsOf`); the ash is not
  turned by the gusts at all. About 15 % more of the rain's own cost.
- **The worlds that froze when edited** (shared `limits.ts` `dampest`): "Possible" held a world's vapour to its mean warmth, and each bit
  taken away cooled it further: one wet world in four cooled at the first slider moved. Vapour is now held by the world's warmest
  part, worked out once; a seed's own world is always possible; a sun dimmed then brightened gives the vapour back.


### Out of scope until parity ships

Other gate types (Atlantis/Universe fonts already exist), chat saved in the database, an admin page.
The engine and the glyph/planet data should leave room for these without a rewrite.

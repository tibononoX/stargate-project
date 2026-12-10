# The scene on the graphics card alone (OK'd by the owner, 2026-12-05)

The owner's request of 2026-12-05: "Can we get rid of the old SVG rendering completely and fully transition to
WebGL?" Today the landscape (`web/src/features/PlanetScene.tsx`) is drawn twice over: the graphics card (WebGL2) draws
the land, its particles, the gas giant's light, the aurora, the cloud decks and the clouds, on by default (Settings >
Display); everything else is SVG and CSS, and all of it still has an SVG and CSS twin that draws the scene when the
card can't (no WebGL2, a context lost) or when the player turns it off. Two ways of drawing everything: twice the
code to keep in step, and every new look made twice.

The goal: one renderer, on the graphics card, for the whole scene. One phase at a time, each with its OK (the working
rules). No new dependency.

## What stays

- **The gate art** (since 2026-12-08 only for players without the graphics card: ours is docs/GATE_PLAN.md's): the live app's SVG, unchanged (the owner's rule), as the source of its look. Drawn by the browser
  until phase 3, which draws it on the graphics card from that same SVG (the owner's request, 2026-12-05).
- **The event horizon**: already WebGL (`features/gate/EventHorizon.tsx`).
- **The page**: menus, DHD, chat, settings, editors: HTML (the show's DHD since 2026-12-07 drawn by the card, its buttons
  HTML: docs/DHD_PLAN.md).
- **Shapes as paths**: the land, flora and shapes are still written as SVG path strings (`lib/shapes.ts`,
  `lib/scene.ts`...) and flattened into triangles (`lib/glPath.ts`, `lib/triangulate.ts`), as the land already is.
  Only the drawing with SVG goes, not the paths as a way to describe shapes.
- **The look**: each part ported is compared with its SVG twin before the twin goes (side by side in the scene
  viewer, pixel by pixel where `src/tuner/glCompare.ts` can). The SVG stays the reference until phase 4.

## Phases

### 1. The sky and its bodies (done 2026-12-05)

One canvas behind the gas giant's light (`lib/glSky.ts`, `features/GlSky.tsx`), drawn when the sky changes and on
the game clock's beat while something in it moves:

- the sky: its gradient from the air (`atmosphere.ts` stops), the painted sky of the old planets (their CSS gradient
  read once), the aureoles round the sun and a close pair's second sun;
- the stars, as points turning about the pole with the planet's day (from the server's clock), the bright ones
  twinkling; hidden behind the gas giant and the moons;
- the system's other lights: a second sun, a far companion, the bright planets, a quiet black hole's ring, the near
  planets' discs lit on their sun's side with the glow of their air (`lib/limbAir.ts`);
- the sun: its wide and close glare, its disc with the low sun's rippling outline and its smear
  (`lib/sunShimmer.ts`, the same figures), a pulsar's flicker; a black hole sun, edge on or face on, drawn once into a
  texture from the same shape as `features/BlackHole.tsx` and blurred there;
- the gas giant's dark side (was a CSS disc), the moons, each hidden where a nearer one covers it;
- the air's turbulence on every body beyond it (`features/AirShimmer.tsx`'s figures), applied in the shader.

The SVG and CSS twins stay, for the player who turns the card off, until phase 4.

Checked against them in the scene viewer, each part close up (the stage zoomed, the canvas drawn at three times the
screen's resolution) with the card and then with the browser: the face-on and edge-on black holes, a low sun's
rippled disc and glare, the stars, a planet's light, a moon's phase, a close pair's second sun, a near planet's
disc, the gas giant's dark side at night. They match, apart from the moment of an animation. The black hole's SVG
was refactored to read lib/blackHole.ts and renders byte for byte as before (8 seeds and views compared).

What it costs: on a night with a 45-minute day, about 30 redraws a second (the stars stepping each quarter of a
pixel, the twinkle in fortieths, the viewer's own renders), each under 0.2 ms of the processor; a still day sky,
none between the sky's ticks. A low sun's outline redraws it every beat, as the SVG's did. The day/night bench can
switch each of its passes off (`setSkyPassOff`).

Left for phase 3: a sway of a body moving in front of the gas giant shows a sliver of the giant's hole (under 1.5
px, only near the horizon in hot air), since the giant's light still has a canvas of its own.

### 2. The ground and the weather (done 2026-12-05)

- The near ground: the sea, the ground's fill and its light (the colour matrices), snow on it, the wet sheen, the
  puddles and the rain's rings on them, lava (`lib/lava.ts`), the gate's platform (`lib/mount.ts`).
- The gate's light on the land (`lib/gateLight.ts`: the chevrons' and the event horizon's, its flicker), and the
  glow in the air over the gate.
- The weather in front of the land: fog banks and veils, rain, snow, dust and ash (`lib/weather.ts`'s tiles), the
  overcast's veil, lightning (the flash and the bolt).

How: the land's renderer (`lib/glLand.ts` LandRenderer, `setItems`) draws several layers of land into textures of their
own boxes (again only when their light or a motion changes) and lays them on one canvas, with passes between them
(`lib/glGround.ts`, `features/GlScene.tsx`): fills cut by a clip (a CSS polygon or an SVG path, its windings counted
once into a multisampled mask), their paint a colour, one of the scene's colours or a CSS gradient read once into a
ramp (premultiplied, as CSS interpolates), lit by the same tint; masked by a tile (the snow patches) or by the gate's
light pools (the same falloff); the falling and drifting tiles, the browser rasterising the same SVG images once, slid
and turned in the shader by half pixels as CSS stepped them; the rain's rings, instanced; the bolt. A light is added
as screen in the canvas over the ground it falls on; the ground and the platform lit by one light are drawn together
and laid as one group (the CSS layer's way). The overcast's veil is drawn by the cloud decks' shader, over them.

The land's four canvases (far, hills, near, particles) became one: behind the gate, one canvas from the lightning's
flash to the particles; one after a cave's shaft of light (the platform behind the gate's plane, and what lies between
it and the eye); one in front of the gate; one for the gate's glows in thick air, which the page adds as light over
the gate (CSS screen, as the shaft of light's canvas), since the gate is still the browser's until phase 3. Fewer
WebGL contexts than before.

Two things are close rather than exact: the flash over the sky (drawn first in its canvas, its screen over the sky
becomes plain alpha: at most 3 % off, for its 0.3 s), and the bolt's two drop shadows, from each pixel's distance to
its segments rather than a blur of its shape.

Checked in the scene viewer, the graphics card against the browser: rain at night with the gate open and the puddles
flooded, their rings; fog at night (the chevrons' and the event horizon's glows) and by day (the veils, the banks);
snow lying in patches and falling; a dust storm; a beach's sea; the open gate's light on the ground and the platform;
a cave. They match. Not caught on screen: a lightning flash (its pass is tested and its shader compiles with the rest).

### 3. One canvas (done 2026-12-05)

- Every layer drawn by one renderer in one WebGL2 context, in the scene's order (the sky, the giant, the aurora, the
  decks, the clouds, the far land, the hills, the near ground, the weather, the particles), instead of one canvas
  per part (eight today, and the browser keeps about sixteen contexts alive on a page).
- A context the browser takes back is made again and everything uploaded again, instead of falling back to SVG.
- Without WebGL2 at all: a still backdrop in CSS (the planet's sky colours, a plain ground line) and a short notice;
  the gate, the DHD and the chat work as ever.
- The day/night bench's ablations (`bench/DayNight.tsx`) switch the renderer's own passes off.
- The gate (the owner's request, 2026-12-05: "Can the gate itself move to webgl too? No need to keep as svg"): drawn
  by the graphics card from the live art itself, so its look stays the live app's: its parts (the frame, the ring that
  turns, each chevron unlit and lit, the iris's blades) rasterised by the browser from the same SVG into textures at
  the screen's resolution, turned, lit (the stone's light of the hour) and veiled (the air in front) in the shader,
  with the same numbers as today's colour matrices (`lib/gateLight.ts` gateMatrix); the event horizon (already WebGL)
  between them. Then what lies behind the gate and what stands in front of it are one picture.
- Bloom (the owner's request, 2026-12-05): with the whole picture in one canvas, its brightest parts (the sun, the
  event horizon, the lit chevrons, lava, a cave's opening and its shaft of light, glowing life) spread over what is
  round them in their own shapes: a pass that keeps what is over a threshold, blurs it at a few sizes (half, quarter,
  eighth resolution) and adds it back, stronger in thick air, fog and haze. It replaces the glows drawn by hand: the
  chevrons' halo in the air (`chevronBloom`), the event horizon's glow in the air (`horizonBloom`), the sun's bloom
  and glare, the glare round a cave's opening (`lib/glBeam.ts`), the glowing details' halos.

Done so far:

- **One canvas** (`lib/glCompositor.ts`, `features/GlCompositor.tsx` useCompositor): every renderer draws into a
  texture of one shared WebGL2 context (`lib/glSurface.ts`: a Surface is a renderer's own canvas or such a texture), and
  the compositor lays them on one canvas, in the order of their placeholders in the page, each with its placeholder's
  CSS blend (screen) and transform. A placeholder's `data-gl-z` (that of the nearest element that has one) orders it as
  a CSS z-index would: the scene behind the gate (0), the gate (2), what stands in front of it (3). When the page draws
  its gate there (PlanetScene's `onCompositor`: the game page, the scene viewer, the world editor's stage, the
  day/night bench), what stands in front of the gate and its lights' glows in the air are layers of the same canvas, so
  one canvas draws the whole scene. Earth, with no landscape, has the canvas too, for its gate.
- **The gate** (`features/gate/gateRaster.tsx`, `useGlGate.ts`, `lib/glGate.ts`, `lib/gateMotion.ts`): the live art
  rendered once, hidden, measured and written out part by part (the dark rings, the glyph ring, the frame under and over
  the lock chevron's two moving parts, each lit chevron, the lit lock chevron's two parts, each blade of the iris, the
  wormhole's gradient), each part drawn by the browser into a picture at the screen's resolution and on the art's own
  pixel grid, in the pose it rests in (the ring at the angle it stops at, drawn again each time it stops; the lock
  chevron in and out; the blades open and closed). The card lays them in the art's order, each group (the iris, the
  stone, the lights) filtered as the art's CSS filters did (`lib/gateLight.ts` gateTint: the same numbers as
  gateMatrix). On the way, a part is its picture turned or slid by the shader (four samples a pixel; the ring's picture
  for turning is twice as fine where the screen is not), moved as the art's CSS transitions moved it (their timing
  functions, a transition turned back taking only as long as it went). The page keeps the art's shapes that catch
  clicks, unseen (the wormhole, the blades). The event horizon is a layer between the wormhole's gradient and the iris
  (`lib/glHorizon.ts`, now WebGL2 only). Compared with the browser's own drawing of the art (`src/tuner/gateCompare.tsx`
  sweepGate, 650 px): at rest, in every pose tried (the ring at 0, 37 and -123.4 degrees, chevrons lit, the lock
  chevron in, open, the iris closed, the night's light, fog), a mean of 0.2 to 0.5 levels in 255 and no pixel more than
  13 apart; on the way, a mean of about 1 (the edges of a turned or slid picture).
- **A lost context made again**: the compositor's canvas is made anew when the browser gives the context back (every
  layer made again on it, the gate's pictures drawn again); not given back within 5 s, or lost more than three times a
  minute, the scene goes back to the browser's drawing.
- **The bench's switches**: `setLayerOff(class)` (a layer not laid: the aurora, the clouds, the gate, the event horizon,
  the glows in the air) and `setGroundPartOff('cast')` (the gate's light on the land), used by the day/night bench's rows.
- The old SVG and CSS clouds and aurora went early (the owner's request, 2026-12-05): with the graphics card's they
  were only the fallback. Without the card the scene now has neither.
- The glows of the gate's lights in the air are now added as light over the gate too (screen in the canvas): in the
  page they were laid over the gate as plain alpha, the front layer's isolation keeping its screen inside it.
- **Bloom** (`lib/glBloom.ts`; the owner's choice of 2026-12-05, shown both ways on real frames: from the lights alone,
  not from everything brighter than a threshold, which made snowfields and white clouds glow by day and missed the
  orange chevrons and lava). A layer gives its own pixels as light (`emits`: the event horizon, a cave's shaft of
  daylight, a cave's sky through its opening), or draws its lights into a second texture of its own, half its size, in
  half floats where the card can (`Surface.lights`: the lit chevrons, the sun's disc, the land's paints in a glowing
  colour: lava, embers, crystals, glowing plants and polyps). The compositor lays each layer's lights into the bloom's
  buffer in the page's order, each over the lights behind it, which its cover hides; blurs it at half, quarter,
  eighth and sixteenth resolution; and adds it to the canvas as light (screen), stronger in thick air (the fog in
  front of the gate). Tuned with the owner: the chevrons bloom more than the event horizon (`CHEVRON_BLOOM`,
  `HORIZON_BLOOM`). It replaces the glows drawn by hand round each light: the chevrons' halo and the event horizon's
  glow in the air (`chevronBloom`, `horizonBloom`, still drawn without the one canvas), the halos round glowing
  shapes (the land's drop shadows), the glare round a cave's opening. What stays, being the air's and not the lens's:
  the sky's glare round the sun (its aureole, coloured by the air, spread along the horizon; the bloom adds the lens's
  on top), the glows in the air over lava and glowing life (the air lit by them). The particles (fireflies, sparks)
  keep the glow they draw round themselves. The bench's "no bloom" row switches it off (`setBloomOff`).

Moved to phase 4: without WebGL2 at all, the scene still falls back to the browser's drawing until then; the still
backdrop and the notice come when that drawing goes.

### 4. The SVG removed

- Without WebGL2 at all (moved here from phase 3): a still backdrop in CSS (the planet's sky colours, a plain ground
  line) and a short notice; the gate (its SVG, as the no-card fallback), the DHD and the chat work as ever.

- The setting "the graphics card draws the landscape" goes (Settings > Display, `lib/settings.ts`, its line on
  /legal, the performance log's field), and so does PlanetScene's `gl` prop.
- PlanetScene's SVG and CSS branches go, with what only they used: `Shapes`, `BoxedSvg`, `lib/svgImage.ts`, the SVG
  sides of `GasGiant.tsx`, `LimbGlow.tsx`, `BlackHole.tsx` (its shape kept where the shader reads it), the scene's
  CSS layers in `app.css`.
- `src/tuner/glCompare.ts` goes: nothing is left to compare with.
- The docs (CLAUDE.md, this plan) say what is left.

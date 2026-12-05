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

- **The gate art**: the live app's SVG, unchanged (the owner's rule), as the source of its look. Drawn by the browser
  until phase 3, which draws it on the graphics card from that same SVG (the owner's request, 2026-12-05).
- **The event horizon**: already WebGL (`features/gate/EventHorizon.tsx`).
- **The page**: menus, DHD, chat, settings, editors: HTML.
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

### 3. One canvas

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

### 4. The SVG removed

- The setting "the graphics card draws the landscape" goes (Settings > Display, `lib/settings.ts`, its line on
  /legal, the performance log's field), and so does PlanetScene's `gl` prop.
- PlanetScene's SVG and CSS branches go, with what only they used: `Shapes`, `BoxedSvg`, `lib/svgImage.ts`, the SVG
  sides of `GasGiant.tsx`, `LimbGlow.tsx`, `BlackHole.tsx` (its shape kept where the shader reads it), the scene's
  CSS layers in `app.css`.
- `src/tuner/glCompare.ts` goes: nothing is left to compare with.
- The docs (CLAUDE.md, this plan) say what is left.

# Stargate rebuild plan: Planet environments (the owner's request of 2026-12-03, ahead of parity)

A part of [REBUILD_PLAN.md](../REBUILD_PLAN.md), its index.

## 3. Phases (continued)

### Planet environments (the owner's request of 2026-12-03, ahead of parity)

The landscape behind the gate, reworked on the owner's request. **Done 2026-12-03** (`npm run check` passes).
- Kept: the seed and the two seeded hill layers of the old app, unchanged (same generator, same clip paths). Earth
  (the `alarm` planet) still shows the gate room, no landscape.
- **The hills and ground take the biome's colours** (`packages/shared/src/palette.ts`, the owner's request): sand,
  snow, basalt, sea, stone, crystal, and for forests, jungles, grassland and swamps the colour plants take under the
  planet's star (green under a Sun, near black under a red dwarf, orange-brown under a hotter star), varied a little
  by the seed. They are no longer picked by hand: the API returns them (`planetView`), saves store them, the editor and
  signup show them as swatches. A planet that never chose an environment keeps the
  biome its old colours suggest, then gets that biome's colours; the old colour columns stay in the database.
  Planets that kept the old signup's untouched default ground and hills (108 of the 235 live ones; they chose nothing)
  get a biome picked by their seed instead, living worlds most often (`hasDefaultColors`, `biomeForColors`); Abydos,
  default colours too, stays a desert. Live planets then: desert 48, grassland 39, forest 20, beach 19, rocky 17,
  volcanic 17, jungle 12, tundra 11, taiga, swamp, Mediterranean and savanna 10 each, ice 8, crystal 3.
  With the alien worlds (below), about one untouched planet in six rolls one instead, on a stream of its own, so every
  other planet keeps its biome: 21 of the 235 live ones (frond forest 10, lantern marsh 6, fungal forest 5). A dark
  violet ground chosen by a player reads as a fungal forest, a dark blue-green one as a lantern marsh (none live).
- Each planet has an **environment** (`packages/shared/src/environment.ts`, validated by zod): biome (desert, forest,
  jungle, grassland, ice, beach, volcanic, rocky, crystal, swamp, savanna, taiga, tundra, Mediterranean scrub, and the
  alien fungal forest, frond forest and lantern marsh; `ocean`, the
  beach's first name, is read as beach), bedrock (optional, see below), detail, sky mode, atmosphere (pressure in bar;
  N₂, O₂, Ar, CO₂, CH₄, H₂O, SO₂ fractions; dust, haze, clouds), star (temperature, light received), day (length in
  real minutes, offset, latitude of the gate) and moons (0 to 3).
- **Only the choices are the player's** (biome, bedrock, mount, detail); everything else comes from the seed,
  realistic for the biome (`seededWorld`, applied by `resolveEnvironment` wherever an environment is read or saved,
  whatever a client sends). Living worlds breathe oxygen-rich air (16 to 28 % O₂, 0.6 to 1.8 bar) as wet as their
  biome; some deserts are thin, dusty, Martian; some ice worlds are Titans of nitrogen and methane at −180 °C;
  volcanic worlds are thick with CO₂ and sulphur; rocky worlds airless, Martian or thin nitrogen; crystal worlds
  argon-rich. The star's colour is drawn from a range that suits the biome, and its light is solved so the air
  brings the surface to a temperature the biome lives at (jungle 24 to 30 °C, taiga −4 to 3 °C...), so no realism
  hint fires. The gate's latitude follows the biome (tropics near the equator, tundra and ice far from it); day
  length and moons by seed. The sky is always computed from the air (the painted sky is gone).
- **Stored** in `planets.environment` (migration 2, JSON, append-only `ALTER TABLE`). NULL means never chosen: the
  server derives one from the seed and colours (biome from the ground colour, the rest from the seed). Every imported
  planet starts that way, so the cutover needs nothing new. Saving in the editor stores it. A stored value that no longer fits the schema reads as
  NULL (derived) instead of breaking the planet.
- **Day and night, from the server:** the planet's hour is `server time / day length + offset`, so all players on a
  planet see the same hour, across restarts. Sun and moons follow the gate's latitude (sun height, day length), moons
  have phases, the stars turn around the pole.
- **Sky** (`web/src/lib/atmosphere.ts`): single scattering in a uniform layer at 680/550/440 nm. Rayleigh by each
  gas (∝ 1/λ⁴, per-gas cross-sections, fewer molecules per bar for heavy air), absorption (CH₄ red, SO₂ violet, ozone
  from O₂), dust (Mars: butterscotch sky, bluish forward glow) and haze (Titan: orange), a multiple-scattering term
  for thick skies, the star as a blackbody white-balanced on the Sun, an eye that adapts to dim worlds and to night.
  Checked: an Earth-like sky is blue with orange sunsets, Mars-like butterscotch, Titan-like orange, Venus-like pale
  and overcast, an airless sky black with stars by day. It is recomputed as often as it visibly changes (it looks 2 s ahead and waits for half a colour step or half a pixel: every 2 s at noon, up to 20 times a second at a fast dusk), with a few hundred exp() calls each time; the star field turns as a CSS rotation of one planet day, so it never jumps.
  **The sky's geometry** (the owner's request: real orbits, `web/src/lib/skyProjection.ts`): the sun's and moons'
  places come from spherical astronomy (hour angle, declination, the gate's latitude), and the sky is projected as
  a wide-angle camera facing the equator would (stereographic, from the point straight behind the view): every
  daily path is a round curve turning about a point below the horizon (not a peaked tent), and what goes behind the
  view (a summer sun far from the equator, setting in the north-west) leaves by the screen's side instead of
  folding back across it (a flat projection drew it going down to the right, then back left); the horizon stays a
  straight line, the zenith at the top. In the north the view faces south and the sun goes left to right; in the south it faces north and the sun
  goes right to left. A lit side (a moon's crescent, the gas giant's) faces the sun along the sky, as the projection draws the arc between them (`litToward`), the same rule for both: pointing straight at where the sun is drawn (far below the horizon at night) turned the moons one way and the giant (lit by its 3D direction) another, the owner saw. The stars
  turn about the celestial pole in front of the view, below the horizon by the latitude (on it at the equator),
  clockwise in the north, the other way in the south. Far features (peaks, mesas, volcano, pyramid) reach below the lowest point of the far hills, which hide their feet.
- **Biome scene** (`web/src/lib/scene.ts`, `features/PlanetScene.tsx`): far features (peaks, mesas, a volcano with
  smoke, a pyramid), details on the far ridge and the ground (conifers, broadleaf trees, palms, dunes, ice spires,
  crystals, rocks, grass, ferns, reeds, puddles, waves, lava cracks), drifting clouds, an aurora on cold or
  high-latitude worlds (green with O₂, violet with N₂), weather (snow, rain, embers, ash, dust, spores, fireflies at
  night). Plants take the star's colour (dark under red dwarfs). The land is lit by the hour, the far
  hills veiled by the air (an SVG colour matrix on each layer, applied before its clip, so edges stay clean). Light on phones: a few merged SVG paths, CSS animations on transform and opacity only, no
  per-frame JavaScript, no animation with `prefers-reduced-motion`.
- **The gate stands on something** (`web/src/lib/mount.ts`, `features/useGateBox.ts`), no longer floating. Both
  ways cut the ring at the same level, the owner's ruler: 58 % of the ring's radius below its centre (`GROUND_LINE`,
  77 % of the gate art's height), which hides the bottom fifth of the ring. `ramp`: a solid stone platform built to
  human measures (`PLATFORM`, in metres, the ring being 6.7 m across), seen in true perspective from a person's eyes
  (`VIEW`: 1.7 m above the ground, 12 m away), so the landing and treads are thin strips: 7.6 m wide,
  1 m high, a 1.6 m landing in front of the event horizon, six 17 × 30 cm steps 4 m wide between cheek walls, a face
  of block courses down to the ground, the top continuing behind the ring (drawn behind the gate); stone to suit the
  biome (sandstone, basalt...). `buried`:
  level ground across the ring, easing down away from it, a rim of darker earth and grass. Both are drawn in front of
  the gate (clicks pass through), on near ground in the ground colour, lit by the hour, around the gate's measured
  position (desktop and phone). `environment.mount`; derived from the seed with a biome bias, environments saved
  before it read as `ramp`.
- **The light on the land and the gate** (`groundLight` in `atmosphere.ts`): the sun's direct light after crossing
  the air, plus the whole sky dome (nine directions towards, across and away from the sun, weighted as irradiance),
  with the light clouds stop coming back as diffuse light. The eye's adaptation compresses brightness but keeps colour,
  so a golden hour is warm, a twilight blue, a Titan noon orange, a red dwarf's afternoon amber; Earth's noon stays
  white. The gate art takes the same light, day and night (`gateShade`, an SVG colour matrix on the stone, with a 12 %
  floor so the glyphs stay readable at night). No filter only under a white light. The wormhole and lit chevrons keep
  their own light. Earth's gate room is unchanged.
- **The gate's own lights** (`web/src/lib/gateLight.ts`): lit chevrons (orange) and the open event horizon
  (blue-white) light the ground and the platform around the gate's foot the way light does: each light is drawn as the
  ground (and the platform's stone) lit by that light only, masked by a falloff in 1 / (1 + (d/d₀)²), flattened by
  perspective, and added on top. So it takes the colour of what it falls on, is brightest at the foot and fades with
  distance. The event horizon's light is measured from the surface itself (`web/src/lib/horizonGlow.ts`: a 48 px copy
  of each frame read back without stalling through WebGL2): its colour is the surface's average hue, half of it shown
  in its own colour at the ground's brightness (so sand under it reads blue, not grey-teal); its strength flickers with
  the surface's light (shimmer, a click's ripple), made larger so it shows. The chevrons' light is steady. Only the low chevrons (3 and 4) reach the ground (7 and 8, below the ground
  line, light nothing: the owner's choice); high chevrons and distant hills are too far. The same light shows far more at night (the eye's
  adaptation). The gate's own stone (glyph ring and frame) is not lit by them (the owner's choice), and the air
  around the gate and the chevrons does not glow in clear air (the halos were removed at the owner's request: only
  the light on the ground stays); in thick air (fog, a dust storm, ash haze) the lit chevrons get a glow of their own wedge shape (blurred twice) and the event
  horizon a faint ring in its own colour, flickering with it (`chevronBloom`, `horizonBloom`), by the air's density; round the part of the surface that shows, flat at its base (the owner's request: no glow below where the platform or the ground hides the gate). The air between the eye and the gate veils it (`gateVeil`, `gateMatrix`: fog, a dust storm,
  ash haze, about as much as the middle distance): the stone and the iris fully, in the stone's own colour matrix;
  the lit chevrons and the event horizon about half (they shine through), the horizon's veil lit by its own light so
  it glows through fog rather than going grey. A lightning flash is caught by the event horizon as by water: its
  ripples light up, most towards the sky and the bolt's side (the scene publishes the flash, the shader reads it).
  Chevron positions were measured from the art (`CHEVRON_CENTERS`).
- **Layers of detail** (`web/src/lib/scene.ts`, shapes in `shapes.ts`): the far ridge, the far hills' slope (a
  middle row, smaller and veiled by the air) and the near ground, drawn far to near; trees, rocks, pebbles, grass,
  flowers, reeds and crystals by biome. No two alike: rocks have 4 to 8 corners, off-centre peaks, slabs or points,
  sometimes in clusters; pebbles are irregular turned blobs in clusters of 1 to 5; grass tufts have 2 to 7 curved
  blades of uneven height, some leaning; each kind is split across two or three tones.
- **The ground the gate stands on** (`mount.ts`) is procedural too: its edge rolls gently from the seed (level under
  the ring or the platform) and it carries the biome's things, bigger as they come nearer, never on the platform or
  its stairs.
- **Biomes from real ones** (Whittaker and WWF biome classes): each draws the species that tell it apart.
  - Forest is temperate mixed woodland (broadleaf crowns, birches and conifers; ferns, bushes, fallen branches).
  - Taiga is boreal: narrow spruce spires shoulder to shoulder, birches, moss, lichen-covered granite, logs.
  - Jungle has emergent giants above the canopy, palms, banana and elephant-ear leaves, ferns.
  - Savanna: flat-topped acacias, the odd baobab, golden grass, red earth, termite mounds, granite kopjes.
  - Mediterranean scrub: cypresses, stone pines, silvery olives, maquis, lavender, limestone.
  - Tundra: no trees; lichen, sedge and cotton grass, russet dwarf shrubs, frost polygons, erratic boulders, old snow.
  - Swamp: snags hung with moss, lily pads, cattails, reeds. Desert: on some seeds column cacti, on others dry shrubs.
  - Volcanic: basalt, cinders, the first ferns on old flows.
  The editor warns when the climate disagrees (a tundra too warm, trees too cold to grow).
- **Alien worlds** (the owner's request: alien, close to realistic, things that could be; no giant mushrooms):
  `web/src/lib/alien.ts`, colours from the seed (`alienPigment`: no chlorophyll green), glow hues from the seed
  (`SceneGeometry.lum`), glowing parts drawn faint by day and bright at night (`.scene-lum`). They do not fade in
  together with the dusk: each plant switches on fully at a moment of its own as the light goes (eight steps, by
  seed, `glowSteps.ts`; a quick flick) and off again at the same point of the dawn.
  - Fungal forest: columns of Prototaxites (the fungus that stood up to 8 m tall on Earth's early land) with bracket
    fungi and specks of foxfire where they rot; mushrooms of their real size (domes, parasols, clusters of glowing
    bell caps), puffballs, glowing threads of mycelium, glowing spores. Damp, foggy, more CO₂; grows under dim stars.
  - Frond forest: fronds like sea pens grown on land (a feather, a whip with a plume, a fan of fronds from one foot),
    their polyps glowing blue; sea fans, barrel sponges, clumps of tubes with glowing mouths. Warm and wet.
  - Lantern marsh: stalks curled like shepherd's crooks hung with glowing fruit, pitcher plants with glowing lips,
    fiddleheads, reeds, black pools glowing blue at their edges where the water moves. Misty, marsh gas.
- **Variety near the gate**: shrubs in four forms (round, cushion, sprawling, twiggy desert brush), picked by biome,
  each of its own size and lobes; the grass along the gate's foot takes its height, unevenness, thickness, clumps, scatter
  and wind from the seed (`grassLine`), thinner on dry ground.
- **Fireflies** (`web/src/lib/fireflies.ts`): only where the air and climate would let animals live (`lifeFor`: oxygen
  to breathe, a sane pressure, warm nights, damp air) and then on some planets only, by biome (`FIREFLY_ODDS`:
  most rainforests and marshes, few dry scrublands). A planet that has them has one to three species, each with its
  own colour, flash and flight: meadow (pulse), J-stroke (flash while climbing), double flasher, amber flickerer,
  blue ghost (steady, low), a synchronous swarm flashing in bursts; on alien worlds teal, violet, red glow-worms and an
  azure synchronous kind too. Each species is a pair of CSS animations (flight and blink), no per-frame JavaScript.
- **Airless worlds** (no air to scatter light, the owner's request): the land, the gate and the stones take the
  sun's whole light, in the star's own colour, while its disc is above the horizon however low (not by the angle,
  as under air), as much as the disc still shows as it sets (`sunAbove`), and night falls the moment it has gone (no
  twilight). Blended in as the air thins below 0.02 bar.
- **The sun's glows** (the aureole round it, the glare and bloom of the disc) fade smoothly with no edge and are
  always centred on it (after sunset the land hides the aureole's lower part: its upper part is the twilight glow). When it is low the aureole spreads along the
  horizon (up to 1.9× wider), the wide bloom a little (1.3×); the close glare stays round.
- **The sun** is a star (the owner's rule): in view, always whole and bright, however low and through however
  thick an air; one even, overexposed face in its star's colour, as the light on the land (peach under a red
  dwarf, white under a Sun, blue-white under a hot star; pale yellow to orange at sunset), its rim melting softly into a
  glare that starts at full strength at the rim, between that white and the colour the air leaves its light (orange,
  deep red in thick air), then fades into the sky: no darker outline (as in a photograph of a sunset). The sun's layer
  is added to the sky's light (screen blending), so its glare never darkens a sky already brighter than it. Only what is in front of it hides it: the land as it sets (it shows longer
  where the hills dip below the mean horizon), an overcast sky, a moon or a gas giant (an eclipse). Below −12° it
  is not drawn; the moons fade below −6°.
- **Bedrock** (`rock` in the environment, optional; `rockOf` gives the biome's usual rock by seed when none is
  chosen; the editor offers it): granite, basalt, sandstone, limestone, slate or quartz. It colours the stone (the
  platform too), shapes the loose stones (granite rounded boulders, basalt faceted blocks, sandstone slabs in layers,
  slate flat plates, quartz shards) and the far land: granite domes and inselbergs, basalt escarpments of columns,
  sandstone mesas showing their beds, limestone karst towers, slate crags. Rocky worlds take the bedrock's colour.
- **Weather** (`packages/shared/src/weather.ts`, drawn by `web/src/lib/weather.ts` and `PlanetScene`): spells of
  clear (cloudless), few clouds, scattered clouds, overcast, rain, thunderstorm, fog, shimmering mist (crystal worlds), snow, blizzard, dust storm or ash fall,
  each about a third of a planet day (4 to 20 minutes), changing gradually over a tenth of a day or so; rain comes in
  gusts. Like the day, a function of the server's time and the seed: everyone on a planet sees the same weather and
  the same lightning, and the server keeps no state.
  - Each biome has its climate (`CLIMATES`: rainforest wet and stormy, swamps foggy, deserts clear with dust storms,
    savannas with wet-season thunderstorms, the Mediterranean dry, tundra and ice snowy). The air decides what can
    happen (`climate`): no weather without air; in a thin Martian air only dust storms and thin cloud; rain freezes to
    snow below 0 °C; methane rain (amber) on a world as cold as Titan; a sky set cloudless stays dry; dust storms more
    often in dusty air.
  - The sky is computed from the air as the weather leaves it (more or less cloud, blown dust), storm clouds darkened
    and the light dimmed under them. Fog is neutral grey (cloud, not the model's orange haze): thickest over the far
    land, then the middle ground, a light veil before the gate, with drifting banks. Rain, snow, dust and ash are
    tiled white masks (data-URI SVG, allowed by the CSP's img-src) moved by CSS, coloured by the light of the hour,
    a fine layer behind the near ground and a coarse one over everything, slanted or blown by the wind. Lightning
    lights the sky and the land with a bolt, at moments every client computes alike. Reduced motion stops the animations.
  - The editor previews each weather, shows the weather now and the biome's usual mix.
- **Wet ground and puddles** (`groundWetness` in `weather.ts`, the puddles' shapes in `web/src/lib/puddles.ts`): the ground's wetness
  and its puddles follow the rain of the last spells, from the server clock (the same for every player): the
  surface darkens within a minute or so of rain, puddles fill only under steady rain, and both dry slowly once it
  stops, faster in heat, wind and on draining sand (desert, beach, savanna: fewer puddles), slower in the cold
  and in swamps; puddles outlast the wet look. Wet ground, stone and bark are darker, with a faint sky sheen;
  puddles reflect part of the sky over a dark bottom (more of it far away: a grazing view), have a wet rim, and
  ripple under the rain; the rain rings show only by the light they reflect (the owner's note): the sky above, a
  lightning flash, the gate's light where it falls (`gateLightAt`, tested), so dark on a dark night.
  - **Their shapes** (redone at the owner's request, 2026-12-04: believable, random, how full they get): the near
    ground has a gentle relief of its own, by seed (smooth hollows of a few sizes and a broad roll, seen from eye
    height: smaller and flatter far away; rising towards its far edge and round the platform, where water does not
    stand). The water fills it from its lowest hollows up: each puddle is the shape of its hollow at the water's
    level (marching squares on a 6 × 2.5 px grid, softened), irregular, changing as it grows, running into its
    neighbours. How much the ground holds varies by planet: full puddles cover 2-14 % of the near ground (by seed),
    half that on sand, more in a swamp or jungle.
  - **Floods** (`flood` in `groundWetness`, rare): once the puddles are nearly full, rain as heavy as a storm's goes
    on to flood the ground, slowly, over spells of it in a row (a short storm does not), up to 88 % of it under
    water, and soaks away within a spell or so. Over the live planets' weather: past 30 % only 0.07-0.5 % of the
    time on wet worlds, never on sand, rock or ice; 32 of 235 planets saw one in 200 spells. A preview of a storm
    never shows one.
  - **The puddle tool** (the scene viewer's Puddles section): how full (of what the ground holds), the flood and
    the rain on them by hand, on any planet, at any hour; kept in share links.
  - **Settled snow** (`snow` in `groundWetness`): builds up while it snows and melts when the gate's local temperature
    (`localTemperature`: the planet's mean, warmer by day, colder by night, a few degrees under moist air, up to
    25 °C in thin dry air) rises above 0 °C, faster the warmer, wetting the ground as it goes; below freezing it
    lasts, slowly wasting away. Drawn as patches spreading into a full cover on the near ground, the front ridge and
    the far hills; it whitens the platform's top, the ground's details (grass pokes through), the far details and the
    lit tops of trees, and hides the puddles.
- **Clouds of real kinds** (`web/src/lib/clouds.ts`; replaced on 2026-12-05 by the cloud decks and the clouds that
  rise from them, docs/WEATHER_PLAN.md phase 3): cumulus (flat shaded bases, lit domes), towering congestus,
  cumulonimbus with anvils on the horizon, stratocumulus rolls, mackerel-sky altocumulus, cirrus wisps, flat stratus,
  the ragged grey nimbostratus of steady rain, lenticular lenses over mountains; amber haze bands on a Titan, faint
  icy cirrus in a thin Martian air, iridescent altocumulus on crystal worlds. Each biome's sky holds its own mix
  (beaches trade-wind cumulus, jungles towers and storms, tundra and taiga stratocumulus and stratus, deserts
  cirrus), seeded; the weather of the moment fades each kind in or out (`cloudWeights`: cumulus on fair days, sheets
  when overcast, anvils with lightning, stratus in fog) by how many of them are in the sky, not by fading them: a
  clear sky has none but a rare thin cirrus. Low clouds are smaller and flatter towards the horizon; cumulus have
  flat bases, their undersides shaded by a soft gradient.
  Each cloud is a body, a shaded underside and a sunlit top clipped to it, coloured by the hour's light; they drift
  across under the overcast deck, sheets stay still.
- **Rendering cost** (measured 2026-12-03 in the editor preview at full 1920 × 1080, desktop Chrome): the browser
  animates only transforms and opacity, on layers it composites, and nothing that animates sits inside a big SVG
  (that repaints the whole SVG every frame).
  - Rain, snow, dust and ash: each tiled layer slides by exactly one tile as a transform (`scene-weather-move`), not
    by animating the mask's position. Rain went from about 22 to about 126 fps, storm 126, snow 117, fog 124, dust
    and ash over 140.
  - The tiles are images painted in the layer's colour (`tinted`, rounded to steps of 4 so the changing light
    makes a new image only now and then), not masks over a colour: Firefox (and Floorp) applied the mask again on
    the processor every frame, so an ash fall's fog banks fell to 11-17 fps at full window; as images, 144 fps,
    the same pixels (at most 10/255 at the soft edges). Measured in Floorp (Firefox 161) and Chromium.
  - Twinkling stars, drifting clouds and other animated shapes get their own SVGs (`Shapes` splits shapes into
    runs by class), each boxed to what it holds; rain rings on puddles are HTML rings scaled by the GPU.
  - The sky updates (sun, light, colours) adapt their rate to what a frame costs (`useSkyTicks`).
  - The gate's stone is darkened by the hour through a filter applied from outside, on its own layer, around the
    unchanged art (GateArt: wormhole and iris, stone, lit chevrons in three stacked layers): changing the filter
    inside the art re-rendered all of it (about 21 ms a change), from outside it costs almost nothing. An hour change
    went from about 35 to about 16 ms. A real phone and Safari are not measured yet.
- **Cheaper on phones** (the owner saw a Note 9 in Firefox slow on planets, 2026-12-03), with the same pixels:
  - The land's light (the hour's colour, the far haze, the gate's lights cast on the ground) tints the layers'
    own colours (`lib/tint.ts`, tested) instead of an SVG colour-matrix filter on each: the same affine change of a
    gradient's stops gives the same gradient, but the filter cost a re-render of layers of millions of pixels at
    every change of light, on the processor in Firefox. Compared at dusk: 99.8 % of pixels within 3/255 (rounding),
    a few edge pixels within 9. The filter stays only for a fill whose colours can't be read.
  - The event horizon draws its fixed per-place phase once into a texture (two of its five noise samples a pixel),
    the same frames to 1/255; and on screens already 2× or denser draws at their own resolution, not above it
    (a Note 9 drew 3× against its 2.6×, 30 % more pixels than it shows).
  - The frame rate is locked (the owner's rule: 60 a second by default, the player's choice in the settings): one
    game clock (`lib/frameClock.ts`) beats at most that often on any screen, keeping its beat on 90 to 144 Hz
    screens, and on each beat moves everything: every CSS animation and transition of the page is held to it (paused
    for the browser, set where it would be at the beat), the event horizon draws, the lightning flashes, the fps
    counter counts. So the page changes, and the browser draws, at most that many times a second (each animation
    stepping at 60 on its own beat still let a 144 Hz screen draw up to 144). With no limit the animations go back to
    the browser. Every new animation must keep to it (CLAUDE.md; `web/test/frameRate.test.ts` fails on a
    `requestAnimationFrame` of its own).
  - The steady animations of two keyframes step as often as they visibly move, at most the limit (`lib/pace.ts`):
    each half pixel for clouds and weather (a slow cloud 6 times a second, rain at the limit), each quarter pixel of
    the outermost stars for the star field (10 a second in an hour-long day). The twinkle, the lava's pulse and the
    water's shimmer keep their ease-in-out (as ten straight stretches, within half a percent) in steps of a fortieth
    of their swing (ten-odd a second).
  - GPU load (the owner saw a lot, 2026-12-04; measured in Floorp, Firefox 161, at 1238 × 928 on a 144 Hz screen:
    the share of the graphics card's 3D engine Windows reports for the browser, each planet at a fixed hour of a
    fixed day so runs compare): the star field, a layer the size of the scene turning 60 times a second, redrew the
    whole scene all night. A night with the gate open in fog went from 59 % to 23-26 %, a clear night from 46 % to
    9-11 %, a forest night from 57 % to 22-24 %, a day with the gate open from 17 % to 8-11 %. Every SVG layer is
    boxed to what it holds (`lib/bounds.ts`: each run of shapes, the sun's glare, the giant, the moons), and so are
    the gate's lights on the ground (`Emitter.box`): what the browser draws again is that box, not the screen. The
    event horizon's flicker on the ground is written only in steps a colour level apart at the brightest pixel it
    lights (by day its tiny changes showed nothing and each redrew the ground under it). Fireflies are not drawn by
    day (they shine by the night only); the aurora is blurred once on a layer moved whole. Not measured after the
    game clock (a later change): Chrome, a phone.
  - Measured on the owner's Note 9 (Mali-G72, 60 Hz), over adb, a storm on a volcanic planet: Chrome 59-60 fps,
    Firefox 160 7-13 fps (45-50 with the weather held still). In Firefox even empty moving layers are slow,
    whatever their size (sized to the screen, see below), timing (linear or stepped), keyframes or content (SVG
    tiles, bitmaps, a plain colour), and hiding the static land or vector shapes barely helps: the cost is in how
    Firefox composites this phone (its graphics report is masked, "Mali-G51, or similar"), not in the scene.
    Chrome-based browsers (Chrome, Samsung Internet, an Android WebView) run it at full speed.
  - The weather layers cover the screen, not the scene's whole box (a turned one, the smallest turned box that
    still covers it): the same pixels, far smaller layers.
- **Beach** (was "ocean"): the gate looks out to sea. The middle layer is flat water from the horizon down (the sky's
  horizon colour reflected near it), glints on the water, islands or a headland on the horizon on some seeds, rocks in
  the shallows; the seeded front ridge is the shore, with wet sand below its edge and two lines of surf; palms along it
  on some seeds. Golden, pale coral or black volcanic sand, with turquoise, blue or dark sea to match. The gate stands on
  dry sand with shells, pebbles, dune grass, driftwood and dried seaweed.
- **Around the gate, on some seeds** (`surroundings` in `mount.ts`, `surroundOf`): a wall of tall trees closing the
  view all round (behind the ring too, well over the gate's height), a dense clearing, a few, or nothing (the gate
  alone in the open), with odds by biome (forests and jungles often enclosed or walled, grassland never walled): trees,
  or dead trees, palms on a beach, boulders, spires or crystals on barren worlds. Behind the gate (smaller and few right
  behind the ring, so the view through it stays open), beside it and in the foreground corners (never in front of the
  ring or on the platform), nearer ones bigger, the nearest running off the screen. Trees big on screen are drawn in
  detail (`near*` in `shapes.ts`): tiered, drooping conifers with jagged needle edges, broadleaf trees with forked
  trunks and crowns of 10 to 16 lobes, palms with ringed trunks and feathery fronds, branching dead trees; in bark,
  foliage in shade and highlights from the upper left. Each kind has variants (spruce, fir, pine, young conifer; oak,
  poplar, birch, bush) and every tree its own lean, width and crown. Trees are drawn far to near and coloured by
  distance (three bands: far ones lighter and greyer through the air, near ones darker) in two tints each, so trees
  overlapping in perspective stay apart. No crown ever reaches in front of the ring. The gate's light falls on them at night.
  Up close they gain detail in three levels by size on screen: the biggest few (about eight in front, six behind,
  those seen through the ring first; fewer on a phone) are drawn leaf by leaf: broadleaf crowns as leafy clumps over
  the crown's dark inside, which shows through the gaps, lit clumps and single glinting leaves on the sunny side;
  conifer tiers as branches with drooping needle sprays over a dark core. Mid-size trees get round scalloped clumps,
  never plain circles; small ones stay silhouettes. Trunks show furrows; birches white bark with dark marks; palms
  ringed trunks, midribs and dry fronds; young conifers are short. Tree counts follow the screen's width in gate
  widths, so a phone draws about a third of a wide screen's trees (a walled jungle: about 0.9 MB of path on a wide
  screen, under 0.3 MB on a phone).
- **Settings** (the owner's request, 2026-12-04): a gear in the right-hand button column opens a window over the game
  (full screen on a phone; Esc or X closes it) with tabs. **Display**: the frame rate limit (30, 45, 60, 90, 120,
  144 fps or none; 60 by default, kept in the browser as `fpsLimit`), see "Rendering cost". **Your planet**: the
  planet editor below (it left the button column for this tab; `/planet` still opens it, for links and for
  admins' `/planet?id=N`). Every planet scene shows its frame rate, small in its top left corner, outlined in
  black, red at 10 fps or less through orange and yellow to white at 60 (`lib/fps.ts`). The log-in button has a
  clearer icon (an arrow into a doorway). The tabs and every dropdown of the game are in the menus' style (the
  buttons' grey and dark edge, orange arrow and active edge; the scene viewer keeps its own), and so is every
  scrollbar, in every browser (the live panels' ::-webkit-scrollbar style made global; in Firefox, which has no
  such parts, the same colours on a thin bar: it can't colour the thumb under the pointer or round it;
  `web/test/scrollbars.test.ts`). The site's text is set in Exo 2 (the owner's choice; SIL Open Font License 1.1,
  credited on the legal page, its licence beside its two files, 17 KB each, served by the site itself); addresses
  and the DHD keep the glyph font.
- **Planet editor** (the settings' "Your planet" tab, or `/planet`; admins `/planet?id=N`): seed, biome, bedrock,
  mount, detail; the world the seed rolls shown, not set (air, sky, star, day, moons); hill and ground colours as
  swatches; live preview with an hour slider and a weather preview; a rough surface temperature (grey greenhouse). `PUT /api/planets/:id` (owner or admin,
  20 per minute; name and address can't change), then every client refetches the planets. Signup uses the same designer.
- Tried in the browser: every biome at several hours in the preview, a full-screen planet on desktop and phone,
  signup with an environment, saving in the editor, an old planet's painted sky by day and computed sky at dusk.
  Not measured: frame rate on a real phone (the emulated pane throttles), Safari.


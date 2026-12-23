# 07. Clouds drawn: from under them to a dot

Part of [RUST_WEATHER_PLAN](../RUST_WEATHER_PLAN.md). How today's games draw clouds, measured, and the renderer this plan proposes for ours. Sources `[W…]` in [part 14](14-sources.md); costs
on the owner's card are **estimates until measured in the game's window**. Read 2026-12-22: the talks' own slides and speaker notes where marked.

## What others measured

**Guerrilla's clouds** (Horizon, "Nubis") are the line every later renderer follows [W71, W72, W73, W101]:

- **2015**: a 128³ noise for the shapes (Perlin-Worley and three Worley octaves), a 32³ one for the edges, a 128² curl noise to stir them; a weather map (cover, what
  falls, kind); three height profiles (stratus, stratocumulus, cumulus); light from Beer's law, a forward lobe and a "powder" darkening of thin edges.
  **20 ms done plainly on a PlayStation 4; some 2 ms by tracing one pixel of each 4 × 4 a frame and moving the rest from the frame before.**
- **2017, the ladder**, each step added to the last, clouds over half the screen on a PS4: the reuse alone 22 ms; cheap samples until a cloud is met and longer steps
  far away 8.1; light asked only where there is cloud 3.34; nothing under the cloud layer's horizon 1.81; **marching only where the sky shows or may show next
  frame 1.2 ms**. "No apparent difference in the clouds with each optimization." The anvil: the cover grows with height near the top.
- **2022** (Forbidden West): **the light and the ambient are read from a smooth profile (cover × height profile), not from the noise: the masses are lit as a
  whole** (`ambient = (1 − profile)^½`); storms ≤ 4 ms on a PS4, 2 to 3 on a PS5; a glow inside the cloud for lightning; stepping by distance to the cloud's
  envelope cut one case from 4.2 to 1.3 ms.
- **2023**: clouds one flies through: a light volume worked out every 8 frames for 0.1 to 0.2 ms saved 40 %; stepping by a distance field 6.1 → 2.2 ms; the near
  200 m at a quarter of the far resolution saved half: **2.1 ms on a PS5 at 60 frames**.

**Others**: Red Dead Redemption 2 [W74]: fog cells in the first 160 m, a march beyond at half size, one ray in each 2 × 2 a frame, rebuilt by depth; a cloud shadow
map of 768² made a sixteenth a frame; lightning as point lights in the march; rainbows as one more light; **all its air's volumes some 2.6 ms on a PS4, the march
1.31**. Frostbite [W105]: 0.72 ms on an Xbox One at 640 × 360. Unreal [W106, W107, W169]: its one mode for going from the ground to space traces at a quarter
size; one scattering octave advised for games; **Hillaire's "Beer shadow map"** (the depth where cloud starts, the mean thickness behind it, the most it can hold)
fits clouds better than the usual shadow maps; the sky with its clouds caught in a small cube over several frames for the world's ambient and reflections. Ghost
of Tsushima [W108]: far clouds cached in a 768² picture of the sky, one of three remade over 60 frames. Kerbal's planet-scale clouds [W100]: a light volume; the
volume fading into a flat layer between two heights; rebuilding a frame from 8 or 9 is "the sweet spot" at 1440p. takram's three-clouds [W109] (MIT): the best open
code at planet scale, its views from space only planned. **None of the open code draws clouds from orbit.**

**The owner's card** (RTX 4060 Ti: 344.8 Gtexels/s, 288 GB/s, 32 MB of cache) is some six PlayStation 4s and one PlayStation 5 for a march that reads
textures [W110]. **Our estimate** [D], scaled from the consoles: at 2560 × 1440 the far part traces one pixel in sixteen each frame (230,400 rays) and the near
part 640 × 360 every frame (as many again, short unless in cloud); one ray 1.7 to 5 ns: **the march some 0.4 to 1.2 ms under a broken sky**, up to twice that if
Horizon's 2 ms was traced at half size (its deck leaves it open), more in cloud. Only the game's window can say.

## The design

**In one line**: clouds marched near, at half size, one ray in four a frame, rebuilt by their own depth and wind; lit from our own air and lamps, their masses as a
whole; shadowed through a Beer shadow map; far away and from orbit, the same clouds' columns as a layer in the air's own sum; one weather map for all of it.

### 1. Their shape

- **From the map** (part 05): where cloud is, what kind, its base and top. The kind gives its **height profile**; the cover carves the noise
  (`density = noise − (1 − cover × profile)`, eased); the noise is one 128³ picture (Perlin-Worley) and one 32³ for the edges, made once by compute.
- **Varied by the world**: in `World_`, by seed, the noise's offset, turn and scale, the layers' heights by `z_T`, the droplets; **each kind with several
  silhouettes** (profiles built apart, as the owner found towers varied only by numbers "a bit too samey"), mixed by seed; clusters and gaps from the cells.
- **Towers as the look rules want them**: a broad heaped skirt, a waist, a swelling head **leaning with the wind's shear** (the shape slid along the wind by its
  height), one side white and the other blue-grey; tops flaring into anvils at the tropopause (the cover growing with height at the top, Nubis 2017); **bases
  uneven and soft**, the bottoms eroded, never a straight cut; mammatus under old anvils, a shelf on a storm's gust front, shafts of rain under the base, ending in
  virga where they dry.
- **Thickness from the water in them**: the column's `τ` and the march's density from the water a cloud holds, its depth and its droplets' size (smaller where
  the air is dusty: brighter), not a constant of its kind [W177]: one sees some 90 m inside a cumulus, 9 to 26 m inside a cumulonimbus, some 500 m in fog;
  300 m of stratocumulus is a `τ` of some 20, 1.5 km of cirrus some 2 [W178, D]. Another matter by its own density.
- **Never marbled** (the owner's no-go): the edges' eases stay wide, at most two octaves of edge noise, the stirring slight; and **no rings from the march**: each
  ray's start jittered by pixel and frame (the reprojection resolves it), steps growing smoothly, a step back when a cloud is first met, every branch of the march
  shading the same surface.
- **They move only with the wind**: the map's states moved along the wind, never switched or crossfaded (part 05); the shapes slide with the wind at their height.
  At the debug clock's fastest paces they race as far as the smoothing keeps up, then form and melt in place (the owner, 2026-12-22).
- **Middle clouds** as sheets (altostratus, the sun watery behind it) or heaped in rows and waves (altocumulus); **high clouds** (cirrus, cirrostratus): layers
  without depth, streaked along the wind aloft, with the same light at every distance.
- **Of the world's own matter**: water droplets and ice, or what its air and cold condense instead ([part 09](09-fog-storms-heat-and-the-gate.md)); each its
  colour and how it scatters, from `World_`: halos only from ice, bows and glories only from droplets.

### 2. Their light, painterly and true

- **Masses lit as a whole**: light, shade and ambient from the smooth profile; the edge noise only carves where the cloud ends (Nubis 2017, 2022). **Soft shading
  inside, crisp silhouettes** ("flat, crisp, one coherent art style", LOOK_RULES): The Witness's uniform masses and soft gradient, its far cut-outs crisp; Sea of
  Thieves' crisp far edges [W111]; textured by one or two edge octaves out to some 5 km, never photographic (the owner's choice, 2026-12-22).
- **Warm light, cool shade, from real lights**: the direct light is the star's colour through our air at that height (warm at a low sun); the ambient is the sky's
  own light there (cool, brighter on the tops); a forward lobe gives the silver lining against the sun; the dark-edge term kept low. One or two octaves of the
  light scattered many times (Wrenninge) [W112].
- **No light from nowhere**: at night the moons, the giant, the aurora, the night sky as it is drawn, a flash; **and the lamps near**: the gate's light and its
  horizon, the kawoosh, the walker's torch, lava's glow, the jumper's lights, each within its reach. A thick deck at night is near black.
- **The day's edge**: cloud tops keep the star after sunset on the ground below them, 1.4° longer at 2 km and 3.2° at 10 km [D]: lit by the same "as much of the
  star's disc as shows over the planet's edge" as our air ([11](../rust-plan/11-planets-from-space.md), B3), or their tops go dark too soon.
- **Several suns, moons**: the six bodies the air already lights by.

### 3. One cloud at every distance

**What is drawn is chosen pixel by pixel by how much ground the pixel covers, not by the eye's height**: from 10 km up one sees clouds 3 km below and 300 km off at
once.

| Where | How | Detail | Size, update |
|---|---|---|---|
| Inside a cloud and its first 200 m | the march, near part | shape + one or two edge octaves | 640 × 360, every frame (nothing to smear in fast flight) |
| From 200 m to where a pixel is a quarter of a cumulus (some 350 km at 1440p) | the march, far part, longer steps further (`3 m + 60 m per 16 km`) | one or two edge octaves out to some 5 km (the owner's choice), fading with the pixel's size; shape only past it | 1280 × 720, one ray in four a frame, rebuilt |
| Beyond, and all of it from high up | the column as a layer in the air's sum: its light let through `e^(−τ/μ)`, its brightness from a table the near march fills | cover, kind, τ, top | each pixel; also beyond the planet's edge, where tops stand out |
| High clouds | flat layers, the same light | streaked, wispy | each pixel |
| A world as a dot, or drawn beside | the clouds' mean in its colour (`PlanetAir.clouds`, `deck`; `Veil`) from its own map | the map's mean | none |

**The far layer in our air's sum**: from one planet radius up `airToSeen` sums each pixel's own way, and the layer is one more term of it; below that, where the
far air's picture (`airTo`) is read, the read is split where the way crosses the cloud shell: `airTo` to the shell, the layer, `airTo` beyond (its cost counted
below; `fromHigh.wgsl`:136-160).

**No seam, by construction**: the far layer's thickness `τ` is the integral of the very density the march reads (with the edge noise's mean loss, measured once),
and its brightness comes from a table filled by running the near march over flat columns of known `τ`: **the near and far share their mean**, as
[part 11](../rust-plan/11-planets-from-space.md)'s law asks (a thing keeps its place, width, height and mean colour at every distance; coming nearer only adds).
**And their pattern**: the far layer is made each pixel from the same shape noise the march reads (its column at the layer's middle, cut by the cover as the march
cuts it), so the same puffs stand in the same places across the change, and from orbit the fair cumulus, the streets and the open and closed cells of a deck show
as in photographs, not as soft blobs; a picture of the tops' heights gives the towers' long shadows across a deck at a low sun. One gives way to the next pixel by
pixel over a band, through the smoothing, never in one frame.

### 4. Their shade, and the light under them

- **On the land near**: a Beer shadow map, 1024² over some 50 km round the eye (or two of 512², 25 and 200 km), an eighth of it made each frame; a factor of the
  star's direct light beside the hills' (`u_landShaded`) and the mist's veil, **wherever that light is worked out**: `starLitAt` on the card and `land_light` on
  the processor (the seam marked in nine shaders); the sea's glint (`glintBy`) and every gloss take it too.
- **The light under them**: what the clouds take from the beam goes on as light from the sky: a deck of τ 10 lets through some 57 %, of τ 50 some 21 % [D,
  two-stream]; an 8-okta overcast some a quarter of the clear light [W167]. It is grey-white (some 6,500 K against a blue sky's 15,000 and more), three times
  brighter overhead than at the horizon [W168]: under a deck tops are lit, sides at half, undersides only by the ground, over snow nearly shadowless; the
  look's cool blue shade goes grey. Under broken cumulus the shade is lighter than under a clear sky (their lit sides). So **a small picture of the sky with its
  clouds**, made over several frames, gives the land its shade light (`u_ambient`, `skyLightAt`) and **every mirror its sky** (water, puddles, wet stone, the hull,
  the event horizon) in place of the clear sky's table; else the land under a deck goes black, or a lake mirrors blue under a storm. **The eye meters only part
  of it, over seconds**: some 2 to 3 stops under an overcast [W168], so a grey day reads grey; a storm's deck stays dark; at night under a deck, pitch black.
- **What they hide**, each by **its own way from the eye** through the clouds (`e^(−τ)`): the star's glare by what shows of its disc through them, as `sunSeen`
  does through crowns; its eclipses (`u_sunShows`), the stars, the moons, the giant, the worlds drawn beside, the aurora. Above a deck nothing is hidden: the stars
  from 40 km up as now (`STARS_IN_SPACE`). The 2D game's overcast, which dims them at any height today, goes.
- **Far, and from space**: the column's `τ` along the star's way from the map; from orbit the shadows fall beside their clouds (`h tan θ`: 2.6 km for a 1.5 km
  base, the sun 60° from overhead), as in photographs.
- **In the air**: aloft, each step of the far air's picture (96 × 64 × 20) reads the cloud shadow, so the shafts through gaps, the dark under a storm and the rays
  meeting opposite the sun come for that picture's cost ([11](../rust-plan/11-planets-from-space.md) B3). **On foot** that picture is not drawn (it runs only when
  climbing): the near air (`airAt`, `mistAlong`) and the sky's tables take the cloud's shade instead, and the present `shafts` pass the rays.
- **On them**: the land's own shade picture read by the march, so peaks throw their shadows across a deck or a sea of fog at dawn; the jumper's shadow on the cloud
  below it, ringed by a glory (droplets of 10 to 30 µm), and one's own on fog from a ridge [W153].

### 5. Storm and sky optics

- **Lightning** inside a cloud: a glow round the flash's place, near free (Nubis 2022), and 1 to 4 lights along the channel for the flash's length; the same flash
  lights the land and the sky's ambient, never the eye's metering. The bolt and our rule over nature (a flash rises once and falls once; two that light much of the
  view never within 900 ms): [part 09](09-fog-storms-heat-and-the-gate.md) and part 04. **From afar and from orbit** a flash lights a patch of cloud (some 450 km²
  for 0.3 s [W155]), and far storms light their tops on the horizon with no thunder ([part 13](13-questions.md), 10).
- **Rainbows** only where it rains with the sun behind: a lookup by the angle from the point opposite the sun, from the liquid's own index (water's primary at
  42°, the secondary at 50 to 53° reversed and fainter, the dark band between), vivid in heavy rain, pale in drizzle, white fogbows in fog [W114]; **halos** in
  cirrostratus (22°, sundogs by the sun's height) [W115].
- **Round the moons and suns through thin cloud** [W153, W154]: the corona (rings some 15° across, the commonest sight on a night of thin cloud) and the aureole;
  the moon's halo, moon dogs and moonbows; light pillars over the gate's and the jumper's lights in still frozen air; diamond dust glittering on cold worlds;
  noctilucent clouds some 82 km up, lit with the star 6 to 16° under the horizon in summer at high latitudes. Each a lookup by the angle from each bright body.

### 6. Our frame

- **Made some beats, not every frame**: `weather` (part 05), `cloudShade` and `cloudLight` (a light volume some 128 × 128 × 32 round the eye, an eighth a frame;
  may come later) go in `Scene::told` beside the hills' shade, with timestamps of their own (the frame's list knows only Always, Climbing and Shown).
- **Each frame**: **`clouds`** (compute) and **`cloudsResolve`** (rebuilding the frame from the one before by the clouds' own depth moved by the wind, keeping
  only neighbours of like depth, marking cloud pixels for the smoothing), lines of the frame's list with their sizes (`a-pass.md`). **Where the march goes**: with
  the eye under the cloud shell, after `dots`, once the trees and what stands have written their depth, so no ray marches the sky behind crowns; above the
  shell, before the land's colour, so **land under a thick deck is not coloured at all**. Each ray from the shell to the nearer of the cloud's far side and the
  depth; tiles hidden by the depth or under the horizon are not marched (a test of their own, part 01). **The composite** in the `sky` pass as `over` is drawn
  (depth compared, blended), or into a picture of its own laid in as the kawoosh's is; the air laid over at the transmittance-weighted depth.
- **Ready before it is seen**: at the gate's tunnel's end, after a jump in time, a change of pace or of view, and when a world made ahead is switched to, the
  clouds' past is traced in full over the last hidden frames (the tunnel hides the loading, LOOK_RULES), so they never settle from noise in view. **No flicker
  flying through**: puffs crossed at 300 m/s would whiten and clear the whole view six times a second; the near cloud's veil is eased by the speed, so the whole
  view never swings faster than the flash rule allows.
- **Seams with our renderer**: **8-bit toned colour until phase 10** ("The new light" today, [rust-plan 15](../rust-plan/15-the-new-light.md), which also gives the clouds' shade one seam in place of nine): a sky of soft gradients shows bands, so the clouds wait for linear light, as all of the
  weather does (the owner, 2026-12-22, [part 13](13-questions.md), 4). **No motion vectors**: the clouds rebuild their own history; the
  general smoothing is told which pixels are cloud. **wgpu**: one queue, so no work beside the frame's own as Red Dead did; noise in `rgba8unorm`, buffers in
  `rgba16float` (`rg11b10ufloat` cannot be written everywhere); mip levels made by compute [W116]; the game asks wgpu's default limits but three
  (`draw/src/lib.rs`): four storage pictures a stage, so the clouds' passes are split or the limit raised there; timing inside a pass needs
  `TIMESTAMP_QUERY_INSIDE_PASSES`, which the game does not ask yet.

## What it costs

| Pass, at 2560 × 1440 | Standing, broken cumulus | Overcast with rain | A storm | Flying through cloud | From 400 km |
|---|---|---|---|---|---|
| cloudShade | 0.08 | 0.08 | 0.08 | 0.08 | 0.03 |
| cloudLight | 0.05 | 0.05 | 0.05 | 0.05 | 0 |
| clouds, the march | 0.5 to 1.3 | 0.3 to 0.8 | 0.8 to 1.8 | 1.1 to 2.5 | 0.2 to 0.5 |
| cloudsResolve | 0.15 | 0.15 | 0.15 | 0.2 | 0.15 |
| far layer, high clouds | 0.05 | 0.05 | 0.05 | 0.05 | 0.2 |
| the sky with its clouds, for shade and mirrors | 0.05 to 0.1 | 0.05 to 0.1 | 0.05 to 0.1 | 0.05 to 0.1 | 0 |
| shade in the air, near or far | 0.15 | 0.1 | 0.2 | 0.2 | 0.1 |
| **In all** | **1.0 to 1.9 ms** | **0.8 to 1.3** | **1.4 to 2.4** | **1.7 to 3.2** | **0.7 to 1.0** |

Under a deck the march's rays fill and stop soon; a storm's towers and anvils fill much of the sky. The map itself is counted once, in part 05. Some of it comes
back: above a deck the land under it is not coloured. **What goes first when over budget**, the look kept longest: the second scattering octave and light
bounced off the ground; shade in the air per pixel (kept in the air's picture); the light cone (the light volume alone); the far march from
one ray in 4 to one in 8 a frame; the near march's size inside thick cloud; the most steps. **Never cut**: stopping when the ray is full, the depth's and the
horizon's culling, light only where there is cloud: they change nothing seen.

**How it is held**: the near and far drawings of one field within 3 ΔE of each other at the switch, **and their pattern's spread too, not only its mean**; a
column's `τ` within 5 % of the march's sum; the flight from 3,000 km to the ground (`--pops`) finds no pop of cloud; between two frames across a weather update the
clouds move no more than the wind moved them; tops at the day's edge lit by the air's own function; under an 8-okta deck the land's light a quarter to a third of
the clear sky's, an upright face 40 to 50 % of the ground's, a puddle mirroring the deck, never black; an overcast world seen from 100 km keeps its stars; the
clouds' own culling test; no world's number in their shaders; **pictures the tests make for Claude's own look** (nothing asked of the owner): a comma from orbit
and a thin edge magnified, checked for rings; a sheet of fifty towers; **a sheet of dozens of worlds' skies at set hours with their own weather**, the Rust game's
stand-in for the hub's Skies that LOOK_RULES judges clouds on.

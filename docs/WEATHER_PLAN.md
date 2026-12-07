# The weather engine, rebuilt (OK'd by the owner, 2026-12-05; phases 0 to 5 done, phase 6's measures put off)

The owner's request of 2026-12-05: weather that is realistic and coherent with the current art style, more varied
and detailed than now; tied to the seasonal biomes, with each planet's year turning through its seasons and the
weather each biome has in each of them; adapted on a gas giant's moons; clouds varied and layered as real ones are
(an overcast greys the whole sky, not a band); some clouds in front of distant ranges, others behind; and the boxed
cloud of the owner's screenshot fixed.

One phase at a time, each with its OK (the working rules). The art style stays: flat shapes in a few tones, lit
tops and shaded undersides, soft edges, the palette lit by the sky (`slotColors`). No new dependency.

## What there is now, and what it lacks

- **Weather** (`packages/shared/src/weather.ts`): spells a third of a day long, each drawn alone from the biome's
  climate (`CLIMATES`: shares of clear, cloudy, rain...), mixed at their ends. Nothing carries from one spell to the
  next: no front comes through, no high settles in, the same odds all year. The season is a fixed offset of the
  mean temperature (`SEASON_WARMTH`), and only if the planet's look is a season.
- **Seasons** (`environment.ts` `VARIANTS`, `VARIANT_SEASONS`): a seasonal biome is shown in one season for good
  (its variant). There is no year.
- **Clouds** (`web/src/lib/clouds.ts`): a fixed, seeded set of clouds per planet (about 40), each kind fading in by a
  weight of the weather (`cloudWeights`); drawn as sprites over the sky, in one band, all behind the land.
- **Overcast**: the sky's colour veiled by up to 95 % (`atmosphere.ts` `overcastOpacity`) and two sheet sprites
  (stratus, nimbostratus) that read as horizontal bands; the blue still shows round them.
- **Gas giant moons**: the giant hangs in the sky and eclipses the sun (`PlanetScene` `behindGiant`); the weather
  doesn't know about either.

## The model (pure, in `packages/shared`, the same for every player)

The rule that stays: the weather is a function of the planet (seed, environment) and the server's time. No state
on the server, every player sees the same sky. What changes is what that function computes.

### 1. A calendar

- **The year**: each planet gets a year (its length in real time, from the seed: about 8 hours to about 5 weeks,
  never under a few of its days) and an axial tilt (0 to 40 degrees, a few planets more). The season at
  the gate comes from the sun's declination and the gate's latitude (`day.latitude`, already there): how high the sun
  climbs and how long the day is change through the year. The temperature follows with a lag of about an eighth of a
  year, damped by a thick air or an ocean (beach, swamp), sharp under a thin dry one (desert, tundra).
- **Seasonal biomes follow it**: forest, taiga, tundra and savanna go through their looks in turn (spring, summer,
  autumn, winter; the savanna's dry and rainy seasons), crossfading over a few days at each change. A planet whose
  owner picked a look keeps it fixed (decision 2). The others keep their look and get seasonal weather only.
- **Wet and dry seasons** where they belong: the savanna and the jungle get a monsoon when the sun is highest, the
  Mediterranean wet winters and dry summers, the desert rare winter rains, the taiga and tundra snow from autumn to
  spring.
- **On a gas giant's moon** (the giant from `planetGiant`):
  - The moon's **day** is its orbit round the giant (tidally locked, as now).
  - Its **year** and **seasons** are the giant's. The moon orbits in the giant's equatorial plane, so the giant's own
    tilt sets them: Saturn-like mild seasons, a Uranus-like ice giant extreme ones, with months of daylight or night.
  - **Eclipses**: once a day the sun goes behind the giant. Often, for a giant with little tilt (like Jupiter's
    moons); only in eclipse seasons for a tilted one (like Saturn's). The air cools in the shadow, so fog,
    frost or a brief snow can follow, and the light changes.
  - **Tidal heating** on close orbits: more volcanic and geothermal activity, more steam, ash and haze.
  - The giant's **magnetosphere**: aurorae more often, the planetshine at night (there already).

### 2. Weather systems, not spells

- **Pressure systems**: highs and lows pass over each planet as smooth seeded waves at a few timescales (two to six
  planet days, and shorter). Their strength and how often they come vary with the season and the biome.
- **Fronts** come through in the order real ones do:
  - A warm front: cirrus, then a high veil (cirrostratus, the sun's halo), then a mid sheet (altostratus, the sun a
    pale disc), then nimbostratus and steady rain or snow.
  - A cold front: a line of cumulonimbus with heavy showers and gusts, then clearing behind it, with crisp cumulus.
  - A high: clear skies, cold nights, fog at dawn in the hollows.
- **The day's own weather**: cumulus building through the day where it is humid and warm, towering into afternoon
  storms in the wet season; clearing at night. Sea breezes on beaches, fog over swamps and marshes at dawn, caps
  over mountains and lenses downwind of them, a low inversion with valley fog and clear tops.
- **Variables**:
  - The model computes the temperature, the humidity, the wind (its speed and direction) and the instability.
  - From those it gives each cloud layer's cover and kind (low, mid, high, and convective), what falls (rain, snow,
    sleet, hail, methane rain on a Titan, ash on a volcanic world), its strength, the fog, the blown dust, and the
    lightning.
- **The air still has its say**, as now: no rain without water or air, wisps only in thin air, dust storms where it
  is dry.
- **Compatibility**: the model still gives today's `Weather` (kind, cover, rain...), from its richer state, until
  the renderer is moved over. The editor's and the viewer's forced weather become scenarios of the new model (a
  front, a storm, a fog morning).
- **The wet ground** (`groundWetness`) is computed from the new rain and snow history, the same way it is now. Snow
  lies in winter from the season itself.

## The look (web)

### 3. The sky's clouds, in layers

- **Cloud decks at real heights**, seen in perspective from the gate:
  - A layer at a height covers the sky from overhead to the horizon, thinner and more compressed towards the
    horizon.
  - **An overcast greys the whole sky down to the horizon**: a lumpy grey ceiling with darker and lighter patches.
    The sky's light comes from it, the sun is hidden, the land is lit flat.
  - Broken cover is the same deck with gaps of sky; thin cover lets the sun show as a pale disc, or a halo under
    cirrostratus.
- **Cloud fields, not a fixed set**: cumulus, stratocumulus and altocumulus placed by thresholding a noise field at
  the deck's cover. More cover means more and bigger clouds, merging into rolls and then into a sheet; the clouds
  grow, shrink and drift with the wind of their layer (high ones faster, and their own way).
- **The same art, richer**:
  - The flat shapes of today, with three or four tones: the lit top, the body, the shaded underside, the dark base.
  - Undersides lit orange and pink at sunset; distant clouds smaller, flatter and hazier (the far air's colour, as
    the ranges have).
  - Each kind keeps its own drawing: domes for cumulus, towers and anvils, rolls, mackerel puffs, cirrus strands,
    lenses, plus new ones for the veils (cirrostratus, altostratus), scud under rain, mammatus under an anvil.
- **Drawn on the graphics card**, as now: shapes into an atlas once, the decks as one shader pass over the sky,
  drawn on the frame clock's beat. The browser's SVG stays the fallback.

### The low sun

- **Refraction** flattens the disc near the horizon (its height about 0.82 of its width on Earth's horizon, more
  under a thick air, none in no air), from about 6° down.
- **Turbulence**: the disc's edges ripple and shift slice by slice, more in the slices nearer the ground; the
  layers just above the horizon bend the light away and pinch it, cutting it into slices that drift slowly.
  `web/src/lib/sunShimmer.ts` (pure, tested), drawn by PlanetScene's `SunDisc` on the game clock's beat (still with
  reduced motion). **Done 2026-12-05.**
- **Its reach follows the drawn sun**: the game's sun is many times the real one's size in the sky, so the effect
  starts a few of its own radii above the horizon (6° plus 2.2 radii), not 6° (when the disc was already half set
  and the effect lasted a minute).
- **The glare drops** as it gets low (the long path takes it, as in a photograph): the close glare to 15 %, the wide
  one to 55 %, and the disc's rim a little crisper, its outline smeared a little by the air (a blur up to 3 % of its radius across, 5.5 % up and down), so the ripples show, soft.
- **By the sun's size** (the owner's request): the air's eddies have a size of their own in the sky, so a small sun
  is shaken whole, sliced deep and fast, a big one nibbled at its sides and slowly (`sunGrain`: the reference
  radius 4°, and a fall-off).
- **The tuner**: every figure is in `SHIMMER_DEFAULTS`, a slider each on the dev page `web/sun.html` (small,
  medium and big suns side by side, at a height or setting again and again; copy the settings out).

### 4. Clouds among the ranges

- **Interleaved with the land**:
  - Each cloud and fog bank has a distance. A low cloud farther than a range is drawn behind it; one nearer, in
    front.
  - So a cloud passes in front of the far mountains and behind the near hills.
  - Cap clouds sit on summits; valley fog lies between ranges; a stratus deck below a summit hides the slopes and
    leaves the top above it.
  - The land's canvas draws its ranges back to front already (`glLand.ts`); the cloud draws go between them, in the
    same canvas. In SVG, the cloud layers go between the ranges' layers.
- **Rain shafts and virga** under distant clouds, the curtain of a passing shower, snow showers as grey veils.
- **Cloud shadows** crossing the land on sunny broken days, as the light's darker patches moving with the wind (on
  the graphics card only).

### 5. What falls, and the ground

- **Rain, snow, sleet and hail** as today's tiled layers, slanted by the wind. Their density follows the
  precipitation, in bursts under showers and steady under a front.
- **Seasonal ground**: snow cover through the winter, melting in spring (the wetness model); autumn leaves on the
  ground and on the land's cover where the season shows it (with the seasonal looks).
- **Fog in depth**: fog banks at a distance (between ranges), thicker and lower in the morning.

## Phases

0. **The boxed cloud of the screenshot**: **done 2026-12-05.** Reproduced from the owner's share link (seed 927156,
   grassland, dawn) with the graphics card drawing: each cloud's whole region came out as a flat box.
   - **The cause**: `CloudRenderer.draw` leaves blending on. When the sky's clouds were rebuilt afterwards
     (`setClouds`), their mask, weights and blur passes were blended over what the cloud before them had left in the
     shared scratch textures, instead of replacing it.
   - **Why only sometimes**: the first build after a page loads was clean. Any later one (the scene rebuilt: another
     biome, the viewer's settings, the game's screen) gave boxes and streaks.
   - **The fix**: blending off for the build, the scratch emptied for each cloud (the blur reads past a cloud's
     corner). Checked by reading the canvas back after rebuilds. A test checks the order in the source (WebGL
     doesn't run under Vitest). The browser's drawing (SVG) never had it.
1. **The calendar**: **done 2026-12-05** (`packages/shared/src/calendar.ts`, tests in `test/calendar.test.ts`).
   - **Each planet's year**, by seed: from 8 hours to 5 weeks of real time (never under four of its days), an axial
     tilt (most 10° to 35°, some under 8°, a few 35° to 70°; at least 12° for a seasonal biome), a start in the year.
     A world set by hand (the full editor) or the viewer sets it in `environment.year` ({ hours, tilt, offset });
     the server keeps it with the full editor only, as the rest of a hand-set world.
   - **The sun's height through the year**: its declination is the tilt times the sine of the year's phase (the
     sky clock's, replacing the old fixed seeded one; the moons stay as they were). At the gate's latitude its daily
     path climbs in summer and sinks in winter, with polar days and nights where the latitude and the tilt make them.
     The gas giant's lighting follows the same sun.
   - **The warmth**: the day's mean sunlight at the latitude against its year's mean, an eighth of a year later,
     times the biome's swing (wide inland, small by the sea), damped by a thick air. The weather (its climate, rain
     or snow, the lying snow) uses the temperature of the moment. Snow lies in a winter only where it freezes.
   - **The seasons**: spring, summer, autumn, winter in quarters round the warmth's peak, the south half a year off;
     the savanna's rainy season while the sun is high. None on an upright planet (under 3°).
   - **Seasonal looks**: forest, taiga, tundra and savanna show their season's look (`withSeason`; PlanetScene
     builds the scene again when the season turns, its land for the season's middle temperature). The pick of a
     season is gone (the editor, the viewer); the server drops a stored one. Other biomes keep their pick.
   - **Gas giant moons**: a moon's year and tilt are its giant's (an ice giant's tilt half again, up to 90°); its
     tidal heat (`tidalHeat`: 1 very close, 0.45 close, 0.1 far) is computed for the weather; its aurorae show at
     any latitude and more often (the giant's magnetosphere). Its eclipses were drawn already (PlanetScene); with
     the sun's declination now moving through the year, they come and go with the seasons.
   - **The sliders**: the full editor's "Year and seasons" (length, tilt, time of year); the player's editor shows
     the year in the world's facts; the viewer's "Year" section (in its presets and share links).
   - **Left for later phases**, done since: the eclipse's cooling and the tidal heat's steam and ash (phase 2, the
     weather); a crossfade between season looks (phase 5, the ground).
2. **The weather systems**: **done 2026-12-05** (`packages/shared/src/weather.ts`, tests in `test/weather.test.ts`;
   the clouds' kinds in `web/src/lib/clouds.ts`, since replaced by the decks' clouds that rise, phase 3 below).
   - **Pressure systems**: a severity signal per planet, four seeded waves (periods 1, 0.618, 0.37, 0.23 of the
     slowest, which is four planet days, held between 1 and 8 real hours), made even over time, plus the day's
     heating where it is warm and wet. It goes through the season's climate in bins: clear, few, scattered,
     cloudy, rain or snow, storm or blizzard. Every part (cover, rain, darkness, wind, lightning) is continuous
     across the bins: no jump from one second to the next.
   - **Fronts and layers** from the severity's course: rising (a low coming) brings the cirrus, then the mid
     sheet, then the low deck and its rain (`front: 'warm'`); falling behind it, the towers and the clearing
     (`front: 'cold'`). `Weather.layers` gives the high, mid, low and convective cover; the clouds' kinds follow
     them (cirrus from high, altocumulus from mid, stratocumulus from low, cumulus and towers from convective).
   - **Fog, mist, dust, ash**: in fair weather, each from its own waves, at its hours (fog and mist at dawn, dust
     in the afternoon), never in less than about five real minutes on a short day.
   - **What falls**: by the temperature of the moment: rain, snow, sleet between about -1 and 1 °C, hail in a warm
     storm, methane on a Titan.
   - **Gas giant moons**: the eclipse cools the air by up to 7 °C, over minutes (the last four minutes' eclipse,
     the latest most), and brings fog; a moon kneaded hot by its giant (`tidalHeat` over 0.3) gets ash, and steam
     on a volcanic or geothermal world.
   - **The targets** (the tests check them):
     - Over a year, each biome's shares of each weather are its `CLIMATES` row, the air's say applied
       (`climate`), within a few percent over 400 spells.
     - By season (`seasonShare`): the savanna's wet season rains at least five times as much as its dry season
       (wet x2.4, dry x0.2); a Mediterranean winter at least three times its summer (winter and autumn x1.8,
       summer x0.25); the desert and the salt flat rain in winter (x1.8); jungle and frond rain more in summer
       (x1.35); storms are summer's (x1.8, winter x0.25); fog is autumn's and winter's (x1.35).
     - A taiga's winter snows more than it rains, its summer rains more than it snows.
     - Most rain (over 60 %) comes after high cloud or a warm front in the spell before.
     - Sleet only between -1.5 and 1.5 °C; no snow above 2 °C, no rain below -2 °C.
     - Wet ground: wetting quick, drying slow, puddles lasting longer than the damp.
   - **The low sun's shimmer** (the owner's request of 2026-12-05, with this phase): near the horizon the sun's
     disc is flattened by refraction and its edges ripple and break into slices in the turbulent air, the more so
     the lower it is (see "The look").
3. **The sky's layers**: **done 2026-12-05**, but for what is listed as left below. Decks and fields, the overcast to
   the horizon, the new kinds, the richer tones, the sunset undersides; the graphics card first, then the SVG
   fallback; a pixel comparison; the bench.
   - **The design** (written 2026-12-05, at the start of the phase):
     - **Three decks from the weather's layers** (`web/src/lib/skyDecks.ts`, pure, tested): low (about 1.2 km:
       stratocumulus cells, rolls along the wind, merging into stratus and, in rain, a ragged nimbostratus
       ceiling), mid (about 4 km: altocumulus puffs, merging into a smooth altostratus) and high (about 9 km:
       cirrus streaks along its own wind, thickening into a cirrostratus veil, a 22° halo round the sun when it
       is thin). Each has a cover (the layer's), a cell size, a stretch, a wind of its own (the higher, the
       faster) and how dark its underside is.
     - **Drawn as one shader pass over the sky** (`glDecks.ts`, `GlDecks.tsx`): each pixel's direction from the
       sky's own projection (the inverse of `skyProjection.ts`), where it meets each deck's plane, a noise field
       there cut at the deck's cover (so more cover, more and bigger clouds, merging; the field growing and
       shrinking slowly, drifting with its wind). Towards the horizon the cells shrink and crowd by perspective,
       their detail fades to their mean and the far air's colour veils them. In the art's style: a few flat tones
       with soft edges (thin lit edges, the body, the shaded base, the dark core of a thick deck), the sun's side
       brighter (a silver lining). Drawn at half resolution (the clouds are soft), on the frame clock's beat, no
       oftener than they visibly move.
     - **The overcast to the horizon**: a full low deck is the grey ceiling, lumpy, darker and lighter patches,
       down to the horizon; the flat veil of before stays only as the light's share (much thinner) under it.
     - **Sunset undersides**: with the sun near the horizon the decks' undersides take its colour, more towards
       its side of the sky; a higher deck keeps it longer after sunset (lit from below the horizon).
     - **The sprites keep what they draw best**: cumulus, towers and anvils, lenticular lenses, cirrus hooks, a
       Titan's haze bands; the stratiform and the fields (stratocumulus, altocumulus, stratus, nimbostratus) go
       to the decks on the graphics card. Their undersides take the sunset's colour too.
     - **The SVG fallback**: the sprites as before, and the overcast as a gradient down the sky (darker
       overhead, paler at the horizon) instead of a flat veil.
     - **Aurorae, redone** (`glAurora.ts`): see below.
   - **Aurorae, redone** (the owner's request of 2026-12-05: more realistic, better looking). Today's is two CSS
     gradients (a repeating band, a glow). The new one, on the graphics card first:
     - Its shape: curtains of fine vertical rays hanging along an arc over the poleward horizon, folding and
       drifting slowly; a sharp, bright lower edge and rays fading upward; the rays flickering, patches pulsing.
     - Its colours from the air, as the real ones: oxygen's green at the lower edge and its deep red high above,
       nitrogen's purple-pink fringe below in strong displays; a hydrogen-rich or a giant's moon's air more pink
       and violet; faint or none where the air has no such gases.
     - Its strength over time: quiet nights, now and then a storm of a few hours (seeded, the same for every
       player), brighter and further from the pole; a giant's moon's more often and anywhere.
     - Only in the dark (twilight fades it in), stars through it, hidden by the cloud cover, a faint glow cast on
       the ground and the water.
   - **As built** (`web/src/lib/aurora.ts`: colours, `auroraActivity`, `auroraOval`, `auroraCurtains`,
     `sightHeight`; `glAurora.ts`, a shader over the sky), reworked at the owner's request (more of the sky, a
     shape that changes with distance, more cinematic, the planet's curvature):
     - **The oval is a ring round the magnetic pole**, its radius its equatorward edge's distance from the pole
       (about 2,900 km quiet, 4,400 km in a storm down to 50°). The view faces the equator, so a real oval would
       hang behind the viewer: it is put in front instead, as far off as the gate is from it.
     - **Its distance by the gate's latitude**: the oval is a band from 64° to 74° when quiet, its equatorward
       edge reaching 14° further in a full storm (111 km a degree). Outside it, the curtains hang from its near
       edge on, crowded there and thinner beyond; under it, round the gate: one overhead, others behind and ahead.
       A gas giant's moon: by its strength alone, at any latitude.
     - **The planet's curvature**: the line of sight's height over the ground counts the surface curving away
       under it (Earth's radius), so a far aurora sinks feet first: from 50° on a quiet night only a low glow on
       the horizon, its tops.
     - **Its shape by distance**: far off a low, nearly flat band; nearer an arc; overhead curtains across the
       zenith, their rays meeting there (a corona). The sky is drawn wide-angle (horizon to horizon), so a near
       curtain bends as it would in a fisheye photograph.
     - **Drawn as light in a volume** (reworked after the owner's reference photographs: winding ribbons, soft and
       luminous, not concentric arches of noisy rays): each line of sight is stepped (72 steps, each pixel starting
       at its own fraction of a step) through the aurora's layer where it crosses the oval's band, gathering the
       light of up to three thin ribbons with soft edges. Each ribbon winds round the pole in sweeping S-curves
       (300 to 550 km out of line over about 1,100 km, so it swings towards the gate and away, crossing the sky in
       perspective), smaller folds on them, drifting and changing; folds seen edge-on blaze by themselves (the line
       of sight crosses more of the sheet), face-on it is a veil. Far sheets thickened to the step (no speckle);
       light from far along the line of sight dimmed by the low air.
     - **Turbulence** (the owner's request): kinks on the ribbons' path over 650, 280 and 80 km, strong on some
       stretches and calm on others, the rough stretches drifting along it; the rays leaning a little and swaying; the
       lower edge rippling. **No marbling** (the owner's no-go, 2026-12-05): a kink is never taller than about a fifth
       of its length and the rays stay nearly straight (they follow the magnetic field), so a line of sight never
       crosses the same ribbon over and over (its lower edges stacked into wavy contour lines) and the ray pattern
       never bends into waves.
     - **Its motion, slow as a real one's** (the owner's requests): quiet arcs nearly still, the sweeps changing
       over minutes and each curtain drifting towards the equator and back over tens of minutes; folds and brightness
       gliding along a curtain, its rays a little quicker the more active it is. **Breakups** (`auroraDance`, seeded
       by the server's time in four-minute slots, the same for every player, none below an activity of 0.3): it
       brightens within seconds, its folds, curls and rays run up to three times as fast (an accumulated flow, so
       nothing jumps), then it calms over a minute or two, and patches pulse on and off every 5 to 15 seconds as it
       recovers. The viewer's Aurora setting has "A storm breaking up" (each patch blending into the next over half
       its width: hard patch boundaries drew a straight seam down the middle of the sky, the owner's report).
     - **Its light**: feet 100 km up, tops 230 km quiet to 530 km in a storm; brightest and greenest at the sharp
       lower edge, fading upward into violet-magenta, a pink fringe below in a storm; soft contrasted streaks along
       it (its rays) and brighter bundles, stretches drifting; a broad faint glow round it; tone-mapped so the
       brightest folds glow.
     - Colours: Earth's air vivid green, violet-magenta tops (oxygen's red with nitrogen's blue, as photographed),
       a pink fringe; nitrogen worlds blue-violet and pink, carbon dioxide worlds orange-red.
     - Cost: the scene's fps counter held at 60 in the viewer with a storm aurora (half resolution).
     - Strength: storms seeded in three-hour slots (one in four, one in two on a giant's moon), a quiet glow
       otherwise; the same for every player. The CSS fallback (the old gradients) scales by it.
     - The viewer's "Aurora" setting: the planet's own, none, a quiet night or a storm (on any planet with air).
   - **Done in this phase**: the three decks (`skyDecks.ts`, `glDecks.ts`, `GlDecks.tsx`), drawn at half
     resolution no oftener than they move (4 to 30 times a second); the overcast to the horizon; the sunset
     undersides on the decks and the sprites (`--cloud`, `--cloud-shade`); the halo; the SVG fallback's overcast
     gradient; the aurorae. Checked in the viewer: overcast, scattered, rain, sunset, night, a storm aurora, the
     SVG fallback; the scene's fps counter held at 60 in the viewer with the decks and the aurora.
   - **The sprites matched to the decks** (the owner's request): on the graphics card the heaps, towers and lenses
     are shaded as the decks are (a lumpy texture of their own in the same tones, darker cores, a silver lining
     towards the sun, the far air's colour near the horizon; `glClouds.ts`); the cirrus hooks went to the high deck.
     The SVG fallback keeps the flat sprites. (Since replaced, below.)
   - **The sprites replaced by clouds that rise** (the owner's request, 2026-12-05: the puffy sprites were the first
     weather's, out of step with the decks; the SVG and CSS clouds were dropped with GL plan phase 3): `clouds.ts`,
     `glClouds.ts`, `GlClouds.tsx` gone. The heaps are the decks' now (`skyDecks.ts` `Convection`, drawn by
     `glDecks.ts`): their bases at the low deck's height, a share of a seeded field's cells clouded by the weather
     (`risingShares`: none in a clear sky, a few on a fair day, many when scattered, fewer in rain, towers as the
     convective layer grows, cumulonimbus with lightning) and each biome's leaning (`CONVECTIVE`, the old skies'
     counts kept: beaches heap, deserts barely, jungles storm), the first cells to form the tallest; fair cumulus a
     kilometre or two across, congestus and cumulonimbus wider and up to the tropopause, where a storm's spreads an
     anvil downwind. First marched as a 3D height field of domes: they read as flat lenses, then as stacked plates
     and mushrooms (the owner: "way too simple, look weird"; sprites welcome, varied better shapes with a cloudy
     feel). So they are sprites (`heaps.ts` places them: an endless hashed field of cells, nothing repeats; each
     cloud on the screen by the sky's projection, as wide as its distance makes it, upright and in its own
     proportions, seen from below when overhead, far to near), drawn by a second program in `glDecks.ts` from each
     one's seed: puffs of many sizes round its outline, melted into a core and each other in a frame warped by noise
     (each puff first lit as its own ball: "those repetitive balls are not wanted", the owner), its crown in a few
     heads, a tower's squarer column, its crown pushed downwind, a storm's anvil, ragged edges (the finer noise faded
     on small ones); lit as one mass rounding off towards its outline, roughened by noise, darker towards the flat
     base as deep as it is thick (a thin one white through), a silver lining with the sun behind, the sunset on
     their lit side and underside. (The owner's next round: dark dots, streaks, a face-like bulge. The noise's sine
     hash lost its precision at the seeds' large offsets: the streaks; now a sine-free hash, read near the origin.
     The pockets between puffs were shaded and thinned as edges: the dots; now the core fills nearly to the outline
     and the edge's effects stay off its inside. Big bulges only up on the crown.) Laid between two passes of the
     decks: behind them the mid and high decks, the lenses, the halo and a scattered low deck; in front the low deck
     as it closes (at their bases: under a storm's overcast its towers are hidden, as they are) and the overcast's
     veil. The viewer's weather editor (the owner's request, 2026-12-05: Weather › Weather by hand,
     `viewer/WeatherEditor.tsx`, `lib/weatherTweaks.ts`): every number the weather and its clouds are made of, each
     slider showing the weather's own until moved: the weather's parts (cover, rain, snow, sleet, hail, fog, dust,
     ash, wind, darkness, lightning) and its cloud layers, from which the decks and the heaps are made; then each
     deck (height, cover, cell, stretch, lumps, softness, darkness, opacity, the low deck's scud), the halo, the amber
     haze, the heaped clouds (cloud base, how many, spacing, the tallest's height, the tropopause, anvils, dark bases)
     and the lenses, set over what the layers make. Kept in presets and in share links (`t` and each number's index
     in `TWEAKS`), checked against their ranges. Lenses: smooth discs over the mountains
     (`cloudCells.ts`), iridescent on crystal worlds: pale bands by the angle from the sun on their thin edges,
     within some 35° of it while it lights them (2026-12-06: the colours had cycled nine times over each lens's
     thickness, rainbow rings and speckles over the whole lens; and the lenses' shading had rings where the march's
     samples began or ceased to catch a thin part: now every line of sight goes in the same way, through the
     underside, and only the rim fades; web glDecks.ts `IRIS`, `iridescence`). A Titan's amber haze: its high deck in bands. Checked in the
     viewer: few, scattered, cloudy, sunset, a storm, an ice world's lenses.
   - **The far clouds in the far air, the planet's shadow on the clouds** (the owner's request, 2026-12-05: "further
     clouds should be affected by atmosphere density and fog, smoke, so the furthest look more distant"): each
     cloud's light reaches the eye through the air along its slant path (`skyDecks.ts` `Air`, `airOf`,
     `airThrough`: the gas and its haze by the scale height, the dust lower, the weather's fog, rain, snow, blown dust
     and ash in the lowest kilometre or so; from the sky's own optics, `FAR_AIR` of it, the art keeping a cloud some
     tens of kilometres off clear, a hundred faint), faded into the sky's horizon colour and, past a point, gone (a
     heap lost in it is not drawn). And each pixel of a cloud is lit by the sun only above the planet's shadow where
     it is (`sunOn`, the planet's radius): at dusk the cumulus go grey from their bases up while the high cirrus
     still glow, the clouds towards the sunset last. A lens near overhead showed in terraces and cut straight: the
     march now finds its surface between its steps, and the lenses keep within their cells.
   - **Smoke and steam** (the owner's request, 2026-12-05: the volcanoes' fumes redone "inline with our new
     methods, impacted by wind"): `plumes.ts`, from each source the land has (`terrain.ts` `PlumeSource`: a live
     volcano's crater, springs and geysers on the ranges; `scene.ts`'s geysers and hot pools on the near ground;
     `mount.ts`'s vents round the gate, under water still jets), drawn by `glGround.ts`'s `plume` pass after their
     range (the nearer ranges in front): as high as its strength takes it, bent over downwind by the low deck's wind
     against its rise, widening, billows rising along it on the beat, its edge sharp near the vent and soft as it
     thins, lit from the sun's side; steam in the cold, darker ash the harder it blows, the crater's light on the
     smoke alone at night (the round glow over the crater gone: "that ugly round orange blob", the owner). The old
     puffs, the ash particles at the vents and the geysers' stacked ellipses are gone; nothing drawn in their place
     without the graphics card (WebGL only). Hot pools (the owner: "that elliptical thing on the ground needs
     rework"), the scene's and those round the gate (`mount.ts`, which the game shows in front of the gate):
     `springs.ts`, the `spring` pass: an irregular rim, deep blue water with the sky in it, fingers of
     mats (thermophile colours where the planet's habitability allows life, sulphur and iron where not), sinter.
   - **The gas giant's shimmer in Floorp** (the owner's report): its canvas was sized again at every sky tick
     (which wipes it) and drawn on the next beat, after the page had painted its CSS dark side; now it is sized
     only when its size changes and drawn before the paint (`GlGiant.tsx`, a layout effect).
   - **Left from this phase, done 2026-12-06** (the owner's "Do those"):
     - **Mammatus**: as a storm moves off, its anvil stays overhead a while (shared `Weather.anvil`: as often as storms
       come in that season, where the day is warm enough to build them), a smooth sheet on the mid deck, its
       underside hanging in pouches (`skyDecks.ts` `pouches`), the sky's light on their bottoms.
     - **The aurora in the water**: puddles, a marsh and the sea mirror what is behind them (phase 5, the water).
     - **Hydrogen's pink**: no world of the game has a hydrogen air, so no sky is pink. It is the aurorae of the gas
       giants, whose air is hydrogen: pink ovals round their poles, and pinker aurorae on their moons.
     - Not done, and not needed: the pixel comparison (the decks have no SVG twin); scud as sprites (the rain deck's
       ragged base is the scud).
   - **Clouds that change gently** (the owner, 2026-12-06: "it seems to update in steps right now, can you make them
     change smoothly and gently", "sometimes I see tower clouds zooming fast in the sky, it's a bug"):
     - **The racing towers**: a cloud's place was its cell's number times a cell size that grew as a storm built, so
       every cloud slid across the sky, at 15,000 km/h and more on the owner's world. Now the fields are of fixed sizes
       (`heaps.ts` `HEAP_CELLS`, the two nearest the weather's own: `heapFields`); a cloud grows from a wisp or
       dwindles to one where it is, and only the wind moves it. The high streaks' length, which followed the
       weather too, is fixed for the same reason.
     - **The steps**: the decks were drawn again every now and then with the weather's latest numbers. Now their
       numbers follow the weather's in two stages (`glide.ts`), a picture is drawn each time the clouds have moved a
       pixel (`deckSpeed`, `pictureMs`: 1 to 30 a second), as they will be when the next is due, and each fades
       into the next on the beat. A world, a weather or a moment picked by hand is shown at once (`picked`).
   - **Towers remade** (the owner, 2026-12-06: "more variety to the tower clouds, so they're able to be wider etc";
     "That looks off" to the first try, then five photographs; then "some bases still look a bit too flat or straight",
     then "still a bit too samey, otherwise great"): a deep cloud is made of heaps lit as one tower (`heaps.ts`
     `towerLobes`, in three levels of detail by how big it looks; a speck is one shape). It is built one of seven ways
     (`TOWERS`): a broad skirt, a waist and a swelling head; a column in steps; a wide heap; two heads on one skirt; a long
     low bank with a few turrets; a thin neck, its head thrown over downwind; one great dome. Each is of its own width
     and height, of a few great heaps or many small ones; a storm's head is flattened and flared into an anvil. One side
     white, the whole other side blue-grey. They stand in groups with gaps between (`gathered`), younger ones beside the
     deep ones, in a line. Bases uneven and soft, one shade over the lowest kilometre, never a straight cut.
   - **Believable in every real sky** (the owner, 2026-12-06, showing a fair day full of pillars: "you fixed the clouds on
     your specific scene's parameters, but what drives those parameters also produces this"): of 1,020 real skies (420
     worlds at twelve moments, by day), 607 had clouds drawn as single columns. A world's air stretches its clouds'
     heights by its scale height, their widths hardly; small clouds came out twice as tall as wide. Now no sky has any:
     - **A cloud's proportions are its weather's** (`heaps.ts` `toweringOf`, `builtOf`): a fair day's heap at most a third to
       three fifths as deep as it is wide, a tower up to 1.75 times, the same on every world.
     - **A fair day's heap has a build of its own** (`heapLobes`): two to five domes of their own sizes on one base, puffs
       on their crowns and fronts; every cloud big enough to see is made of parts.
     - **A thin layer is faint, soft patches in groups** (it was torn scraps); the mid deck's puffs are a few degrees
       wide, as altocumulus are. Towers go as the low deck closes over them, and what rises past a closed mid deck is
       hidden by it (they showed through as ghosts).
     - **Judged on real skies**: `web/skies.html` (a dev page, `src/tuner/skies.ts`) draws dozens of them at once, each a
       world by its seed at a moment of its own day, its own weather, the game's renderer. A test walks 160 worlds.
   - **The land lit by its sky** (the owner, 2026-12-06: at the golden hours "the sky should light up and color the scene
     properly"; the eye adapted to the sky, the land stayed near black under it): `atmosphere.ts` `skyOver`, the whole sky
     as drawn, with the clouds the low sun lights, and `litBySky`, the land as bright as that and in its colours from dusk
     to some 20° up; by day the sun outshines it, at night nothing changes, a dim world stays dim, no dawn dims the
     land as the sun climbs (885 dawns). Clouds take the sunset only as far as its light gets through the air
     (`sun.reach`). Then, "a sky like this should color the ground a bit more", twice: the sky's colour falls on the land
     stronger than it is (`VIVID`), and shines off it (`wash`: its own colour laid over the ground, the stone and the gate,
     less over the plants, which stand dark against it): black sand takes no tint, but reflects the sky.
4. **Clouds among the ranges**: **done 2026-12-06** (`web/src/lib/among.ts`, drawn by `glGround.ts`'s `among` pass
   between the land's layers; tests in `test/among.test.ts`). Each thing at its distance, after the range it lies in
   front of and before the nearer one: a low cloud passes in front of the far mountains and behind the near hills.
   - **What there is**: cloud lying along the mountains' slopes with the summit above it, smooth caps on summits, an
     overcast's base swallowing the tops, fog in the valleys, far showers of rain or snow as curtains, the clouds'
     shadows crossing the land on a sunny broken day.
   - **How much of each** from the weather and the air's own damp: its water against what it can hold at the warmth of
     the moment (`humidityAt`), so how high rising air must go before it clouds (`liftingLevel`). Damp air over
     mountains clouds low on their slopes, a desert's not at all; the valleys' fog comes on a still damp night and
     burns off in the morning (`dawnFog`).
   - Drifting with the low wind, changing gently, as the decks do.
5. **What falls and the ground**: **done 2026-12-06**, and reworked with the owner the same day (the rules below).
   - **Storms by world** (the owner: "much stronger weather on some planets"): each world's weather has a strength of
     its own (shared `stormPower`, 0.4 to 5 times an ordinary one's, from its air's depth, warmth and water, and its
     seed): its rain (`rainRate`, up to 270 mm an hour), its gales (`galeFactor`), its lightning, hail and floods.
     Told in the planet info ("Its storms"), where its year has any.
   - **Rain, snow, sleet and hail drop by drop** (`drops.ts`, the `drops` pass): as many as fall, as big and as fast
     as real ones for that rain, slanted by the wind, in sheets in the gusts, splashing, their spray; the far land lost
     behind a downpour (`rainVeil`).
   - **The seasons blend**: one look fades into the next over three of the planet's days (a fifth of the season at
     most; shared `seasonTurn`, `turnMs`): the colours mixed, the shapes crossfaded by the graphics card, the weather's
     odds going over with them. The land, the trees and the stars are the same all year, so only the season changes.
   - **The ground's water, snow and hail, redrawn** (`groundCover.ts`, `glCover.ts`) on the near ground's own relief
     (`puddles.ts`): puddles in its hollows, their banks soaked; snow dusting, gathering in the hollows, joining into a
     cover, and piled on what stands there (`snowCaps.ts`); hailstones lying; patches of moss, silt or bare earth with
     ragged outlines instead of the old flat ovals.
   - **What becomes of it** (shared `ground.ts`; the owner: "hail should accumulate and then melt gradually depending
     on surrounding factors (sun visible, energy received, pressure...), same for water getting frozen or liquid or
     evaporated"): the heat the ground trades with the sky and the air (`groundHeat`: the sunlight through the air and
     the clouds, a clear night's cold, the wind's warmth, the rain's) melts or freezes it, the air's dryness, wind and
     pressure take its water, the soil drinks the rest. Followed all along, a planet's hour an hour, the same for
     every player. Before, it was rebuilt from 18 moments of the past weather, and the hail blinked. On 700 worlds the
     new ground matches the old one's averages by biome, but for the hail, which lies far less of the time.
   - **Plants in the wind** (`sway.ts`): gusts come as fronts that strike at once and die away slowly, crossing the
     view; each plant takes them at its own pace, and its boughs toss and its leaves flutter.
   - **Weather that holds together** (the owner: "make sure the weather transitions are coherent between themselves and
     the biomes"): worked out every half minute and drawn between (`weatherAt`: a cubic B-spline), so no part of it
     changes faster than over a minute or two (the largest change of any part in 5 s: from all of it to 0.12). Rain
     only from a closed sky and its low deck, lightning only in it, dust only in the dry; clouds cool the day and keep
     the night warm, rain cools warm air; no hail in great heat.
6. **The bench and the docs**: the docs done 2026-12-06. The bench's `?year` mode is built (each planet's whole year in
   `?seconds=`, seen every `?step=` seconds at another hour of its day; `?seeds=` worlds as they are; a switch for each
   of the new parts in `?ablate`). **Its measures are put off by the owner** (2026-12-06, docs/BACKLOG.md): nothing
   yet says what phases 4 and 5 cost in Floorp and Edge. The legal page is unchanged: nothing new is kept or shown.

Constraints throughout:
- Every animation on the frame clock (`onBeat`), held to the player's limit.
- Every layer boxed to what it holds.
- The graphics card first, the SVG fallback kept.
- `npm run check` passing.
- The weather the same for every player at the same moment.

**The clouds as the time is moved by hand** (the owner, 2026-12-06: "If I move the time slider too fast, the clouds stops
moving"). Moved slowly, they raced by accident: each step of the slider threw away a picture drawn up to a second ahead,
but kept how far the wind had carried them in it; moved at every frame, no picture was drawn ahead, and they went at the
wind's own crawl. Now (`web/src/lib/rush.ts`) what is thrown away is taken back, and they go on, or back, with the time moved
(their shapes a third of it), at most 160 px/s overhead however fast it is moved, slowing down within a second of being let
go; another moment picked at once (a click, another day) leaves them where they are. What hangs among the mountains goes
along. The viewer's faster paces move them so too.

## The owner's decisions (2026-12-05)

1. **Year length**: each planet its own, by seed: from about 8 hours to about 5 weeks of real time (a planet can
   go round its star in 8 hours, another in 5 weeks).
2. **Seasonal looks**: forests, taiga, tundra and savanna go through their seasons over the year. The manual pick
   of a season goes: the season comes from the year, which new sliders control (its length, the planet's tilt,
   the time of year). Biomes whose looks are not seasons (canyon, mangroves...) keep their pick.
3. **Gas giant moons**: all of it (eclipses and their cooling, the giant's seasons, tidal heat, more aurorae).
4. **Order**: phases 1 to 5 in turn (each still with its OK; the owner's go for phase 1 came with these answers).
5. **The sun's height through the year** (the owner's note): from the planet's axial tilt and the gate's latitude:
   the sun's declination follows the year, so its daily path climbs in summer and sinks in winter, with polar
   days and nights where the latitude and the tilt make them.
6. **The low sun's shimmer** (the owner's request, 2026-12-05): the sun near the horizon flattened by refraction,
   its edges rippling and slicing in the turbulent air (as photographed at sea).
7. **Aurorae** (the owner's request, 2026-12-05): made more realistic and better looking, in phase 3 (the sky).
8. **The look of it** (2026-12-06, seeing phases 4 and 5):
   - Flat, crisp, one coherent art style: nothing photographic ("don't make it too realistic"), no flat ovals on the
     ground.
   - Water is a mirror only in a dead calm; the least wind ruffles it. A hurricane blows the puddles away, as a faint
     low mist, and none fills again until the wind has calmed down.
   - The wind on plants has attack: sudden fronts, a slow release, not springy.
   - A wide sun's glow fits the sky's colours.
   - Clouds move only with the wind and change gently. Towers as in the owner's photographs: a broad heaped skirt, a
     waist, a swelling leaning head, one side white and the other blue-grey, flat tops flaring into anvils. Bases
     uneven and soft, never straight cuts.

## The gusts seen in what falls (done 2026-12-07, for the owner to look at)

The owner: "the falling rain, hail and snow visuals should also convey these gusts visually, right now everything on the screen follow the
same direction and changes at the same time". One gust's number slanted every drop of the view at once.
- A gust is a front (`web/src/lib/gusts.ts`): it reaches the side the wind blows from first and crosses the view in one to three seconds, the
  near drops sooner than the far ones; its edge is uneven, the air aloft a little ahead, small eddies tumble in it, each layer of drops a little apart.
- As it comes the drops lean more, go faster and streak longer, and gather into a sheet; in a downpour a pale curtain crosses with it. Behind it
  they are fewer and steeper. Splashes come and go with it. Next to nothing in a light air.
- The gusts are the sound's and the plants' own (shared `gustFactor`), a few seconds of them past and to come given to the drops' shader
  (`lib/glDrops.ts`), which takes at each place the moment that is there. Still at set slants, never turned.
- Cost (GTX 980, 1920 × 1080, a ×5 storm with hail): the drops about 1.5 ms a frame on the card, 1.1 to 1.4 before. Looked at in Edge without a window.
- Lighter (2026-12-08, the owner: "my gpu is heating up"): each drop is a small quad of its own (`lib/glDrops.ts`); before, every pixel of the view asked which of eight drops it
  was in, five times a frame. On P4G-881 in its storm (RTX 4060 Ti, 2560 × 1310): the drops 2.55 ms a frame, now 0.5; the whole scene 4.7 ms, now 2.8 (5.5, now 3.1 with the gate open). The same picture,
  compared pixel by pixel in eight weathers: drops are no longer cut in two where a gust's edge crosses them.
- With it the ground lit by the gate, drawn only where its light falls (`castBox`, lib/glLand.ts `Cast.within`): a calm night with the gate open 2.9 ms a frame, now 2.0. The event horizon's own shader is 0.2 ms.

## Squalls (done 2026-12-07, for the owner to look at)

The owner, of a ×5 storm: "not scary, not impressive enough, and the gusts need to be more obvious, both in sound and visuals". A violent world's storm (a mean
wind past 24 m/s, where no ordinary world's goes) strikes in squalls (shared `squallsBetween`, `gustIntensity`; docs/SOUND_PLAN.md says what they sound like):
- As its front crosses the air pales, with no edge to it; while it blows the rain is far denser, a mist of fine threads driven flat (`DropsLook.whips`), its drops no bigger (first long white
  streaks and a curtain; the owner: "these gusts are still too visible and with big raindrops, raindrops shouldn't be bigger, just denser, and the gusts should fade in a little bit more"). More spray comes off the ground.
- Raindrops everywhere are thinner and fainter, a pixel or so wide (the owner: "more thin and realistic, right now they're too big and bright").
- What grows there would be held flat by such a wind, no gust showing: it gives in each squall and gets up between two (`lib/sway.ts` `stands`), thrown farther
  than by any gale, its crown streaming downwind (`thrown`).
- What the storm tears loose flies past (`lib/debris.ts`, `lib/glDebris.ts`): fronds, leaves, twigs, straw or grit by what is there; some thirty at once in a squall, hardly any in a lull.
- The rain and the spray show at night, torn white.
- Its lightning is nearer and strikes the ground more; the 900 ms between two flashes kept.

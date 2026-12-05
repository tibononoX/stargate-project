# The weather engine, rebuilt (proposed 2026-12-05, waiting for the owner's OK)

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
   - **Left for later phases**: the eclipse's cooling and the tidal heat's steam and ash (phase 2, the weather);
     a crossfade between season looks (the look switches when the season turns; phase 5, the ground).
2. **The weather systems**: **done 2026-12-05** (`packages/shared/src/weather.ts`, tests in `test/weather.test.ts`;
   the clouds' kinds in `web/src/lib/clouds.ts`).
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
3. **The sky's layers**: decks and fields, the overcast to the horizon, the new kinds, the richer tones, the sunset
   undersides; the graphics card first, then the SVG fallback; a pixel comparison; the bench.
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
4. **Clouds among the ranges**: the interleaving with the land, caps, valley fog, rain shafts, cloud shadows; the
   bench.
5. **What falls and the ground**: slanted rain, showers, sleet and hail; seasonal snow and leaves; fog in depth.
6. **The bench and the docs**: every biome's year in a minute on the day/night bench (a `?year` mode); the frame
   rate held at the limit in Floorp and Edge; CLAUDE.md, this plan's figures; the legal page untouched unless
   something new is kept or shown (nothing planned).

Constraints throughout:
- Every animation on the frame clock (`onBeat`), held to the player's limit.
- Every layer boxed to what it holds.
- The graphics card first, the SVG fallback kept.
- `npm run check` passing.
- The weather the same for every player at the same moment.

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

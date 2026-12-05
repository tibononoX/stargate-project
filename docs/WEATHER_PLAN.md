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
2. **The weather systems** (in `shared`): pressure waves, fronts, the day's convection, fog, what falls, the wind;
   the layers' cover and kinds; today's `Weather` kept from it so nothing visible breaks yet.
   - Tests: no jumps from one second to the next, every player the same, and each biome's climate over a simulated
     year matching its targets (rain days, storms, fog, snow by season). Those targets are written into the plan
     first.
3. **The sky's layers**: decks and fields, the overcast to the horizon, the new kinds, the richer tones, the sunset
   undersides; the graphics card first, then the SVG fallback; a pixel comparison; the bench.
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

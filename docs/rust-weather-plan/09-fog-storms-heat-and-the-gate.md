# 09. Fog, dust and heat, storms and lightning, the gate in weather, other worlds

Part of [RUST_WEATHER_PLAN](../RUST_WEATHER_PLAN.md). The rest of the weather drawn: what veils the air, what a storm shows, the Stargate's own places, and worlds unlike
the Earth; wind, rain and snow are [part 08](08-wind-rain-snow-and-what-lies.md), the clouds [part 07](07-clouds-drawn.md). Sources `[W…]` in [part 14](14-sources.md);
costs on the owner's card are **estimates until measured in the game's window**.

## What others measured

| Who | How | Measured |
|---|---|---|
| **Fog in cells on the view** (Wronski 2014, Frostbite, Unreal) [W104, W103, W123] | A volume of 160 × 90 × 64 cells over the nearest 50 to 128 m, lit by the sun's shadows and the lamps, read by everything in it | some 1.1 ms on an Xbox One; Unreal 1 ms on a PS4, 3 ms on a GTX 970 at its highest |
| **Red Dead Redemption 2** [W74] | Fog cells to 160 m, their smoothing over frames moved by the wind; a fog map (start height, fall-off, density) by weather and hour; each strike of lightning a light in every sample | the volumes 0.9 ms on a PS4 |
| **Quilez's fog** [W124] | Fog thinning with height, summed along each way in closed form | one division more than plain fog |

## 1. Fog, mist, haze, dust, ash

- **The same medium as our air**: the weather's fog, haze, dust and ash by place in the air's sums (`mistAlong`, `airAt`, `airWhole`, `mistVeil`) in place of the
  gate's `u_mist` and `u_mistEye` (`u_mistFog` and `u_mistDust` stay the light the fog and dust send back, lit by place), from the map (how far one sees, and what veils it) and its windows; the processor's own, for the sight and the sound, by the
  same rule (law 4). Within 5 km of the gate the eye still takes the gate's sky (`a-sky-at-an-hour.md`): it must be the place's then.
- **Two levels**: always, a fog by height of the place's own kind (its top, its fall-off, its density), folded into the near air: a few instructions a pixel
  [W124]. **Only when light in it shows** (shafts in a misty wood, a flash, the gate's glow or a lamp in fog, a blizzard, a dust storm): cells on the view,
  160 × 90 × 64 over the nearest 100 to 160 m, lit by the suns, the clouds' shade and the lamps near, their far end giving way to the air's picture [W104, W74]. Where no lamp or shaft shows they give exactly the fog by height, so switching them on adds only
  the light near, faded in over frames, and changes nothing else.
- **Fog from above**: valley and radiation fog end flat at the inversion, clear air above: from a hill or the jumper a white sea filling the valleys, its shore
  the land's line at that height, the peaks' shadows across it at dawn; from orbit a flat sheet in the land's colour.
- **Haze by the weather**: swelling in damp spells (steeply over some 80 % damp), washed out behind a cold front, the clearest air of the cycle [M].
- **A whiteout**: as much light from below as from above, no shadows, the horizon lost [W132]. **The breath** and the steam of springs seen in cold damp air.
- **Dust**, a matter of its own: the ground's mineral colour, absorbing, with a strong forward glow (on a dusty world the sunset is blue round the sun). **A dust
  storm** a wall up to some 2 km high and 100 km wide coming at up to 70 km/h [W50, W134], its rolling front billowed, dark ochre inside, a brown arc from orbit,
  drawn by the clouds' march with dust in place of water (no game's way of drawing one was found [W160]); **dust devils** as tall leaning turning columns, their dark tracks seen from orbit on dry worlds.
- **Ash and smoke**: from live volcanoes a plume as high as the eruption is strong [W165], carried by the wind aloft (seen from orbit), lightning in it, lava
  lighting it and the cloud bases at night; ash greying the land and the snow downwind; a red sun through it.
- **What hides is not drawn**: past where fog, rain, snow, dust or ash let through under 1 % (some 1.5 times how far one sees: 4.6 extinction lengths, how far one sees being 3), the land, the woods and what
  stands are left out (the sight), **which pays back much of the weather's cost** in bad weather.

## 2. Heat

**Shimmer** over hot ground and lava at midday; **the desert's mirage**, the sky mirrored as water a fraction of a degree under the horizon over flat hot ground;
**looming** over cold seas and ice [W159]. From the ground's warmth over the air's, which the weather gives: none at night, under cloud or in a strong wind. On the
game's beat, under the comfort slider.

## 3. Storms and lightning

- **Where and when** from the model (part 04): each flash a hashed event of its live cell, thinned there so that no two in neighbouring regions are within
  900 ms, the same for every player; three in four stay in the cloud [W129]; a common storm flashes 1 to 10 times a minute, a severe one over 60.
- **The bolt**: a branching walk (some 16° between segments, branching more near the ground [W113]) seeded by its flash, made on a worker before it shows; its main channel brightest;
  bright ribbons into the glow. **Its light**: the cloud lit from inside (part 07), the land, the fog and the rain by a light at the bolt for the flash, the
  sky's light raised with it: no light from nowhere; never the eye's metering.
- **Our rule over nature**: a real flash has 3 to 5 strokes some 60 ms apart [W129]; **ours rises once and falls once, its strokes merged**; two that brighten
  much of the view are never within 900 ms (LOOK_RULES), stricter than the broadcasters' and consoles' three a second over a quarter or a fifth of the screen
  [W130, W131, W170]; a long storm's flashes are held in brightness, not only spaced. **A frame test** holds it: the toned picture's brightness, by windows of a
  tenth of the view, through a night storm, the kawoosh and the tunnel. **A "fewer flashes" setting** keeps the bolt and drops the view's brightening.
- **From afar and from orbit**: a flash lights a patch of cloud (some 450 km² for 0.3 s [W155]), far storms light their tops on the horizon with no thunder
  heard; whether the 900 ms rule thins these small ones too is the owner's ([part 13](13-questions.md)).
- **A storm's own shapes**: the shelf on its gust front, rain shafts and virga, mammatus under the anvil (part 07); a tropical cyclone's eye and bands near; a
  squall line's dark wall.
- **Vortices**: tornadoes, rare children of the strongest storms; waterspouts over warm shallow seas, mostly in fair weather (50 to 500 a year round the Florida
  Keys [W163]); dust devils on hot dry ground. Twisted tapering columns in the march, with a foot of spray or dust, as rare seeded events of the cells [W164].

## 4. The gate in weather

The game's first sight of every world. **The owner's word first** ([part 13](13-questions.md), 11): rain on the event horizon changes its look.

- **The event horizon** is calm, rings only where something touches it (LOOK_RULES): the rain, hail and snow that strike its face (the share that slants onto it)
  ring it as a puddle is ringed, steady rain a texture of rings, and pass into it: no splash, nothing wet behind it. The kawoosh clears what falls through it.
- **The ring and the DHD** shelter the ground in the rain's depth picture, take wet and snow on their upper faces and ice in a freeze (part 08); the horizon's and
  the kawoosh's light lights the rain, the snow and the fog round them; at night the open gate shines in the wet ground and the puddles before it.
- **The cave's shaft** dims to the sky's light under cloud (LOOK_RULES), rain and snow falling down it, the storm heard through it; **a gate under the sea** sees an
  overcast's dimness and a storm's swell from below and hears the rain on the surface (part 10).
- **The jumper**: mist or frost inside the glass when cold and damp, ice in a cold cloud, lightning striking it, flying blind in cloud (part 13, 6).

## 5. On other worlds

- **What condenses**: water (droplets, ice below some −40 °C), methane on a world as cold as Titan, the air's own carbon dioxide at the poles of a thin cold one;
  dust where nothing condenses; nothing without air. Its numbers (density, surface tension, index, heat of melting and boiling) in `World_`.
- **Drops by the world**: the largest drop that holds together grows as `g^−½` [W37]; speeds as `√(g ρ_drop D / ρ_air)`: on a light world with thick air, big
  slow drops (a Titan's methane drops up to some 9.5 mm, falling at some 1.6 m/s [S]: rain as slow as snow); on a heavy one with thin air, small fast ones.
- **Each kind its seasons** [W171, W172]: a methane world's rain rare and near its equinoxes, its summer pole clouded, deserts between; a thin world's dust season
  when nearest its star, a global storm every few of its years (a regime with a long step), its snow evaporating before the ground, its air's own snow over the
  winter pole; a thick world's deck over all, its star never seen from the ground, its rain dried far above it.
- **Bows by the liquid's own index**: water's at 42° and 51°; methane's (index 1.29) some 49°, its second inside the first, never placed by hand [D].
- **A giant's moon**: the eclipse each day of its orbit, cooling the air by a few degrees, stilling the wind and killing the cumulus, then dew, frost or fog where
  the air was near saturation [W173]. **The giant itself**, seen from its moons over a sixth of the sky: its bands' ragged edges, its storms drifting, belts
  slipping against each other, lightning on its night side, all seeded and turning with the moment [W161, W162].

## What it costs

| Piece, at 2560 × 1440 | Fair | Fog or rain | Storm, blizzard, dust |
|---|---|---|---|
| Fog by height, haze | 0.03 | 0.03 | 0.03 |
| Fog cells, only when light shows in them | 0 | 0 or 0.2 to 0.4 | 0.3 to 0.6 |
| Heat's shimmer, where it is | 0 to 0.05 | 0 | 0 |
| Lightning, during a flash | 0 | 0 | 0.1 to 0.3 |
| **In all, on the card** | **0.03 to 0.08 ms** | **0.03 to 0.43** | **0.43 to 0.93** |

A dust wall and a vortex are drawn by the clouds' march (part 07). **What goes first**: the fog cells' slices and reach, off when nothing lights the fog.

## How it is held

- The processor's fog the card's (law 4); what fog, rain and dust hide is not drawn, and the saving is timed.
- A flash rises once and falls once; the frame test finds no window of the view brightening twice within 900 ms over a quarter of it, nor regular bands of rain.
- The event horizon rings only where something touches it; nothing passes through to wet what is behind it.
- Each world's bows, drops and seasons from its own numbers: none placed by hand.

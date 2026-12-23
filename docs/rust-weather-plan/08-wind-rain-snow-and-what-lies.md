# 08. Wind, rain, snow and hail, and what lies after them

Part of [RUST_WEATHER_PLAN](../RUST_WEATHER_PLAN.md). How games draw them, measured, and what this plan proposes; fog, storms, heat and the gate in weather are
[part 09](09-fog-storms-heat-and-the-gate.md), the clouds [part 07](07-clouds-drawn.md), the sound [part 10](10-sound.md). Sources `[W…]` in [part 14](14-sources.md);
costs on the owner's card are **estimates until measured in the game's window**.

## What others measured

| Who | How | Measured |
|---|---|---|
| **Remember Me** (Lagarde) [W118] | Rain as four layers of streaks scrolled on a half-cone round the eye, their depth tested softly against the scene's; a map of the rain's depth seen from above, 256² over 20 m, so none falls under cover; splashes, drops on the lens, ripples from a texture of rings in four layers | all its rain some 2.8 ms on a PlayStation 3, **the same at any rate** |
| **Assassin's Creed IV** (Wronski) [W121] | Drops moved in compute in 3 × 3 clusters round the eye, started where a coarse map from above says rain falls, turned into splashes of six drops where they meet the depth | up to 20 ms until drawn by instancing from the vertex stage in place of a geometry stage |
| **NVIDIA, 2007** (Tariq) [W120] | Streaks textured by the light's way to the drop, from Garg and Nayar's measured streaks, so that they answer to the sun and the lamps | a million drops: 3.9 ms moved, 7.9 drawn, on a 2006 card |
| **Lagarde's wet ground** [W118] | Darker and glossier by how porous the ground is; puddles flat, with water's gloss; ripples where water lies | a few instructions and two reads; ripples 0.14 ms on a PlayStation 3 |
| **Ghost of Tsushima** [W76] | One wind for the world; gusts as two noises scrolled along it; small whirls summed; grass, trees, cloth and particles all read it; no fluid | no figure |
| **Crysis, SpeedTree** [W125, W126] | A plant's main bend (pivoting on its foot as on a sphere) and a detail bend from its corners' colours; gusts with a rise, a fall and a time to answer | a few instructions a corner |

## What the eye sees of rain

A drop shows the light of some 165° round it and loses 6 % of it: **brighter than what it hides, and the same over any background**. One under a pixel crosses it
in about a millisecond, so in a frame it is a **faint streak, its colour the mean of the light round it, its opacity a few % within some 2.5 m and falling with the
distance past it (under 1 % at 10 m)** (Garg and Nayar [W119]). At 2560 × 1440 and a 60° view a 2 mm drop is wider than a pixel only within some 2.5 m [D].

| Rain, mm/h | Drops over 1 mm in view within 10 m | How far one sees |
|---|---|---|
| 1 (light) | 25,000 | some 8 km |
| 10 (heavy) | 200,000 | 1.9 km |
| 50 (violent) | 580,000 | 0.7 km |
| 100 | 850,000 | 0.45 km |

From Marshall and Palmer's sizes [W122] and geometric optics, how far one sees counted as the meteorologists count it (where a dark thing keeps 5 % of its
contrast) [D]; at 10 mm/h some 4,200 drops strike a m² a second, 1,300 of them over 1 mm [D]. Snow: some 300,000 flakes of 5 mm within 10 m at 1 mm of water an hour, each seen as a flake only within some 6 m (12 m for large ones) [D]:
**snow is where drops cost most**.

## The design

### 1. One wind, read by everything

- **The wind at a place** is the model's (part 04): its mean and way at 10 m and aloft from the systems and the land, its turbulence by the ground's roughness.
  **Its gusts** are a function of the place and real time (the moment's scale): patches across the wind carried downwind, waves over a field some eight times
  the shear's depth apart, moving at some 1.8 times the wind at the plants' tops [W127]; **each front rising fast and letting go slowly** (LOOK_RULES); the same
  for every player.
- **Shaped by the land** [M]: faster over ridges and hilltops (some 1.6 times the height over the length for a long ridge), sheltered in the lee and for some 5 to
  10 tree heights behind a wood's edge, channelled along valleys.
- **The five winds become this one** (part 01): the grass's constant, the sound's `seed % 360`, the sea glint's fixed belts (4, 6 and 10 m/s) and the rules'
  unused `wind_at` go; the climate's `Winds::at` (a way with no speed, used today only while the map is made), given a speed by its belts and made a rule
  both sides run, becomes the wind under the weather's.
- **Grass**: `u_wind`, read by the blades', cards' and tufts' corners as now, from the weather.
- **Trees sway**, new (**built on 2026-12-23 by the plant maker**, [its part 21](../plant-maker-plan/21-the-wind.md): every kind by how supple it is, far pictures as a whole to 170 m, what sways telling the smoothing; shadows stay still; (the check of 2026-12-23, [part 18](18-the-check-of-2026-12-23.md))): the crown bending on its foot, slow and over-damped, never springy; branches and leaves by their height in the crown and distance from the
  trunk, from the made tree; **both drawings of a tree, `early`'s depth and `trees`' light, sway alike**, or the cut-outs tear, and the smoothing over
  frames is told what moved by itself (one more picture read by `smooth`, `smooth-edges.md`:31), or swaying crowns smear. Their shadows stay as the sun's maps
  drew them (made again only when old, the far one some 2 ms a drawing), near ones shifted by the crown's sway where they are read, if it shows. Far trees lean and pale with a gust (their undersides shown); past where a sway is under half a pixel (0.3 m at some 750 m, 1 m at 2.5 km [D])
  nothing moves.
- **Water is a work of its own**, later (the owner, 2026-12-22: "Waves and water will be a work of its own later on"): the sea's, the lakes' and the rivers' answer to
  the wind and the rain is drawn there, from the weather's wind and rain: roughness and ripples, whitecaps (their share of the sea `3.84 × 10⁻⁶ U^3.41`: 0.5 % at
  8 m/s, 4 % at 15 [W128]), foam, spray, rain's rings, the sheen dulled, the surf, a swell reaching a coast a day or two before its storm (a 15 s swell runs some
  1,000 km a day [D]), a storm sea's outline. The weather moves no mesh of the land or the sea; only the plants bend. The far glint reads the one wind from weather 1, dimmed under the clouds' shade (weather 5).
- **Dust, sand and snow lifted** past their thresholds (sand some 5 to 7 m/s at 10 m [M]; dry snow 4 to 11, wet 7 to 14 [W133, M]): drifting below the eye, blowing
  above it [W26]; streaming ankle-high over loose ground in the gusts.
- **Debris** where the look needs it (the owner, 2026-12-22): what the place's own plants shed and its ground holds loose, by its cover and season (none off
  bare rock, dry leaves in an autumn wood), raised where the wind passes its threshold (dust and loose litter from some 5.5 m/s, twigs broken off from 17.2
  [W48]), carried and set down by the gusts' own field, thinned with distance; heard where it strikes (part 10). The 2D game's storm debris gave the idea; none
  of its kinds, numbers or lists are carried over.
- **The body**: wind on the jumper and the walker is the sim's to work out (law 5), the same for all, its turbulence from the same field; later, as weather 15, a phase
  of its own ([part 13](13-questions.md), 6).

### 2. What falls

- **Near, drops and flakes**: a pool moved in compute in 3 × 3 × 2 cells round the eye, only the cells in view drawn, by instancing (Assassin's Creed IV's
  lesson). Counts from the rate and the sizes (table above); speeds by size (rain 2 to 9 m/s; snow's flakes some 1 m/s; graupel 2 to 3; hail some 9 m/s at 1 cm,
  20 at 5 cm [W35, W36, W38]); slant from the wind and its gusts (a 2 mm drop leans 17° in 2 m/s, 51° in 8; snow 63° and 83° [D]); sheets in the gusts. **Rain
  within some 10 m, snow within 8 to 10**: a blizzard's flakes out to 20 m would be two to four million [D]; past them, the layers.
- **How each shows**: rain a streak of the light round it; snow soft flakes, tumbling slowly, lit as the lying snow is; hail white and fast, bouncing once or
  twice off hard ground; sleet bouncing; freezing rain as rain, then glaze where it lands.
- **Lit by what shines near**: the sky's light, and the lamps: the gate's lights and its horizon, the kawoosh, the jumper's lamps, the walker's torch, lava,
  fires. On a moonless night rain shows only where they light it: no light from nowhere.
- **At flight speed**: drops started ahead along the way, their streaks drawn by their speed against the eye's (snow a rush of specks), their number by the
  volume swept; drops and hail striking the canopy at the airspeed.
- **Farther, layers**: two or three layers of streaks scrolled on a cone round the eye, their depth tested softly against the scene's (Remember Me): one cost
  at any rate, never in regular bands over much of the view.
- **One mean for the three**: the drops, the layers and the veil take from the light what a metre of rain takes, so none pops where one gives way to the next.
- **Farther still, the veil**: rain, snow and hail thicken the air in our air's own sums (`mistAlong`, `airWhole`, `mistVeil`), as far as one sees by the table;
  the far land goes grey behind a downpour; seen from afar, the rain under a storm is a slanting shaft hanging from its base (part 07).
- **None under cover**: a picture of the rain's depth, 512² seen along the rain's way over some 64 m, drawn again when the eye has moved 8 m or the rain's way
  has turned some 5° (as the suns' maps are kept). It starts and stops drops, places splashes, **keeps the ground under trees and roofs dry**, and none falls in
  the jumper's cabin, the gate room or a cave but down its shaft of light; crowns let a share through, and drip big drops after the rain.
- **Splashes** where drops meet the depth: a small burst on what was hit, rings on puddles (on lakes, rivers and the sea, the water's own work). **Drops on glass only**, never on a lens (never photographic): on the
  jumper's canopy, held, merging, running back with the air's speed; none in a vacuum or under cover.
- **In our frame**: seven programs already blend (the jumper's panes, the gate's lines, the kawoosh's sheet laid in, the shafts); the drops go into a picture of
  their own laid in as the kawoosh's is, and their pixels are marked so the smoothing counts the new frame for more (`smooth-edges.md`:31), or the thin streaks
  shimmer and vanish; their cells in the sight's `ASKS`, each asking `sight.shows`. **Ready before it is seen**: the pool is filled while the tunnel or the world made ahead hides it (part 07).

### 3. What lies, drawn

**How the ground itself looks under what lies is [the ground's plan](../rust-plan/20-the-ground.md)'s since 2026-12-23** (its [part 4](../rust-plan/20-the-ground/04-the-design.md), its steps G6, G8
and G9): each kind's own darkening and gloss, where its puddles stand, mud, frost on it, cracks, salt. The first two points below are kept as what was found
for it; the rest (what stands, the snow, the rivers and lakes, from orbit) stays the weather's.

- **Wet ground** darker and glossier by how porous it is (soil and sand much, rock and ice little) [W118], **laid on where the near rings are read**, every beat,
  from the ground's memory (part 05): the rings keep the ground's own colour and are never painted again for what changes within a day (painting all six again takes some 24
  frames, so the ground would darken in sweeps); far, in the land's colour from the ground's picture.
- **Puddles** where the parallax's height lies under a water level that rises and falls with the ground's water (part 05): flat, water's own gloss, the sky with
  its clouds in them (part 07), ringed by the rain within some 30 m, ruffled by the wind; **no mesh moved**; past a hurricane's wind blown off as a faint low mist, none filling again until
  it calms (LOOK_RULES).
- **On everything that stands** (what falls on it; what comes up from its ground onto it, splash, dust and what the wind heaps at its foot, is [the ground's plan, part 8](../rust-plan/20-the-ground/08-what-stands-and-what-crosses.md)): bark, leaves, stone, the ring, the DHD, the jumper and the walker darker and glossier in rain by their porosity, wet first on the
  windward side, drying unevenly; fresh snow on crowns and boughs (a spruce wood holds some 20 to 45 mm of water of it [W157, D]), bowing them, shaken off by
  gusts, gone in days by wind and warmth; snow on the ring's top, the DHD, the jumper, rocks; hoarfrost on grass and leaf edges after a clear night, rime
  feathers on the windward side in freezing fog, glaze and icicles after freezing rain, branches bowed. The same share by exposure that keeps the ground dry under
  cover [W156]. **At every distance**: the far cards, pictures and crowns' colour take it too, or they pop.
- **Snow on the ground**: the climate's old snow under the weather's last two to three weeks of falls and melts (part 05), whitening gradually as it falls, drifted in the
  lee. **Hail** lying minutes to an hour, white pellets by parallax.
- **Rivers and lakes** are the water's own work too (the owner, 2026-12-22), drawn from the ground's memory (part 05), which the weather keeps: after heavy rain
  the near river rises, browns and runs louder for days (its basin's rain); a desert's dry bed runs in a flash flood; lake ice forms from the shores on calm cold
  nights and thickens with the cold's sum.
- **From orbit**: swaths of fresh snow, the land darker behind a front's rain, from the map.

## What it costs

| Piece, at 2560 × 1440 | Fair | Rain or snow | Storm, blizzard |
|---|---|---|---|
| The wind, read by passes already there; grass and trees bending | 0.1 to 0.2 | 0.1 to 0.2 | 0.1 to 0.2 |
| Wet ground, puddles, ripples, in the land's passes | 0 | 0.1 to 0.3 | 0.1 to 0.3 |
| The rain's depth picture, when drawn again | 0 | 0.1 to 0.2 | 0.1 to 0.2 |
| Near drops and flakes, layers, splashes, debris | 0 | 0.2 to 0.6 | 0.4 to 1 |
| **In all, on the card** | **0.1 to 0.2 ms** | **0.5 to 1.3** | **0.7 to 1.7** |

From the figures others measured, scaled to the owner's card and its 2.8 times as many pixels [D]; a cloudburst of 270 mm/h would be 1.4 million drops within
10 m. Some comes back: what rain and snow hide is not drawn (part 09), and under a deck the clouds hide the land (part 07). **What goes first** when over budget:
drops near (the layers take more), the rain's depth picture at half rate, trees' small sway past 50 m.

## How it is held

- Counts, sizes and speeds from the rules (a test sums the pool against the rate); none falls under cover, in the cabin, in a vacuum; **what falls lands under
  its cloud carried downwind over its fall** (part 04).
- What is not in view is not drawn (`every_renderer_asks_the_sight`); no world's number in the shaders; drops and gusts on the game's beat, at their real lengths.
- A gust's front rises in under a third of its fall; the grass, the trees, the sea and the sound read one wind (a test asks them all at one place).
- Wet ground dries in its time and darkens by less than a step a beat; puddles and snow move no mesh, and a hurricane leaves none; a tree's two drawings sway
  alike, the smoothing told what moved.

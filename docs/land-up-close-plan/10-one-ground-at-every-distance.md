# 10. One ground at every distance: its colour, its light, its detail, its trees and things

Part of [the land up close plan](../LAND_UP_CLOSE_PLAN.md). The owner's request, 2026-12-11, before phase 6: "let's focus on making the ground a
better quality, with better textures and smoother transitions between the far terrain and the ground you walk on. currently it's looks very
undetailed and uncoherent, you get close to a white mountain peak and you suddenly see the white transforming into brown wood color. We need LOD
coloration consistency [...] Same for trees and other assets, their placement should be coherent and at the same location, no tree or asset
visible enough on screen should disappear just because you got further away". Planned that evening; nothing started (the owner's choice, G4).

## What is wrong today

Seen in a copy of the Dev app driven from a session (desktop/ `npm run drive`, Vulkan, 1584 × 861): world 3000's wet range, its peak at
−7.2701, −41.6432 (5,685 m), neared from 8 km to 80 m with `landShot.go`. From 8 km its upper slopes are pale, near white; from 1 km and at
80 m the same slope is a dull olive brown, nearly even. Read in the code (glTrial.ts `fs`, the planet terrain's one program for all its land):

1. **Two colours.** Within `u_nearGround` (detail.ts `nearOf`: 130 to 235 m at the default 270 m) the ground is `nearGround`, beyond it
   `farLand`, crossfaded between. `farLand` lays the cover's snow (`cw0_`), the cover's bare rock (`cw1_`) and the season's snow (`snowNow_`)
   over its covers' tones; `nearGround` knows only the snow and rock lines (`linesAt`): an ice cap or a winter's snow white from afar turns to
   grass, earth and litter as one nears it. Their tones differ besides: `farLand`'s meadow is the grass's tint mixed with
   `grass × (0.8, 0.9, 0.78)` and its soil by `cw9_`, `nearGround`'s the grass × 0.86 over earth or the woods' floor, under strewn blades,
   litter and grit: their means are not the same colour, even where both have the same cover.
2. **Two lights.** The far land is lit in soft bands (three tones of `facing`, × up to 1.5 for a low sun), the ground near by plain light
   (`facing / level`, up to 1.7), crossfaded from 235 to 294 m (`ground_`), with the wash and the sky under trees switched with it.
3. **Little detail up close.** One flat colour a material, three sizes of strewn shapes (0.1 to 0.25 m) and noises; nothing between 0.5 and
   30 m but the cover's own noise; a rock wall's colour stretched down its slope; no relief of its own in the light below the finer relief's.
4. **Trees placed twice, then gone.** The near land's trees (land.ts, its pieces) and the far woods' (far.ts `treesIn`: 520 tries a 300 m
   tile, its own random) stand in different places, swapped from 225 to 262 m (forest.ts `FAR_IN`); the far ones thinner than the near woods.
   They stop at 2.1 km (far.ts `TREES_TO`), where a 20 m tree is still some 10 px tall at 1080p; beyond, `farLand`'s painted woods (`woodsAt`,
   `lumps`), whose colour is the cover's leaf tone, not the trees' own seen from there.
5. **Things only near.** Rocks, logs, bushes and flowers (things.ts) are the near land's alone: a 3 m boulder, some 11 px tall at its edge,
   is gone past 270 m.

Seen besides, not this plan's (docs/BACKLOG.md, "Seen on the way, 2026-12-11"): comb-like teeth along the wet range's crests from 8 km (fixed 2026-12-12: part 06, phase 7); the
sun's disc and glare drawn over the mountain that hides it; a row of black dashes along the horizon from 4 km up (Vulkan).

## The rules it holds to

- **R1, one colour a place.** The ground's colour at a place is one function of it (its cover, its tones, its rock and snow, the season's
  snow), the same from space to the boots: `farLand`'s, made the base. The detail up close varies round it, each layer's mean the base,
  each faded to its own mean as it shrinks under a pixel (by the pixel's size, `px`, never by metres): the far colour is the near detail's
  average by its making, not by tuning.
- **R2, one light** (G1). The land's big forms (the mesh's normal) lit in the far land's bands everywhere; its fine bumps (the finer relief's
  and the textures' own) add soft light on top, and fade with distance as their detail does: nothing switches.
- **R3, one place a thing.** Every tree, rock, log, bush and flower is placed once, on the planet's lattice (its faces' cells: parts 12
  and 13), the same whoever draws it and wherever the chart's middle is. How it is drawn changes with its size on screen
  (full, middle level, impostor, a billboard), never where it stands, nor how many stand.
- **R4, nothing seen vanishes** (G3). A thing is drawn till it is under a pixel; then its average is in the paint under it: the woods'
  paint is their trees' own colour seen from that far (the impostors' mean, their canopy's cover over the floor's), the ground's grit its
  small stones'. Trees go as far as the owner's slider says ("Trees, how far", Graphics; by default till a tree is under a pixel).
- **R5, painted in code** (G2). The ground's textures are generated on the card at load in the art style (flat, crisp, never
  photographic; docs/LOOK_RULES.md), in grey and shape alone, each world's tones laid on them as it draws: no files, nothing
  to credit, every world its own.
- **R6, its cost.** Each phase states its share and is measured against it on the owner's card (part 07's views, 1600 × 900 and
  1920 × 1080); one over its share is cut down before the next starts, as phases 0 to 5 were held.

## The phases

One at a time, each on the owner's OK; `npm run check` before each push (CLAUDE.md); each ends on its gauge and the owner's eye.

**Phase 1, one colour and one light.** The jump the owner saw gone; no new detail yet.
Builds: `nearGround` built over `farLand`'s base (cover snow, cover rock, the season's snow, the same tones), its blades, litter and grit
varying round it with their means the base's; the light of R2 in the one program (the near land's own ground, glTrial.ts `KIND.ground`, the
same); `?show=albedo` (the land's colour unlit, without its air: what the gauge reads); scripts/bench/landApproach.mjs, the same place neared
from 8 km to 20 m in the driven Dev app (`landShot.go`), the mean colour of its middle in each shot.
Checked: the approach at a snowy peak, a tree line, a meadow and a dry range, each place's mean within a small ΔE at every step (the figure
set in the phase, from the noise's own spread); the gate's meadow up close as the owner judges it; its cost (share: 0.2 ms).
**Done** (2026-12-11, the owner's OK that evening):
- *One colour* (R1). `nearGround` lays the far land's own covers (their snow, rock and soil, the season's snow, its woods only where the cover is
  woods), its meadow, its rock in bands and its lines, all worked out once a pixel for both (glTrial.ts `basesAt`); its detail round their
  mean: blades over grass by how much the strewn shapes cover (`STREWN_COVER` 0.182, `BLADE_MEAN` 0.977, measured from the shapes as the card
  draws them: test/landNear.test.ts, the mean within half a percent), drier and greener patches round the meadow's tint, grit and stones over
  rock, snow a little uneven. The brown the owner saw was the woods' floor: the near ground's woods followed their pattern above the tree line.
- *One light* (R2). The land's big forms: the patch maker's second height, as a mesh `BIG_FORMS` (70 m) apart holds it, and its slope beside
  the slope it had (terrain.ts, terrainGlsl.ts; the slopes' atlas RG32UI, a piece 17 kB more: 52 MB of pieces at the gate, 36 before). The land
  lit in the far land's bands by them everywhere, what is finer softly over them (`SOFT` 1.1, the bands' own steepness); its rock and snow by
  how steep, and its covers' sunny side, by them too. The low sun's wash 0.45 of it on all of the land (the far land had taken all of it), the
  ground's light bounced by its own colour (it had been the gate's grass's everywhere: a peak's snow in the shade came out olive).
- *Measured* (scripts/bench/landApproach.mjs, the driven Dev app, Vulkan, 1584 by 861, world 3000, 11 h): each place's colour seen straight down
  from 8 km to 25 m, ΔE from 8 km: the snowy peak 0.6 at most (before: white from afar, olive from 1 km in), the tree line 1.0, the meadow and
  the dry range within 1 from 8 km to 400 m, up to 4.3 nearer, where the 30 m read is 5 to 27 m across and catches single patches. The land
  2.0 ms a frame at the gate. Its compile on Windows' Direct3D, from scratch: the land's program 14.1 s (13.1 before), the patch maker 1.8 s
  (10.9: its heights read at one call of landAt, five copies of the relief before), B 11.5 s, all of Play in 3D's 48 s (some 47).
- *Seen, for the owner*: the shade's light was the 2D game's land light, shared out by light.ts (ambient), warm olive at this world's gate; a
  shaded snow face up close came out olive grey where the air makes it blue from afar. The owner chose the real sky's (below).
- *The shade from the sky* (the owner's request, that evening): the shade lit by the real sky's own colour over the horizon, as the eye's
  meter reads it every few beats (glSky360.ts `skyLight`: its picture's smallest copy, read back without waiting), as dark as before (the
  game's shadows, 0.44 of the light by day) and all of the land's light as before, colour by colour (light.ts `shadedBy`: the shade no
  brighter than a colour's whole, the sun's part the rest; test/cameraRig.test.ts). Seen: the peak's shaded snow blue grey up close as from
  afar, the gate's shadow on the meadow a cooler green, the dusk's shade the dusk sky's. Where the card draws no floats (no meter): as before.
  Mended 2026-12-13: under a sky of a strong colour (a yellow, a red world), the sun had been left what remained of each colour (a yellow sky's
  shade, a blue sun), so every shadow was the sky's colour as bright as the sunlit ground; a test run of 20 worlds took the gate's shadow for holes
  in the ground. Now what a shadow takes of each colour, a share of all of it, stays within 35 % of what it takes on the whole (light.ts `SHADE_HUE`):
  the shade tinted the sky's way, every colour of it darker by about as much. Worlds with skies of a pale colour unchanged. Replaced 2026-12-14 by
  the land lit by its star through its own air, the shade the sky's light itself (docs/real-sky-plan/05 phase 2): `shadedBy` gone.
- *Not done*: the planet's own colours from very high up (globeGlsl.ts `litGround`, a pixel over 300 m: a third rule; its light the near land's
  since docs/real-sky-plan/05 phase 3); the grass's blades
  (turf.ts) thinned by the woods' pattern above the tree line as before (the ground under them is right); the old ring mesh (?terrain=old)
  keeps its own light.

**Phase 2, painted textures.** Detail from 2 cm to 30 m that never tiles to the eye.
Builds: a texture array painted by the card at load (grass, earth, litter, rock, scree, snow, sand, mud; their mips made from it), its
layers in grey and shape, the cover's tones laid on at draw; three sizes of each, blended so that none repeats in sight; rock walls mapped
from the three axes where steep (no stretching); the textures' bumps lighting the ground softly (R2), fading with their mips. The far
land's program has its 16 texture units used (part 04, phase 3): the phase frees one first (two atlases merged, or the tones moved).
Checked: no tiling from 2 m to 300 m in the shots; phase 1's gauge unchanged (R1); Firefox's compile time; its cost (share: 0.4 ms).
- *Done* (2026-12-12, the owner's OK that night, painting in code rather than files their choice: "paint them in code as you say"; a viewer
  asked for). tuner/camera/groundPaint.ts: 8 materials, two variants each, 16 layers of 512 by 512 (RGBA8: brightness, height, slope two
  ways; their mips), painted by the card from the world's seed once its program is ready (15 ms for all 16 on the owner's card), each layer's
  mean read back from its smallest copy. Each place's materials' shares by its colours' own (its grass, litter, bare earth or a desert's sand,
  rock, scree where the rock lies gently, snow; the far woods' canopy untextured), the two strongest read at 1.7, 7.3 and 31 m a repeat,
  turned their own ways, the three sizes taking the two variants in turn; on walls by the planes the big forms face; each size left unread
  once a pixel is a twelfth of it, none past 1.5 m a pixel (glTrial.ts GROUND_LAY). Its brightness against its mean over the place's colour
  (R1), its slopes in the light as the finer slopes are (R2). The unit: the map's water tiles joined its land tiles' texture (glSky360.ts
  TILE_UNITS, SLOTS layers on), unit 13 freed. Mud painted, laid by no cover yet (a wetland's, the biomes to come).
  Seen on the way: shapes big against a layer (a few a repeat) are seen again in rows, whatever the sizes: each layer's shapes are eight or
  more a side, its broader variety left to the bigger sizes and the land's own noises. The hub's "Ground textures" (web/ground.html,
  tuner/ground/): every layer as painted (lit, brightness, height, repeated to show any seam), or one laid as the land lays it, in a
  cover's colour, 2 to 400 m across, any world.
- *Never repeated* (the owner's request, the same night, with a picture from 809 m up over the meadow: a grid where a size's repeat was
  some 20 pixels across). However small its shapes, a texture repeated as it is shows its repeat once that is small on screen: each size is
  laid in hexagons some half a repeat wide (2√3 rows a repeat, HEX), each its own part of the texture chosen at random, blended into its
  neighbours, the higher shapes over the lower (after Mikkelsen, "Practical real-time hex-tiling", 2022, and Heitz and Neyret, 2018); snow's
  and sand's ripples shifted along their crests alone, their rows running on (gPart). Its corners written out, nothing indexed as it runs (an
  array so indexed cost 0.2 ms more: the card kept it out of its registers); each size's bumps per size (sand's and snow's biggest hardly
  bumped: no ripples a metre and more apart) and faded where its texels are magnified (BUMP_MAGNIFIED: a zigzag along the rock's cracks up
  close). Seen then: the textures ended at 1.5 m a pixel while the biggest size was still strong, its edge seen from 300 m: they now fade
  size by size (FADES, a repeat 24 then 12 pixels across), the last read to its own end (GROUND_PX, 2.6 m).
  Measured (the Dev app, Direct3D, 1584 by 861; two loads each, ±0.2 ms from one load to another): the land at the gate 2.74 ms without
  them, 3.16 with (0.42 ms; some 0.65 at 1080p, 1.1 at 2560 by 1440: over its share of 0.4, the owner's to judge; read once without the
  hexagons, 0.25 ms; fewer reads, cheaper filtering or sizes ending sooner gained no more than 0.05: the cost is the code's own in the land's
  large program); from 1 km up 0.14 ms; all of Play in 3D's programs compiled from nothing in 13.7 s, 12.4 without them. The gauge from 8 km
  to 25 m: snowy peak 1.0 ΔE at most, tree line 1.3, meadow 3.1, dry range 2.1, the largest at 150 m and nearer where it reads a small
  patch (phase 1: 0.6, 1.0, 4.3, 3.4). Not checked: Firefox's compile time; Vulkan; the textures' look judged by the owner.
- *Fixed* (2026-12-12, with the grass, part 11): ripples at the smallest size alone (a faint weave from afar), the materials' shares in the colours' order
  (bare rock had snow's texture), a desert's ground sand's (it had grass's).
  For the biomes to come: a material is a few lines of paint; a biome's ground is its colours over these, or a new material (another two
  layers, some 2.8 MB with their mips; WebGL2 allows 256 layers); a place still reads two, whatever their number.

**Phase 3, one placement for the trees.** (Done 2026-12-12: part 12.) No tree moves, swaps or thins as one walks away.
Builds: the near land's trees taken from the lattice's cubes too, one function placing every tree (`treesIn`'s, its density the near
woods' own); the levels chosen by a tree's size on screen; the far trees' "fewer, bigger clumps the farther" gone. The worlds' trees move
once (no stored test holds them; the gate's apron kept clear as it is).
Checked: walking out from the gate and flying out at 500 m, each tree's place the same in every shot; trees a hectare the same near and far.

**Phase 4, trees till under a pixel, and the woods' paint their own.** (Done 2026-12-12: part 12.)
Builds: past the impostors, a tree as one billboard (its impostor's outline and mean colour), drawn from coarser tiles out to the reach;
the Graphics slider "Trees, how far" (the owner's request), its default till a 20 m tree is under a pixel (some 8 to 10 km at 1080p), its
"?" from the code; past the reach, the woods' paint the trees' mean as seen from there, so that the reach is not seen. The trees within
10 km are many (some millions on the whole disc, a sixth of it in view): the billboards' cost decides the default on the owner's card.
Checked: flying out and up from the gate, no woods appearing or going; the woods' colour the same either side of the reach (phase 1's
gauge); its cost at 10 km up against the land's 9.6 ms there (share: set with the owner before the phase, G6).

**Phase 5, rocks and the other things alike.** (Done 2026-12-12: part 13; what they add to the ground's mean colour 1.6 parts in 255 at most: none of them in its paint.)
Builds: rocks, boulders, logs, bushes and flowers placed on the lattice by kind and size (R3), each drawn till under a pixel (a boulder
some kilometres, a flower some tens of metres), then its share in the ground's paint (scree and grit, flowers' specks: phase 2's layers).
Checked: walking and flying out, nothing seen going; the ground's mean unchanged (R1); its cost (share: 0.3 ms).

Then phase 6 (snow, scree and avalanche paths, part 06) on this ground: its snow and scree in phase 2's layers.

## Decisions

The owner's, 2026-12-11:
- **G1, the light**: bands by the land's big forms, soft light by its fine bumps on top (R2).
- **G2, the textures**: painted in code at load, no files (R5).
- **G3, the trees' reach**: till a tree is under a pixel, with a slider for how far (R4, phase 4).
- **G4, the start**: this plan only; each phase on the owner's OK.

Left for their phases: **G5**, which texture unit phase 2 frees; **G6**, the trees' share of a frame from high up (phase 4: 1.7 ms from 1 km up, 1.4 from 6; the
slider is theirs to set it by).

## Risks

- **Phase 1 changes the ground at the gate**: its means move to the far land's. Shots before and after for the owner.
- **The trees' count to 10 km** may not fit low cards: the slider is the answer, its default set on the owner's card (five million held, 64 MB).
- **Every world's trees move** in phase 3 (they are placed anew): none is stored, the gate's apron is kept clear.
- **Texture units**: if none can be freed, phase 2's textures share one array with what is there; found at its start.

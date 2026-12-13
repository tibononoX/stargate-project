# 14. The rocks: as rock breaks, each world its own

Part of [the land up close plan](../LAND_UP_CLOSE_PLAN.md): its phase 6's first piece, built 2026-12-13 ("Let's rock!!"). Part 13 left them as they were: a rock was a ball of
80 flat triangles, its moss whole green triangles, the same in every world; beside the trees they looked plain.

## What real rocks are like

- **Broken rock** has three axes some 1 : 0.7 : 0.5 on the whole (Fujiwara 1978; basalt 0.73 and 0.50; Itokawa's boulders 0.62 to 0.7 and 0.46).
- **Each bedrock breaks its own way**: of 1,120 fallen blocks over 0.5 m (Wegner et al. 2021), basaltic lava's the roundest (axial ratio 1.73 at the median), limestones
  2.33 to 2.40, slaty gneiss 2.63, in plates; their median volumes 3.38 m³, 1.63 and 13.16, 0.08. Blocks farther down a talus cone are rounder; platy ones stop short.
- **Weather rounds a block** from its cracks inward, its corners first (worn from three sides), then its edges (from two), its faces hardly: granite's blocks end as
  round boulders (spheroidal weathering). Frost splits them instead, where the year crosses 0 °C; a hot wet climate rots and rounds them; a dry one leaves them sharp, a
  dark skin (desert varnish) on what faces the sky.
- **What grows on them**: mosses most on the side away from the sun, on tops and in hollows where the woods are wet; lichens on the sunny side, most where little else grows.
- **The Witness's rocks**: a plain block with its edges chipped reads as stone; "the perfect, minimum amount of detail"; flat faces, soft edges, colour in broad patches.
  Games cut their rocks from a convex solid with planes, the cuts' depth from ball-like to blocky.

## How they are made

`web/src/tuner/rocks/make.ts`, pure. A rock is one or a few solids of flat sides:

- **A block as cracks cut it**: three pairs of sides nearly square to one another (how far off square: its bedrock's), its lengths its bedrock's (`STYLES`: granite
  chunky, basalt the chunkiest, sandstone and limestone in beds, slate in plates, quartz in sharp splinters of a dozen sides); then some corners and edges broken off,
  a broad side split in two at a slant.
- **Its skin**: each side flat but for a narrow soft rim along its edges, where it turns into the next; along an edge its way out is the mean of its two sides' but for
  its last part before each end (or a block's upright edges came out dark at their foot).
- **Worn**: each corner drawn to the mean of those round it, again and again (a corner of the block goes first, an edge next, a side hardly), then uneven, then made as
  big as it was, so that what it stands on or against it still touches. **As it broke**: its edges drawn in a little, unevenly, its sides never quite flat.
- **Its corners told** how much light is left there (40 rays against its ground and its other pieces; finer where that changes fast, under a ledge or against a block),
  how much of an edge it is (rubbed paler), where across its beds it lies (its cracks run there).
- **Ten forms a world**, each in its bedrock's way and from its seed: worn ones (a boulder, one on its end, a low one mostly buried, two together) and broken ones (a block,
  a slab aslant, a few tumbled, and its bedrock showing: a granite tor, basalt columns, sandstone ledges, limestone blocks with gaps, slate on edge, quartz spires); two
  sorts of stones. Each fills one ball over its ground, the same in every world (`BALLS`): the shaders know its size and no world's number is in their text.
- 450 to 3,300 triangles each, some 1,000 on the whole; their far shadows' in some 50. A world's all made in a worker when its planet is made (`quarry.ts`): a third of a
  second, its grain a quarter more.

## How they are painted

`paint.ts`, the same in the 3D model viewer and in Play in 3D, near and in the far pictures: in 3D where it is on the rock, as the trees' bark is.

- Its stone in broad warmer and cooler patches, some rusty; its beds a tone each and the thin cracks it splits along, only where it is cut across them (along them,
  bands would be contour lines: marbling); granite's crystals; a lava's or limestone's pits; smooth here and rough there; its broken edges paler; its foot stained.
- **What its ground lays on it** (`GROWS`, by cover): moss on tops, in hollows and on the shaded side (the pole's, by where the eye is), as much as its ground is wet
  (none on ice or sand, the most in a jungle); lichens in round crusts, a few rust yellow, most where the light is; a desert's dark skin. Nothing living on a world that
  bears no life (shared habitability).
- **Its noises read, not worked out**: two blocks of 64³ (`grain.ts`) the card reads in a few fetches, made smaller as they are farther, so nothing glitters. A whole
  1920 by 1080 window of rock: 0.10 ms read, 0.34 worked out (the owner's card, Direct3D; the owner's idea, "parallax or other tricks if it's cheaper", 2026-12-13).
- **In the trees' light** (canopy.ts `litBy`, as their wood), its hollows darker: no longer two hard bands.

## Where each lies

- Its world's bedrock (shared `rockOf`, by where its gate stands) and its seed: no two worlds have the same rocks.
- **Worn or as it broke** by where it lies (`thingPlaces.ts` `BREAKS`, `brokenAt`; the card the same): a few broken everywhere, more the colder its year (from 9 °C down
  to 0), where it is dry, over the trees' limit and under steep slopes; never all. Then one of four by the cell's own number. The bedrock shows in nothing smaller than
  some 0.9 m (a broken block there), its beds the same way all round there, leaning half as much as its slope.
- Each other rock comes to rest a little aslant, its own way.

## What whoever walks meets

`camera/rockSolids.ts`. Before (the owner, 2026-12-13: "The rock's collision isn't right"), each rock, stump and trunk was handed to the walker as a square post,
along the chart's axes and as tall as the sky. Measured over every bedrock: a wall in thin air as much as half the rock's size off its side (tumbled blocks 0.7),
and his body up to an eighth of its size into it, at a long one's ends; never up on a low slab; what was under half a metre nothing, his legs through it.

- **Each piece of each rock where it lies**: its outline seen from above, made with the rock (make.ts `RockShape`), turned and laid as it is drawn (`laidOf`, the
  shaders' `laid` in JS); his own width (lib/character/ground.ts `RADIUS`) from its sides as they are.
- **Its top where he meets it**: a grid of how high it stands over each place, its model's. From outside, its top a little within its edge decides: a steep side stops
  him, a slab whose end is under a step (22 cm) is stepped onto, and he walks up its top, no steeper than a step's height 0.2 m ahead of him (some 48°: moves.ts
  `AHEAD`); steeper is a face, and he goes along it. Where he stands on a rock it is his ground, its steps heard on rock (hearing.ts `tellSteps`). He may jump onto a
  boulder from against it; at a run he may clear a small one.
- **Stumps and trunks** round posts of eight sides.
- The walker's rules gained outlines of their own for it (ground.ts `Solid`'s `poly`, `surface`; `edgeOf`, `topNear`; moves.ts, acts.ts, its feet and hands): boxes
  as before; a rock is no railing to vault.

## Near and far

A rock is its model to some 25 pixels across, then its picture (part 13). The pictures are painted from the models with the same paint, its stone grey; the moss is
told by how ready each place of the picture is for it, so that one picture does for every ground. Two things did not match at first: the stain at a rock's foot went by
metres in the model and by the picture's size in the picture (a low slab came out dark brown far off): now by its own height in both; and the dark skin was even on the
picture, on the sky's side of the model: now face by face in both.

## In the 3D model viewer

"The rocks" (`glRocks.ts`, `RockModel.tsx`, ?model=rocks): a world's ten forms side by side, or one; its bedrock, the ground they lie on (what grows on them), snow, another
world's.

## What it costs

The owner's card, Direct3D, 1600 by 900, ms a frame, what lies among the trees (the whole frame): at the gate 0.57 to 0.6 (7.1 to 7.5), in a meadow 0.64 (6.8 to 7.0), in
the woods 0.47 (6.1), in the desert 0.2 (6.7 to 7.0), 120 m up 0.28 (7.3 to 7.6). Before: 0.32, 0.33, 0.4, 0.25 from 120 m. Some 0.3 ms more on foot where there are
many, their triangles most of it.

## Not done, not checked

- A coarser middle level for the models, between 25 and some 100 pixels across, would win back most of that 0.3 ms.
- Walking: getting up onto a rock's edge with his hands (`mantle`) as onto a platform's; where it leans over, he can't go under it; walked in the dev app only by its tests.
- Snow on them is the season's, as before, its edge ragged: the snow's own phase is next (part 06, phase 6). Scree and the rocks of cliffs and gullies are after it.
- Rocks in the sea, in rivers, wet ones by the water; a desert's honeycomb hollows; Firefox; 1440p and 4K.

## Sources

- Fujiwara, Kamimoto and Tsukamoto 1978, impact fragments of basalt (Nature); Itokawa's boulders in Hayabusa's pictures: the axes of broken rock.
- Wegner, K. et al. 2021, *Assessing the effect of lithological setting, block characteristics and slope topography on the runout length of rockfalls*, NHESS: https://nhess.copernicus.org/preprints/nhess-2020-322/
- Spheroidal weathering: https://pubs.usgs.gov/of/2004/1007/granite.html; https://en.wikipedia.org/wiki/Spheroidal_weathering
- Mosses and lichens on boulders by aspect (Schefferville, Quebec): https://journalhosting.ucalgary.ca/index.php/arctic/article/download/64825/48739/184216; boulder mosses in Swedish woods: https://pub.epsilon.slu.se/13/
- The Witness's art (Luis Antonio): https://gamedeveloper.com/design/-i-the-witness-i-artist-reminds-us-to-keep-it-simple-stupid
- Rocks cut from a convex solid: https://tomgia.artstation.com/projects/yJk8A8; Voronoi cells eroded: https://perso.liris.cnrs.fr/egalin/Articles/2009-aperiodic.pdf

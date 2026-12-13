# 22. Made

Part of [the flora](../FLORA.md). What each kind came to, as `web/src/tuner/trees/kinds.ts` makes it and the 3D models page shows it
(`?model=flora`); the makers are [02](02-the-makers.md)'s, the plants' entries their families' parts. None stands in Play in 3D yet.

In `web/src/tuner/trees/kinds.ts`, shown on the 3D models page (`?model=flora`): each kind young, grown and old, how high (m) and its triangles in
full; every one within the sizes below (`web/test/flora.test.ts`). Young broadleaves, the larch and the young pine come from the conifer's maker; the
grown and old broadleaves from the broadleaf's, their crowns filled along their limbs (`fill`), their wood on a wider grid (`grid`); the spruce's
boughs are drawn one by one, each a stalk with a comb of hanging twigs (`arms`), as photographs of many show them.

| Kind | Young | Grown | Old |
|---|---|---|---|
| `oak` | 11.1, 2,900 | 21.3, 13,900 | 26.3, 17,700 |
| `beech` | 11.5, 3,500 | 24.0, 13,100 | 28.4, 16,200 |
| `birch` | 8.9, 2,300 | 18.2, 12,100 | 20.4, 15,600 |
| `spruce` | 8.0, 4,500 | 23.2, 14,600 | 28.5, 14,700 |
| `larch` | 8.0, 1,500 | 21.4, 7,300 | 25.5, 8,000 |
| `pine` | 8.0, 1,800 | 18.6, 10,600 | 21.4, 14,100 |
| `dwarfPine` | 1.0, 3,000 | 1.9, 4,700 | 2.5, 7,700 |
| `blossom` | 3.4, 4,000 | 6.0, 9,000 | 7.4, 14,700 |
| `acacia` | 3.1, 3,900 | 7.1, 16,300 | 9.4, 10,100 |
| `baobab` | 7.7, 4,000 | 13.8, 9,700 | 15.2, 11,200 |
| `bushTree` | 4.3, 2,900 | 8.1, 7,900 | 10.4, 8,500 |
| `giant` | 15.2, 3,700 | 46.4, 9,100 | 51.6, 11,100 |
| `canopyTree` | 16.9, 3,300 | 34.9, 9,100 | 41.4, 10,700 |
| `mossyTree` | 3.0, 4,200 | 8.8, 14,400 | 11.0, 18,500 |
| `umbrellaLeaf` | 4.2, 1,200 | 11.0, 3,900 | 13.3, 6,400 |
| `palm` | 4.9, 330 | 14.2, 410 | 19.6, 330 |
| `fanPalm` | 5.0, 300 | 13.0, 460 | 19.8, 480 |
| `treeFern` | 1.4, 350 | 4.0, 610 | 6.8, 660 |
| `bamboo` | 6.0, 2,000 | 11.8, 4,800 | 15.4, 6,400 |
| `thornBush` | 0.88, 2,400 | 2.5, 3,700 | 4.1, 4,600 |
| `greyShrub` | 0.60, 1,300 | 1.3, 1,600 | 2.3, 2,300 |
| `wandShrub` | 1.6, 620 | 3.8, 2,600 | 4.6, 3,800 |
| `saxaul` | 1.9, 680 | 4.4, 1,000 | 5.7, 1,200 |
| `columnCactus` | 2.1, 510 | 8.1, 2,300 | 13.1, 4,600 |
| `barrelCactus` | 0.37, 520 | 1.1, 740 | 1.7, 880 |
| `padCactus` | 0.63, 100 | 1.2, 540 | 2.0, 1,100 |
| `spikyRosette` | 0.48, 220 | 1.2, 260 | 5.7, 430 |
| `tussock` | 0.31, 80 | 0.61, 250 | 0.80, 350 |
| `savannaGrass`, a patch | 0.35, 1,600 | 0.73, 3,100 | 0.88, 4,000 |
| `termiteMound` | 1.1, 310 | 2.7, 610 | 4.6, 920 |
| `bush` | 0.91, 270 | 2.1, 540 | 2.9, 730 |
| `dwarfShrub`, a patch | 0.13, 340 | 0.25, 1,400 | 0.35, 2,900 |
| `fern` | 0.37, 240 | 0.64, 350 | 0.67, 410 |
| `flowerCup`, a drift | 0.18, 80 | 0.30, 540 | 0.43, 1,500 |
| `flowerSpike`, a drift | 0.56, 60 | 1.1, 280 | 1.6, 670 |
| `flowerUmbel`, a drift | 0.41, 70 | 1.0, 290 | 1.4, 700 |
| `flowerGlobe`, a drift | 0.11, 100 | 0.37, 570 | 0.75, 940 |
| `springCarpet`, a patch | 0.13, 680 | 0.26, 2,700 | 0.35, 4,000 |
| `cushion` | 0.03, 140 | 0.09, 140 | 0.13, 420 |
| `palePuff` | 0.04, 420 | 0.10, 1,400 | 0.12, 2,500 |
| `mushroom` | 0.09, 310 | 0.15, 520 | 0.17, 590 |
| `log` | 0.37, 120 | 1.1, 160 | 1.6, 170 |
| `stump` | 0.37, 130 | 0.67, 150 | 1.0, 170 |
| `snag` | 8.0, 2,000 | 15.1, 5,400 | 21.5, 6,300 |
| `glasswort`, a patch | 0.09, 460 | 0.18, 1,100 | 0.30, 2,400 |
| `bigPaddle` | 1.5, 230 | 3.8, 330 | 5.4, 370 |
| `bigHeart` | 0.60, 230 | 1.4, 260 | 2.0, 290 |
| `beachCreeper` | 0.06, 230 | 0.08, 660 | 0.11, 1,200 |
| `driftwood` | 0.31, 120 | 1.0, 210 | 1.3, 250 |
| `weedLine` | 0.06, 30 | 0.09, 90 | 0.12, 180 |
| `cottonGrass` | 0.21, 140 | 0.39, 280 | 0.55, 380 |
| `featherGrass` | 0.24, 180 | 0.48, 370 | 0.70, 500 |
| `giantRosette` | 0.96, 360 | 2.9, 620 | 4.6, 800 |
| `tumbleweed` | 0.33, 690 | 0.59, 870 | 0.85, 970 |
| `olive` | 3.4, 4,000 | 6.2, 11,800 | 7.2, 14,900 |
| `stonePine` | 4.6, 4,300 | 14.6, 8,600 | 19.5, 9,400 |
| `cypress` | 5.6, 660 | 19.6, 2,400 | 25.6, 4,700 |
| `laurel` | 5.4, 3,900 | 13.5, 10,700 | 18.1, 12,300 |
| `gum` | 8.3, 4,100 | 27.7, 7,900 | 38.7, 10,400 |
| `giantFir` | 11.4, 2,800 | 53.6, 11,400 | 71.5, 15,000 |
| `mossMaple` | 5.8, 4,300 | 16.8, 9,800 | 22.2, 12,100 |
| `heather` | 0.13, 560 | 0.32, 1,900 | 0.45, 3,200 |
| `gorse` | 0.75, 310 | 1.3, 660 | 2.3, 860 |
| `bracken`, a patch | 0.53, 180 | 1.1, 560 | 1.5, 970 |
| `flowerBush` | 1.3, 360 | 2.9, 740 | 3.7, 930 |
| `willow` | 4.7, 2,500 | 15.9, 12,200 | 21.0, 15,100 |
| `poplar` | 7.5, 590 | 25.5, 5,200 | 31.5, 7,600 |
| `swampCypress` | 7.6, 1,900 | 27.4, 9,500 | 33.2, 12,800 |
| `mangrove` | 2.4, 1,700 | 9.0, 8,400 | 11.1, 13,700 |
| `lilyPad`, a raft | 0.06, 20 | 0.08, 70 | 0.08, 130 |
| `reed`, a clump | 1.3, 430 | 2.8, 1,300 | 3.6, 2,100 |
| `cattail`, a clump | 0.96, 130 | 2.1, 320 | 2.7, 500 |
| `papyrus`, a clump | 1.5, 360 | 3.9, 1,100 | 4.9, 1,700 |
| `tamarisk` | 1.5, 1,100 | 3.7, 1,900 | 5.6, 2,000 |
| `iris` | 0.51, 60 | 1.0, 250 | 1.4, 520 |
| `pencilRoots`, a ring | 0.12, 180 | 0.18, 900 | 0.23, 2,100 |
| `matStone`, a group | 0.24, 480 | 0.48, 670 | 1.1, 1,100 |
| `meadowGrass`, a patch 3 m across | 0.17, 1,100 | 0.47, 4,100 | 0.69, 4,600 |
| `woodGrass`, a patch | 0.12, 180 | 0.21, 420 | 0.26, 540 |
| `woodlandGrass`, a patch | 0.35, 1,200 | 0.65, 4,000 | 1.00, 4,500 |
| `alpineTurf`, a patch 1.5 m across | 0.06, 2,300 | 0.12, 7,800 | 0.18, 8,600 |
| `steppeGrass`, a patch | 0.25, 760 | 0.55, 1,900 | 0.80, 2,200 |
| `coldSteppeGrass`, a patch | 0.06, 420 | 0.10, 900 | 0.14, 1,000 |
| `gladeGrass`, a patch | 0.45, 1,400 | 0.75, 3,200 | 1.0, 3,600 |
| `dryGrass`, a patch | 0.12, 610 | 0.22, 2,100 | 0.32, 2,400 |
| `heathGrass`, a patch | 0.16, 420 | 0.25, 900 | 0.34, 1,000 |
| `cliffTurf`, a patch 1.5 m across | 0.04, 2,500 | 0.06, 6,600 | 0.08, 7,200 |
| `wetGrass`, a patch | 0.40, 1,900 | 0.70, 6,000 | 0.92, 6,700 |
| `saltGrass`, a patch | 0.30, 1,800 | 0.55, 4,100 | 0.80, 4,400 |

Their year: each leaf card has a number of its own; a season keeps the cards under its share and tints them between two tones, so leaves turn and
fall, oaks and beeches keeping a few dead ones; bare twigs in winter; the blossoming tree flowers in spring, red berries in autumn. The savanna's
go by the rains: the umbrella thorn flowers with the first rain, nearly bare at the end of the dry, the baobab bare some eight months, the bush
tree's new leaves red; the jungle's evergreen, the giant bare a few weeks in flower, bamboo yellowing in the long dry; the deserts' flowers and
fruit on buds of their own (a cactus's, an agave's mast, grass heads), grass gold then straw, its dead blades the same all year. Seen near and
far: in full, at the middle level, and as impostors baked for each season.

**Nine leaves a card** (the owner, 2026-12-13: one big leaf a card looked too big beside a man; leaves of their real size then too small, the crown
too thin, and dear): a broadleaf's card is a twig with four pairs of leaves and one at its end, each a third of the card long (an oak's ~25 cm),
as full as one big leaf was; a pixel tests five leaves. The larch's tufts are ten to a twig, the pine's needles three brushes.

- **Raising today's four is not scaling them**: twice as high, they keep the crowns they have, 8 to 13 m wide, and gain trunk. Tried, with their
  numbers: [06](06-woods-the-trees.md).
- Their crowns still sit too high: the maker's limbs leave the trunk from 0.7 of its height up; let them from half, for a deep crown.
- Low plants vary the same way, 0.7 to 1.3 of their size, in drifts of one age.

**The low plants** (phase 2, 2026-12-13): the bush's stems arch from one foot under heaps of the trees' leaf cards (make.ts `bush`); flowers stand
in clumps and drifts, a head of their form on each stem, there only in flower and gone to seed (`flower`); cushions, lichen puffs and mushrooms
are shapes turned round an upright (`domes`, `mushrooms`), the mushrooms there in autumn alone; a log is a trunk laid down with its root plate, a
stump a broken foot with its roots (`log`, `stump`), moss on what faces the sky; a dead tree is the broadleaf's wood alone, its twigs gone.

**What hangs on trees** (phase 5, 2026-12-13): lianas, beards of moss, perched rosettes and shelf fungi are parts of the tree that bears them, laid
on its own limbs from a stream of their own (make.ts `parts`), counted in its triangles above.

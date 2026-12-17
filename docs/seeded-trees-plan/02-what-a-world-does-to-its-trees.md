# 02. What a world does to its trees

Part of [the seeded trees plan](../SEEDED_TREES_PLAN.md). The owner, 2026-12-16: what matters is that the generation be realistic: how the numbers our
planets and biomes have can change their trees. Researched that day by an agent, then tried on our own worlds. **M** measured, **Mo** modelled, **P** worked
out from physics, **J** our judgement; *q*: seen quoted only, to be opened before its figure is final.

## The surprise: more oxygen makes trees lower

Rich oxygen is often tied to giant insects, never shown for trees. Two things happen to trees, both measured:
- **Oxygen gets in the way of growing.** The part of a leaf that catches carbon dioxide catches oxygen by mistake, the more there is and the warmer it is.
  At 400 ppm of CO₂ and 25 °C: 10 % oxygen grows 1.23 times as much, 30 % 0.84, 35 % 0.77 (after [Vitali 2026](https://eprints.whiterose.ac.uk/id/eprint/241030/1/sciadv.ady0542.pdf)).
- **It burns.** The wettest wood that still carries a fire holds 8 times the oxygen's share less 128 % of its weight in water: none at 16 %, 40 at
  our 21, 112 at 30 (the same paper, M). At 35 % its model loses 86 % of the forests: nearly half by fire alone, as much by growth alone.

So the owner's world, rich in oxygen and heavy, has low trees twice over. **What such a forest looks like** (J, from lands that burn): trees somewhat lower,
thick corky bark, charred feet, first boughs high, shoots from the base, stands of one age with grassy gaps, hardly any dead wood. Closed woods only where it is
always wet. Easy to tell at a glance, which plain height is not. **Poor in oxygen** (under some 18 %) nothing burns: old, tall, mossy woods full of fallen trunks.

## Each number, what it does

Where our living worlds lie: the middle nine tenths of 3,966 of them (seeds 1 to 6,000).

| Number | Our worlds | What it does to a tree | |
|---|---|---|---|
| **Rain less what the air dries up**, its dry months | Each place's (`climate.ts`) | The first cause of height: 19.3 m + 0.077 a mm, to some 45 m | M *q*, [Klein 2015](https://www.weizmann.ac.il/plants/klein/sites/plants.klein/files/uploads/Klein%20et%20al%202015%20global%20tree%20height%20water.pdf) |
| **Warmth**, the season's length | Each place's | No wood with under 94 days above 0.9 °C or a season under 6.4; most wood at a steady 16 °C | M *q*, [treeline](https://link.springer.com/doi/10.1007/s00035-014-0124-0); Mo, [2024](https://www.frontiersin.org/articles/10.3389/ffgc.2024.1142209/full) |
| **Gravity** | 0.66 to 1.91 g | Trunk thicker as √g; boughs shorter, as g to the power -1/3 to -1/2; leaves on shorter stalks; ordinary height little, as g to the power -1/4 at most; the tallest possible much: 187 / (g + 0.5) m | P, set on the Earth's 125 m ([Koch 2004](https://link.springer.com/article/10.1038/nature02417), *q*) |
| **Oxygen**, its pressure | 0.125 to 0.41 bar | Growth, above | M, Mo |
| **Oxygen**, its share | 17 to 27 % | Fire, above: bark, gaps, age, dead wood | M, Mo |
| **Carbon dioxide** | 220 to 4,750 (millionths of a bar) | Grows faster, hardly taller: +36 % wood, +9.5 % height for half as much again; fast trees die younger and shorter; dry lands greener, as leaves lose less water | M *q*, [a review](https://agris.fao.org/search/en/records/6705158dfea2a3f24f3494c5), [Brienen](https://www.nature.com/articles/s41467-020-17966-z) |
| **The air's density** | 0.63 to 1.70 of ours | The wind's push goes as density times speed squared: thick air, lower stouter trees, shorn edges; it cools leaves better, so they may be larger | P |
| **Its pressure** | 0.64 to 1.71 bar | Thin air dries leaves: smaller, thicker | M, [Zhou 2017](https://www.frontiersin.org/journals/plant-science/articles/10.3389/fpls.2017.00528/full) |
| **Light plants can use** (`usableLight`) | 0.14 to 1.26 of ours | Dim: open woods, few thin layers of leaves, dark; bright: deep crowns, small thick leaves outside. The main thing under a red dwarf: 0.2 at equal warmth | Mo, [2026](https://arxiv.org/html/2602.20789v1) |
| **A sun that never moves** | 6 in 100 worlds | Crowns grown out to its side, leaves square to it, trees spaced by their long shadows; lean follows the light | J, no study found |
| **Long nights, long years** | Year 11 to 680 h in the game | Dark costs little: six weeks of it, 1 to 2 % of a year's growth. Seasons of a few days are too short to shed leaves for; the game's own year rules as now | M, [Royer 2003](https://eprints.whiterose.ac.uk/58/1/osbornecp1.pdf) |
| **Flares, no shield** | | Leaves waxy, hairy or red on more species ([part 03](03-colours-glow-and-names.md)); wood hardly cares | M *q*, small |
| **Sulphur**, near volcanoes | | Thin crowns, then none | M *q* |
| **Rock** | `rockOf` | Poor granite stays bare here and there, lava needs time (the fire phase has it); no figure by rock | M *q* |
| **Salt**, height above the sea | Each place's | Salt: lower trees. Height: through its cold and thin air, no more | M, way only |
| **Magnetic field, nitrogen, argon** | | Nothing found of their own; the two gases add weight to the air and thin its oxygen | |

## Gravity, looked at closer

The owner, 2026-12-16: "look into what the effects of gravity would do to a tree size too". **It changes a tree's shape more than its height.** One species, one place, the same air and
light; 25 m high on the Earth, its trunk 45 cm, its crown 11 m wide:

| Gravity | Height | Trunk | Crown, at most so changed | The tallest any tree can be |
|---|---|---|---|---|
| 0.5 g | 26.9 m | 43 cm | 14.9 m | 187 m |
| 0.66 (one world in twenty has less) | 26.2 | 44 | 13.2 | 161 |
| **1** | **25** | **45** | **11** | **125** |
| 1.5 | 23.6 | 46 | 9.1 | 94 |
| 1.91 (one in twenty has more) | 22.8 | 47 | 8.1 | 78 |
| 2.26, our heaviest | 22.1 | 48 | 7.4 | 68 |

(P. Height by the rule below, gravity half of what its trunk bears; trunk by its height and load: the same wood in all, spent shorter and thicker. Crown: boughs of one thickness reach as
g to the power -1/3; a tree that thickens them loses less.)

**What one would see**
- **Heavy worlds**: narrow crowns, short thick boughs leaving the trunk steeply, few level ones; stout saplings; small leaves on short stalks, nothing long hanging out level; drooping
  shoots hang straight down. No giants over some 70 m. Dead boughs fall sooner, so a cleaner trunk and more wood on the ground.
- **Light worlds**: wide airy crowns, long level boughs, thin young trees that stand where ours would bend over, big leaves held out on long stalks; and where it is wet and calm,
  giants of 130 to 160 m, the sight of a light world.
- **Young trees show it most.** Trees in a wood's shade stand nearest to bending under their own weight, tall ones farthest from it: they are built against the wind
  ([Jackson 2019](https://www.biorxiv.org/content/10.1101/664292), read: the risk from weight falls as trees grow, and goes by the crown's size, not the wood's kind). So gravity is given
  more of the load in the young (0.7) than in the grown (0.5) and in giants in the open (0.3).

**How sure**: the ways are physics; the amounts for whole trees are ours, no tree has grown at another gravity. The nearest test: a small weed spun at 8 g for ten days grew stems 31 % shorter, with
71 % more dry weight and 40 % more of what stiffens wood ([2023](https://www.biorxiv.org/content/10.1101/2023.06.15.545094), read); our rule says 31 % shorter at 8 g. A happy match, not a proof: a weed, ten
days. Pines kept from swaying by wires for fifteen years grew their trunks by half as much, and a little taller ([Jacobs 1954](https://publish.csiro.au/bt/BT9540035), *q*): load does make the trunk. One paper
treats the very question and finds "significantly smaller trees" on heavy planets ([Stevenson 2019](https://cambridge.org/core/journals/international-journal-of-astrobiology/article/planetary-mass-vegetation-height-and-climate/74030A58F13A40F31F7D00DCFD12B5AF), its abstract; its figures are behind a pay wall).

## The rule proposed

For each place and species, beside the Earth's 1:

1. **What may stand** (`may`): no trees where water, warmth, light or oxygen is under its least. As now.
2. **What its climate allows**: height from rain and dry months, at most 45 m: a role's own limits hold it (a wood's oak 11 to 27 m).
3. **Times its world's share**: `(growth × age ÷ load) ^ ¼`. *Growth*: the leaf's sum of O₂, CO₂ and warmth, times light. *Age*: how long trees live before fire,
   0.5 at 28 % oxygen to 1.3 at 18 %. *Load*: half its gravity, half its wind's push (more of the wind's on open ridges and for giants, more of gravity's for the young).
4. **Never over** 0.7 of the tallest possible for a whole wood; a few giants up to 1.8 times their wood's height, where nothing burns or blows.
5. **The rest follows**: trunk as height to the power 1.5 times √load; boughs' length over √g to ∛g; bark by fire; leaves by warmth, rain and air ([part 01](01-the-rules-and-the-sources.md)).

The power ¼ is why no one number runs away: four times the growth is 1.4 times the height. Checked against the +36 % wood, +9.5 % height measured: it gives 8 %.

**On our worlds**, in one same climate (a 25 m wood on the Earth):

| World | Height | Trunk, at one height |
|---|---|---|
| Oxygen 28 %, our most | 20.5 m | 1 |
| Oxygen 28 % and 1.9 g | 18.7 m | 1.2 |
| 1.9 g alone | 22.8 m | 1.2 |
| 0.6 g alone | 26.4 m | 0.89 |
| Ten times our CO₂ | 26.5 m | 1 |
| 0.6 g, much CO₂, oxygen 17 % | 30.0 m | 0.89 |
| A red dwarf's light | 20.9 m | 1 |
| Air 1.7 times as dense | 23.2 m | 1.16 |

Over all 3,966: 0.70 to 1.15 for nine in ten, 0.38 to 1.31 at most. Today's rule (`forms.ts` `tall`, ∛ of gravity alone): 0.81 to 1.15. So a world's numbers show
less in plain height than one would think, and more in **stoutness, bark, how open the wood is, its leaves and its giants**: the tool must show those.

## Wrong, though often said

More oxygen, bigger trees. Oxygen made the coal age's trees giant (no evidence found). Much CO₂, giant trees. Half the gravity, twice the tree. Trees near to buckling
under their own weight (they stand some four times under it, *q*). Polar trees shed their leaves to save themselves in the dark.

**Not settled**: the least oxygen a tree needs (5 to 8 % at the Earth's pressure, a guess); how leaves sit under a fixed sun; salt and rock as numbers; CO₂ over 1,000 on trees.

## As built (phase 2, 2026-12-16)

`trees/world.ts` (`markOf`, `saidOf`), read by `species.ts`; a test holds it to the table above. What was added or left open:
- **Giants** (`species.ts`): 8 species in 100 of a closed, wet, calm wood where nothing burns stand 1.35 to 1.7 times as high, never over 0.9 of the tallest possible.
- **Fire counts by place**: wholly where a part of the year is dry, next to nothing in a wood that never dries, so a rainforest of a world rich in oxygen looks as ours do.
- **Umbrellas**: of an open land dry for a part of its year, some three species in four; the rest broad.
- **The wind's strength is not on our maps**, only where it comes from: a light wind everywhere, more under the jets (`realWorld.ts`). To be worked out before phase 4, as it sets how low coasts and ridges keep their trees.
- **A real world's lands** are read off a small map of it (24 cells a side, under a second), each at the cell nearest its usual climate.

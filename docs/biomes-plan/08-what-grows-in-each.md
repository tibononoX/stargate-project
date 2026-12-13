# 08. What grows in each biome: its trees, how many, how high

Part of [the biomes plan](../BIOMES_PLAN.md). The owner, 2026-12-13: "add the proper trees list in the biome plan [...] it's important because
vegetation is what will make the biome look the way it does for the most part". So no family is finished before these stand (part 05).

This is what the table's fields `trees`, `species`, `low` and `grass` hold (part 02), a row a biome. Each name in `code` is a model, described in
[the flora](../FLORA.md): its outline near and far, its year, how to make it. Here: which, how many of each, how high.

- **Of ten trees**: the mix, by number. Kinds come in stands, never one by one (below).
- **Height**: what a grown one reaches there; in brackets, from the youngest to the oldest. Real metres (B10).
- **How many**: times today's woods, 170 trees a hectare, as `cover.ts` WOODED counts.
- **Under them**: the musts alone, without which the place isn't known. The good to have, and how much of each, are in the flora's parts.
- Nearly every figure is a judgement, after the sources the flora names: to be looked at on real worlds. Three trees of its list are for later and not
  here: the saxaul, the screw pine, the candelabra conifer.

## How high, and no two the same (B10)

- **Real heights.** A wood is 20 to 30 m high, not 8 to 16 as today; a jungle's roof 36, a rainforest's firs 55.
- **A kind's three shapes are three ages**: young (under half as high, narrow, leafy nearly to the ground), grown, old (a little higher, its trunk
  half as thick again or more, its crown broken up). Today's three are all grown ones. It takes no more memory.
- **Each tree has its own size**, 0.75 to 1.2 times its shape's, as today (`treePlaces.ts` SIZES): so one oak wood holds trees of 8 to 32 m.
- **Of ten, 3 young, 5 grown, 2 old** inside a wood. More young ones at its edges, in its gaps and after a fire; the old ones alone in the open.
- **By the place**: lower towards the tree line (there already, `cover.ts` THIN), on ridges, on thin or dry ground, in the sea's wind; tallest on the
  valleys' floors. A row's height is a factor on its models'.
- **By the world**: the same trunk holds a tree 11 % lower at 1.4 g and 13 % higher at 0.7 (as one over the cube root of g: worked out, not read).
- **Tried** on a scratch copy with the four trees there are: 60 of them, at real height and in three ages, take as many triangles in full as today's
  60 (713,000 for 745,000): a young broadleaf costs a fifth of a grown one at most. Their numbers: [flora/06](../flora/06-woods-the-trees.md).

## Woods, meadows, mountains (phase 2)

| Biome | Of ten trees | Height, m | How many | Under them, the musts | Known at a glance by |
|---|---|---|---|---|---|
| Woods, mild | 3 `oak`, 5 `beech`, 2 `birch`; `blossom` along the edges | 22 to 24 (8 to 35) | ×1 | Litter, logs, moss; `fern` in hollows, `bush` at the edge; grass thin and dark | Round crowns closed overhead on clean tall trunks, over a floor of leaves |
| Woods, cold; mountain forest | 5 `spruce`, 2 `pine` (rock, sand), 2 `beech`, 1 `birch`; no beech under a yearly 4 °C, birch in its place | 23 (8 to 35), down to 8 at the tree line | ×1 | The same, more moss | Dark spires among round heads |
| Open woodland | 5 `oak` in its open form, 4 `birch` as aspen, in groves of one age, 1 `blossom`; warm: `laurel` and `gum` (phase 7) | Oak 14 (6 to 18), wider than high; aspen 18 (8 to 25) | ×0.33 over six tenths of it | Grass to the knee with its heads; a ring of `bush` round each grove | Groves on gold grass |
| Meadows | None. A hedge of `bush` and `blossom` against the wood | 5 (2 to 9) | | Grass; flowers in drifts of one colour, two forms at least | Flowers, and nothing taller |
| Taiga, spruce | 8 `spruce`, 1 `pine`, 1 `birch` | 16 (4 to 24); 5 at its cold edge | ×1.2, down to ×0.2 at that edge | Moss, `dwarfShrub`, logs, **no grass**; pale lichen where the trees stand apart | Dark narrow spires without end |
| Taiga, larch | 8 `larch`, 1 `pine`, 1 `birch` | 15 (4 to 22) | ×0.8, down to ×0.2 | The same | Gold for three weeks, then bare and seen through |
| Alpine meadow | None, but at its foot: `dwarfPine` in patches, the last `larch`, `spruce` or `pine` (as the arolla), bent | Dwarf pine 1.8 (0.8 to 3); the last trees 5 (3 to 8) | Patches on ~20 % of the lowest 100 m | Short turf, flowers, `cushion` on gravel | Flowers over the last trees |

## Savanna, thorn scrub, deserts (phase 3)

| Biome | Of ten trees | Height, m | How many | Under them, the musts | Known at a glance by |
|---|---|---|---|---|---|
| Savanna, its dry half | 9 `acacia`, 1 `bushTree`; on some worlds a `baobab` in 1 to 10 hectares | Acacia 8 (2 to 12), half again as wide or more; baobab 13 (5 to 19) | ×0.07 to 0.3 | Grass to the thigh (B11), `tussock`, `thornBush`, termite mounds | Flat crowns hovering over gold grass |
| Savanna, its wet half | 7 `bushTree`, 3 `acacia` | 8 (3 to 13) | ×0.3 to 0.6 | The same, greener; pure grass where it floods | An orchard gone wild |
| Thorn scrub | 10 `acacia`, a third as tall; on some worlds a squat `baobab` in 20 hectares | 3.5 (2 to 5) | ×0.08 | `thornBush`, `tussock` a metre or two apart, bare sand | Grey thorn on orange ground |
| Stony desert | None, but a small `acacia` in the dry riverbeds. On some worlds `columnCactus`, on others hummock grass, never both (B12) | Cactus 6 (2 to 14); acacia 4 (2 to 6) | Cacti ~10 a hectare, 44 to 156 in a stand | `greyShrub` evenly apart, thicker with the rain | Bare stones; cacti, or domes of grass, or neither |
| Sand sea | None | | | Nothing, or stiff `tussock` at the dunes' feet | Bareness |

## Water and salt (phase 4)

| Biome | Trees | Under them, the musts | Known at a glance by |
|---|---|---|---|
| Lakes, rivers, gravel | The country's own, greener and a size taller along the water; `willow` whips to the knee on old gravel | Grass and stones down to the water until phase 8: bare rather than wrong | Water, and what is green beside it |
| Salt flat and shore | None | A ring of `glasswort`, green, then red in autumn or at the dry season's end; `greyShrub` outside it | White, with a coloured rim |

## Jungles and warm shores (phase 5)

| Biome | Of ten trees | Height, m | How many | Under them, the musts | Known at a glance by |
|---|---|---|---|---|---|
| Jungle | 6 `canopyTree`, 3 `palm`, 1 `treeFern` (streams) or `umbrellaLeaf` (gaps); a `giant` every 60 m, over them | Roof 36 (12 to 48); palms 14 (4 to 24); giants 48 (36 to 66) | ×1 in all | `liana` on one tree in two; `bigPaddle`, `bigHeart` in gaps and on banks **alone**: else an open, dark, brown floor | Giants over a roof like cauliflower; trunks with fins |
| Monsoon forest | 9 `canopyTree` (teak, sal: one in twenty flowers on bare boughs), 1 `palm` or `fanPalm`; clumps of `bamboo`; a `giant` a hectare in wet valleys | 26 (8 to 35); bamboo 12 (5 to 19) | ×0.8, and 40 clumps of bamboo a hectare over half of it | Litter of big leaves, deep in the dry season | Pale bare crowns and bamboo, scarlet flowers before the rain |
| Cloud forest | 8 `mossyTree`, 2 `treeFern`; a few small palms, thin `bamboo` | 8 (2 to 13); 25 at its foot, 1.5 on the crests; tree ferns 4 (1 to 8) | ×1.3, and 60 tree ferns a hectare | Moss on all that is wood or stone, `fern` everywhere, `hangingMoss` | Low, bent, furred in green |
| Beach, warm | 10 `palm` as the coconut, leaning to the sea, in groves of 5 to 30 | 12 (4 to 22) | ×0.1 | `tussock` as dune grass, `weedLine`, driftwood | Palms over pale sand |
| Beach, cold | `pine` behind the second dune, bent away from the sea; `bush` before it | 8 (2 to 11) | ×0.3 there | The same | Blue-grey dunes |

## Cold and dry lands (phase 6)

| Biome | Trees | Under them, the musts | Known at a glance by |
|---|---|---|---|
| Tundra | None; willow thickets (`bush`) to the chest along its warmest streams | `dwarfShrub`, `cottonGrass`, sedge tussocks, moss, pale lichen; **no lawn** | Russet and white to the horizon, nothing over the knee |
| Polar desert | None | Lichen on stones, a `cushion` in 20 m² | Stones |
| Cold desert, shrub steppe | None but `poplar` and `willow` by water | `greyShrub` as sagebrush on 6 to 20 % of the ground, `tussock` | Grey-green shrubs, all alike |
| Steppe; the short cold one | None; `blossom` and low `bush` in hollows, 4 m (2 to 8) | `featherGrass`; yellow tufts on gravel in the cold one | Silver plumes, then straw |
| Tussock moor | `giantRosette`, on high ground in the hot belt alone: 3 m (1 to 6), 0.7 to 2.6 a m² in a stand, stands over a tenth of it | `tussock` to the knee or the thigh, `cushion`, black peat | Mops of grass; a crowd in robes |
| Bare rock; ice | None | Lichen; nothing | |

## The mild coasts (phase 7)

| Biome | Of ten trees | Height, m | How many | Under them, the musts | Known at a glance by |
|---|---|---|---|---|---|
| Mediterranean | 3 `stonePine` (sand, near the sea), 3 `olive` (stony slopes), 3 `laurel` as holm oak (valleys, shaded sides), 1 `cypress` | Pine 16 (4 to 24); olive 6 (2 to 10); holm oak 12 (4 to 18); cypress 15 (5 to 24) | ×0.35; ×0.8 in the valleys, none on thin soil | `bush` as maquis, `heather` as lavender, `greyShrub` as cistus, pale stones | Parasols, silver heads and black flames on pale ground |
| Heath and moor | A wind-bent `blossom` (hawthorn) or a `birch` in a gully; `cypress` as juniper | 4 (2 to 7) | ×0.02 | `heather`, `gorse`, `bracken` | Purple, then brown, and one bent tree |
| Temperate rainforest | 4 `giantFir`, 5 young `spruce` as hemlocks under them, 1 `mossMaple`; on some worlds `mossyTree` and `treeFern` in the maple's place | Firs 55 (16 to 80); hemlocks 10 (3 to 25); maples 16 (6 to 23) | ×1.2 in all, the firs ×0.5 | `fern` to the waist, `nurseLog`, moss, `hangingMoss` | Trunks like walls, going up out of sight |
| Evergreen forest, wet side | 10 `laurel`; `treeFern` in gullies | 17 (5 to 26) | ×1.1 | `fern`, hard brown leaves | The darkest round crowns there are |
| Evergreen forest, dry side | 10 `gum` | 32 (9 to 50) | ×0.5 | `bracken`, `tussock`, strips of bark | White trunks, more sky than leaf |
| One world in five, its cool half | The rainforest's `giantFir` | 50 (16 to 75) | ×0.5 | Moss, `fern` | The show's own forest |

## Wet ground (phase 8)

| Biome | Of ten trees | Height, m | How many | Under them, the musts | Known at a glance by |
|---|---|---|---|---|---|
| Marsh | Only a step above the water: 5 `willow`, 5 `birch` or `beech` as alders | Willow 14 (5 to 20); alders 12 (4 to 18) | ×0.5 in a belt 10 to 50 m wide | `lilyPad`, `reed` and `cattail` over one's head, sedge tussocks, wet meadow: **in that order** out of the water | Its zones |
| Swamp forest | 10 `swampCypress`; where it is cool, alders; in the hot belt `canopyTree` and `palm` on props | 26 (8 to 36) | ×0.7, fewer in deep water | `hangingMoss` on all, `lilyPad`, `log`, `snag` | Swollen feet in black water |
| Bog | Sick `pine` or `spruce`, on raised bogs alone | 2.5 (1 to 4) | ×0.25 at the rim and on humps | Bog moss in red and lime, `heather`, `cottonGrass` | Red ground and brown pools |
| Mangrove | 10 `mangrove` | 6 (2 to 11), lowest by the sea | ×0.8 to 1.5 | Mud, their own roots | A green wall on legs |
| Salt marsh, flats | None | | | `turf` as cordgrass, level; `glasswort` | Grey-green, flat as a table |
| Ribbons, cool lands | 6 `poplar`, 3 `willow`, 1 `tamarisk` behind | Poplar 23 (7 to 34); willow 14; tamarisk 4 | ×0.6, as wide as the valley's floor | Grass, stopping dead | A green line; a gold one in autumn |
| Oases, hot lands | 8 `palm` as the date palm, 1 `fanPalm`, 1 `acacia` at the rim | 15 (4 to 24) | ×0.6, in clumps | Grass, `reed` in the ditch | Palms in the sand |

## Fire, bare worlds, strange worlds (phases 9, 1, 11)

| Place | Trees | Under them |
|---|---|---|
| Young lava, hot and wet | `bushTree` with red brushes of flowers, one in each big crack, 1 to 4 m; as the flow ages, a closed wood of 10 to 25 | `fern`, knee-high `treeFern`, lichen crust |
| Old lava, cool | `birch`, `pine`, small, on the oldest; before them none | Grey-green moss over every stone |
| Ash | `snag`s of the wood it killed, ~100 a hectare at first | `flowerSpike`, `tussock` in islands |
| Hot springs | `snag`s with white feet; the nearest living trees thin | Rings of microbes, grass green in winter |
| Badlands; land too hot for leaves; worlds without plants; crystal, Titan, Io | None | Microbes' films by the water where there is some, stromatolites in its shallows |

## Alien life (phase 10): what stands where trees would

| Look | What stands | Height, m | How many | Under them, the musts |
|---|---|---|---|---|
| Column forest | `column`, in groups of one age, with `brackets` | 5 (2 to 8) | ×0.8 | `bellCluster`, `bushLichen`, felted moss |
| Lichen barrens | `column`, low and few | 3 (1 to 4) | ~5 a hectare | `bushLichen` on 40 % of the ground, crusts |
| Frond forest | 9 `pen`, 1 `fan` | 13 (5 to 20) | ×0.9 | `pen` as tufts, `tubes`, films |
| Giant fans | `fan`, all facing one way | 6 (3 to 9) | ×0.3 | Silt and pebbles |
| Lantern marsh | `lantern` stalks, 250 a hectare | 3.5 (2 to 5) | | `pitcher`, dark `reed`, black water |
| Lantern trees | `lantern` as a tree | 8 (4 to 12) | ×0.4 | The same, drier |
| Floater groves | `floater`, 1 to 4 m wide, 60 a hectare | Tied 3 to 25 up | | Young ones on short strings, moss |
| Spire reefs | `spire`, 80 a hectare | 6 (2 to 12; to 25 on some worlds) | | Stumps, mineral sand |

## Which kind stands where, within a biome

By what the land already knows. **A stand, not a mix**: over 30 to 150 m one kind rules and the others are one in four; today only the firs go by
groves, and an oak, a beech and a birch are drawn tree by tree.

| What the land says | More of |
|---|---|
| A dry ridge, rock, sand | Pine, birch, juniper; stone pine by the sea |
| A shaded side, a damp floor | Beech, spruce, holm oak, ferns |
| A sunny side | Oak, aspen, olive |
| A wood's edge, a gap, an old burn | Birch, blossom, bush, the young of all |
| A stream, a lake | Willow, alder, poplar, palms, tree ferns |
| The cold, the height | Fewer kinds, then one, then small and bent |

## What it asks of the code

1. **Kinds at a time.** Four stand in memory (42 MB each). Six meet where woods meet taiga; five in a jungle, three of them cheap; up to eight where
   woods, evergreen forest and mediterranean meet. Ways out: [flora/02](../flora/02-the-makers.md), "What stands in the way". To settle in phase 2.
2. **What twice the height costs.** As many triangles a tree as today; but a tree twice as high looks as big from twice as far, and if its finer
   levels went twice as far out, four times as many would be drawn in full (70 of them are 2.2 ms today). So keep today's 30, 70 and 400 m first,
   look, then measure.
3. **How wide.** The cells keep trees apart up to crowns of some 13 m before their size (`ROUND`): the old ones of a closed wood are to stay near it
   (the tried oak does, at 13.8; the beech, at 14.6, is to be narrowed); broad ones stand in the open; the giants need cells of their own. Reach and
   trunk go by shape, no longer by kind.
4. **Age and stand by the place** (above): draws a cell has already, read with the groves' noise and how thick the wood is.
5. **The wind.** Only the grass near one moves today. Trees, bushes and flowers that stand still in a gale would give it away once they fill the view:
   proposed for phase 2, with the first trees.

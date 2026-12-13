# 03. The climate's biomes: each one

Part of [the biomes plan](../BIOMES_PLAN.md). What the climate makes: each missing biome, then the own plants of the ten already there. Its threshold
is in part 02's chain, its share of the land too. "2D" is the 2D game's nearest biome, for reference only: the 2D game is a separate game (part 02).

Materials are the ground's textures (`groundPaint.ts` MATERIALS: grass, earth, litter, rock, scree, snow, sand, mud; new ones in part 02). Trees are
counted against today's woods (1), as `cover.ts` WOODED does; **which trees, the mix and their heights: part 08**. Snow comes over every one of them
by the warmth alone, as now. The [S…] are in [the rules' sources](../terrain/sources.md); a threshold without one is ours, to be judged on real
worlds.

## Warm and dry

### Mediterranean (maquis, stone pines)
- **Where**: dry summers and mild wet winters: the western coasts between the deserts and the woods. Our four moments a year are too coarse for
  Köppen's own test (it finds 0.7 % of land, Earth 2 %); the rain's season term finds 1.5 %.
- **Meets**: the desert or the steppe towards the equator, woods towards the pole and higher up. Sunny, thin soils low and stony (garrigue), shaded
  slopes and valley floors wooded: by the land's own shape (`shiftedBy`). Woods and scrub held apart by fire, in sharp patches (salt 2091).
- **Ground**: scree and earth, reddish brown on limestone; grass short and sparse.
- **Plants**: olive on the stony slopes, stone pine near the sea, holm oak in the valleys, a cypress here and there (trees 0.35); dark round bushes
  (maquis), lavender, dry grass, pale stones.
- **Its year**: the other way round: green in winter, flowers in spring, straw all summer, green again with the autumn's rain. Its trees keep
  their leaves.
- **2D**: exists (maquis, pines), without seasons; here its four are drawn from its own colours.

### Thorn scrub
- **Where**: hot, with rain between half and three quarters of the savanna's edge (the Sahel's 200 to 600 mm, 6 to 8 dry months [S127]).
- **Meets**: savanna where it is wetter, desert where it is drier: grass first thins, then trees shrink, then only shrubs in the low ground.
- **Ground**: sand and earth, orange and pale, between tufts a metre or two apart.
- **Plants**: low flat thorn trees (the acacia, a third as tall; 0.08), leafless twiggy shrubs, tufts of grass that stand apart, a termite mound here
  and there.
- **Its year**: the rain's: a short green flush, then straw, then grey bare thorns.
- **2D**: new savanna look `thorn`.

### Stony desert and sand seas
- **Where**: today every desert is sand; on Earth a fifth is (rule 3.4). Sand where it gathers: flat, low ground, a third of such places by a field
  of its own, then (phase 8) downwind of the dry rivers and lake beds that brought it; stone everywhere else.
- **Meets**: sand seas end sharply against stone; both fade into thorn scrub or steppe by tufts.
- **Ground**: stone: a pavement of pebbles (scree laid flat), darkened by desert varnish, bare rock on slopes; gravel in the dry riverbeds. Sand:
  ripples, as now; its dunes wait for their shapes (part 04, "Later").
- **Plants**: dry shrubs, far apart; column cacti on some worlds (the 2D game's `hasCacti`), domes of hummock grass on others, never both (B12); a
  thorn tree in a dry riverbed. On the sand seas nothing, or stiff tufts at the dunes' feet.
- **Its year**: none of its own; snow where it freezes; after a rainy season, for a few weeks, flowers in the dry riverbeds.
- **2D**: the sand sea exists (`erg`); new look `reg` for stone.

## Cold and dry

### Cold desert and shrub steppe
- **Where**: as dry as the desert or the steppe, their year under 12 °C: interiors and rain shadows (the Gobi, Patagonia, the Great Basin).
- **Meets**: steppe where it is wetter: shrubs give way to grass, in patches (shrub against grass: salt 2091); polar desert or tundra where colder.
- **Ground**: scree and earth, grey-brown, salt in its hollows; grass in separate tufts.
- **Plants**: grey-green twiggy shrubs to the knee, all alike; no trees but along water.
- **Its year**: a dusting of snow, a few green weeks in spring, straw by midsummer, grey in autumn.
- **2D**: new plains look `steppe`, which the rules already name.

### Polar desert
- **Where**: summers under 8 °C with less than 150 mm a year: the driest cold lands, free of ice (Antarctica's dry valleys, the high Arctic).
- **Meets**: tundra where it is wetter, ice where it is colder.
- **Ground**: scree and rock, dark; snow only in hollows. Its polygons later (rule 3.3).
- **Plants**: lichen on stones, a cushion of moss by meltwater.
- **Its year**: white in winter, bare and brown in summer.
- **2D**: new ice look `drybare`, drawn as the tundra's ground.

## Cool and wet

### Heath and moor
- **Where**: mild summers, never hard winters, rain all year, open to the wind: coasts, ridges, hills over 250 m; more on poor rock (granite,
  sandstone), once the land has its bedrock (rule 2.10). On Earth, the western edge of Europe above all [S126].
- **Meets**: woods, which take the valleys and the lee sides: wind and fire keep them apart in sharp patches; bog on the flats (part 04).
- **Ground**: moss and peat (earth, black), granite through it.
- **Plants**: heather in cushions, gorse, bracken, tough grass, boulders; a birch, a juniper or a wind-bent hawthorn alone in a gully (trees 0.02).
- **Its year**: purple at summer's end, russet bracken in autumn, brown all winter, green shoots and yellow gorse in spring.
- **2D**: exists (`moor`), without seasons; here its four are drawn from its own colours.

### Temperate rainforest
- **Where**: cool coasts the westerlies blow onto, over 1.5 m of rain, summers under 23 °C (on Earth over 1,400 mm, 4 to 12 °C a year [S122]). Rare.
- **Meets**: woods inland as the rain falls off; taiga or alpine meadow above.
- **Ground**: moss everywhere, litter, black earth.
- **Plants**: the tallest trees of all (firs of 55 m, the oldest 80), young hemlocks under them, maples hung with moss, ferns to the waist, fallen
  trunks with young trees on them.
- **Its year**: green all year; its few broadleaves turn yellow.
- **2D**: new forest look `rainforest`.

### Alpine meadow
- **Where**: too cold for trees because it is high, not because it is far north: its summer under 8 °C, but 10 or more at the sea's level. Between the
  tree line and bare rock, on every range (2.6 % of Earth's land [S125]; 4.8 % of ours).
- **Meets**: trees that thin and shrink below it (already so), bare rock and scree above, steep ground through it.
- **Ground**: grass, short and dense; scree in stripes; moss by the melting snow.
- **Plants**: flowers in their thousands, cushion plants near the top, dwarf pines at its foot, boulders.
- **Its year**: under snow for half of it; pale straw as it melts, then green and full of flowers for some weeks, then gold and brown.
- **2D**: new forest look `montane`. Not "tundra": the same cold, but another sun, another soil, and slopes that drain.

## Hot and wet

### Monsoon forest
- **Where**: never cold, over 1.2 m of rain, but a dry season (a month under 60 mm): where the rain belt comes part of the year [S124].
- **Meets**: jungle where no month is dry; savanna where it rains less, with which fire keeps it in sharp patches.
- **Ground**: red-brown earth, litter deep in the dry season; grass under the gaps.
- **Plants**: tall broadleaves with light crowns (teak, sal), palms, lianas, bamboo in clumps (trees 0.8).
- **Its year**: the rain's: deep green, then yellow, then bare over its fallen leaves; some trees flower on bare branches before the rain.
- **2D**: new jungle look `monsoon`, with its wet and its dry season.

### Cloud forest
- **Where**: mountains of the hot belt, where it is 9 to 21 °C all year and rains over 1.2 m: some 900 to 2,800 m up (Earth's are mostly between 400
  and 2,800 m, on average at 1,700 m and 17.7 °C [S123]).
- **Meets**: jungle below; above, trees ever lower, then alpine meadow.
- **Ground**: moss, black earth, ferns.
- **Plants**: low bent trees covered in moss, tree ferns, hanging moss, plants perched on every bough. The clouds it lives in wait for Play in 3D's
  clouds (put off by the owner).
- **Its year**: the same all year.
- **2D**: exists (`cloud`).

## The edge of the sea

### Beach, shingle and cliffs
- **Where**: the first metres above the sea: sand where the shore is gentle and waves are low, shingle where it is steeper, bare rock where it rises at
  once. Worked out on the spot from its height over the sea and its slope: nothing to store. Some 50 to 200 m wide at most.
- **Meets**: the sea, at a crisp wet line; behind, dune grass, then the country's own cover.
- **Ground**: sand of its own rock (pale, black by volcanoes, pink-white by coral: section 7 of the rules), dark where wet; scree for shingle.
- **Plants**: dune grass; palms on warm shores (trees 0.1), pines bent by the wind behind the cold ones; driftwood, shells, a line of weed, living
  weed on the rocks between the tides.
- **Its year**: the grass's; on cold shores, ice along the water in winter.
- **2D**: exists (`tropical`, `cliffs`).

## What the ten covers of today still lack

| Cover | Plants and things of its own | Its year |
|---|---|---|
| Savanna | Acacias, small crooked trees in its wet half, a baobab here and there; termite mounds; grass to the thigh (B11), tufts; boulders | Green, then gold: there already; its trees bare in the dry season |
| Jungle | Giants of some 50 m with buttresses over a closed roof of 30 to 45, palms, lianas, perched plants. Its big leaves and ferns belong to gaps and banks: the deep floor is open, dark and brown | The same all year |
| Taiga | Spruce, pine, larch; berry shrubs; moss, no grass. Near its cold edge, open, over pale lichen (the same row, its floor by how thin its trees are) | Larches gold in autumn, bare in winter |
| Tundra | Dwarf shrubs, cotton grass, moss, lichen, no lawn; erratic boulders, thaw pools (part 04) | Russet in autumn: there; pools in spring |
| Woods | More conifers as it gets colder (none at a yearly 12 °C, all at -1): mountain forest by itself; pine on dry rock and sand, a flowering tree at the edges | The trees' year: part 02 |
| Meadows | Flowers, as now; a hedge of shrubs against the woods' edge | Four greens; today one |
| Steppe | Feather grass, sparser than meadows | Green spring, straw summer; today one |
| Bare rock | Lichen, cushion plants, scree | None |
| Ice | Blue bare ice where the wind sweeps it; crevasses later | None |

## A walk up a mountain, then

In the temperate lands: meadow or woods, conifers, small scattered trees, alpine meadow, scree and rock, snow. In the hot wet ones: jungle, cloud
forest, dwarf trees, alpine meadow, rock, snow. On a dry range: steppe, woods on its shaded side alone, alpine meadow, rock. Each by the same chain, read
at the height one stands.

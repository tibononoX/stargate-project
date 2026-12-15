# 04. Places, other worlds, alien life

Part of [the biomes plan](../BIOMES_PLAN.md). What the climate alone doesn't decide: water, salt and fire; the worlds that are not Earths; the
alien ones. Then what waits for later, and the looks to come. The [S…] are in [the rules' sources](../terrain/sources.md).

## Water and salt

### Lakes and rivers, near as from afar (phase 4, done: [part 12](12-the-water-near.md))
- **Where**: where the planet's map already has them (rules 3.1, 3.10, 3.11).
- **Drawn**: a lake as the sea is, flat at its own level over its carved bed, its water the sea's own material; frozen where its winter is cold
  enough. A river as wide as the map says, its gravel beside it, down to streams 3 m wide; smaller ones wait for the land up close's phase 7.
- **Meets**: a crisp waterline; its banks zoned by height (below).

### Salt flat (done with phase 4)
- **Where**: the floor of a closed basin in a dry land, up to some 5 m over its lake's level: the map's salt, narrowed (since 2026-12-13 its floor
  alone, to some 2 to 20 m over the first level's ground: globeMap.ts `SALT_LIES`). A ring of salt-loving plants round it, green, then red in autumn
  or at the dry season's end, then the country's own cover.
- **Ground**: white crust in plates with raised rims; nothing grows, a few stones blown out on it.
- **Its year**: the 2D game's two looks are its two seasons: a dry crust, then, after the rains, a hand's depth of still water: a mirror only in a
  dead calm (the owner's rule).
- **2D**: exists (`crust`, `mirror`).

### Marsh, by its water
- **Where**: flat ground within a couple of metres of its stream's, its lake's or its coast's level, in a climate not too dry: the tiles' wetness.
- **Zones**, a step of wetness each, as one walks out of the water: lilies; reeds and cattails over one's head (papyrus in the hot belt); sedges in
  tussocks; wet meadow; willows or alders; the country's own. Black mud and puddles between.
- **Its year**: flooded in spring, deep green, straw in autumn, frozen in winter.
- **2D**: new swamp look `reeds`. Wetlands cover 12.1 million km² of Earth, some 8 % of its land [S129].

### Swamp forest
- **Where**: as a marsh, where trees grow and the year is warm (over 14 °C).
- **Ground and plants**: mud and black water; trees with swollen feet standing in it (trees 0.7), hanging moss, lily pads, fallen trunks.
- **Its year**: its cypresses rust in autumn and stand bare in winter; green all year in the tropics.
- **2D**: exists (`cypress`).

### Bog
- **Where**: two kinds. Blanket bog: cool lands of endless rain, over 1.2 m a year falling on 160 days or more [S121], our warmth 3 to 12 °C: over
  everything but steep slopes. Raised bog: the taiga's and the tundra's flat wet ground.
- **Ground and plants**: moss, red and green, over black peat; pools of brown water; cotton grass, heather on its drier humps; small sick pines.
- **Its year**: green, red in autumn, straw and frost in winter, white with cotton grass in early summer.
- **2D**: exists (heath's `bog`).

### Mangrove, salt marsh and tidal flats
- **Where**: flat coasts out of the waves (deltas, estuaries, gulfs), between the tides. Mangrove where winters stay over 18 °C, its sea then some
  20 [S128], and the coast is not a desert; salt marsh elsewhere; bare mud below both.
- **Ground and plants**: mud cut by creeks; mangrove: low dense trees on arching roots (trees 0.8); salt marsh: grey-green grass, flat as
  a table (the marsh's row, greyed by the sea).
- **Its year**: the mangrove's none; the salt marsh red in autumn, straw in winter. The tide itself waits for the sea's.
- **2D**: mangrove exists; new looks: swamp `saltmarsh`, beach `flats`.

### Green ribbons and oases
- **Where**: dry lands, along a river that flows or under its dry bed: its valley's floor up to some metres over it (the land already knows its floors);
  an oasis where such water comes up in a desert.
- **Ground and plants**: earth and grass; poplars and willows in the cool deserts, tamarisk behind them, palms in the hot ones (trees 0.6).
- **Meets**: the desert at once: the edge of the water in the ground, the sharpest border of all.
- **Its year**: the poplars' gold in autumn. **2D**: a place on the desert, not a look (as the rules say).

## Fire

### Lava, ash and old flows
- **Where**: round the volcanoes that stand already (rule 2.12), by their state and a date drawn for each flow (its own salt): an active one's youngest
  flows bare and black, ash round its vent and downwind; then, as a flow ages, ferns and the first shrubs in its cracks, open scrub, and at last the
  country's own cover: under 150 years where it is hot and wet, far slower where it is dry [S130] or cold; on bare worlds, never.
- **Ground**: lava (ropes, blocks, cracks), ash (black sand), rock. Old flows keep their lobes under the plants.
- **Light**: molten rock only where the volcano is active, and it lights what is round it: no light from nowhere.
- **Its year**: snow lies late on cold flows, never on hot ones; plants on old flows follow the country's year.
- **2D**: exists (`ash`, `lava`); new looks `flows`, `shield`.

### Hot springs
- **Where**: by an active or sleeping volcano, where water is near: a few hundred metres across, some a volcano.
- **Ground**: white sinter in terraces (crust), pools clear and blue in the middle where they are too hot, over some 72 °C, for anything that lives by
  light (55 °C in acid ones) [S131], then rings of microbes, yellow-green first, orange and brown as they cool; mud pots; steam; a geyser on its
  own clock.
- **Plants**: dead white trunks, tough grass on warm ground; none on a world without life, its pools ringed by minerals alone.
- **Its year**: green and free of snow in mid-winter. **2D**: exists (`springs`, `geysers`).

## Worlds that are not Earths

| World | Share | Its land (phase 1), then its own things |
|---|---|---|
| Water, no plants | 11 % (25.5 before B1) | Bare rock, scree, earth and mud under rain: grey, green-grey, dark, no red without oxygen; gullies, braided gravel rivers, dark films of microbes at the water's edge. An early Earth |
| of which crystal | 9.3 % | The same, in the crystal's own colours; crystals standing in fields, glass plains (phase 11) |
| Rock without water, hot or cold | 5.2 % | Rock, scree and sand of its own rock, darkened by desert varnish; no ice, no snow |
| A Mars | 2.5 % | Red dust and dark sand, stones everywhere, old channels (there already); ice at its poles alone, where even summer stays under its thin vapour's frost point |
| Airless | 1.4 % | Grey regolith to the horizon, pale highlands and dark lava seas (rule 2.5), no ripple of wind; its craters wait on rule 2.9 |
| A Titan | 0.2 % | Dark organic sand, pebbles of water ice, methane lakes by its poles (phase 11) |
| An Io | 0.6 % | Yellow, white and red sulphur frost, black flows (phases 9 and 11) |

**By their past, not their climate** (part 07): where there is no water, nothing rains and no belt shows; what one sees is how old the ground is and what made
it. Asked in this order; the lines are ours, to be judged by eye:

| Ground | Where | Its look |
|---|---|---|
| Young lava, lava lakes | Within 1.5 radii of a living volcano, 3 on an Io | Black, ropy or blocky; it glows only where the volcano is active |
| Dried sea bed | Hollows over 150 m deep in the lower half, where there is air and the world had a sea | Pale layered clay, gypsum and salt, old shores in steps |
| Frozen ground, caps | Where the year's mean stays under the frost point of the air's own vapour [S150]; the caps its coldest 2 %; an airless world of ice (one of a system's other planets, none a gate's: real-sky-plan/08 phase 2) its coldest 30 % to all of it by its own draw, Callisto to Europa (kit.ts `ICY`) | Cracked polygons, frost in winter; layered ice and dust |
| Dust, sulphur, organic grains | Smooth ground, in wide patches; most of an Io and of a Titan | A soft cover that hides the stones, ripples where there is wind |
| Sand seas | Flat low ground, with air; a Titan's, by its equator | The world's own sand: dark basalt on a Mars, nearly black on a Titan |
| Old high ground | Above the lowest third of the land (an airless world's lowest 12 to 32 %: the Moon's seas are 17 %) [S150], and every range | The palest, broken and bouldery; its craters painted until rule 2.9 |
| Old lava plain | The rest | Dark flat basalt, each flow a slightly different dark by its age |

A Mars goes from one brown to six grounds so; an airless world has the Moon's two. A world of one lava plain stays nearly one dark colour.

**Their year**: none has leaves, so the seasons are frost and snow where there is water, dust and caps on a Mars, nothing on an airless one.

## Alien life

14.5 % of worlds, drawn today as Earth in other colours. Each of the five families exists in the 2D game with its plants (`lib/alien.ts`, `lib/flora.ts`),
its pigment (`alienPigment`) and its glow at night. Where a world's own life holds the land, each takes its niche (rule 5.3), the gate's the widest:

| Family | Takes the place of | Its ground and plants | Its year |
|---|---|---|---|
| Column forest (`fungal`), lichen barrens | Woods, taiga; tundra, alpine meadow | Felted moss with glowing threads; columns to 8 m, parasols, brackets, puffballs; lichen crusts on rock | Caps open in the wet season, shrivel in the cold, spores drifting in autumn |
| Frond forest, giant fans | Jungle, monsoon, cloud and rain forests; savanna, thorn scrub, mediterranean | Silt and pebbles; fronds to 20 m, fans, sponges, clumps of tubes | Unrolled in the warm or wet season, coiled in the other |
| Lantern marsh, lantern trees | Marsh, swamp, bog, mangrove; green ribbons | Black water; lantern stalks, pitchers, fiddleheads, reeds | Lanterns lit in the dark season, dim and pale in summer |
| Floater groves | Meadows, steppe, heath, where the air is thick enough | Moss and low leaves; gas bladders tied to the ground, some adrift | Tied down in winter, adrift in summer: the 2D game's two looks |
| Spire reefs | Beaches, flats, salt | Mineral sand; banded spires, stumps of fallen ones | Tips lit as they grow, in the warm season |

**How much of a world it holds** (B2: the owner, 2026-12-12, "A mix of both"). Read so, to be confirmed when phase 10 starts: each alien world's seed
says how much, from groves here and there among Earth-like woods and meadows to every niche held by its own life. Where both grow they keep apart, in
sharp patches: no tree, flower or fern of Earth's stands in an alien grove, and the gate always stands among its own family.

Deserts, bare rock and ice stay what they are. Every family of a world leans to the gate's pigment, so that they read as one life.

## Later: named, not built here

| What | What it waits on |
|---|---|
| Dunes as relief; badlands; canyon mesas; tower karst; frost polygons; fjords | The land's shapes: rules 3.4, 3.8, 3.5, 3.3, 3.9, with the land up close's phases 7 and 8 |
| Craters on airless and Martian worlds | Rule 2.9 |
| A locked world's twilight lands: plants on the lit side of every slope, low, turned to a sun that never moves (8.6 % of worlds; their rings are made since 2026-12-12) | After the families |
| Coral atolls; the sea's floor; tides | The sea, after its surface |
| Caves and ice caves, the rare gates | 3D geometry under the ground |
| Coastal fog desert; the cloud forest's clouds | Play in 3D's clouds (taken out by the owner, 2026-12-11) |
| Glaciers' crevasses, ice sheets' forms | The land up close's phases 6 and 7 |

## Looks to come

Section 6 of the rules names the looks the map can give; each is named in Play in 3D's table when its phase builds it, never in the 2D game's lists
(the 2D game is a separate game, 2026-12-13: part 02): desert `reg`, `badlands`, `fog`, `martian`; plains `steppe`; savanna `thorn`; forest `rainforest`, `montane`; jungle `monsoon`, `karst`; ice `sheet`,
`drybare`, `titandunes`, `titanlakes`, `nightside`; beach `flats`, `fjord`, `atoll`; swamp `reeds`, `saltmarsh`; volcanic `flows`, `shield`, `hell`,
`sulphur`; rocky `craters`.

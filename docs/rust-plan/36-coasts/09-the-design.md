# 9. The design

Part of [the coasts' plan](../36-coasts.md), **a proposal, nothing built**. Marks: [part 12](12-choices-risks-sources.md#marks). The rule that tells each stretch of each world's shore what it is, and how each kind is made. **Every figure of ours here is a first number to try** [M], to be set in an open copy.

## In one paragraph

A world has one small table of what its coasts go by. At each point of land near the sea, three slow fields say how hard the rock is there, how open the shore lies to the waves, and how much sand comes. From them one length is worked out: **how far the sea has cut into the land**. Where that is far and the land climbs, there is a cliff as high as the land stands that far in; where it is little, the shore is what it is today, and the sand, the rock or the mud on it goes by the same fields. Nothing is placed by hand, nothing needs to know what lies along the shore: each point works out its own.

## 1. A world's table

Worked out once as the world is made (`world/src/map/coasts.rs`), given to the shaders in the block every one of them reads, never in their text:

| | From | Used for |
|---|---|---|
| **Its coast's rock, and how fast the sea cuts it** | The bedrock (`rock_of`); lava where it ran; soft beds on coasts the map says were filled; chalk ([below](#4-chalk-when-expected)) | The cut; the cliff's face; the beach's stuff |
| **How long its sea has stood at this level** | Its ice ages, its age (`Sea::history_on`) | The cut. A sea that just rose has cut nothing: plunging shores |
| **Its waves' strength** | Its wind, its pull, its air's weight: the water's own law ([its part 2](../28-water/02-what-real-water-does.md)) | The cut, the beach's grain and slope, the storm ridge's height |
| **Its tide** | `tides_of`, and a coast's own share | How tall the band the sea works on; platforms level or sloping; barriers or flats |
| **Its life, and since when** | `kit.no_plants`, its age | Chalk, white sand, reefs, marsh, mangrove, dune ridge, weed, wood |
| **One face to its sun** | Its orbit | No tide's band |

## 2. Three fields at a point

Each is a slow change over the ground itself, so no point needs its place along the shore:

- **Hard**: bands of harder and softer rock some 300 m to 3 km wide, running the way the plates' edge runs there, or across it. It makes the sea's cut a quarter to twice the rock's own.
- **Open**: how much open sea lies before the shore the way the wind comes, from the map's cells, and how the shore faces it. None in an inlet or behind an island.
- **Sand**: how much comes: a river's mouth near, a soft cliff up the shore, a gentle shelf, a reef. Today's `shoreLand_` is a first form of it.

And one the land has already: **how fast the ground climbs**, its small relief left out (`canyons.wgsl` `canyonClimb_`).

## 3. The cut

**How far the sea has cut back = how fast it cuts that rock × how long it has stood there × how open the shore is × the band's hardness.**

| The coast's rock | Cut a year [parts 3 and 5] | In 6,000 years on an open shore | So, its cliff on land climbing 1 in 10 [sum] |
|---|---|---|---|
| Granite, quartz | 1 to 5 mm | 6 to 30 m | Under 3 m: none. Its high coasts are hillsides going into the sea as they are |
| Basalt, old | 1 to 3 cm | 60 to 180 m | 6 to 18 m |
| Slate | 2 to 5 cm | 120 to 300 m | 12 to 30 m |
| Sandstone, limestone | 3 to 10 cm | 180 to 600 m | 18 to 60 m |
| Chalk | 10 to 30 cm | 0.6 to 1.8 km | 60 m and more; on land climbing 1 in 30, 20 to 60 m |
| Clay, loose beds | 0.5 to 2 m | 3 to 12 km, held to 3 | On a plain climbing 1 in 200: 15 m of sliding bank |

**Checked against real ones** [sum]: boulder clay cut 5 km since Roman times stands in banks of some tens of metres on a plain; chalk at 20 cm a year stands 30 to 105 m on a gently sloping tableland; granite makes no cut cliff. The rule gives each.

**On our land as measured** [sum, [part 2](02-ours-measured.md)]: it stands some 12 m at 500 m from the water, 25 m at 1 km and 38 m at 2 km at the median place, twice that at the high ones. The cut alone would give chalk 25 to 40 m and sandstone 7 to 12 m: low. Two things raise it, both tried in CO2's first day. The land behind the line keeps its hills, which today fade toward the sea. And a sea that comes back to one level after each ice age takes up its old cliff again, so its years count several times: first number, three [M].

**The line.** Take the ground with its small relief left out: it rises smoothly from the sea. The cut's line is where that smooth ground stands as high as `climb × cut`. It is a smooth line, some way in from the old shore, going in where the rock is soft and out where it is hard.

- **Landward of it** the land is as it is, with all its relief (today's fading of the hills toward the sea is not done there).
- **Seaward of it** the land is taken down to a ramp that falls from the wall's foot, at high water, to below low water within 20 to 200 m: the platform, or a beach on it. Beyond, the sea: the coast has moved in.
- **At it** a wall, on the canyons' rule (four points wide at the least, its line's bends faded before the points lose them).

What comes of itself, with no rule of its own [sum]:

| | Why |
|---|---|
| **The cliff's top goes up and down** | The line is level on the smooth ground; the true land there has its hills and hollows. Cut through a hill the cliff is high, through a hollow low: the seven crests of a chalk coast |
| **Hanging valleys** | A dry hollow cut by the line ends in the air at its own height |
| **A way down to the beach, and a river's gap** | A river's valley reaches the line at its river's height, near the sea's: the cliff opens there. Three river valleys cut Normandy's 130 km |
| **Headlands and bays** | The hard field: the line goes in at a soft band, out at a hard one |
| **No cliff on a plain, in an inlet, on a young sea, in thin air** | Each makes the cut or the climb next to nothing |

## 4. Chalk, when expected

A coast is told chalk when **all** hold: the world's rock is limestone; it has life in its sea and has had it long; the coast is open; the land there is a gently sloping low tableland that the cut line reaches at 30 to 160 m. Then: the chalk's rate of cutting, its white upright face, its flint rows, its brown cap, flint shingle at its foot.

**How seldom** [M]: limestone is one rock in four or five among the worlds that can have it; perhaps half of those have life enough; on such a world a tenth to a third of the open coast. So one living world in eight or ten has chalk cliffs, and there they run for tens to hundreds of km. A dead world, a young one, one with no limestone: never, by the table.

## 5. Which shore a point gets

In this order; each "how much" is a share from 0 to 1 that changes over some hundreds of metres, never a switch:

| | When | It gets | Step |
|---|---|---|---|
| 1 | The sea freezes there | An ice shore | CO11 |
| 2 | Lava ran there, and is young | A low black wall, black sand in pockets | CO3 |
| 3 | Not open, gentle, a tide | Mud: salt marsh (life, not hot), mangrove (life, warm), bare flats (no life), a salt flat (hot and dry) | CO8 |
| 4 | Warm, clear, life | A reef off it (built), white sand behind | CO1 |
| 5 | The cut's line stands 10 m and more over the sea | A cliff, by its rock | CO2, CO3 |
| 6 | It stands 2 to 10 m | A low bank behind the beach or the rock | CO3 |
| 7 | Sand comes, or the line goes in (a bay) | A beach, its stuff by [part 4](04-beaches.md)'s table | CO1, CO4 |
| 8 | Hard rock, little sand | A rock platform, a low rocky shore, pools, skerries | CO7 |
| 9 | A gentle bed, much sand, a small tide | A barrier off it, a lagoon behind | CO9 |

## 6. Sand's great forms, at a point too

A barrier is a ridge of sand where the waves break on a gentle bed. **Rule**: on an open sandy shore with a small tide, the bed's level line some 4 m under the sea is raised into a strip of sand 200 to 400 m wide and 2 m over it, with an inlet wherever a slow field says so, every 5 to 30 km. Where the bed is gentle that line lies kilometres out: a lagoon between. Where it is steep the line lies at the beach's own foot: nothing is added. Across a shallow bay's mouth the same line runs straight on: a bar, and the bay is a lagoon; with an inlet at one end, a spit [sum].

## 7. What stands before the cliff, and what is hollow in it

[Part 10](10-cliff-arch-needle.md). **Where** [M]: at a headland (the hard field's points) of an open cliff 25 m and more high in bedded or columnar rock (chalk, limestone, sandstone, basalt), one headland in six has something; there, from the land out to sea and each with its own chance: a cave in the cliff, an arch, a stack or needle, a stump awash. Slate: fins and clefts. Granite: blocks and low castles off the point, never an arch. Clay: nothing.

## 8. The line on the map

What the land's points cannot do is the coast's shape from 1 km to 100: inlets that branch, belts of islands. That is the map's (`world/src/map/`), and step CO10's: a drowned valley's branches kept as far up as the sea reaches; before a coast the ice cut, a belt of low rock knobs to the sea's level and a little under. **[The measure](02-ours-measured.md) says the figure is there already**: by rulers of 2.5 to 80 km our lines are as crooked as real ones, on world 3000 more. The step is for these shapes themselves, and can wait.

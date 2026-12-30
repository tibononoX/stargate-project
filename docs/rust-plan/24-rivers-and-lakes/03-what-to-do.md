# Rivers and lakes, 3: what to do

Part of [rivers and lakes](../24-rivers-and-lakes.md). The figures that were lacking, how others do it, three ways weighed, one recommended, then the steps. What is my own judgement says so. Written before anything of it was built: what is in the game now is [part 4](04-what-was-built.md)'s.

## The figures that were lacking

Width, depth, patterns, mouths and lake kinds are in [3.10 and 3.11](../../terrain/3.10-3.11-rivers-lakes.md); the ground beside a river in [river flats](../20-the-ground/35-river-flats.md). What they do not have:

| | Figure | From |
|---|---|---|
| How steep rivers are | 2.6 m/km the world's mean reach; gentle under 10 m/km, steep over 40 | [a] |
| | A great lowland river: 0.08 m/km (the Red River of the North, 72 m in 890 km) | [b] |
| Speed | `v = R^(2/3) × S^(1/2) / n` m/s: R the depth of a wide river (m), S its fall (m/m), n its roughness: 0.0125 smooth concrete, 0.05 rough stone; lower as it fills, higher with summer weeds | [c] |
| | By it [my sums, n 0.035 to 0.05]: 70 m wide, 1.6 m deep, 1 m/km: 1.2 m/s; a brook 0.5 m deep at 30 m/km: 2.2 m/s; 9 m deep at 0.1 m/km: 1.4 m/s. Speed grows only as `Q^0.1` downstream | [c, d] |
| Which flow shapes the bed | The flood of every 1 to 2 years, not the year's mean | [d] |
| Pools and riffles | One pool every 5 to 7 widths, in gravel or coarser only; pools outside the bends, riffles where the river crosses over | [e] |
| Kinds of bed by steepness | Pools and riffles under 15 m/km; a plain bed of cobbles 15 to 30; steps and pools 30 to 65, a step every 1 to 4 widths; cascades over 65 | **from memory** (Montgomery and Buffington 1997): no copy could be opened |
| Rapids | Need flow, fall, narrowing and things in the way; where hard rock crosses the bed. No figure | [f] |
| Falls | Count from 1.5 m high (some say 6); most where hard rock lies over soft, at a fault, or where a side valley hangs over a glacier's trough. Kinds: plunge (clear of the rock), horsetail (on it), cascade (steps), tiered, block (a wide sheet). The pool below is deep; no size given | [g] |
| | A fall walks upstream 1 mm to 10 cm a year (Niagara: 1 m a year about 1900) | [h] |
| Old bends | Cut off across the neck; sealed from the river in a few years to some decades; one known bend 4 km round | [i] |
| Dry beds | Run after rain only, in sudden floods ("a river in under two minutes"); braided on a basin's floor, from the foot of its fans; the water sinks into the bed | [j] |
| Small mountain lakes | In a cirque, behind a lip of rock or moraine. No size given | [k] |

Not found: how a river's flow goes through the year by climate (the page asked for is gone); a figure for when white water begins.

## How others do it

- **The rivers first, the land from them.** Génevaux and others (2013) grow the tree of rivers up from the mouths, give each node its height as they go, and build the land from the rivers' own pieces: the water cannot climb, the land was made to fit it [S263 of [the sources](../../terrain/sources.md), read in part earlier]. Red Blob Games' maps: "basins first, rivers second, heights last" [S260, a summary]. **This game does the first half** (map, tiles, streams all fall) **and then lays relief that does not know the rivers on top.**
- **A tree at one point, nothing stored**: Dendry (2019), a function that gives the distance to a branching pattern built on the fly; some ten seconds for 512 by 512 points on four cores [l: its code's page read whole by a helper; the paper is over the size the reader takes]. Far too dear for each pixel; our tiles do the same work once a tile.
- **Moving water without a simulation.** Flow maps (Portal 2, 2010): a direction painted a texel, the ripples slid along it in two copies half a turn apart; they stretch and pulse ([the lava plain](../20-the-ground/21-lava-plain.md), its sources). Tiled directional flow (van Hoesel, 2010): the surface cut in squares, each with one direction, its ripples turned to it and mixed with its neighbours'; ripples stay across the flow, more and smaller where it is fast; its faults: the squares show where the flow is even, and in the highlights [m, read whole by a helper]. Rivers animated from their banks' shape alone (Yu and others, 2009) and a bed carved with its current drawn from a tree of flow pieces (Peytavie and others, 2019): **known by their summaries only**, the papers were too large to open [n, o].
- **Waterfalls**: Emilien and others (2015) lay a net of rivers, falls and pools on a given land and size each from the water it carries [p: its summary only; the paper was refused].
- **Games**: nothing usable found. Star Citizen showed "river tech" in 2022, no word of how [a search's summary]. From memory, unchecked: Minecraft keeps its rivers at the sea's level, which is why none of them falls; No Man's Sky has no rivers.

## Three ways

| | What it is | The world's making | A tile's making | The frame | Stops the climbing |
|---|---|---|---|---|---|
| **A. The line rules** (recommended) | The water takes its height from its river's own line, and the land near is fitted to the line, up and down, at every size | Nothing | Nothing, or one number more a river | Nothing a frame; four noises more a point of a piece near a river, once, when the piece is made | Yes, wholly: the line falls all the way [proved, part 2] |
| **B. Courses found on the finished land** | The finest land stored on a grid, hollows filled, water run down it | A grid of 6.5 km: 14 million cells, 1 to 2 s and some 110 MB [my sum]; of 407 m: 3.6 billion, out of reach | The courses read from it | Nothing | No: the land near (rolling land from 8.6 km, hills) is added after, and finer than any grid a world can hold |
| **C. Lines fitted to the land, a tile at a time** | When a tile's rivers are laid, the land is asked along each one and its bed made the lowest so far | Nothing | Some 6,500 asks of the land a tile; the walk paid 80 µs an ask: half a second a tile [my sum], on the processor | Nothing | Half: it follows dips, but a line that falls through land that rises must still cut it; and a tile no longer stands alone, its rivers' heights come from the tile upstream |

**A, because the fault is not where the rivers run but what is laid on them afterwards.** The courses and their beds are sound; B and C make new courses and leave the cause in place. A is also the only one that keeps "any point, alone, from the seed".

What A is, as three rules for the near land (`landAt`, `banksAt`, `waterOn`):

1. **The water's top is the line's**: the bed kept (`r.z`) and the depth, never `h - bank`.
2. **Everything laid on the land yields on the line**: the hills' low with the hills, craters, lava. Today only the hills and the finest bumps do.
3. **The rolling land near a river is counted from the river**: in place of its own height, its height less what it is at the river's nearest point, taken upward only (rounded at nought), going back to its own height over a quarter of each size's length (20, 9.5, 4.5 and 2.2 km). So the river lies in a gentle valley of the rolling land, at most some 4 degrees, 1 as a rule [my sums], and the land between rivers rolls as before. The river's nearest point is had from its distance in the nine cells already read. **Stilling the rolling land on the line alone will not do**: where it is low beside the river, the river would stand on a dike up to 350 m high.

What A leaves: land of the tile itself lower than the line (part 2, cause 3). The first step measures it; if it is often more than a few metres, the tile's rule fills as it cuts (`carvedAt`, both ways within the valley's floor), which is what a river does with its gravel.

## Steps

RW1 stops the uphill rivers. Hours are of work, for one session; each step ends looked at in an open copy driven by orders.

| | Step, and what the player sees | Touches | Hours | How it is checked |
|---|---|---|---|---|
| RW1 | **The water on its own line.** **Built** on 2026-12-26 ([how](04-what-was-built.md)). No river climbs, anywhere; rivers of the uplands lie in gentle valleys | `made/rivers.wgsl` (`banksAt`, `waterOn`, `hilly`), `made/pieces.wgsl` (`landAt`), `made/inputs.wgsl` (the rolling land by a river); the far rule's twin (`midAt`); perhaps `tile.wgsl` `carvedAt`. Every world's land near its rivers moves | 10 to 16 | The walk (beside the notes) made an example of the crate `world`: no stretch climbs over 0.5 m in 800 km on worlds 3000 and 66; it also counts how far the tile's land lies under the line. Then the places of part 2's table, from a jumper |
| RW2 | **No river up a dry hollow.** **Built** on 2026-12-26 ([how](04-what-was-built.md)). A closed lake's rivers run down to it; none leaves over the rim | `map/water.rs` (`closes`, `settle`: the hollow's dry cells drained to the lake, their flow ended there), `map/valleys.rs` `cut` | 3 to 5 | A test of the map: in a closed hollow no cell's way leads to a higher bed. One such lake looked at from orbit |
| RW3 | **A river tells how it runs.** **Built** on 2026-12-26 ([how](04-what-was-built.md)). Nothing seen yet: its fall (m/m), its speed (the rule above), how far along it a point is, which bank is inside a bend and how tight (the number [river flats](../20-the-ground/35-river-flats.md) asks for) | `tileRivers.wgsl` `riverKept` and its unpacking (`made/rivers.wgsl`), `worlds/ground.rs` `Here`. One texel more a cell if no room is left | 5 to 8 | The walk prints fall and speed; a test that the distance along grows down every river |
| RW4 | **The water runs.** **Built** on 2026-12-26 ([how](04-what-was-built.md)). Ripples and lanes slide downstream, faster in the middle and where it is steep, slack in the pools; white where it is steep or over rock; a lake stays still | The water's own drawing (`nearWaterPaint.wgsl` `waterOver`, `sea.wgsl`), by the distance along and across: no flow map, no simulation | 10 to 16 | Looked at on a brook, a river of 70 m and a great one, from the bank and from a jumper; the frame's time before and after, by night |
| RW5 | **Rapids and falls.** **Built** on 2026-12-27 ([how](04-what-was-built.md)). Beds by their steepness (the table above): pools and fords, steps, cascades; a fall where a stream joins a glacier's trough or a canyon, with its pool and its white water; heard from afar | `tiles/chords.rs`, `tiles/twigs.rs` (a bed's fall gathered in steps, by its river's own draw), `made/rivers.wgsl` `riverBed`, the sound's list of what a river is | 12 to 20 | Driven to three falls and a gorge; the walk counts falls a 100 km by steepness |
| RW6 | **A lake's shore is the land's.** **Built** on 2026-12-27 ([how](04-what-was-built.md)). Bays, capes and islands where the land dips under its level; its way out at the lowest place of its rim | `cube.wgsl` `lakeAt`, `tile.wgsl` `filledAt`, `map/valleys.rs` (where the outlet's river begins) | 8 to 14 | Two great lakes from orbit and from a boat's height; no water outside its hollow (a test of the tiles) |
| RW7 | **Small lakes of every kind.** **Begun**: craters', valleys' and mountains' lakes done on 2026-12-29 ([what is left](../24-rivers-and-lakes.md)). A lake in a wet crater, a tarn under a cirque's wall, ponds behind a moraine, old bends beside a wandering river | `tiles/lakes.rs` (more kinds of district), `map/shapes.rs`, `rules/meres.wgsl` | 8 to 12 | One of each found by the game's own placing and looked at |
| RW8 | **The year.** High water in the thaw or the rains, low water with bare bars, beds of dry lands that run after rain only | The flow by the season (`map/water.rs` keeps the year's mean: what share falls in which season), `waterOn` (depth by it), the dry bed's look | 6 to 10 | One river at four dates; one dry bed dry, then running |
| RW9 | **Bends as wide as they are.** A wandering river swings over 15 widths, not 6; its outer bank steep, its inner one a bar: with [river flats](../20-the-ground/35-river-flats.md) | `tileRivers.wgsl` (the wave; the distance to a steep wave is not its height: to be set right), the ground's drawing | 8 to 14 | From 500 m up: three bends as the river flats' page asks |

80 to 115 hours in all. RW1 and RW2 stand alone and come first. RW4 needs RW3; RW5 needs RW1 and RW3. RW6 to RW9 in any order.

## The owner's choices

**All four settled as advised on 2026-12-26 ("Yes, plan approved").** As they were put:

1. **Way A, and RW1 at once?** My advice: yes. It moves the land beside every river over some 100 m up (free while in development) and changes how river country looks: gentle valleys where rivers now ride the swells.
2. **Who makes the water run (RW4)?** "The water is to be made anew" (the owner, 2026-12-25). My advice: RW3 here, since it is the rivers' own numbers, and RW4 as part of that remaking, from this page's figures.
3. **True falls, or white water first?** A fall needs a step in the land that the mesh can hold. My advice: steepness, white water and sound first, true falls at the few places where they belong (a trough's side valley, a canyon's head).
4. **Rivers that swell and run dry by the season (RW8), and wider bends (RW9)?** Both change the look of what is there now. My advice: yes to both, last.

## Sources

Pages [a] to [k] and [m] were read by a helper that opens pages, whole unless said; its report is what I read.

- [a] https://en.wikipedia.org/wiki/Stream_gradient. [b] https://en.wikipedia.org/wiki/Flood (its first fifth). [c] https://en.wikipedia.org/wiki/Manning_formula. [d] https://en.wikipedia.org/wiki/Discharge_(hydrology).
- [e] https://en.wikipedia.org/wiki/Riffle-pool_sequence. [f] https://en.wikipedia.org/wiki/Rapids. [g] https://en.wikipedia.org/wiki/Waterfall (its first 40,000 characters). [h] https://en.wikipedia.org/wiki/Knickpoint.
- [i] https://en.wikipedia.org/wiki/Oxbow_lake. [j] https://en.wikipedia.org/wiki/Arroyo_(watercourse), https://en.wikipedia.org/wiki/Wadi. [k] https://en.wikipedia.org/wiki/Tarn_(lake).
- [l] M. Gaillard and others, "Dendry: a procedural model for dendritic patterns", I3D 2019, doi 10.1145/3306131.3317020; https://github.com/mgaillard/Noise.
- [m] https://catlikecoding.com/unity/tutorials/flow/directional-flow/.
- [n] Q. Yu, F. Neyret, E. Bruneton, N. Holzschuch, "Scalable real-time animation of rivers", Computer Graphics Forum 28(2), 2009, https://maverick.inria.fr/Publications/2009/YNBH09/.
- [o] A. Peytavie and others, "Procedural riverscapes", Computer Graphics Forum 38(7), 2019, doi 10.1111/cgf.13814.
- [p] A. Emilien, P. Poulin, M.-P. Cani, U. Vimont, "Interactive procedural modelling of coherent waterfall scenes", Computer Graphics Forum 34(6), 2015, doi 10.1111/cgf.12515.
- D. Montgomery and J. Buffington, "Channel-reach morphology in mountain drainage basins", GSA Bulletin 109 (1997): not opened, its figures above are from memory.

# 13. Wet ground: marsh, swamp, bog, mangrove, ribbons

Part of [the biomes plan](../BIOMES_PLAN.md), its phase 8: how it works. What it checked and left is in [part 09](09-what-each-phase-did.md). Code:
web/src/tuner/camera/wetGround.ts unless said.

## How wet a place is

Nothing is kept for it. Each point of the land already knows how high it stands over its own water ([part 12](12-the-water-near.md): terrain.ts
`WATER_KEPT`), and that says most of it. `WetHere`, five numbers:

| Number | From where |
|---|---|
| `low`: how high over its fresh water, m (under 0: how deep in it) | Its lake's level, or its river's: a river's ground is told as rising 4 cm a metre off it, so 1.2 m is some 20 m away. None by a salt lake (`SALTED`), nor for the sea's own water (`seasOwn`: as high over it as over the sea) |
| `tan`: how steep its big forms are | As its covers have them. Its normal is the chart's, up y: never read against the way up at the gate |
| `floor`: how much of a valley's floor it is | relief.ts shapeFrom |
| `tide`: how far its coast is out of the waves | The planet's country (26 km: look.ts), or a river's mouth |
| `soft`: how much `low` changes over a pixel | The card's alone |

## Which cover it makes (`wetShares`; in the chain, cover.ts coverWeights)

| Cover | Where |
|---|---|
| Mangrove, salt marsh | Between the tides (0.6 m under the sea to 1.2 m over) of a flat coast out of the waves; mangrove where winters stay over 18 °C; not on a desert's coast. Before the beach |
| Green ribbon | By fresh water in a dry land (its rain under its dry edge), up to 6 m over it: some 130 m from a river, stopping dead |
| Bog | By still water where the year is under 3 °C; the cold woods' lowest flats (raised bog); where it rains over 1.2 m a year under cool summers, but on steep ground (blanket bog) |
| Swamp forest | By still water where trees grow and the year is over 14 °C |
| Marsh | By still water, the rest: from 2 m deep to some 1.2 m over it |

**By a river** (`RUNS`; the owner, 2026-12-16: the trees round it its biome's own, none in it) there is no swamp, no bog of its water's and no willow: its biome's
trees stand down to its bank, its water is open, and at its edge alone a fringe of reeds and sedges, up to some half a metre over it. None on bare gravel.
`WetHere.run` tells a river's water from a lake's. A dry land's river keeps its ribbon.

Each edge moves with the choosing field, as the other covers' do: a marsh 0.3 to 2.2 m high, wide here and a bare bank there. Its plants have all the
water they need whatever its rain (`WATERED`): a desert river's trees grow whole. A bog's do not.

They are on no map, narrower than its cells. coverMap.ts `OFF_MAPS` says beside which covers each may lie, so that a world makes the pictures of their trees
only if it can have them. From afar a dry land's ribbon is drawn along its rivers by their share of a cell (`RIBBON_FAR`, in globeGlsl.ts groundAt and
system/surface.ts alike).

## What stands in it

- **Low plants, zone by zone** (`WET_ROWS`, `wetKind`): what may lie in a cell of the small lattice is replaced by its zone's own, by height over the water.
  A marsh: lilies from 2 to 1 m deep in still water, reeds and cattails (papyrus where it is hot) to the water's edge, sedge tussocks, then iris and
  flowers in tall grass. What floats lies on its water (`FLOATS`), the rest on its bed.
- **Trees** (treePlaces.ts `wetTreeOf`, `WET_BY`): willows and alders (beeches, or birches) from 0.8 m over a marsh; swamp cypresses in up to 1.5 m of water, trees
  of the roof and palms where it is hot; sick pines, small, on a bog; mangroves to 0.6 m under the sea; poplars and willows on a ribbon, palms where it
  is hot.
- `treeStands` and the same in thingPlaces.ts say what may stand in water; all else keeps to dry land as before.

## What is painted (nearWaterPaint.ts, glTrial.ts)

Black mud at the water's edge and under its trees, where a bare bank has gravel; a bog's pools (`POOLS`: 15 % of it, soft blobs of the look's noises, none
where it slopes, under its snow in winter); dark water with the sky on it down to some 1.5 m, then its lake's own colour.

**In the Rust game a mangrove's ground has a fifth of a wood's shade** (ticket 229, 2026-12-31; `world/rules/made/crowns.wgsl` `tideOpen_`): it is a fringe 1.8 m high up the shore, with open water beside it, and light comes in
under it from the side. Shut in as the heart of a forest is, with a forest's litter over its mud, it was a black band along the whole shore. Its trees' own shadows fall on it as they are.

## Checking it

The card's plants against the processor's, in the game's console: `compareTrees()` (glWoods.ts), `compareThings('small')` (glThings.ts). World 3000: a marsh at
-41.221, 64.861; swamp cypresses at -19.171, 39.482; a tropical swamp with lilies at -3.128, 41.318; mangroves at -3.620, 118.832; a bog at -41.755, 10.073; a
salt marsh at -40.582, -64.773; an oasis at -18.744, 152.085.

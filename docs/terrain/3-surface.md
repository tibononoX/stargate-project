# Terrain rules: what shapes the surface, place by place (3.1 to 3.7)

Part of the terrain rules: [the index](../TERRAIN_RULES.md) says which section is in which file; the [S…] are in [sources.md](sources.md).

## 3. What shapes the surface, place by place

### 3.1 Water: rivers, lakes, coasts

- **Says**: rain that is not evaporated runs down the steepest way, gathers into streams, then rivers, which cut valleys and carry the land to the sea or
  to a closed basin. A river grows longer with the land it drains: Hack's law, length about `1.3 × A^0.6` (km, A in km²). Valleys are V-shaped where
  rivers cut, flat-floored where they wander and flood; rivers meander on flat land (bends about ten widths long), fan out at mountain feet (alluvial
  fans), build deltas at calm coasts. A basin with no way out (a desert's, behind ranges) fills to a salt lake or dries to a salt flat.
- **Numbers**: runoff = rain − evaporation (section 4); a river shows where it drains over 100 km² in a wet land, 1,000 km² in a dry one; wadis,
  dry most of the year, in deserts. Lakes where ice scoured the land (3.2), in rifts, in craters, behind lava flows, and thousands in thawed
  permafrost.
- **Other liquids**: Titan's rivers and seas are methane and ethane; its land is carved by them the same way, more slowly.
- **Coasts**: rocky and cliffed where land rises or waves are strong (westerly storms), sandy where rivers bring sand, muddy and marshy in calm deltas
  and estuaries; fjords where glaciers met the sea (high latitudes with mountains); coral reefs and atolls in warm clear shallow seas where life builds.
- **In depth**: rivers in 3.10, lakes in 3.11, coasts drowned or built out by the sea's history in 3.9.
- **Source**: [S16], [S9]. **Seeded**: by the global map (section 9), no draw.

### 3.2 Ice: glaciers and ice sheets

- **Says**: snow that does not melt in summer becomes ice; on land it flows as glaciers and ice sheets. They carve U-shaped valleys, cirques, sharp
  ridges and horns, scour lakes, leave moraines and drumlins; where they reach the sea, fjords. A sheet over a whole region (Antarctica) is a
  white dome some 2 to 4 km thick, flat inside, its edges glaciers between mountains.
- **Numbers**: ice stays above the line where the summer's mean is about 0 °C (the equilibrium line), which follows the lapse rate (4.6); an ice sheet
  where the yearly mean is under about −10 °C and snow falls; on a world whose whole year is under about −15 °C, ice to the coasts and frozen seas.
  Valleys that glaciers held lie where the mountains reach some 1,000 m over the summer snow line, and in the last ice age's reach on a world whose
  climate the seed has swung (stream 2012: none, mild or strong, its ice reaching 10° to 20° nearer the equator than today's; when a world may have
  them at all, and what else they leave, in 3.9).
- **Source**: [S16], [S9]. **Seeded**: stream 2012.

### 3.3 Frozen ground

- Where the yearly mean is under about 0 °C, the ground is frozen below (permafrost): its surface in summer cracks into polygons 10 to 30 m across, heaves
  into mounds (pingos), and thaws into lakes; on slopes, soil creeps down in lobes. The tundra's "thaw lakes" look is this. The cracks
  need a colder year, some −6 °C or under [S248]. Each shape in figures: [the ground, 19](../rust-plan/20-the-ground/19-frozen-shapes.md).

### 3.4 Wind: dunes and desert pavement

- **Says**: wind moves sand where it is dry, bare and windy enough; the thinner the air, the stronger the wind must be (Mars needs gusts of tens of
  m/s; Titan's thick air moves its grains easily) [S17]. Most of a desert is not sand: stony plains (desert pavement, a skin of pebbles left when the
  wind took the fine dust), bare rock, dry riverbeds; sand seas are some 20 % of Earth's deserts.
- **Dune shapes** by how much sand and how the wind turns: little sand and one wind, crescents (barchans); much sand and one wind, ridges across it
  (transverse); two winds, long ridges along their mean (linear, seif: Titan's, some 100 m high, 1 to 3 km apart, along its equator); winds from all
  sides, stars. Giant dunes some 1 to 3.5 km apart, which the air's lowest layer may limit [S18] (argued).
- **Rule**: dunes where the yearly rain is under some 250 mm, the plants sparse, sand is there (sandstone or granite land upwind, or old sea and river
  beds) and the wind's strength (`stormPower`, the belts' winds) passes the threshold for the air's density and g; their kind from the belts' winds
  (trade winds steady: barchans and transverse; where two belts meet: linear).
- **Source**: [S17], [S18]. **Seeded**: by the map, each field's ridges by its cell's hash.

### 3.5 Dissolving rock: karst

- Limestone in a wet land with carbon dioxide in its soil (life breathing) dissolves: sinkholes, dry valleys, caves and underground rivers; in hot wet
  climates, towers and cones (Guilin, Halong Bay). Needs limestone, rain over some 500 mm, and soils with life; none on a dry or lifeless world.

### 3.6 Caves

- Three kinds: solution caves in limestone (karst, 3.5), lava tubes in basalt shields (wider under low gravity: on the Moon, possibly a kilometre),
  ice caves in glaciers and in cold volcanic ground. The game's caverns (`cavern`, `icecave`) are kept rare (the owner's rule: about 1 world in 500
  each); the rule only says which kind a cave is from the province it is under.

### 3.7 Slopes and hillsides (the land one walks on)

- **Says**: loose material lies at most at its angle of repose, about 30 to 35° for dry sand, scree and gravel, whatever the gravity; soil-covered
  hills rarely over 25 to 30°; only solid rock stands steeper, cliffs only in strong rock. Hilltops are rounded where soil creeps, hill feet concave
  where water washes; rivers' long profiles concave, steep at their heads, flat at their mouths. Screes and fans gather at the foot of every cliff.
- **Rock by rock**: granite in domes, tors and rounded boulders; basalt in columns, steps and dark blocky fields; sandstone in flat-topped mesas,
  buttes, arches and banded cliffs; limestone in pale crags, pavements and towers; slate in jagged sharp crags and thin flat shards; ice smooth, cracked,
  blue in its depths.
- **Rule** (3D): no slope steeper than its material holds (as GROUND_PLAN's tests ask); the heightfield worn by water's way (section 9) rather than
  pure noise; "no marbled patterns" (the owner's): warped noise kept to folds under a fifth of their length.

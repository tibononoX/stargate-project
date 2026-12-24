# The ground, 16: every kind into the game

Part of [the ground](../20-the-ground.md): how T4 ([part 9](09-making-the-textures.md#the-steps)) and M4 ([part 10](10-in-layers.md#the-steps)) are done, by Game - Rust conversion.
**Agreed on 2026-12-24, and done that day**: its five pieces are in `rust-conversion` since `c93c5771`, with [part 17](17-seen-from-above.md). Left: the browser version timed with them. Asked whether all the other new grounds go in the game after the ice, the owner: "Yes, all of them". Ice goes first, by itself ([part 15](15-ice.md)).

## What it is held to

What the owner has asked of these grounds, each looked for in the pictures of each piece before it is handed over:

| The owner's words | So, in the game |
|---|---|
| "we'll need all those anyway, for variety"; of the grass, "keep both for variety too" | **None left out**: every look of a kind lies somewhere, chosen by the place, more than one of them within a walk |
| "stone type should be taken into account properly too" | Rock, scree, gravel and the stones laid are painted by the world's own stone, never by one for all |
| "Some faint grid-like pattern is still visible" | 60 m from above with no rows and no repeat, before each piece is handed over |
| Of the grass: "it lacks the brown soil under it", "looks like beans" | Brown soil in its gaps, long flat blades, seen at a boot and standing |
| "make sure it can be colored by the seed like the actual grass does" | Its green, its straw and its soil are the world's own: looked at on a world of another colour |
| "depending on biomes and seasons, for ex: autumn in a forest should have leaves on the ground" | Leaves by the wood over them and the time of year; none where nothing grows |
| Stones that "can mix with snow/dirt/sand etc"; small ones settled with World - Plant generator | Laid by the rule the solid ones go by, so that a block and its broken pieces lie together |
| The look rules | No wavy bands, no flat ovals, quiet places; a lifeless world has nothing of life |

## How

- **A look is a kind of its own**, as the three ices are: two layers each, its share of its kind by the place. The two strongest at a place meet by their heights, as today's kinds do, so no look ends at a line, and
  the same rule says it in the rings, where they are worked out anew and from afar. Eleven kinds and three ices become 28: 56 layers, some 78 MB where there are 39 with the ice [worked out]; painted one a beat, a second in
  all. If that is too much, a world is given room only for those it has.
- **Which look lies where**, by what the land already tells there, its borders ragged over some 5 to 30 m: earth crumbly under trees and in the damp, packed on open flats, stony on slopes and thin soils; sand rippled in the open, smooth in the
  lee and by the water, pebbly where the wind has carried the fine away; rock broken where it is young and steep, worn where old and low, in layers where the stone has beds. The others: patches, the drier look on rises.
  Written for the first three (`rust/draw/shaders/ground/looks.wgsl`), 2026-12-24, by the globe's own noises: the chart's is laid anew every 1,500 m. By chance over 6,000 places, how much of each a land would show [worked out, not seen]: a dry open plain 26 % crumbly, 70 packed, 4 stony; a wood
  94, 1, 4; a slope 8, 22, 70; a desert's sand 72 % rippled, 21 smooth, 6 pebbly; a beach's 4, 89, 7; gentle granite 22 % broken, 78 worn; a slate cliff 14 broken, 85 in beds.
  The next five, 2026-12-24: scree in blocks at its foot and in fine shards from some 30 degrees; gravel washed round by shores and rivers, broken elsewhere; a crust in dry plates, a pan of salt where a sea has dried
  and of lime in few patches elsewhere; mud wet where it is soaked, drying at the edge of that where it rains little; snow eaten by the sun where it stays all year, settled in winter.
- **The kinds first, then their looks** (a fresh helper's read, 2026-12-24): two paints are read at a place, no more. All 28 ranked together, a kind split between two of its looks was overtaken by the next kind: a ribbon of pure grass, or
  of none, round every patch of the earth in it. The two strongest kinds are chosen first, each at its full share; a kind by itself blends its two looks, beside another they change over along a ragged edge a hand to a stride deep.
- **Where stones meet grass or soil** (2026-12-24, seen on a meadow's slope in the first pictures): both were shown over a fifth of their height, right between soils, but on a stone's round top it was
  all of it: pale blurred discs. A stone has a hard edge now, its shade at its foot and darker sides (`overBy_`, `ground/looks.wgsl`), and one part of a ground laid beside another shows the higher of the two
  (`onTop_`, `groundPaint.wgsl`). Drawn by the rule's own text; to be seen in the game.
- **Its colours by the scale**, about its mean, so that near is as far ([ice](15-ice.md) is so already).
- **The small stones** (2026-12-24, seen in the game): `rust/draw/shaders/ground/stones_laid.wgsl`. Two layers more, 60 in all. Asked for once a pixel, laid in the rings with their height; where the ground is worked out anew, in its
  colour alone. The soil between them is its cover's colour less theirs, so nothing is laid past the rings and near is as far. Their tails of sand ask four cells of a grid where they asked nine, and the hollow scooped before
  a stone left with it. **Read by a fresh helper, mended and measured by the rule's own text, no card** (the same day): most stones lay under the soil, a tenth or less of their outlines seen where four fifths were told; they sit
  on it now, a quarter to two thirds seen by their size and their stone, and as many are laid as show what the law has. Near is as light as far within 1 % on earth, 3 % on sand; on scree over dark humus near is 4 to 5 % darker, and
  a mid distance (pixels of 4 cm) 12 % lighter: to be looked at. **Left for later**: frost's rings, whose painted stones lie at their mean, not on the rings the solid ones lie on (G5, what lies where by the land's shape).
- **The fallen leaves** (2026-12-24, in the game; seen in World 3000's woods in their autumn: orange, yellow and brown leaves all over the ground under its trees, some nearly black among the old, lightened since): `rust/draw/shaders/ground/leaves_laid.wgsl`, how many by `rust/world/rules/shed.wgsl`. Four layers more, 64 in all, some 90 MB. A wood of broad leaves sheds in its autumn, half of a savanna's, a
  swamp's and a river's trees with it; a jungle and an evergreen wood a few all the year; firs their needles always, a taiga's, a rainforest's, some of a mediterranean land's. A mixed wood has both, by its share of firs. A wood's floor
  seen from afar takes their mean colour. **Read by a fresh helper, mended and measured by the rule's own text** (the same day): they were laid twice from 130 to 235 m, near and in the far land's colour; cut across at a wood's edge
  (they are smaller there now, whole); an evergreen wood shed needles of firs it has none of; 8 to 16 m off the ground was 7 % darker than nearer or further (within 3 % now, all distances alike).
  **Left for later**: a savanna's by its dry season; leaves gathered in hollows and behind stones; larger ones in a jungle.
- **One text for both**: what paints and colours a kind moves from the editor to `rust/draw/shaders/ground/`, and its propositions call it there. The viewer goes on showing them.
- Today's paint of a kind leaves with the piece that replaces it. Once the last is in, what each of today's kinds has of its own in the laying (which size shows its depth, which face lies at which size) leaves too.

## The pieces

Each is looked at in the game in the same places before and after, timed, read by a fresh helper. Handed over all together, with the pass of [part 17](17-seen-from-above.md) (2026-12-24: from above they were blotchy, the owner).

| Piece | What goes in | Looked at where |
|---|---|---|
| **1. Earth, sand, rock** (built and seen, 2026-12-24) | Three looks each; the world's stone told to the paint | A meadow's bare patches, a desert, a beach, a cliff; two stones |
| **2. Scree, gravel, crust, mud, snow** (built and seen, 2026-12-24) | Two looks each | A mountain's foot, a river's bar, a cold desert, a bog, a snow field |
| **3. Grass, litter, humus** (built and seen, 2026-12-24) | Two looks each; the grass's straw from the kind that stands there | A meadow, a wood, a heath; a world whose grass is not green |
| **4. The stones laid** (M4), with World - Plant generator (built and seen, 2026-12-24) | The painted stones in the place of today's small ones, by `stonesUnder_` and the groups; their mean past where they are seen; their tails of sand made lighter first; the flat flecks strewn today leave | Stony soil, a desert, scree's foot, snow |
| **5. The leaves fallen** (M3's, in the game; built, 2026-12-24) | Broad leaves and needles, by the wood and the season | One wood in four seasons, a taiga, a jungle, a desert (none) |

Then [M5 with G5](10-in-layers.md#the-steps), what lies where by the land's shape. **Small sticks painted in the ground** stay out until the owner has seen them in pictures (part 10, "For the owner").

**Timed for each piece**: what a layer costs to paint; a tile of the rings; a frame standing, and on steep ground worked out anew; the browser version with the last of them.

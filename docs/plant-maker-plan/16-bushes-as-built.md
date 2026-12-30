# 16. Bushes, as built

Part of [PLANT_MAKER_PLAN](../PLANT_MAKER_PLAN.md). Slice 6 of [part 12](12-the-later-slices.md), built in the night of 2026-12-22 as nineteen forms laid
from their numbers, then **made again whole on 2026-12-23**: "Redo all bushes with the generator yes, have them accurate too and more varied" (the owner,
relayed). What a shrub is: [part 09](09-bushes.md). The real ones they are grown after, measured: flora [23](../flora/23-shrubs-dry.md) and
[25](../flora/25-shrubs-cool.md). Where it lives in the code: rust/docs/systems/plants-made.md, a-worlds-numbers.md, where-things-stand.md,
things-drawn.md.

## What there is now

- **Every bush is grown by the trees' grower**, the mats too: the same room, buds, shared vigour and shade (`grow::crown`), in a build of its own
  (`grow::shrub`): its stems sprout at its foot over the years, near equals, each going its own way before its side shoots fill the shrub's outline;
  some die, lose their tops and stay, grey and bare. Then dressed (`dress.rs`): wood, twigs, leaves as the form bears them, flowers, fruit, thorns.
- **Forty forms**, one table (`table/`, `RANGES`), each after real shrubs:

| Lands | Forms |
|---|---|
| Mild | stool (hazel), hedge (hawthorn, blackthorn), canes (bramble), briar (dog rose), elder, holly, rosebay (rhododendron), hebe |
| Cold and wet | thicket (grey willow, green alder), osier (dogwood), dwarf pine, juniper, dwarf birch, bilberry, heather, mat (dwarf willow), krummholz |
| Savanna | thorn bush, umbrella thorn, raisin bush |
| Desert | grey shrub (sagebrush, saltbush), creosote, wands (ocotillo), saxaul, tamarisk, thorn cushion |
| Dry summers, heaths | mound (maquis), mallee, manzanita, sugarbush, broom, rock rose, rosemary, lavender, gorse, tree heath |
| Jungle floors | understorey, melastome, tufted canes (cordyline), hibiscus |

- **Four plants a kind**, each grown apart: a young one, a grown one, one marked by its place (shorn and leaning to the lee, bitten level by what grazes with
  the leader that got away, or another grown), an old one, its middle opened and more of its stems dead. Each bush lying is one of them by its own chance.
  One blown by the wind is turned to the lee of the wind where it stands.
- **A world's own**: eight kinds at most, no two of a form, by eight sorts of places: at most a tall kind and a low one a place; its genes by its seed and
  its place's year, its leaf and its bark as a tree's are drawn there.
- **Placed** as before (`bushPlaces.wgsl`): the things' kinds 0, 18, 22, 24, 34, 35, 56 and 57. Counted as the game lists them, on the mean of three
  places a cover:

| World 3000 | A hectare | | World 66 | A hectare |
|---|---|---|---|---|
| woods, briar | 25 | | savanna, umbrella thorn | 47 |
| meadows, briar | 8 | | jungle, melastome | 26 |
| savanna, thorn bush | 37 | | desert, saxaul | 11 |
| jungle, melastome | 18 | | desert, thorn cushion | 18 |
| cold desert, creosote | 84 | | dry summers, mallee | 30 |
| tundra, dwarf birch | 62 | | dry summers, thorn cushion | 64 |

- **Drawn** as before: their depth first, then lit once a pixel, with the trees' passes; past their models by their pictures, painted from the grown one.
- **Cost**: made on one thread, 76 ms a kind on average for its four plants at both levels (24 to 119 ms, the umbrella thorn 287), so some 0.6 s of one
  thread for a world of eight kinds, on a job's thread; 850 to 3,940 triangles whole, 300 to 980 at the middle level. On the card: 3 to 4 ms on a heath full of them ([part 22](22-what-it-costs.md)).

## What the research changed

- **Few stems, a third of them dead in an old one** (chamise: 9 living, 30 % of its wood dead), not dozens: the old plant of each kind.
- **The lean of the outer stems makes the outline**: a V for the wands (24° from upright, ocotillo's measured mean), a cone to a half dome for the
  creosote, a fan for the umbrella thorn.
- **Leaves only on the newest wood**: how many of a shoot's last joints bear any is each form's own (`leafy`), which bares the inside.
- **A shoot that flowers at its end stops there**, and those under it go on: the manzanita's and the sugarbush's crooked limbs, the tufted canes' forks.
- **Browsing sets the outline and the thorns**: the hedge and the thorn bush bitten level, a leader above.

## What differs from part 09

- Its O15 stands again (tall ones grown), and goes further: the low ones too, by no maker of the flora's.
- Krummholz and the other forms of the tree line grow in cold lands' covers: no cover is the tree line's band.
- **Past their pictures** (3 km the tall, 250 m the low) the ground does not take their colour yet: a heath seen from the air is its ground's.
- **Not there**: wide rings. An old plant's stems already stand round an emptied middle (`Shrub::stand`, its fourth: `hollow` 0.42), as a creosote's ring of 1 m after some 1,500 years (docs/flora/23); a wider one would be a thicket with a hole, young on its rim (`thicketKept_`: none where `there.x` is near 1, for the kinds and the share of patches that do); thickets are built (below). Snow on their stems came with the snow on all plants, 2026-12-26 (`draw/shaders/made/pass_plant.wgsl`).
- Today's six stayed in `kinds.rs` and its tests, as the mushroom did, drawn on no world; gone with the last of today's, 2026-12-23 (part 01, "Gone since").

## Thickets, built on 2026-12-27

One bush among its suckers as one clone: the willow and alder thicket, the dogwood, the hedge, the canes, the dwarf pine, the krummholz, the rosebay and the jungle's
understorey gather in ragged patches 12 to 23 m wide, the tallest in the middle; how much of a kind does, by its own seed (`Shrub::gathers`); as many in all as before (within
1 %, world/tests/thickets.rs), but no more gathered than the patches hold, 18 % of the ground.

- `thicketAt_`, `thicketKept_`, `bushSpread_` (`world/rules/bushPlaces.wgsl`), called by `bushKept_` and `pass_grown.wgsl`; `lies.wgsl` lets those of a thicket touch.
- One bush to a cell of 31 m² leaves gaps, so round one with five others of its kind within 8.5 m stand two or three young ones, on its slope (`filled`, `world/src/strewn.rs`).
- **Found on the way**: `takes` counts by the m², `u_area`: 0.1 a m² offers nearly every free cell to a bush, and its ground says how many stay. A first rule that left
  the area out had ten times too few bushes and cacti, and the land between its thickets bare.
- **Seen** in an open copy on worlds 24 and 27 (leafless there, its dry season), by pictures on 3000 and 338. **Cost**, timed alone at 2560 x 1440, twice each, with and
  without: world 24 with one in view 8.9 to 9.3 ms (105 to 101 frames a second), from 25 m up 8.5 to 8.9, world 3000 8.5 to 9.0, a wood of world 331 11.7 to 11.8.
- **Made cheaper**, the same picture: what lies near is drawn nearest first, as the trees are (`lying.rs`): 0.09 ms less with a thicket before one, 0.02 from 25 m up. Tried and
  left out: a thicket's young in their middle model from 13 m on, 0.01 to 0.08 ms for pixels that changed. What is left is the leaves one sees.
- **Left**: those at the edge of a tile have fewer young ones, their neighbours over it not being counted; past 420 m the card draws the old ones alone.

## What stands where no bush does, 2026-12-29

A jungle's big leaves, a dry evergreen wood's bracken and a beach's driftwood stand in a tall bush's place. Ticket 206 left them the first three tenths of these cells, a third of
what they had; most of the other cells stay empty, their bush not kept. Now such an empty cell may hold one of them (`afterBush_`, `world/rules/treePlaces.wgsl`).

- **Counted** round some forty places of worlds 3000, 27, 2 and 53, a hectare: leaves 6.4, now 13.5; bracken 4.2, now 10.4; driftwood 0.6, now 1.4 (two beaches alone).
  Bushes the same, but for up to three in a hundred that give way at a few places. By sums, two thirds to four fifths of what stood before ticket 206; the rest would take the bushes' own cells.
- **Seen** in jungle gaps of worlds 27 and 3000, before and after, and a dry wood of 27, after alone. **Cost**, timed alone at 2560 x 1440, twice each, with and without: none over
  what two runs differ by (world 27's jungle 7.9 and 7.6 ms against 8.0 and 7.5, its dry wood 12.9 against 12.9, world 3000's gap 14.9 against 15.6, a near leaf hiding much there).
- **Tried and left out**: a greater share for each of these cells. It brought back 1.2 to 2 times: the leaves stand in gaps, where each such cell holds one already.
- **Not touched by ticket 206 after all**: a savanna's big mounds have cells of their own (`moundOf_`), and a heath had no such plant on these worlds.

## Found on the way

- A stem that reached its outline's side under the height its shoots begin at, or went over it leaning out where the crown is still narrow, found no room
  and stayed a stump, one old umbrella thorn in five: it now climbs on until it is in its crown's room.
- Chance killed every stem but one of some old ones: most of a bush's stems live, however unlucky.
- A cover without a low kind fell back on kind 0, the tall one: `bushAt_` answers none, and `keptAt` keeps none.

# Detail that changes in sight

The owner, 2026-12-16, after a night flight over world 3000: "Switching LODs should be as discreet as possible, the user should notice it as rarely as possible", and the planet's whole
detail "will need full rework/enhancement at some point". Then: "do the Detail changing in sight plan". What was seen: rivers that pop into view, the tree line that drops on far ridges,
cliffs in waves whose shape jumps (docs/BUGS.md).

**Its phases 4 to 6 are done in the Rust game, not here** (the owner, 2026-12-17): [rust-plan/11](rust-plan/11-planets-from-space.md).

**Where it stands:** phases 1 to 3 done (2026-12-16). Phase 4 put aside (the owner, 2026-12-16: "Woods are being reworked so put that aside for now"): the trees of
[SEEDED_TREES_PLAN](SEEDED_TREES_PLAN.md) first. One phase at a time, each on the owner's OK.

**The rule it works to:** a thing keeps its place, its width, its height and its mean colour at every distance; coming nearer only adds to it. Nothing is found by a cell or a piece that its
neighbour does not know of.

## What was found

Read in the code and measured in the game, 2026-12-16, at the video's own places.

### 1. The cliffs are tears in the land
Most of the walls at 4:02 are no cliffs. Seen from 900 m up (-10.105, -72.682) they are straight lines that meet in an X, and the rivers stop dead at them. Across one, the land's height goes
from -168 to 49 m in 10 m; its map is smooth there (1,355.1 m on both sides).

The cause is in how a place learns of its rivers (lod.ts `waterWhole`, terrainGlsl.ts `waterThere`, valleys.ts `besideAt`). Each cell of the map's finest level (485 m) keeps two rivers, its
nearest and the next. A place blends nine cells round it, following a river from cell to cell by how far off it is. Where three run near each other, the next cell has forgotten one: there, in
10 m, the river 154 m off became another, 671 m off, and the valley it held open sprang up as a wall. The line is the cell's edge. The teeth are the same wall held by the land's square grid.

How many: the land's height read every 12 m along lines 12 km long, 372 km of them round each place, a jump being over 8 m.

| Place (world 3000) | Jumps | Over 30 m | The highest, m |
|---|---|---|---|
| The video's cliffs, -10.105, -72.682 | 41 | 26 | 191 |
| The wall across the frozen river, -2.797, -42.757 | 8 | 6 | 334 |
| The gate, -10.253, -72.945 | 1 | 1 | 97 |
| 20.4, 30 and 45, 10 | 0 | 0 | |

It was so before the rivers were made to wind (2026-12-16): the wall across the frozen river was noted before. It is the land walked on as well, not only the land drawn.

### 2. A river is two different things
Near one, a piece of the land holds its bed, with its water, its threads and its gravel (nearWater.ts `waterOn`). Farther, the piece is too coarse: the river is a share of each of its points
(`riverSeen`), painted flat. Between the two (`RIVER.seen`, 1.1 to 2.8 of the piece's spacings to half the river's width):
- **It changes while it is large.** The land's points lie some 1/64 of their distance apart (K 4). The water of a river 30 m wide comes at some 490 m, where it is some 55 pixels wide
  (at 900 pixels a metre a metre away); one 160 m wide, at 2.6 km. From 400 m up it comes right under one.
- **It changes width.** The painted one is its main water's width; the bed of a braided one, its gravel, is 2.5 times that.
- **It ends in round tips**, as each point is either near or far; and a brook fades for a stretch, too thin for the one and not yet held by the other.

### 3. The woods lose their height
Trees are drawn one by one to 3, 5, 6.5 or 8 km (Low to Ultra), shrinking away over the last part (forest.ts `ENDS`); past them the land is painted in their colour, at the ground's height.
A ridge's line so drops by a tree: some 3 pixels for a tree of 20 m at 6.5 km, more in Low and through a zoom. Likely what was seen at 3:09; the phase begins by making sure (the line
must move with the slider "Trees, how far").

### 4. The land's grid is even, whatever it holds
A piece is split by its distance alone (quadtree.ts `rangesOf`): a plain has as many points as a crag. Their points are some 14 pixels apart, and a crest between two of them moves as a piece turns
into its parent, over the last 30 % of its range. It is soft on hills; on steep ground it shows.

### 5. The ground loses its colour on the way up
The owner, 2026-12-16: "the details from the ground is lost through lower LODs when going to space", "the grass not coloring the ground like trees does". Read in the code, not yet measured:
- **Two painters.** Near one the land is coloured by one rule (glTrial.ts `farLand`); from where a pixel is 300 m wide to where it is 3 km, another takes over (globeGlsl.ts `litGround`), with
  colours of its own: its woods one plain leaf's, its meadows drawn towards that same green. The plan of one ground (docs/land-up-close-plan/10) left it so, as "a third rule".
- **Only the trees colour the ground.** The woods' paint is read off their trees' own pictures (canopy.ts `crownsHere`). The meadows' is a tint chosen by hand: no straw, no seed heads, no bushes, heather
  or flowers in it, all of which stand there since the biomes came. Past the grass's reach (200 to 1,000 m) they are gone, and their colour with them.

### What is right already, and stays
The pieces meet without cracks and turn into each other by degrees; the slopes and the light do the same; every tree has one place however far; the bare ground's colour is one
rule from one's feet to some hundreds of km up (docs/land-up-close-plan/10 and 12).

## The phases

### Phase 1. The tears (done 2026-12-16)
- **A river has a number** (valleys.ts `riverNumber`, `stem`), its own from where it begins to where it runs into a greater one. Each cell keeps the three nearest, once each, with it; a place blends
  each river's own numbers over the nine cells round it, as much of it as the share of them that know it, and keeps the four nearest of up to eight (lod.ts `waterWhole`, terrainGlsl.ts `waterThere`). What
  guessed which was which is gone.
- **No valley's side is a wall**: where its land stands far over its river, its plain is as wide as 1.3 times that (nearWater.ts `RIVER.plain`).
- **Rivers meet, they never cross** (asked for on the way, with a picture), and one that a stream feeds at its source is that stream going on, no dry stretch between: [the water near](biomes-plan/12-the-water-near.md).

Measured (test/riverTears.test.ts: the land read every 10 m along lines; a jump is over 8 m):

| | Before | After |
|---|---|---|
| The video's cliffs, 698 km of lines | 28 jumps, to 750 m | none |
| The frozen river, 698 km | 24, to 86 m | none |
| The gate, 698 km | 36, to 116 m | none |
| 18 other worlds, where their rivers meet, some 21,000 km | not counted | none over 20 m |
| Streams over another river, at 15 places | 40 | none |

In the game, its bends with them, the five places of the table further up: none. The card's land and the processor's: under 1 mm apart at the finest; their reading of rivers the same at 184,512 points. The land moved
by rivers on every world, some gates with it perhaps. The tool for pictures against the finest, "How it is judged" below, is left to phase 2, which needs it: for tears a count was enough.

**Found on the way.** Windows' shader compiler takes minutes, or takes the whole graphics process down, over an array written in a loop by a number worked out as it runs: the reading is written in vectors. The land's
program compiles in 11 s (8 before), the trees' in 39 (32), on the first load after a change alone. Not timed in play: another game was open.

### Phase 2. One river at every distance (done 2026-12-16)
- **Each point of a piece keeps how far off its rivers' middles it is**, the two nearest, with their widths and their threads (riverPixels.ts), in place of a share. It costs no memory on the card: one of
  the four numbers of the slopes' atlas was unused (and the near land has no room for a texture more: 16 of 16).
- **Each pixel then draws the same river**: the same bed, water, gravel, threads and mouths from 100 m as from 20 km; what is narrower than it goes into its mean. The carved bed comes in under it, unseen.
- `riverSeen` and the step from share to depth are gone. The map seen from space keeps its own share: it takes over where a pixel is 300 m wide.

Measured from straight above, without trees nor light (.claude/near-water-scripts/profile.mjs, this machine's alone). What the brook's water adds up to across it, m:

| From | 300 m | 800 m | 1.5 km | 2.5 km | 4 km | 6.5 km | 10 km |
|---|---|---|---|---|---|---|---|
| Before | 8.3 | 12.8 | 12.6 | 9.7 | 8.7 | 7.0 | 5.7 |
| After | 6.5 | 7.3 | 7.6 | 7.7 | 7.8 | 8.1 | 6.7 |

How far each river's colour is from what it is from 800 m, blurred as a pixel there blurs it (CIE ΔE; under some 2, not seen side by side):

| | 2.5 km, before | after | 4 km, before | after | 6.5 km, before | after |
|---|---|---|---|---|---|---|
| A brook, 13 m wide | 11.2 | 1.4 | 13.6 | 2.9 | 15.8 | 5.5 |
| A braided one of 24 m | 6.7 | 1.9 | 4.8 | 2.6 | 1.8 | 3.2 |
| A braided one of 44 m | 3.3 | 0.8 | 2.6 | 0.7 | 1.6 | 0.8 |
| A great one, 290 m (from 1.5 km) | 0.2 | 0.2 | 0.4 | 0.4 | 0.7 | 0.3 |

The great one's width: 274 to 277 m from 1.5 to 6.5 km. In test/riverPixels.test.ts: as much water and as much bare bed, within 12 %, for a pixel from a 50th to 20 times the river's half width.

**Left:** where three rivers meet within one step of a piece, the third is not drawn there (gaps of a few pixels, seen from 80 km up). Not timed: another game was open; the programs compile in the same time as before.

### Phase 3. One colour from the boots to space (done 2026-12-16)
One principle came out of the measures: **what is still drawn is not painted on the ground as well, and what is gone is.**

- **Grass colours its ground** (grassSeen.ts). Each of the nine grasses grown in turn on one meadow and read 270 to 370 m off: so much of its ground's colour, so much of straw (its heads, its dead blades).
  Past its last tufts the ground takes that on, as the cards themselves melt into it. Read in the game, not worked out from the pictures: seen aslant their tops hide the rest, and the pictures' own mean was
  half as straw as what one sees. One table says which cover grows which grass, for the tufts and the ground.
- **Trees colour their ground as they go** (forest.ts `crownsShown`, cover.ts `crownsOver`): a thin wood's ground was darkened by crowns that were still standing on it. As many crowns as the trees' own rule
  grows (none where a savanna burnt, smaller ones towards their limit), closing as one looks along them.
- **Two colours too small to tell apart mix by their light** (canopy.ts `among`), not by their screen's numbers, which came out darker wherever dark firs stand among pale birches.
- **Space paints with the near land** (globeGlsl.ts `GROUND_FAR_GLSL`): the same grass, crowns, forest floor, rock, gravel and lava. Its own colours for them are gone, and so is its own relief for the climate: it
  drew a net of snow over high country from 1,000 km up. The planet viewer and the other worlds seen from afar (system/surface.ts) follow, their crowns from a table read in the game.
- **Patterns go into their mean** as each falls under a pixel: the meadows' patches, the rock's bands, a tundra's bare soil.
- **Found on the way:** a thin wood's ground up close was half as bright again as its own colour (its texture weighed as leaf litter where the colour was grass).

Bushes and flowers change their ground's colour by under 1.5 ΔE from 130 m up (measured at six places): left out.

Measured at twelve places of world 3000, from straight above, unlit and without the air (`?show=albedo`; .claude/near-water-scripts/colours.mjs and steps.mjs, this machine's alone): the same ground
compared from each height to the next (50, 120, 200, 300, 500, 800 m, 2.5, 8, 25, 250 and 1,000 km), CIE ΔE. Under some 2, not seen side by side.

| | Its largest step, before | after | Farthest from its colour at 800 m, before | after |
|---|---|---|---|---|
| Meadow | 3.3 | 0.8 | 6.3 | 3.2 |
| Savanna | 4.5 | 1.3 | 4.6 | 2.6 |
| Heath | 4.3 | 2.6 | 4.8 | 4.3 |
| Steppe | 2.5 | 1.1 | 3.6 | 1.8 |
| Jungle | 5.6 | 4.2 | 10.1 | 5.0 |
| Taiga | 6.6 | 2.7 | 6.4 | 3.3 |
| Desert | 0.5 | 0.5 | 0.9 | 0.9 |
| Marsh, to 25 km (its shore past that) | 2.7 | 2.0 | 5.1 | 2.0 |
| Tundra | 3.9 | 2.7 | 3.3 | 2.6 |
| Mediterranean | 17.6 | 1.9 | 20.3 | 3.5 |
| Broadleaved woods | 6.9 | 4.7 | 7.7 | 4.2 |
| Evergreen forest | 4.9 | 2.3 | 7.2 | 4.6 |

The aim, within 3 ΔE from 2 m to 1,000 km, is met by the savanna, the steppe and the desert, and by the marsh as far as it is all marsh. The others pass it by little but the jungle. Under 50 m a picture shows
a few metres of one patch: not told by this.

**Left:**
- A closed wood from straight above: between 120 and 200 m its brown floor gives way to its painted roof (4 ΔE). With its floor left showing, a jungle came out brown from 2.5 km up, its far trees being
  drawn by groups. Phase 4 raises that roof to the crowns' height: to be looked at again there.
- Mixed woods seen from 2.5 km are a little paler than from 800 m and from 8 km (3 to 5 ΔE): the groups of far trees.
- The table is of the trees of before. With each world's own species ([SEEDED_TREES_PLAN](SEEDED_TREES_PLAN.md), merged 2026-12-17), which hide 14 to 46 % of a full wood's ground where the old ones hid some
  65 (cover.ts `WOOD_HIDES`): savanna 1.3, evergreen forest 2.8, mediterranean 3.5, taiga 4.7, jungle 5.3, broadleaved woods 7.3, the last three from 120 to 200 m up. To be measured again once the trees are settled.
- The frame rate was not timed, another game being open. The land's two big programs take about a tenth longer to compile (45 and 43 s alone and uncached, 38 and 40 before; once a version).

### Phase 4. Woods that keep their height (put aside, 2026-12-16: the woods are being reworked)
- As the trees shrink away, the land under them rises by their crowns' height, where its woods are and by as much as they cover; a ridge's line stays where it was.
- Drawn only: one walks on the ground, and near trees stand on it.
- The last trees go later on a ridge against the sky than on a slope, where they are not told from the paint.

Done when: the skyline at five ridges moves by under a pixel as "Trees, how far" goes from Low to Ultra.

### Phase 5. Points where the land needs them
Once the tears are gone, the real cliffs are looked at again; if they still step:
- each piece tells how far its points are from the finer land's; a piece is split by that error in pixels, within the distances of now: crags sooner, plains later;
- the points saved on plains pay for those on crags, so it must cost no more than now (a flight's land is 14 of the card's 23 ms: it may cost less).

Done when: no point of a crest moves by more than a pixel and a half from one beat to the next as one flies by at 250 m/s, for no more time a frame.

### Phase 6. What is left
By what the measure below still shows: pieces that come late in fast flight (16 made a beat, faded in over 600 ms: to be asked for ahead, along one's way), the grass's and the plants' edges, the land's relief
that ends at a line at 220 km (docs/BUGS.md, video 2).

## How it is judged

A small tool first, in phase 1, used by each: a set flight over the video's places, day and night, its eye set by the script, the same each time. It gives:
- the land's jumps, as in the table;
- at each distance, how far the picture is from the same one drawn as fine as can be (K 8, trees at Ultra);
- how much that changes from one beat to the next: a pop is a peak in it.

Run before and after each phase, in the packaged dev app, with no other game open when it is timed. The last judge is the owner, flying.

## To decide (the owner)

- **The order.** This one puts the tears first, then what one sees most. Flight speed (docs/BUGS.md) can go before, after, or between; phase 5 touches it.
- **The frame rate.** Phases 2 to 4 may cost a little on the card; kept to half a millisecond each at 2560 by 1440, or brought back to the owner.

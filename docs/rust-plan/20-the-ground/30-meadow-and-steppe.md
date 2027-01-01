# The ground, 30: meadow and steppe

Part of [the ground](../20-the-ground.md). Researched on 2026-12-26 by Doc - Research and plans; the second of the eleven grounds the owner agreed to that day ([part 28](28-more-grounds.md)). It covers the green meadow, tall grass, dry steppe and chalk downs. Trees in grass are the [savanna's](27-savanna.md). **In the game since 2026-12-30.**

## As built, 2026-12-30

`rust/world/rules/meadows.wgsl`, laid on the land's other shapes by `forms.wgsl` `meadowsOn_`, its greens by `made/cover.wgsl` `formed_`; held by `rust/world/tests/meadows.rs`.

- **There**: dry valleys some 250 m apart that wind and join down the slope, floors flat, one side steeper; ribs 50 to 80 m apart down their sides; round tops; a shallow dish on the flattest. Floors deep green with the tall grass, tops pale and short. Half of all slopes are under 10 degrees, nine in ten under 18.
- **Turf holds on every bank**: where a few slopes add up past 34 degrees, one place in a thousand, the shared rule laid a grey panel of bare rock. A meadow is told a little low and a little high all over (`MEADOW_BOTH_`), and `made/ground.wgsl` keeps rock and grit off by it (`loose_`).
- **What went wrong on the way**: valleys wound too tight had crests like knives (bent by over a metre within 2.5 m; now under 0.2).
- **Green little by little** (2027-01-01, ticket 313; the owner: "Is it realistic? If so, leave them in, else, mend them"): the floors' green came in over some 15 m and was the same all over them, a dark net with clean edges from above, a camouflage print from 18 km. It grows all the way down a side now, faint at a valley's head and deepest where several have met.
- **Cost**, timed alone, 2560 x 1440 Ultra: from 400 m up 80 to 75 frames a second, the steppe 85 to 80; on foot none.
- **Left**: ponds with rushes, slips, brooks with the only trees, stony crowns; one kind of country only of the seven below; chalk's great dry valleys. The year's colours are the covers' own.

**How sure**: a letter in brackets is a source, at the end; **"told"** there means a search told it, the page was not opened. **[c]** is common knowledge, not checked. **[p]** is my own judgement or sum. Nothing here was tried in the game.

## In short: the three things that matter most

1. **The land itself is the picture.** No other ground hides its shape so little: round tops, smooth sides, dry valleys side by side, evenly spaced, 30 to 300 m from one to the next by the country [A]. Wetter country and harder rock put them further apart [A]. A meadow with weak valleys is a green sheet, whatever its grass.
2. **High and low are two greens.** Tall, deep and late on the valley's floor; short, pale and early dry on the top. In Kansas burnt lowland carries 477 g of plants a m², upland 368 [B, told]: three tenths more, and far more to the eye, as the low grass is taller and darker [p].
3. **Quiet needs an accent**: a round pond with its ring of rushes, a steep bank where the turf has slipped, a stony crown. One in sight at a time, never more [p].

## The forms, in figures

| | Figure |
|---|---|
| **Ridges and valleys** | One every 30 to 300 m, measured by laser in five parts of America [A]; even in one country, changed in the next |
| **Round tops** | Bent over a radius of 12 to 50 m [S245]; sides 5 to 20°, straight in their middle, then a foot spread wide [p] |
| **Dry valleys in chalk** | 2.3 km of them a km², against 0.1 km of living streams [C, told]: one every 400 m or so [p]. Common ones 100 to 300 m wide, 10 to 40 m deep, floor flat and 10 to 40 m wide [p]. A great one, Devil's Dyke: 1 km long, 400 m wide, over 80 m deep, sides over 30° [D, told]. **One side steeper in many**: the steepest part of a gentle side 7 to 11°, of a steep one 19 to 23°; the steep side faces west to south-west in the Chilterns [I] |
| **Loess country** (steppe) | Broad flat tops cut by valleys that end in a steep head, 5 to 30 m deep with walls near upright [c] |
| **Saucers on flat tops** | Round, 25 to 50 m across in Poland's loess [E]; mean depth 0.49 m, some to 4.9 m [F, told]; the steppe's 30 to 50 m across, 1 to 1.5 m deep at most [told] |
| **Ponds of old ice's ground** | 18 a km² where the ground is hummocky, 5 elsewhere, up to 74; half of them under 1,600 m² (45 m across), under 1 m deep. In water: 0.8 a km² in a drought, 4.4 in a usual year [G, told] |
| **Low mounds** (Mima) | 3 to 50 m across, 0.3 to over 2 m high, several to over 50 a hectare [H]; Brazil's 0.3 to 20 m, 0.2 to 2 m high, 26 to 61 a hectare [S240] |
| **Slips** on steep banks | A bare crescent 3 to 15 m wide, 0.3 to 1 m high, its turf in a heap below; only on slopes over 20°, on the outside of a stream [p] |
| **Streams** | In a wet meadow a bed 1 to 3 m wide, nearly as deep, winding tightly, upright turf banks [p] |
| **Beasts' marks** | Paths 0.3 m wide between water and pasture; dust hollows 3 to 5 m across, 0.3 m deep [p] |

The small steps grazing leaves along slopes are real, and the owner's refused lines: **left out**.

## The kinds, with their shares [p]

| | Where | Shapes | Look |
|---|---|---|---|
| **Wet green meadow** | Rain over 600 mm, mild | Round hills; winding brooks; ponds | Even deep green, flowers in the damp; rushes where wet |
| **Tall grass** | 500 to 900 mm, hot summers | Long low swells, 200 to 500 m; small streams with trees in their beds | Grass to the waist or shoulder low, to the knee high; copper in autumn |
| **Short-grass steppe** | 250 to 450 mm | Nearly flat; saucers; sudden steep gullies | Grey-green a month or two, then straw; a tenth to a third of the earth bare |
| **Chalk or limestone downs** | Soft pale rock, any rain | The best shapes: smooth deep dry valleys, a steep scarp on one side of the country | Short bright turf; white where it is broken |
| **Mountain meadow** | Above or between trees | Steeper; hummocks, boulders, snow-water runs | Bright green in patches of flowers; stones |
| **Hummocky, old ice's ground** | Cold plains | Knolls and hollows without order, 50 to 200 m, no valleys that lead out | A pond in every third hollow |
| **Mounded prairie** | Flat ground over a hard layer | Round low mounds, one kind a region | Dry flowers on mounds, wet green between |

**How it begins and ends**: toward woods, single trees and thickets, first in the valleys (wet country) or on north sides (dry); toward the desert, the grass opens into tufts, bare earth shows on noses first; toward rock, turf thins to a skin and stone shows on tops and steepest sides, never in the floors.

## How it is seen

| From | What is seen |
|---|---|
| **300 km** | A smooth green to straw that turns with the month; darker threads where streams have trees |
| **30 km** | The valleys' branching as shade at low sun, as a deeper green at noon |
| **3 km** | Tops and valleys at their best: this is the height for which the ground must be made. Ponds as points of sky |
| **300 m** | Pale crowns, dark floors, the ring of rushes, a slip's bare scar, paths |
| **30 m** | Clumps of different grasses 0.5 to 3 m across, seed heads, patches of flowers |
| **On foot** | The next crest hides what lies behind: a new view every 100 to 300 m. Grass moves in long waves of wind |

**Colours**: fresh green 0.17 to 0.22 of the light sent back, straw 0.2 to 0.27 [c]; darker and shinier looking down the wind's lay than against it. Never one green: four or five kinds of grass in patches of 1 to 5 m, larger patches by damp and by which way the ground faces.

## The year

1. **Spring**: green runs from the valleys' floors and sunny feet upward in two or three weeks. Ponds full.
2. **Early summer**: flowers, by kind of ground: yellow in the wet, white and blue in the dry. Tops already paling.
3. **Late summer**: straw on tops and sunny sides, green left in floors and round ponds: **the shapes are drawn twice, by light and by colour**.
4. **Autumn**: tawny; tall grasses copper to red; ponds shrunk within pale mud rings.
5. **Winter**: flattened, dull straw. Snow drifts off tops into valleys and behind crests; it stays on the shaded sides weeks longer, so each valley shows one white side.
6. **Fire** in dry grass, as in the savanna: fast, black, then the brightest green of all.

## What a player comes upon [p for the distances]

| | How far apart |
|---|---|
| **A pond** with rushes and birds | 300 m on old ice's ground, 1 to 2 km elsewhere |
| **A lone tree or a small clump** on a crest or in a hollow | 1 km |
| **A great dry valley**, its floor flat as a road, sides over 25° | 5 km, in chalk |
| **A stony crown** with a view | 2 to 3 km |
| **A spring** at a valley's lower end, where its brook begins | At each valley's foot |
| **A great stone** the ice left | 1 to 3 km on that ground, none elsewhere |
| **An edge**: the whole country breaks into a scarp, 100 to 200 m high | 20 to 50 km |

## On other worlds

| | What changes |
|---|---|
| **No grass, but life** | Something else as a low carpet (moss, lichen, ferns): shapes the same, no waves of wind, sharper small relief; streams' banks weaker, beds wide and shallow |
| **No life** | Not this ground: slopes go bare and are cut closer: the badlands |
| **Weaker pull** | Rounder and higher hills, the same angles; grass taller |
| **Thick air** | Strong slow waves in the grass; grass low and stiff on crests |
| **Colder** | Hummocks, stones coming up, snow in the hollows into summer; toward the frozen plain |
| **Another star** | The living colour turns, straw does not: from late summer such a world is nearly ours |

## Rules that work at one point alone

- **The valleys**: the gullies' waves (some 510, 235, 125, 60 m) with two changes of section: **round tops** (the wave's upper half flattened to a radius of 12 to 50 m) and a **flat floor** of 10 to 40 m on the larger ones, no bed at all in the upper two thirds. One spacing leads in each region: one wave strong, the next at a third, the others nearly nothing. All equal is what looks like noise.
- **Steeper on one side**: one bearing a region, its slopes up to twice as steep as those across the valley (20° against 10°), in the chalk and the cold kinds; in dry country the side that faces the pole [c]. A valley begins even and grows lopsided downstream [I].
- **The number "how low"**: the gullies' own depth, 0 on top, 1 in the floor. It gives height of the grass (0.15 to 0.3 m high up, 0.6 to 1.5 m low), its green, its flowers, when it dries, and where snow stays. **It is the whole look.** The same as the savanna's and part 18's shared rule (F2).
- **Ponds and saucers**: one a cell of 200 to 250 m, one in one to one in five filled by the kind; only where the slope is under 2°; a flat dish, 0.5 to 1 m deep, 25 to 60 m across, edge a little out of round. How full by the calendar; two rings of plants round it.
- **Mounds**: one a cell of 15 to 25 m, moved by a quarter at most; on flat ground only; one country in ten.
- **Slips**: rare, a cell of 150 m on slopes over 22°: a step across the slope 5 to 15 m wide with bare earth, a lump below. Short, never two in a line.
- **What the mesh holds**: all but the brook (a cut of 1 to 3 m), a slip's edge, paths and dust hollows: the pixel's or a thing's.
- **From far**: the shapes' mean colour by "how low", and their shade kept in the light until the wave is under a pixel or two.

**In games**: large grass lands stand on the height of the grass and its wind, seldom on the ground's own shape; where they please, the hills hide and show things in turn. A judgement from common knowledge, no source.

**What looks fake** [p]: bumps of every size alike; hills with no valley that leads anywhere; one green; flowers strewn evenly; grass one height; ponds on slopes; a sharp crest under turf.

## What a first drawing must show, most important first

1. From some 300 m up, low sun: five or six round spurs side by side, evenly spaced, dry valleys between that join a larger one with a flat floor.
2. Floors deep green and tall, tops pale and short, at the end of summer.
3. One pond with its two rings, on the flat top; one slip on the steepest bank.
4. A brook that begins two thirds down the large valley, with the only trees.
5. The same from a man's height, on a crest: near grass, the next crest, a third one blue.

## What this did not settle

Common dry valleys' width and depth, slips' and dust hollows' sizes, brooks' beds: my judgement. How much taller low grass stands than high was not found, only its weight.

## Sources

- [A] https://news.mit.edu/2009/hills-valleys-0722 (read), on Perron, Kirchner and Dietrich, Nature 460 (2009).
- [B] Konza prairie, ten years, https://daac.ornl.gov/NPP/guides/NPP_KNZ.html (told: 477 and 389 g/m² low, burnt and not; 368 and 340 high).
- [C] https://mvgs.org.uk/geomorphology (told).
- [D] https://geoguide.scottishgeologytrust.org/page/809 (told).
- [E] Polish Journal of Soil Science 52(2), 2019, https://journals.umcs.pl/pjss/article/download/9037/7162 (its part on forms read).
- [F] https://www.irpi.cnr.it/conference-files/geomorphometry-2020/23.pdf (told).
- [G] https://www.researchgate.net/publication/271646066 and https://pmc.ncbi.nlm.nih.gov/articles/PMC6979724/ (told).
- [H] https://en.wikipedia.org/wiki/Mima_mound (read).
- [I] H. M. French, "Asymmetrical slope development in the Chiltern Hills", Biuletyn Peryglacjalny, https://www.czasopisma.ltn.lodz.pl/Biuletyn-Peryglacjalny/article/download/3169/2810/5966 (its measures read).
- [S240], [S245]: [the land's sources](../../terrain/sources.md).

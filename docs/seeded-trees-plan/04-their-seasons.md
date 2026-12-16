# 04. Their seasons

Part of [the seeded trees plan](../SEEDED_TREES_PLAN.md). The owner, 2026-12-16: "make it so the trees follows seasons too of course, coloring in autumn, missing their leaves in
winter when adequate and for the proper specie, depending on the current data we have on our planets (we can add more variables if needed)". Marks as in
[part 02](02-what-a-world-does-to-its-trees.md).

## What is there

- **Each kind's year in four looks** (`kinds.ts` `year`): its leaves' tint, how many it holds, flowers, fruit; blended as the year goes, leaf by leaf (`treeYear.ts`, `yearOf`), the same in
  its model, its pictures and its dots. The grower's trees take this as it is.
- **Each world's year**: its length, its axis's tilt, the north and the south half a year apart (`calendar.ts`). Nine living worlds in ten: 11 to 670 real hours long, 18 to 1,400 of its own
  days; tilt 0 to 58°. No seasons on 11 in 100 (axis upright), the 6 that never turn among them.
- **Each place's climate at four moments of its year** (`climate.ts`): its warmth, its rain; how fast its ground dries; how round its orbit is.

**What is missing**: the last is not used. A kind turns on one date in a whole hemisphere, valley and mountain alike, by a year written once for all worlds; and kinds that live by the rains keep the cold
lands' calendar.

## What the year asks, on our worlds

Of the land where trees can stand, on 60 living worlds (seeds from 3000; a moment under 5 °C is cold, one with rain under 0.6 m a year dry: J):

| Its year | On the whole | By world | The trees it makes |
|---|---|---|---|
| No bad season | 42 % | 0 to 100 | Evergreen; each sheds and flushes by its own clock, some crown always in new leaf |
| A dry one | 33 % | 0 to 68 | Shed in the dry, green with the first rain (often flowering bare, just before), or keep small hard leaves |
| A cold one, summers long enough | 8 % | 0 to 77 | Autumn's colours, bare in winter: our woods |
| Cold, its summer short | 12 % | 0 to 69 | Evergreen needles, no time to make leaves anew; here and there one that sheds them, as the larch does, where it is coldest |
| Cold and dry in turn | 6 % | 0 to 37 | Two short greens, or hard leaves all year |

So bare winter woods are a sight of some worlds, not of all. That is as it should be.

## The rule proposed

**A species' habit is a gene, weighed by its climate**: it keeps its leaves, sheds them for the cold, sheds them for the dry, or half sheds. No bad season, or too short a good one, or poor soil: it
keeps them. A long bad season and a good one long enough: it sheds (as measured on 695 species: kept leaves live longer the shorter the good season,
[a study](https://typeset.io/pdf/global-quantification-of-contrasting-leaf-life-span-41bx71h3a1.pdf), M *q*). Its other genes follow: leaves that are shed are thin, often toothed; kept ones thick (part 01).

**A tree's leaves follow the warmth and water at its own foot**, not a date:

| | When | |
|---|---|---|
| **Buds open** | Warmth since the cold's end adds up to its own sum (some 200 degree-days over 5 °C), or the first rains; pale, or red in warm wet lands | A model's sum, *q* ([CABLE](https://arxiv.org/pdf/1711.05351)) |
| **Full leaf** | The good season | |
| **Turns** | Cold and short days; in the dry, the ground's water running out. Its green is taken back first and the yellow under it shows; some make red as well | M, its causes *q* |
| **Falls** | Over some weeks, its top and outside first; each leaf by its own number, as now | J |
| **Bare** | Till its buds open; oaks and beeches may hold dead brown leaves, young ones most (there already) | |

- **Colours in autumn**: gold where red is rare, red on one to three species in ten with cold bright autumns (part 03); on a violet or a red world the gold under its pigment; a tree shed for the dry goes
  yellow-brown, little more. An evergreen keeps its own, a little darker or bronze in the cold.
- **Not all at once**: some species weeks before others; each tree a few days off its neighbour. Spring climbs a mountain some 3 days each 100 m (2.7 and 3.4 measured in America, M *q*), autumn comes
  down it some 2: a band of colour going down the slopes. On a year of another length, the same share of it.
- **Summer's wet and dry years, storms, frost out of season**: no, for now.

**Other worlds' years**, from what we have:
- Axis upright: no seasons, all keep their leaves but where rain alone has seasons.
- Far tilted: hard ones, colours and bare woods even near its tropics.
- A long-drawn orbit (`eccentricity`): both halves have winter together when it is far from its star.
- One face to its star for ever: no year; what it gets is told by the place, not the time.
- A year of few days: our calendar's year stands for the orbit's, drawn together for play, so its trees live it as a whole year.

## What to add to our data

| | Why | From |
|---|---|---|
| **The water in the ground**, moment by moment | Leaves outlast the rain: they go when the ground is dry, not the sky | Rain, drying and the moment before: worked out with the climate map |
| **How long its good season is**, its first and last day | Habit, buds, fall | The four moments, a smooth curve through them |
| **Where each tree is in its own year** | Not one date a hemisphere | Its climate at its foot, read already to place it: one number more a tree, or worked out as it is drawn |
| **Each species' habit, sums, colours** | Its own year | Its genes |

Four moments are enough: a curve through them gives a place's year to some days. Nothing is stored on the server.

**It must hold**: the same at every distance, a bare wood bare from afar, its painted woods and its ground's fallen leaves with it (the owner's rule); the wind heard in bare boughs, not in leaves; snow on
boughs is the snow's plan. **What it costs**: the same draw; a tree's year worked out once a tree, not once a kind. Phase 4 measures it.

## As built (phase 2, 2026-12-16)

`trees/year.ts`: 96 steps a year, a smooth curve through the four moments; the ground's water filled by rain and dried by warmth; from them each species' leaves, how fresh and how far turned; `species.ts` `lookOf`
gives the look at any time. The tool has a slider through the year, the place's warmth and rain and the species' leaves drawn under it.
- **No broad leaf is kept through a hard winter** (from none lost at 2 °C in its middle to none kept at -5, J): such a tree sheds even where the summer is short, as birches do at the last tree line. Only needles
  stay green there: phase 3.
- A step counts as a share of a year of ours, so a short year is lived as a whole one, as decided above.
- Flowers, and each tree a few days off its neighbour, wait for phase 4.

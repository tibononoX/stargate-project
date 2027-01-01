# Rivers and lakes

**Researched on 2026-12-26, asked for by the owner that day ("how we make them right now, what's wrong with them, and what to do to improve them by a lot (for ex, I saw rivers going uphill and downhill then uphill again, not good)"). Agreed by the owner the same day ("Yes, plan approved"), its four choices as advised. Begun the same day on the owner's word ("Have a session start the river and lakes plan"), by World - Rivers and lakes: RW1 to RW6 are built, RW7 begun, tickets 211, 214 and 223 and the rivers that climbed by great craters mended on its way; old river bends built on 2026-12-30; next, ponds behind moraines. RW6 to RW9 go on in their order on the owner's word that evening ("any sessions can continue their work and the next step of their plans until I come back in the morning", passed on by Stargate Galaxy). A choice of the owner's that is easily undone is taken as advised and written here; any other waits.**

By Doc - High Intensity. Read in the Rust code, measured once with no window, the rest looked up. Three parts, and what was built, in two:

| Part | What it holds |
|---|---|
| [1. How they are made now](24-rivers-and-lakes/01-how-they-are-made.md) | From the planet's map to a pixel, by file and function: where water runs, beds, curves and streams, the tile's rule, the near land, what is drawn, each distance |
| [2. What is wrong, and why](24-rivers-and-lakes/02-what-is-wrong.md) | The uphill rivers measured and their cause; the cases asked about; lakes and tickets 166 and 178; the rest, each marked proved, seen or suspected |
| [3. What to do](24-rivers-and-lakes/03-what-to-do.md) | The figures lacking, how others do it, three ways weighed, the steps RW1 to RW9, the owner's choices, the sources |
| [4. What was built](24-rivers-and-lakes/04-what-was-built.md) | Each step done: what it came to, where it went another way than part 3, its figures, what the next one needs |
| [5. Small lakes, volcanoes, craters](24-rivers-and-lakes/05-small-lakes-volcanoes-craters.md) | RW7 as far as it is built; rivers on volcanoes, lakes in the air, rivers by great craters, old river bends, the lakes old ice left: what each came to, its figures, what is left |

## The three things that matter most

1. **A river's water has no height of its own.** Its top is the land's height on the river's line (`waterOn`, `made/rivers.wgsl`: `surface = h - bank`). The rivers' courses and beds do fall all the way, on the map, in the tiles and in the streams; then the near land's rule lays the rolling land (80 to 8.6 km long, up to 350 m each way) on the line whole, and the water rides it.
2. **It is the rule on high ground, not a rare place.** Walked with no window, 842 km of rivers on worlds 3000 and 66: over 100 m up they climb 699 m while falling 2,359 on the first, 229 m while falling 578 on the second, uphill over 14 to 19 % of their length; the worst comes back up by 109 m over 14 km. Under 100 m up: no climb at all.
3. **The mend is to let the line rule** (way A, step RW1): the water at its line's height, and the land fitted to the line at every size, the rolling land counted from the river so that the river lies in a valley of it. Nothing more in a world's making or in a frame. New courses (a flood over stored land) would not mend it: the relief at fault is added after any course is laid.

## The steps, in short

| | Step | Hours |
|---|---|---|
| RW1 | **The water on its own line**: no river climbs. **Built** on 2026-12-26 and 27 ([how](24-rivers-and-lakes/04-what-was-built.md)) | 10 to 16 |
| RW2 | **No river up a dry hollow**: a closed lake's rivers run down to it. **Built** on 2026-12-26 ([how](24-rivers-and-lakes/04-what-was-built.md)) | 3 to 5 |
| RW3 | **A river tells how it runs**: fall, speed, distance along, the inside of a bend. **Built** on 2026-12-26 ([how](24-rivers-and-lakes/04-what-was-built.md)) | 5 to 8 |
| RW4 | **The water runs**: ripples downstream, white where steep. **Built** on 2026-12-26 and 27 ([how](24-rivers-and-lakes/04-what-was-built.md)) | 10 to 16 |
| RW5 | **Rapids and falls**. **Built** on 2026-12-27 ([how](24-rivers-and-lakes/04-what-was-built.md)) | 12 to 20 |
| RW6 | **A lake's shore is the land's**. **Built** on 2026-12-27 ([how](24-rivers-and-lakes/04-what-was-built.md)) | 8 to 14 |
| RW7 | **Small lakes of every kind**. **Craters', valleys' and mountains' lakes done** on 2026-12-29 ([what was built](24-rivers-and-lakes/05-small-lakes-volcanoes-craters.md)); rivers by great craters mended the same day; old river bends, and mountains' lakes by where old glaciers began and ended, done on 2026-12-30; left: small ponds behind a moraine | 8 to 12 |
| RW8 | **The year**: high and low water, dry beds | 6 to 10 |
| RW9 | **Bends as wide as they are** | 8 to 14 |

What each shows, touches and how it is checked: [part 3](24-rivers-and-lakes/03-what-to-do.md#steps).

## The owner's choices, settled on 2026-12-26

1. **Way A, RW1 first**, then RW2. The word to build was given on 2026-12-26.
2. **The water runs (RW4) as part of the water's remaking**, from the numbers RW3 gives. That remaking has its page since 2026-12-27, [the water made anew](28-water.md), which has a session of its own since 2026-12-30; RW4 is counted here, for it was built here on 2026-12-26.
3. **White water and its sound first (RW5)**, true falls after, only at the few places they belong.
4. **The year (RW8) and wider bends (RW9): yes, last.** So the order is RW1, RW2, RW3, RW4, RW5, RW6, RW7, RW8, RW9.

## What was not done

Nothing was looked at in the game. The short steep climbs (8 to 23 m within some hundred metres) have no cause proved. How much of the climbing is the tile's own land lying under the line was not told apart. Mouths, deltas and the look from orbit were read, not judged. Several papers could not be opened: part 3 says which figures are from memory.

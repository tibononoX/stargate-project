# 18. Where mountains stand: ranges laid out as a planet's own, from orbit down to a valley

Part of [RUST_PLAN](../RUST_PLAN.md). **Option A was agreed by the owner on 2026-12-23 ("Option A is good"), the planet's layout
first (steps 1 to 4), then a range's inside (5 and 6). It is Game - Rust conversion's. Steps 1 to 4 are done and in the game
since that day. The owner, the same day, of the rest: "Yes finish mountain plan then start the ground right after"; and of step 7's pictures, on 2026-12-24: "Yes, put them in": all seven steps are done. What
each step changed, measured: [part 03](18-where-mountains-stand/03-what-was-built.md).** The owner,
2026-12-23: "start a high intensity research about how to improve our mountain generation patterns, because I think those look too repetitive
and clearly noisy (altho i could be wrong)"; then: "It's about the way mountains are distributed on the planets actually, so the planet
generator itself could need an upgrade".

| Part | What it holds |
|---|---|
| [terrain 2.15](../terrain/2.15-where-mountains-stand.md) | The Earth's relief measured, and the eleven rules it gives: how much land is mountains, how long and wide the belts, what a belt holds across it, where old ones lie |
| [terrain 2.16](../terrain/2.16-our-mountains-measured.md) | Ours measured the same way on seventeen worlds, and windows of real ground on two; which part of the code makes each fault |
| [terrain 2.17](../terrain/2.17-how-others-lay-mountains.md) | Five ways others do it, each with what it gives, lacks and costs; what suits us |
| [02-the-steps.md](18-where-mountains-stand/02-the-steps.md) | The option recommended, step by step, with what done means and what the player sees; the two dearer options; costs; risks |
| [03-what-was-built.md](18-where-mountains-stand/03-what-was-built.md) | Each step done: what it is in the code, its figures before and after by the same script, what is left |
| [05-more-summits.md](18-where-mountains-stand/05-more-summits.md) | **Step 8, agreed on 2027-01-01, put on hold that evening**: real ranges measured up close beside ours; summits, passes and side ridges, and more rugged land |
| [04-shown.md](18-where-mountains-stand/04-shown.md) | Step 7: four worlds' highest ranges before and after, a fault the pictures showed and its mend, the light on their snow, what it all costs |

## In short

- **The owner is right, at every size**, and the measures say where. From orbit a range is a rope: one smooth ridge of the same width and
  height from end to end, every range of every world drawn with the same numbers; old ranges are thin loops, the level lines of a noise; two
  worlds in three have no young range at all; the continents are tables with few low plains. From a jumper, 600 km of mountains is one
  texture: no range, no main divide, no great valley. On the ground, a fifth to a third of a range's land is a pit with no way out (land cut
  by rivers has almost none), and its crests are thin walls that curl into hooks and rings, with stars of spurs along them.
- **Why**: heights are drawn, as bells of the distance to a plate's edge with noises added on top, where real ones are what rivers leave of
  land that rose. The game already has the right skeleton under it (plates that move, four kinds of edge, rivers on the map, streams two
  levels finer with beds by the stream power law): the noises are laid over it with no regard for it, and are as large as it is.
- **What others do** (2.17): of the ways read, those that look right either cut rivers over a whole stored grid, or learnt the Earth's own
  shapes; those that answer at any point are noise over still plates, as ours; none gives a belt its inside. What suits us is the idea, not
  anyone's program: the large shape from rules of plates, the heights from the streams we already have.
- **Recommended: option A**, order in what there is, seven steps, 57 to 98 hours guessed, costing a point of land some 10 to 20 ns more, a
  world's making a few ms, and a tile's making what one more level of streams costs (to be measured first). B (the large shape from rivers over the whole world, one to three seconds more a world) only if A's pictures leave
  the owner wanting; C (plates with a history) not.

## The steps of option A

One at a time, each measured by the same script before and after, and shown from the same eyes. In full, with the other two options:
[part 02](18-where-mountains-stand/02-the-steps.md). Steps 2 to 4 are the planet's layout, 5 and 6 a range's inside: the layout goes first (agreed 2026-12-23).

| | Step | What the player sees | Time |
|---|---|---|---|
| 1 | **The measure, kept** (done, 2026-12-23) | Nothing: what every later step is judged by | 4 to 7 h |
| 2 | **Belts with an inside, each its own** | No two ranges alike on one world: young and old on the same planet, knots and passes along them, a plain at their foot, a plateau or a basin behind | 12 to 20 h |
| 3 | **Old belts as edges that were** | Low worn ranges that cross a continent in a long arc, in place of loops; high ranges far inland with basins between | 8 to 14 h |
| 4 | **Low land** | Wide plains along the quiet coasts and inside the continents, the mountains standing over them | 5 to 9 h |
| 5 | **Ridges from the streams** (**done, 2026-12-24**) | Valleys one can follow down to a river, ridges that branch and meet at passes, no pits, no crest that curls into a ring | 14 to 24 h |
| 6 | **A grain** (**done, 2026-12-24**) | Ridges that run with their range and bend with it, long valleys along it, rivers through gaps across it | 10 to 18 h |
| 7 | **Shown, for the owner's yes** (**done, 2026-12-24**: "Yes, put them in") | The same views before and after, seventeen worlds' figures beside the Earth's, the costs measured | 4 to 6 h |
| 8 | **More summits** (agreed on 2027-01-01, [put on hold by the owner that evening](18-where-mountains-stand/05-more-summits.md)) | From 50 km, ranges cut into many peaks with a lit and a dark side; more of the land hilly | 15 to 30 h |

Every step moves every world's land, which is free while the game is in development; the stored copies are made again each time.

The research's script and its probe of the land (a small Rust program that asks the game's code for maps, tiles and windows of ground) are in
the repository since step 1 ([how to run them](18-where-mountains-stand/03-what-was-built.md#the-measure)). Its try at land cut by streams is outside it, at `F:\devWeb\stargate-build\high-intensity\` (`measure/`, `probe/`,
`proto/`; its pictures in `out/`): throwaway work.

## For the owner to say

1. **Which option: settled, A** (the owner, 2026-12-23: "Option A is good"). B is looked at again only on A's pictures (step 7).
2. **Which group first: settled, the planet's layout** (2 to 4), as asked with A, and what the owner's second sentence is about. The mountains'
   spurs that 5 had to wait for (p2-02, p2-03) are done.
3. **Whether the layer of ranges chosen on 2026-12-21 may change its work: settled, yes** (the owner, 2026-12-23: "Yes, change it"; "New layer of relief",
   [06](06-the-phases.md), 9b, i): step 5 makes it roughen the land between streams in place of raising crests of its own. Its reason, ranges with a lit and a shaded side from orbit, is kept as
   the step's own test.
4. *Settled, 2026-12-23: as recommended, built by Game - Rust conversion, 5 to 7 right after 1 to 4.* **Where it goes in "Finishing the game"** ([14](14-finishing-the-game.md)). In "The land", first of
   all that is left there, since it moves every world's land and all that stands on it.
5. **Six windows of the Earth's relief at one arc minute: settled, fetched and measured** (the owner, 2026-12-23: "yes but one at a time and delete them when you
   don't need them"; public data of NOAA's, 0.3 MB each, none kept): steps 5 and 6 are judged against real ranges
   ([2.16](../terrain/2.16-our-mountains-measured.md), "Beside six real ranges").

## What is unsure

- The figures at a range's scale are from few windows of ground: six of the Earth's, six of ours, 600 km each at 2 km a point; nothing of the Earth's finer than that.
- Hours are guesses. Step 6 was the one most likely to cost more (where three plates meet, a range's own two lengths jump): read off the map in place of the plates' edges, it did not.
- What B and C would cost a world's making is guessed from one paper's figures in another language on another machine (2.17).
- The papers on plates moved through time and on rivers cut over a whole grid could not all be opened (2.17 says which were read, and how).

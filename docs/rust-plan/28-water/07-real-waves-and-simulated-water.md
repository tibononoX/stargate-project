# The water, 7: real waves, and water that is simulated

Part of [the water made anew](../28-water.md). Written on 2026-12-30 by Doc - Research and plans, on the owner's words that day: **"If possible, realistic waves and simulated water would be great"**. It changes the plan of 2026-12-27, which had left both out. Read in our code **[C]**; a page read **[R]**, a search's word only **[S]**, worked out here **[sum]**, a guess **[M]**. Nothing was built, tried or timed. **The owner gave it a session of its own on 2026-12-30** ("start a new session dedicated for water work, yes"), beginning with WA0 and WA1; the later steps wait for their word on WA1's pictures.

## In short

- **Both are possible**, on the desktop and in the browser. One of the two reasons for leaving them out was wrong: the browser was said to lack the passes they need, and the game already runs such passes there [C: `draw/src/weather_map.rs`, `rings.rs`; the page has its card by WebGPU]. The other, that pictures of waves repeat, has a known answer (below).
- **Real waves**: the sea becomes the sum of tens of thousands of waves, as strong as a real wind raises them, in place of today's 34. This is what films and today's games do.
- **Simulated water, near one**: within some 130 m, the water is worked out as it runs, over its true bed. Waves turn, break and run up the sand by themselves; a river parts round a stone and round one's legs; a jumper pushes the water down and leaves a wake.
- **Not possible**: a whole planet's water so worked out. **Not given by it: a wave that curls over**, which is added on top, last of the shore ([WA13](#wa13-a-wave-that-curls-over)). Far off, the rules of [part 4](04-the-design.md) stay.
- It costs some 32 to 54 hours more, and by guess 0.5 to 1.3 ms a frame more by a shore; the curling waves 20 to 35 hours and 0.1 to 0.4 ms on top.

## 1. The sea's own waves

| | Rule | From |
|---|---|---|
| **Which waves** | Four pictures of 256 by 256 waves, made anew each frame on the card: some 1,000, 230, 50 and 11 m wide | web-ocean, in a browser: six of 256, from 1,103 m to 0.26 m [R]; Arc Blanc: three of 256 [R] |
| **How strong** | By the wind, the room it has, the world's pull and air: part 4's own laws, now giving each size its share as measured seas have it. The swell is a second set, from its own side | [M] for which measured law (JONSWAP is the usual one): set by WA0's pictures |
| **No repeating** | The four widths share no whole number, so all four together never come round in sight; and our groups (`groupsAt`) stay, which run high here and low there | [M]: **the first thing to look at**, from 200 m and 2 km up |
| **Lakes, ponds** | The same four pictures, the large ones let go by how much room the wind has | [M] |
| **From orbit to a boot** | As today: a wave narrower than a pixel goes from the surface's lean into its roughness. Each picture is kept in smaller and smaller copies, with what was lost told beside it | [C]: the way of `wavesAt` (`world/rules/sea.wgsl`), its sum replaced |
| **The same for all** | Told by the world's seed and the clock alone, so that two players see one crest | [D: [what is shared](../23-playing-together/04-what-is-shared.md)] |
| **On the processor** | The hundred or so strongest waves summed at the few places that need it (a hull, a foot, the ear): they hold nearly all the height | [M]; a test holds the two together |
| **White** | Where the surface folds, now of the true waves, kept in a picture that fades and drifts downwind: patches that break into streaks | web-ocean [R] |

**Cost**: 0.4 ms for three such pictures' heights, 1.6 with the water's speed at depth, which we do not need, on an RTX 2070 Super [R: Arc Blanc, whose ripple grid of 512 by 512 takes 0.1]; 0.1 to 0.4 ms for four, on a card not known [S]. So 0.2 to 0.6 ms by guess, less what today's sum costs each pixel.

## 2. The water simulated near one

**Two grids round the eye**, each worked out on the card at a steady beat, whatever the frame rate:

| | The running water | The ripples |
|---|---|---|
| **Size** | 512 by 512, 0.5 m a point: 256 m wide | 256 by 256, 6 cm a point: 15 m wide |
| **Keeps** | How deep, how fast it runs and which way, how much white | How high, how fast it rises |
| **Gives** | Breakers, run-up and backwash; a river round its stones, eddies behind them; wakes, a jumper's push, a splash that spreads and comes back off a bank | Rings round legs, drips, small things |
| **Rule** | The shallow water equations, over the land's own bed | The plain wave equation |
| **Others' figures** | Photon: 512 by 512 at 1 m, 0.5 ms on a PlayStation 5; nothing under 1 m touches it [R] | Photon: under 0.1 ms, same machine [R] |

- **That it gives real surf** is shown by Celeris: the same family of equations, on a card, held to three measured tests, a breaking wave's run up a beach among them; its newer version runs in a browser, open to all (MIT) [R]. Nothing of its text is taken: the equations are everyone's.
- **What comes in at its edge**: at sea, the waves of 1; on a river, its own speed and height (`flow.wgsl`, RW4); on a lake, both nought but its waves.
- **Where it holds**: shallow water only, for these equations have every wave run at one speed. Deeper than some 3 to 5 m it hands over to 1, over a band some 30 m wide. **This join is the largest risk of this part.** If it shows, Celeris's fuller equations go deeper, at a higher cost.
- **It keeps to the map**: the water is drawn back, slowly, to the height and speed the land's rules give, so no river runs dry and no lake spills as one walks by.
- **It follows the eye** by whole points; what comes in at its rim starts from the rule. Over 60 m up, or over 60 m/s, it stops, and the rule alone is seen.
- **Steps**: a point of 0.5 m in 5 m of water needs a step under some 0.05 s [sum: 0.5 m over 7 m/s and the water's own speed], so one or two a frame are enough, and a slow frame never does more than three.
- **Bodies**: the few nearest (one's legs, others', a ship's feet, its hull, its push) press the water where they are. What the water gives back to a body (a jumper rocked at rest on a lake) is read from the card some frames late, and is left for after.
- **Playing together**: the sea's waves are everyone's; the grids are each one's own, so a small eddy differs between two players. Nothing of the game's rules hangs on it.
- **Rapids and falls** stay RW5's own shapes: water in the air is not in these equations. Their pools are.
- **Water in caves**: these grids ask one bed and one top a place; whether a cave's pool can use them is for [the caves](../27-caves.md)' research, in hand.

## 3. What it does to the steps

| | Was | Is now | Hours |
|---|---|---|---|
| WA1 | One set of waves, 34 told by a table | The sea's own waves, as in 1 above | 16 to 26, for 8 to 12 |
| WA2 | White from the sum, 2 and 5 s earlier | White from the fold, kept in a picture | As before |
| WA6 | The mesh moved by `seaHigh_` | The same mesh, moved by the pictures. **The owner's wish for real waves asks for it**: without it the sea stays level | As before |
| **WA12**, new | | **Water simulated near one**, as in 2: begun by a try of 4 to 6 hours on one beach and one river, timed and shown, before the rest | 30 to 50 |
| WA7 | The shore by rule | By rule past some 130 m; near one, by the simulation, which must break where the rule does. Its white, its wet sand and its sound as planned | As before |
| WA8 | What touches it, told one by one | Only what the grids do not give: rain's rings, a splash's column, the V of a ship too high or too fast for them | 4 to 6, for 10 to 16 |
| **WA13**, new | | **A wave that curls over**, below | 20 to 35 |

**In this order**: WA0, WA1, WA2, WA3, WA6, WA12, WA7, WA13, WA8, then WA4, WA5, WA9, WA10, WA11.

### WA12. Water simulated near one

- **Touches**: new `draw/src/ran.rs` and its passes in `draw/shaders/pass/` (the grids, on the frame's list before the water's pass, as `weather_map.rs` does for its own); `pass/water.wgsl` and the sea's rings read them; the bed from the land's near levels; `desk` tells the bodies.
- **Checked by**: a test that still water stays still over any bed, to a millimetre, for ten minutes; that no water is made or lost but at its rim; a wave's run up a beach within a fifth of the rule's; pictures and a short film of a beach, a river with stones, wading, a jumper settling over a lake; walking and flying in and out of its reach, no line seen; its cost alone, and in the frame.
- **What would stop it**: over 1 ms in the try, or a join that shows after a day's work on it. Then the rules of part 4 stay near one too, and only the ripples are kept.
- **Budget**: +0.4 to 1.0 ms within 130 m of water; nothing elsewhere.

**Begun on 2027-01-01**, on the owner's "Start it". The try as it is built:

- **The join is no wall but a handing over.** The net holds only what the ruled waves do not have: in deep water a wake, or what a beach threw back; in shallow water all of it. Between the two depths (1.6 and 2.1 times as deep as the waves are high) just what the ruled waves lose comes in, with its speed, and what comes back goes out freely. The same way serves its rim.
- **The equations**: speeds kept between the points, what flows taken from where it comes (Stelling and Duinmeijer, 2003): no water made or lost, a dry point stays dry, a front runs as fast as a real one. A step is as long as the frame, 0.02 s at the most, three at the most.
- **Its bed** is the water as the land's pieces are drawn from above each frame (WA6), kept where one looks away.
- **The river waits for WA4**: a river is a painted sheet yet, with no bed drawn under it, so there is nothing to run round a stone in. The try is a beach and a lake.
- **How it came out** (2027-01-01): waves break on world 3000's reef and its beach, run up the pebbles and drain off them, no line seen from 1.7, 5, 8 or 40 m (one of saw's teeth beside the bar, seen in a brighter light, mended the same day). 0.3 to 0.6 ms a frame, in its budget. Still water stays still to the millimetre, none is made or lost, a front runs as Stoker's within 2 %. Waves reach the sand 0.60 m high for 0.64, and run up it some 60 % as far as measured ones. (They came in a third too low: the ruled waves were held to half their depth far too early; now they break down to six tenths of it, in all shallows.)
- **Put in the game** on the owner's word ("Put it in", 2027-01-01), to be judged by them as it moves.
- **Mended the same day**: after a long jump a hill by world 3000's shore lay under water. Coarse land tells its sea as high as its hills, and it was poured out there: now none is laid till the land is fine, nor by the place left (`Done`, `world/src/moment/ran.rs`), and none can stand higher than a wave could bring it.
- **Left of WA12**: what presses it (legs, stones, a ship's hull and its push), the fine ripple grid, walking and flying in and out of its reach looked at, the long run up the sand. `filled` (`draw/shaders/pass/ran.wgsl`) is where a body's press goes in, told by `Ask` (`world/src/moment/ran.rs`).

### WA13. A wave that curls over

The owner asked on 2026-12-30: "And why can't we have curling waves?" It had been said here to be impossible: it is not. **Agreed the same day** ("Yes, add them").

- **Why the simulation gives none**: it keeps one height a place. Under a lip there are three: the lip's top, its underside, the water below. Working out water in every direction, in small enough cells, is too dear for a beach.
- **How others do it**: Thürey and others, 2007, find the lines of steep fronts in such a simulation and send a sheet of water over from them, in real time [S]; NVIDIA holds a patent on it (US 8,204,725) [S], to be read before anything like it is built. Horizon Forbidden West lays shapes made beforehand along its fronts (part 3).
- **Ours**: a lip of our own, a strip of mesh laid along a front the simulation says is breaking. Its shape is a rule by the wave's height and how steep the beach is; it is thrown forward, falls, and ends in the white. Real ones curl where `ξ` is 0.5 to 3.3 ([part 2](02-what-real-water-does.md)): steeper beaches, reefs, a long swell. Flat beaches keep rollers.
- **When**: after WA7, once the owner has seen its rollers. 20 to 35 hours, 0.1 to 0.4 ms near such a shore, both guesses [M].
- **Checked by**: a film from the beach and one from beside the crest, on a steep beach, a reef and a flat beach (which must have none); ten waves in a row, no two alike; its cost alone and in the frame.
- **Risks**: the lip's join with the water, its two ends along the crest, and every wave alike.

## Sources

[Real-time breaking waves](https://matthias-research.github.io/pages/publications/breakingWaves.pdf), Thürey and others, 2007 [S]. [web-ocean](https://github.com/noniv/web-ocean) [R]. [Arc Blanc](https://arxiv.org/abs/2503.03326), Algis and others, 2025, its table 16 [R]. [Photon's water](https://80.lv/articles/developing-a-next-gen-water-rendering-solution-for-games/) [R]. [Celeris](https://arxiv.org/abs/1611.05984), Tavakkol and Lynett, 2017 [R, in part], and [its browser version](https://github.com/cwedk/celeris) [R].
[An FFT sea in WebGPU](https://barthpaleologue.github.io/Blog/posts/ocean-simulation-webgpu), B. Paleologue [R]. The four pictures' 0.1 to 0.4 ms: [a portfolio page](https://contra.com/p/r6AeEEeZ-the-blood-curse) [S]. Not read, refused to us: Epic's page on Still Wakes the Deep, which used such a simulation in 2D [S].

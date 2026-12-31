# Volcanoes, 7: how others draw it

Part of [volcanoes](../33-volcanoes.md). Marks as there. **No game's makers were found telling how they draw an eruption, nor what it costs them a frame.** What follows is two papers, three engines' tools, and what our weather's plan already gathered on marching through clouds.

## Papers

| Who | How | Cost, limits |
|---|---|---|
| **Mizuno and others, 2002** | The column as a fluid on a grid | 100 × 100 × 100 cells at the most, for memory and time [R: told in the paper below] |
| **Lastic and others, 2022**, "Interactive simulation of plume and pyroclastic volcanic ejections" | **No fluid.** The column is a stack of flat round slices, each a body that rises: pulled by gravity, lifted by its heat, pushed by the wind, growing as it pulls air in. Balls ride on the slices for its lumps. Detail is added by a noise when it is drawn | "Interactive". Its own figures: not read (the paper's page refused; told here from the paper below, which builds on it) |
| **Pretorius and others, 2024**, "Volcanic Skies" [R: the paper, its text taken from the file a reader fetched] | The same slices and balls, **joined to a sky**: some 20 level sheets of air, cells of 60 to 100 m, each carrying warmth, vapour, cloud, ash and wind, which the column heats, wets and blocks, and which bend the column. From it: the plume windswept; caps, skirts and bells of cloud on sheets pushed up round it; a blast's ring of mist; ash falling in streaks; lightning, by a charge that grows with ash and speed below the freezing height and with ice above it | **Far from real time**: under 2 minutes of work for each second of eruption, on a processor of 2018; the sky's sheets 0.9 s a step at 256 a side and 10 sheets, 52 s at 1,024 and 20. The column itself costs next to nothing at first |
| The same, **how it is drawn** | Per cell of 100 m: how far the nearest ball is, how thick its ash, and where that ball started. The surface is where that distance, **less a noise that flows**, crosses zero; the noise is tied to where the ball started, so a lump keeps its face as it rises. Ash fall: a noise that is fine across (1 to 3 m) and long down (1 to 3 km) | Drawn off line |

What they prove for us: **a believable column needs no fluid.** A few dozen simple bodies that rise by a rule, and a noise that travels with them, read as an eruption. And the rule can be closed: where a slice is at a moment follows from when it left, so nothing needs stepping or storing.

## Engines' tools

| Tool | How | For us |
|---|---|---|
| **Smoke as pictures lit six ways** (Unity; the same maps come out of EmberGen) [R: Unity's page; JangaFX's page] | A fluid is run once by an artist; each frame of it is kept as a picture with six more, how it looks lit from each side. In the game a flat card shows it, lit by mixing the six by where the light is. As cheap as any lit card. It looks flat under shadows, and one card knows nothing of the next | Needs films of smoke made in a tool we do not have, and a column 20 km high is no card. The idea of **one puff lit by where the light is** is what our wisps keep |
| **Volumes played back** (Unreal's, marked experimental) [R: its page] | A fluid run beforehand, kept as a sparse grid for each moment, marched in the game; 512 steps at the most, its light kept in a grid of up to 1,024 × 1,024 × 512 | Hundreds of megabytes a film, and the same eruption every time |
| **A fluid run in the game** (Unreal's Niagara) [R: its page] | On the card, each frame. Its own page calls such scenes heavy and tells one to bake them to a film of pictures | Not the same for two players, and a frame's worth of card |

## Marching through cloud

From [the weather's plan, part 07](../../rust-weather-plan/07-clouds-drawn.md) [D]: a march through clouds over half the screen cost 20 ms done plainly on a PlayStation 4 and some 2 ms by tracing one pixel in sixteen a frame; 2.1 ms on a PlayStation 5 for clouds one flies through; our own is guessed at 0.4 to 1.2 ms, **and is not built** (weather 5). Dense smoke needs only 2 to 8 samples toward the light, and shows bands if marched carelessly [S: a card maker's talk of 2014].

## What this plan does with it

1. **The column is bodies that rise by a closed rule**, after the 2022 and 2024 papers, without their stepping: [part 9](09-how-we-build.md).
2. **Thick ash is drawn as a surface**, since light does not go through it: a mesh whose lumps travel with it. It needs no march, so it does not wait for weather 5.
3. **Thin smoke is soft puffs summed in a small picture**, each lit as one, as the gate's splash is drawn today.
4. What the sky does round a column (caps, skirts, rain through ash) is the weather's, by what this plan hands it: [part 10](10-the-line-with-the-weather.md).

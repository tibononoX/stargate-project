# Volcanoes: the mountain, its eruptions, and what they give the weather

Part of [RUST_PLAN](../RUST_PLAN.md). Asked by the owner on 2026-12-31: "Make a high intensity reasearch for a plan to thoroughly and make realistic volcano visuals, impacting the future weather (currently planned and started) system". And on 2026-12-30, of the weather: "can't we simulate the atmosphere's particles directly with our weather system? So that a volcano erupting even on world 3000 would leave particles drifting with the weather's wind and spreading so it colors the sky differently too?" Researched on 2026-12-31 by Doc - High Intensity; put right the same day after its first reading (moving lava's own steps, how a flow comes, the clock, the count over the gate's worlds, the order).

**A proposal: not agreed, nothing built, every step not begun.** Docs alone: no code was written, no game opened, nothing timed.

Marks: **[R]** a page read, in whole or in the part that holds the figure; **[S]** a search's answer or a reader's summary alone; **[C]** read in the code on 2026-12-31 (paths from `rust/`); **[D]** our docs; **[sum]** worked out here from figures so marked; **[M]** memory or judgement: a guess until checked.

## In short

- **Today a volcano is a smooth round cone with flows, ash and springs painted round it, and nothing in the air over it.** Its place, its number and its lava are done and good. It has no smoke, no steam, no fountain, no column, no sound, nothing that moves, and no time: one that erupts has always erupted ([part 1](33-volcanoes/01-what-we-have.md)).
- **The plan in one line**: make an eruption a thing in time that every player sees the same; give it smoke, lava that moves and all it throws, drawn in cheap ways; give the mountain its own build and colours; and hand the weather a list of what each volcano gives the air.
- **Eruptions in time are one record**, a rule of the seed and the date, nothing stored. Its hours are life's, the player's own. The same record is weather 11b's second step: built once, whichever plan goes first.
- **What is drawn**: thick ash as a mesh whose lumps boil upward; thin smoke as soft puffs, as the gate's splash is drawn; clots and blocks as sparks that fly by the world's pull; molten lava as a layer that moves over the kept ground. No fluid is run, no march is needed, so none of it waits for the weather's clouds near.
- **Nothing jumps**: a flow lengthens under its own front, ash deepens by the hour, and the land is made again in small steps hidden under what moves ([part 13](33-volcanoes/13-as-it-happens.md)).
- **A column's height goes by the world**: as the fourth root of the eruption's strength, as one over the root of the pull, and as one over the fourth root of the air's density. Low and wide under thick air, tall in thin air, and with next to no air a dome of spray as on Io.
- **How often**: at the Earth's pace a great column is rare on one world and common among the gate's 182: by a guess still to be counted, one somewhere every week. The address book and the maps say where.
- **The line with the weather**: this plan owns the eruption and the plume as a shape, to 150 km and a day; 11b owns it as an amount in the air from there on ([part 10](33-volcanoes/10-the-line-with-the-weather.md)). Five corrections went into 11b's page.
- **Worlds that die of it** (the owner, 2026-12-31): some gate worlds went through it already, long ago or lately, by a rule of the seed with the Earth's own odds; one can be in the middle of it ([part 14](33-volcanoes/14-worlds-that-die.md)).
- **Seventeen steps, 161 to 260 hours**, all guesses. The first two, 20 to 30 hours, give every live volcano its time, its smoke and its glow.

## The parts

| | |
|---|---|
| [1. What the game has](33-volcanoes/01-what-we-have.md) | By file; what of the lava plain's page is built; what is not there at all |
| [2. The mountain itself](33-volcanoes/02-the-mountain.md) | Profiles by kind, what breaks the round shape, colours, snow; ours beside each |
| [3. The kinds of eruption](33-volcanoes/03-eruptions.md) | What each looks like, heights, speeds, how long, how often; the life of one |
| [4. The column, and the air](33-volcanoes/04-the-column-and-other-airs.md) | Its three parts, its height by strength, by air and by pull; worlds with no air |
| [5. What one sees](33-volcanoes/05-what-is-seen.md) | By distance and hour; how a column is lit; lightning, blocks, hot ash, mud, gas |
| [6. After](33-volcanoes/06-after.md) | Ash by distance and thickness, what grows back, the crater's lake, the sky and the cold |
| [7. How others draw it](33-volcanoes/07-how-others-draw-it.md) | Two papers, three engines' tools, what each costs |
| [8. What is heard](33-volcanoes/08-the-sound.md) | Levels, delays, each thing's sound, by the world's air |
| [9. How it is built](33-volcanoes/09-how-we-build.md) | The record; billows, wisps and sparks; the gate kept safe; finding one |
| [10. The line with the weather](33-volcanoes/10-the-line-with-the-weather.md) | Who builds what; what is handed over and given back; 11b corrected |
| [11. The steps](33-volcanoes/11-the-steps.md) | Their order and why; each with what is done when |
| [12. Choices and sources](33-volcanoes/12-choices-and-sources.md) | Seven choices; what is least sure; references; sources |
| [13. As it happens](33-volcanoes/13-as-it-happens.md) | Whose hours; how a flow comes with nothing seen to jump; how often among the gate's worlds, and how a player hears of it |
| [14. Worlds that die](33-volcanoes/14-worlds-that-die.md) | What really ends a world; how often; what is seen by how long ago; how the seed tells it; one that is dying now |

## The steps

Every one **not begun**. Hours and costs are guesses; a cost is when the thing is in view. Smoke and moving lava first, since what a live volcano lacks most is that nothing moves; then the shape, which every volcano has; then the column, which few have.

| Step | What | Hours | Card, a frame | Needs |
|---|---|---|---|---|
| VO1 | Eruptions in time, and the news of them (weather 11b's AC2) | 10 to 14 | none | |
| VO2 | Smoke, steam and glow | 10 to 16 | 0.2 to 0.5 ms | VO1 |
| VO3 | Lava that moves | 12 to 18 | 0.1 to 0.4 ms | VO1, VO2 |
| VO4 | A flow that comes | 10 to 16 | the land's own making | VO3 |
| VO5 | Fountains and bursts | 10 to 16 | under 0.3 ms | VO2 |
| VO6 | The mountain's own shape | 12 to 20 | none | |
| VO7 | Its colours | 6 to 10 | next to none | VO6 |
| VO8 | The column and its umbrella | 20 to 32 | 0.3 to 0.8 ms | VO2 |
| VO9 | Ash that falls and lies | 10 to 16 | 0.1 to 0.3 ms | VO8 |
| VO10 | Lightning and the blast's ring | 4 to 8 | under 0.1 ms | VO8; weather 10 for the bolt |
| VO11 | Hot ash down the slopes, domes | 8 to 14 | as VO8 | VO8 |
| VO12 | After: cooling, the lake, what grows | 8 to 12 | none | VO1, VO4, VO9; rivers' RW7 |
| VO13 | Other airs, ice and sea | 10 to 16 | as VO2 to VO8 | VO8 |
| VO14 | What is heard | 6 to 10 | none | VO5; the sound's plan |
| VO15 | What the weather takes | 3 to 6 | none | VO1; read by 11b's AC3 |
| VO16 | A world's past, by its seed: whole, healing, broken, dead | 10 to 16 | none | |
| VO17 | A world that is dying now | 12 to 20 | as VO4, VO5, VO9 | VO1, VO4, VO5, VO9, VO16; 11b's AC3 |

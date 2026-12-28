# 15, part 09: the shadows

Part of [the new light](../15-the-new-light.md). The owner, 2026-12-28: "Have a look at our shadows and improve them". Begun that day by World - New light.

## What was wrong, seen in the game

Looked at on snow (world 98), in a jungle (3000) and in a savanna (500), on foot and from the air, under a high and a low sun.

| What | Where | Why |
|---|---|---|
| **Every edge is as hard as every other**: a crown's 30 m up as a boot's | The gate's far arch on snow; the spots of light in a wood | Four readings of the sun's picture, half a point apart, whatever casts |
| **Its rim is wavy**, in small steps | The gate's and the jumper's on smooth snow | The same: the picture's points show |
| **Shadows end 170 m off**: a hillside of ice pillars, a savanna's trees, stand on their ground with none | Open land, most under a low sun | Two pictures only: 30 m round (90 in flight) and 170 |

What was right stays: the light's and the shade's colours (the sky's own light), the land's own shadow, the shade under closed woods.

## What is built

| Step | What | State |
|---|---|---|
| S1 | **Edges as soft as the light is wide and what casts it is far** (`softShade_`, `world/rules/falls/shade.wgsl`): crisp at a foot, softer the higher what casts it, up to some 12 cm across, no more: at the sun's true width (two decimetres under a crown 20 m up) the jungle lost its spots of light. The light's true width, each world's own sun, moon or giant (`LandLight::wide`) | Built 2026-12-28 |
| S2 | **A third picture, 800 m round** (`WIDE`, `world/src/moment/suns.rs`), the second layer of the far one's: the same trees and things, drawn again every 50 m or as the sun has turned four times as far as for the near one, at a beat none of the others is. The land alone reads it (`wideOpen_`), in the open: a wood's floor and its crowns from afar have their shade painted already. At first everything read it, and that painted shade gave way to it: from 120 m over a jungle, a band of the middle distance came out up to 25 % lighter. Now that ground is 0.7 % darker than it was, 1.5 % at the most in any band of it | Built 2026-12-28 |
| S3 | Walked through in an open copy, its cost timed, before and after; handed over | Done 2026-12-28 |

## What it costs

The card's time for the land and all on it, 1920 x 1080, two rounds each way alone on the machine, 2026-12-28:

| Where | Before | After |
|---|---|---|
| Savanna (500), in its grass | 5.8 ms | 6.2 |
| Snow (98), on foot | 6.45 | 6.6 |
| Jungle (3000), on foot | 7.9 | 8.2 |
| Each from the air | | at most 0.1 more |

The grass asks four places, not eight: with eight that savanna was at 6.9. The wide picture takes some 4 ms at the one beat it is drawn, every 50 m of way, at one none of the sun's others is drawn at (after twenty such missed, all the same).

## What must hold

- Crisp where a thing touches its ground; no grain, no flicker: the readings turn with the place and the frames together smooth them.
- No shadow on the event horizon ([LOOK_RULES](../../LOOK_RULES.md)).
- Nothing drawn again more often than it was: a turn of the sun redraws the wide one a quarter as often as the near.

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
| S1 | **Edges as soft as the light is wide and what casts it is far** (`softShade_`, `world/rules/falls/shade.wgsl`): crisp at a foot, two decimetres wide under a crown 20 m up. The light's true width, each world's own sun, moon or giant (`LandLight::wide`) | Built 2026-12-28 |
| S2 | **A third picture, 800 m round** (`WIDE`, `world/src/moment/suns.rs`), the second layer of the far one's: the same trees and things, drawn again every 50 m or as the sun has turned four times as far as for the near one, at a beat none of the others is | Being built |
| S3 | Its cost timed, before and after; handed over | To do |

## What must hold

- Crisp where a thing touches its ground; no grain, no flicker: the readings turn with the place and the frames together smooth them.
- No shadow on the event horizon ([LOOK_RULES](../../LOOK_RULES.md)).
- Nothing drawn again more often than it was: a turn of the sun redraws the wide one a quarter as often as the near.

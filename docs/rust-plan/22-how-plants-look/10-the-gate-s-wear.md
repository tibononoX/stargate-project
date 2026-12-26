# The gate's and the DHD's wear, by their place

The owner, 2026-12-26, on the plant that climbs the gate: "Can the gate itself get matching colored "decals"? So it shows overgrown on its texture too. If that's
possible I'd love a frost and dusty/sandy effect on it too depending on the gate's environment."

**It takes the place of an earlier choice** ([the ground's](../20-the-ground/07-risks-measures-choices.md), 9: dirt no higher than a metre, chevrons, glyphs and the
inside of the ring always clean). What the ground throws on it keeps that ceiling, half as high where moss lives, and the moss it used to bring there is gone (the owner: "the old way of weathering … overlaps
with the new … the bottom part is too strong"); what the air and the plants bring goes all over it, and **the signs and the
chevrons stay to be read**: they take less of it. A chevron's glass has a thinner coat (the owner: "less than the rest, as their light heats up"), next to none while it is lit.

## What lies on it

| What | Where a world has it | Where on the metal |
|---|---|---|
| **A green film** | Where moss lives: as much as its covers there bear | All over where it is damp, thin; thick where its plant is, in that plant's own green, by the very leaves that grew |
| **Moss** | The same | In what is shut in, on what faces up, low down, under its plant |
| **Dust, sand** | Deserts, sand seas, dry sea beds, badlands; less on steppes, savannas, beaches, lava | A breath of it all over, drifts, thick on ledges and in grooves; the colour of the ground there |
| **Rime** | Under some -3 °C, whole by -18, with air to bring it; a Mars less | Feathered patches, most high up and on what stands out |
| **Snow** | While snow lies on its ground: with the season | On what faces the sky, caught in what is shut in |

Nothing without its cause: none of it on a world of bare rock without air, but a little thrown dust.

## How it is built

- `world/src/moment/gate_worn.rs` `lain`: how much of each and in what colours, each frame, so with the seasons.
- `forms/src/climbers/creep/traces.rs`: where its plant's leaves are, by thirty-two parts of the ring, and on the DHD.
- `draw/shaders/worn.wgsl` `wornOn_`: the paint, one for the gate, its engraved lines and the DHD; its block told by `draw/src/worn.rs`. What is covered is dull and its cast grain is filled.
- It turns with the ring as that turns. The leaves cut by the gate's first opening leave their green on the metal.

## The steps

1. The paint, its numbers, the plant's traces: done, 2026-12-26.
2. Looked at on worlds 3000 (a wood, overgrown), 3015 (sand), 3018 (a wood), 3009 (snow on grass), 3254 and 3374 (ice): done, 2026-12-26; the owner: "I love your results".
   Timed alone, with it and without, twice, 2560 x 1440, worlds 3000 and 3374, far and near: 0.03 to 0.3 ms more, 0.1 on the whole.

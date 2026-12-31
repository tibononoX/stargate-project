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
- Its noise is `draw/shaders/noised.wgsl` `roundNoise_`, in the round. **Never `footAt` on a face turned to the sky**: it is made for walls, and there it is streaks two ways, a weave.
  Nor a noise of heights (`metalNoise_`) under a threshold: up close its cells are squares.
- It turns with the ring as that turns. The leaves cut by the gate's first opening leave their green on the metal.

## Finer (the owner, 2026-12-26: "The weathering looks patterny, improve their resolution and textures")

A picture of a DHD in a dry land: a cross-hatch all over it, blurred orange blobs. Now: the same whichever way a face stands; six sizes, a metre down to a millimetre
up close; dust a soft veil, deep between the keys and along their edges, thin on open faces; moss in cushions, frost in needles, snow uneven, each with a relief that takes the light. The
lichens and the grime of the years lie by the same noise.

## Uneven (the owner, 2026-12-29)

Of the new paint of the ships ("moss gathers in seams, on ledges and on one side of each ship, and leaves much of the hull bare. Sand, snow and frost have their own uneven paint too"): "This needs to
be the case for the gate and DHD too". So one paint for them all ([how](12-the-ships-wear.md)), twice as fine on the gate and the DHD, that are smaller; the plant that climbs them still says where
most of their moss is, and their foot takes less sand than a ship's. One side of each gate is mossier, more frosted, less sandy than the other, each gate its own.

## What it keeps for good (the owner, 2026-12-30)

"The same kind of wear needs to be applied to the stargate (altho notworn paint as its material is supposed to be very durable)", then "And same for DHD ofc": what the ships' hulls got that day ([how](12-the-ships-wear.md)),
but for what is paint. Nothing chipped, no other metal under it, nothing faded:

- **Scuffs**, fine and faint, in patches: along the way it turns on the ring, every way on the frame and the DHD; they shine where the light catches them. Each fades out at both its ends ("NO LINES end up ABRUPTLY", of the lines
  engraved in it, 2026-12-08), and none is as dark or as wide as those.
- **A few shallow marks** of what struck it, paler, no deeper than the stone's own tone.
- **Edges rubbed smooth**: a soft paler band, glossier, never ragged. The DHD's keys the same where fingers press them.
- **Stains**: grime in what is shut in, thin straight runs down the frame and the DHD's foot; none down the ring, that turns.
- Each world its own (`world/src/moment/gate_worn.rs` `kept`): more scuffed and smoother where sand blows, more stained where it is damp, no stains without air. Under the moss, the sand and the snow; the signs take a third of it.

## The steps

1. The paint, its numbers, the plant's traces: done, 2026-12-26.
2. Looked at on worlds 3000 (a wood, overgrown), 3015 (sand), 3018 (a wood), 3009 (snow on grass), 3254 and 3374 (ice): done, 2026-12-26; the owner: "I love your results".
   Timed alone, with it and without, twice, 2560 x 1440, worlds 3000 and 3374, far and near: 0.03 to 0.3 ms more, 0.1 on the whole.
3. Finer: done, 2026-12-26. Looked at a metre off and from the arrival on 3000, 3007, 3009, 3015 and 3374.
   Timed alone against the first, twice, as above: 0.1 to 0.3 ms more.
4. The same noise elsewhere, looked for on 2026-12-26: `footAt` lays the soil on stones and the snow on leaves too, and no weave shows there (limestone on sand, world 28; a snowy bush, world 3000;
   each beside the round noise, from one start): a stone is hardly changed by it, the snow falls on other leaves. Left as they are.
5. Uneven, with the ships' paint: done, 2026-12-29. Looked at on 24, 3000 and 3374, the gate from 8 m and the DHD close by, beside the old. Timed: 0.1 ms more in the jungle, none on the ice.
6. What it keeps for good, the gate and the DHD: done, 2026-12-30. Looked at in the Model Viewer on 24 (sand) and 3000 (jungle). The chevrons' pale edges, that moss had filled as grooves and left in dashes, are whole. Its cost: not
   told yet (from 5 m, 2560 x 1440, the game holds its limit of 60 frames a second with it; what it takes under that: 12-the-ships-wear.md, "What it costs"); six scratch looks and three noises a pixel, the scratches only within some metres.

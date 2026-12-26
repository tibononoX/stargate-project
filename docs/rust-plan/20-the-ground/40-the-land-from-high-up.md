# The ground, 40: the land from high up

Part of [the ground](../20-the-ground.md). **Asked for by the owner on 2026-12-26**, on a picture of the moor's country from 12 km up, by Game - Rust conversion.

## What was asked

- "Those blurry ground textures needs some rework".
- "Can you improve all the already made grounds in similar ways too?"
- "just make sure the transition between those layers and the actual ground is coherent and smooth from space to ground".

## What made the blur [found, 2026-12-26]

One layer alone, `farMosaic` (`rust/world/rules/fromHigh.wgsl`): the land's tone, wetter or drier, read off soft noises of 620 m to 80 km and laid over every ground alike. Switched off, the land was crisp and plain; the light's own shade
changed nothing there. The land from some 300 m up had nothing else of its own but its covers' borders.

## What takes its place (`rust/world/rules/landTone.wgsl`)

The same tone says how much there is of each thing, no longer how light it is: patches with an edge ragged at every size a pixel can tell, and a grain of its own in each. So far off that a size can't be told, what it did is what the tone
was: so nothing comes or goes at once, from space down.

| Ground | Its patches | Its grain |
|---|---|---|
| Grass, tundra, moor, steppe, savanna | Marsh in the low places, straw on the dry backs | Sedge and low scrub in clumps |
| Bare rock, lava | Damp and dark with lichens; worn pale | Long straight joints |
| Stony deserts, badlands, polar gravel | Dark pavement | Pale grit strung out by the wind, in straight streaks |
| Sand | Firm greyer flats between the fields of dunes | The wind's long ridges, one side paler |
| Snow, ice | The same, faint | None: waves on snow had shown as a weave |

Tried first and dropped: threads of water down the slopes, by the gullies' own waves (`gullies.wgsl` `waveOf_`): on gentle land they burst into stars at each hollow and curled as hair.

## Steps

1. Grass, tundra, moor, rock, desert, snow: written and seen in the game from 100 km down to 2 m, 2026-12-26: each patch stays the same one all the way down.
2. The real grass has its ground's patches too (`grass/tuft.wgsl`), sand its fields of dunes, rock's older speckle (`made/ground.wgsl` `stone_`) goes from afar: written, to be looked at (`tools/orders-again2.txt`, outside the repository).
3. Timed in daylight (`tools/time-tone.sh`). The figures of [part 18](18-the-lands-own-shapes.md) from 120 m up were taken at night there: `--hour` with `--at` is the gate's hour; to be taken again.
4. The tests; the skies' and the land's kept answers made again where only the colours moved; shown to the owner.

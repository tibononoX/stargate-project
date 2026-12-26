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

The edges are a hint only (`graded_`): two thirds of each patch come little by little over a wide band, one third at its ragged line. Cut at the line alone, three flat tones, the savanna was a camouflage print (2026-12-26).

## Steps

1. **Done, 2026-12-26**: every ground above written, seen in the game from 100 km down to 2 m; each patch stays the same one all the way down; the real grass has its ground's patches (`grass/tuft.wgsl`), rock's older speckle (`made/ground.wgsl` `stone_`) goes from afar.
2. **Done, 2026-12-26**: the land's quick tests, the grass's, the shaders', the ground texture tool's cut and the globe's five pass (36 hard steps in 1,000 on the ball, 40 at most).
3. **Timed in daylight, 2560 x 1440**, frames a second without this layer, then with it: moor from 120 m 49, 44; frozen plain from 120 m 55, 50; moor from 12 km 90, 84. On foot on the moor, before the last changes: 108, 106. It costs 1.5 ms a frame from 120 m.
4. Shown to the owner; their word awaited, with the frozen plains and the moor of [part 18](18-the-lands-own-shapes.md).

## Next

- **Low flight under 60**: past the 128 m the ground is kept to (`draw/src/rings.rs`, six rings), each pixel's near paint is worked out again every frame (`near_kept.wgsl`), this layer in it. Proposed: rings whose size grows with the eye's height. Not begun: the owner's word awaited.
- Where grass meets bare rock on steep sides the edge is soft and smeared from 700 m: older than this layer, not looked into.
- A straight edge across a meadow's plants (34.0162 S, 120.0636 E, from 700 m): ticket 186, older as well.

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
4. Shown to the owner, 2026-12-26, with the frozen plains and the moor of [part 18](18-the-lands-own-shapes.md): "Speed up first", then all of it goes in the shared game.

5. **The joints are cracks** (ticket 238, 2026-12-30; `jointsFar_`): they were the lines where two soft noises crossed their middles, level lines, which wound over whole pale slopes in curls and closed rings. Now each is a straight piece with a place, a length and a lean of its own, thinning out to both ends, in two sets some 70 degrees apart. Fewer and fainter since a second look the same night: at first they lay on the rock like a net; none now where a place has few, the second set fainter than the first.

## Next

- **Low flight under 60** [in hand, 2026-12-26; the owner: "Speed up first"]: past the 128 m the ground was kept to, each pixel's paint was worked out again every frame, this layer in it.
  1. The rings kept (`draw/src/rings.rs`): six of ten, the finest of them what a pixel right under the eye asks for (`Over::finest`), the widest 2,048 m each way; as one climbs the finest gives its place to the next
     wider, so the card holds no more than on foot. On foot they are the same six.
  2. Read (`rings.wgsl` `ringFor`, `near_kept.wgsl`) while a pixel shows the paint (`paintedFar_`, 1.2 to 1.4 m wide), not to 130 m alone; under more than a few trees worked out as before, as their crowns hide their floor by how one looks at it.
  3. The wide rings keep both paints, near and far, and what the grass makes of the far one (`ring_grass.wgsl`), in the place of relief none sees there, mixed by distance as before: the look is the one shown. With the near paint alone, tried
     first, a savanna from 600 m up was speckled as a camouflage, and teal.
  4. Checked: pictures at seven places the same as before; flights from space to the ground and level at 120 m over a moor and a savanna, no more jumps than before (`desk --pops`); the wide rings each the mean of the finer, near and far
     (`desk/tests/rings.rs`). At 2560 x 1440, frames a second before and now, still: moor 44 and 94, frozen plain 51 and 89, meadow 63 and 92, desert 95 and 118, savanna 111 and 121, 69 and 96 from 600 m; on foot 109 and 109.
  5. The faster one flies, the wider the finest ring kept (`went`): at 200 m/s it was painted for nothing.
  6. The owner, 2026-12-26, on a savanna from 600 m up: "you can clearly distinguish a more defined circle at the bottom center". The drawn grass's far cards, to 712 m from the eye: they melted into a flat colour of their own, in patches redder than the land's.
     They now melt into the ground's own colour from afar where they stand, read from the wide rings (`rings.wgsl` `ringAfar_`, `grass/card_pixels.wgsl`). And by the eye's height as by how far they are (`grassOff_`): all at once as one climbs, over by 445 m up.
     And the land's colour from afar is kept with its grass, the bare one derived (the other way round its green patches were grey). Looked at over the savanna from 120, 300, 450 and 600 m, a moor and a frozen plain from 600: no disc.
  7. Ticket 173's mend is in the wide rings too (`ring_paint.wgsl`), its moon looked at both ways: no hard line.
  8. Right under the eye the first ring of far grass closes in from 10 to 24 m up, the near tufts leaving from 45 to 70 (`meadowed.rs` `OVER`, `tuft.wgsl`): a pale spot lay there from 15 to 300 m. Left: a faint swirl in the cards straight below from 22 to 30 m, as they turn to the eye.
  9. **Done**, timed against the shared game of that evening, 2560 x 1440, frames a second, its first: moor 50, 85; frozen plain 57, 80; meadow 64, 86; desert 94, 107; savanna 118, 113, from 600 m 71, 94; **on foot on the moor 103, 97**: 0.6 ms more there: grass grows on that moor now, where none did (its "things" 0.2 to 1.1 ms). For the speed work, later. Flying level at 200 m/s: 15.9 ms a frame over the moor, 17.4 over the meadow. The owner, 2026-12-26: "Optimization work will be done later, carry on with the other ground types".
- Where grass meets bare rock on steep sides the edge is soft and smeared from 700 m: older than this layer, not looked into.
- A straight edge across a meadow's plants (34.0162 S, 120.0636 E, from 700 m): ticket 186, older as well.

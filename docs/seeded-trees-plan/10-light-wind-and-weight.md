# 10. Light, wind and weight: the Rust game's trees bend

The owner, 2026-12-22, after an audit found the Rust trees grown and stood by today's rules to the last number (both games upright, roots bent to
the slope): "Mend the gaps, and add the crowns leaning/growing towards light, wind-bent crowns like palms leaning to the sea etc, and broad boughs
sagging. Do it only for RUST version of course". The WebGL game stays as it is.

## What is wrong now

- **Gaps against today's game** (rust/docs/systems/trees-drawn.md, "Not yet"): a fallen tree is laid by the slope at its foot only, so a long log
  digs into a hump or floats over a hollow at its far end (today's lays it from end to end, `trees/lay.ts` `leanOn`); no young tree grows on the dead
  ones (today's: 4 dead in 10 in a wood, 12 in 100 where trees stand apart, 0.32 to 0.54 of a grown one, `forest.ts` l.1114-1120, `treeStands.ts`
  l.40; the spot is already worked out, `forms/src/grow/aged.rs` `perch`).
- **In the docs only, in neither game**: crowns toward the light (02, "A sun that never moves"; flora/03, "Neighbours"), wind-bent trees (flora/03,
  "The wind", last line; biomes 08: palms leaning to the sea, wind-bent heath trees), boughs sinking under their weight (01, "To add").

## What real trees do, with figures

| Cause | What it does | Figures |
|---|---|---|
| **A gap or an edge** | Crowns grow out into the light, the lower third most; trunks lean a little that way | 83 % of 172 gap-edge crowns wider on the gap's side, by 2.1 m on average, radii 6.2 m (Guyana, 23 years after the gaps) [F228]; boreal edge trees grow up to 2 m into a gap in five years; edges change how lopsided crowns are as far as 55 m into an Amazon wood, their width within 10 m [F229] |
| **The sun's side** | Away from the equator the sun stands to one side all year: crowns fuller and leaning toward the equator, the more the higher the latitude; on a world locked to its sun, toward the point under it (02) | No study gives a figure (02): kept small, a few degrees |
| **A wind that always blows** | Trees lean to the lee for good, their windward side shorn, boughs streaming like a flag; the stronger, the lower, to krummholz | The Griggs-Putnam index, from the trees' form, follows the mean wind (r² 0.75 in one study) [F230]: brushed, flagged, thrown (the trunk leant), carpeted, as the mean wind goes from some 3 to over 9 m/s (the chart in mph, read again) |
| **The sea's open sky** | Palms on a shore lean out over the water, toward its light; the very top bends back a little landward, the light and the wind pulling against each other | Popular sources, no controlled study [F231]: not every palm leans |
| **A bough's own weight** | A long, level, thin bough sinks; the tree straightens part of it again with reaction wood | Its turn goes as its weight times its reach over its radius to the fourth (a beam), part of it kept for good (01) |

## The rules, Rust only

- **Each tree's bend**, worked out on the processor as its tile comes (never per frame), told the card with it: a way on the chart and an angle, and
  how much its windward side is shorn. Its trunk leans from its foot, curving more toward its top (the tip's offset `tan θ · H`, along its height as
  `0.35 u + 0.65 u²`); its roots stay as they are (the lowest 1.5 m, bent to the slope). The far pictures lean as a whole (a picture can be leant,
  not shorn: 01, "How others vary their trees").
- **Toward the light**: the way from its neighbours to the open (the standing trees within 12 m, each pulling as 1/d), by how lopsided they are round
  it, at most 5° for a broadleaf, 2° for a conifer (a strong leader), 8° for a palm; plus the sun's side, `sin |lat|` of 2° toward the equator (on a
  world locked to its sun, 4° toward the point under it). None inside a closed wood with neighbours all round (they cancel).
- **The wind**: its place's lasting wind, the one wind's mean over the year since 2026-12-27 (`bend.rs` `lasting`; before, a belt's by latitude), more on ridges and shores,
  broken by the wood (× (1 − its thickness round it)). Under 3 m/s nothing; then leaning to the lee and shorn as the index grows: at 9 m/s 25°,
  its windward side 0.6 shorn. Heath and tundra trees, already low, take it fully.
- **Palms by the sea**: a palm whose foot is within 6 m of the sea's level leans out toward the water (down its slope), 10° to 30° by its own
  chance, one in four not at all; its top bends back a little.
- **Sagging boughs**: in the grower, after it has grown and before it is meshed, the game's path only: each bough (not the trunk, nor spires, palms
  or tree ferns, which have their own) turned down at each joint as its load beyond it times its reach over its radius to the fourth, by the world's
  gravity, half of it kept (the rest straightened again). A long level bough of a broad crown sinks its tip some 0.5 to 1.5 m; a thin upright one
  barely. The test that holds the Rust grower to today's grows without it.
- **Fallen trees from end to end**: the land's height at its far end, over any hump between (today's `leanOn`, its numbers).
- **Young trees on dead ones**: as today's (its numbers above).

## Phases

| | What | Done |
|---|---|---|
| 1 | Fallen trees from end to end; young trees on the dead ones | 2026-12-22 (`desk/src/lain.rs`; `world::woods::lean_on`) |
| 2 | Sagging boughs | 2026-12-22 (`forms/src/grow/sag.rs`: a broad crown's middle level bough 0.97 m down at 1 g, 0.47 at 0.5, 1.25 at 2, of 40) |
| 3 | Each tree's bend: the card's side (near trees, their shadows, their pictures) | 2026-12-22 (`trees.wgsl` `bent_`, `afar.wgsl` `bentFoot_`; `desk/src/bent.rs`) |
| 4 | Each tree's bend: toward the light, the wind, palms by the sea | 2026-12-22 (`world/src/bend.rs`; round world 3000's gate a broadleaf leans 1.4° on the whole, 5.2° the most, a palm 2.1° and 8°; its wind 3.1 m/s, 6 of 39,000 shorn) |
| 5 | Seen and timed in the game | 2026-12-22 (world 3000's gate, alone: the card's frame 10.6 ms against 10.75 before; [trees drawn](../../rust/docs/systems/trees-drawn.md), Cost) |
| 6 | Bent by the one wind, as the grass, the ear and the sea have it | 2026-12-27 (`world/src/bend.rs` `lasting`: most trees as they stood; the hundredth that lean the most, on world 24, 8° for 5° before, its most thrown 29°; world 331's 22°; world 3000's as before, 8°. Seen on world 331, a windy ridge: firs leant and streaming to the lee. Not timed: worked out once a tile, 2 ms) |

Sources: [flora/21](../flora/21-sources.md), F228 to F231.

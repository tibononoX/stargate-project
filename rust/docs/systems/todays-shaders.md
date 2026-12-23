# Today's shaders

## Job

Today's GLSL turned into WGSL modules, so that the land is drawn as it is now from the first day. A bridge: each module it makes goes as its own takes its place.
**Not its job**: the modules made ([land](land.md), [sky and air](sky-and-air.md)).

## Owns

- `tools/today/toWgsl.mjs`
- `tools/today/toWgsl.test.mjs`
- `tools/today/glsl.mjs`
- `tools/today/items.mjs`
- `tools/today/kinds.mjs`
- `tools/today/blocks.mjs`
- `tools/today/modules.mjs`
- `tools/today/lean.mjs`
- `tools/today/programs.mjs`
- `tools/today/nearPacked.mjs`
- `tools/today/places.ts`
- `tools/today/mapShaders.mjs`

**Door**: `node rust/tools/today/modules.mjs`, from the views written out.

Door sum: `4fd0bfc1`

## In and out

In: the shaders a view's programs had (`rust/worlds/<view>/`), and today's sources, for which file each function is from. Out: `draw/shaders/made/`, a module a source file, each naming those it uses; what a rule the processor runs reaches, in `world/rules/made/`.

## How it is built

`toWgsl.mjs` reads GLSL into its parts and writes them anew. The forest's programs come after the land's (`FOREST`: the trees' corners and pixels, `pass/trees_corners` and `pass/trees`, from the texts `shots.mjs` writes): what only they tell goes in `made/flora`; what they name as the land's passes do and tell otherwise (a corner's `landOpen`, the lamps' light since lava lights too, `v_k`), or name as the land's passes name a number of their own (`h`, `cut`, `year`), is told under a name of its own, ending in `_trees`, so that no module of the land's or of the rules' moves. What a tree's draw is told of its own (`TREE`) is in a block apart, `Tree`, as `tr`; which of its two passes it is (`u_early`) is asked of its program (`isEarly_`). `modules.mjs` puts side by side the same function of every program: one text for all where they agree, a program's own where they do not; what a world has or lacks, once a `#define`, is asked of its numbers.

## What is modular

`programs.mjs` writes out every program today's game has made at a view (`worlds/programs/`): those of the gate, the DHD, the event horizon, the vortex, the ship and the person were told apart there on 2026-12-20 and copied to `worlds/places/` by name (`gate-faces`, `gate-lines`, `dhd`, `horizon`, `vortex-disc`, `vortex-puffs`, `vortex-seen`, `ship`, `person`), not translated yet.

Two things are changed in what it writes (`lean.mjs`). From high up, behind a switch (part 11, A2 and A3): the planet's ground from afar asks `world/rules/fromHigh.wgsl` for the bare rock of steep sides a wide pixel no longer shows, and for the shade its slopes throw on one another under a low star; and, its covers' borders and its snow's and bare rock's lines ragged at 6, 24 and 80 km (`farRough`, `farField`), the near land's the same (9b, b): the near ground's (`coversHere` told its way, `nearWay_`, for `linesAt`), what stands (`pass_grown`) and the ground one is on (`world/rules/ground.wgsl`), these two worked out on the processor, their frames told the switch by the world's own `Globe::look` (`Globe::from_high`, set by `Flown::look_from_high`), so that what grows agrees with what is painted and the near land meets the far; the season's snow near, and what lies by it, take that raggedness colder where it is high, as the far land's snow does (the covers' field goes the other way round: `snowField_`, 2026-12-22), and the grass's tufts end where the ground's lines do (its way from the eye's `u_up`: in ours since 2026-12-22, `draw/shaders/grass/tuft.wgsl`); the ground baked from afar (9b, h): its sea's, its lakes' and its lines' widths through `shoreWide`, `lakeWide`, `linesRise` and `linesWide`, which give today's but where the bake asks for surface.ts's. The far land drawn live (9b, k's rest): the near land's `coversHere`, `basesAt` and the slopes' normal read from G tell what the covers' field, the roughness and the slopes change across a pixel (`farCoverWide`, `farRoughWide`, `farSteepWide`, not in `pass_relief`: with it there a shot from 3,000 km never settled within its minute, why not looked into), and the far land's covers' borders, lines and steep rock take it (`farBordersBy`, `farLinesBy`, `farSteep`). The land lit by its own form once a pixel is wide (9b, s): the near land's light and the far land's (`litGround`) take their bands by `bandsOver`; and the near land's covers and lines by the land as the pixel sees it where its mesh is coarser: `finerHere` before `coversHere`, its height's rise and its normal to `coversHere` and `linesAt`, the land read from G told it (`finerLie_`). And the ground's tone tied to the land (9b, u): where `coversHere` and `groundAt` begin, the planet's point it is read at (`toneQ_`, for `landToneAt`). And a lake district's smallest lakes near (9b, q: [relief](relief.md)): `waterThere` keeps their district's share and kind as it reads the map's water (`meresCleared`, `meresRead`), `landAt` finds the one by its point (`mereAt`), calms its hills (`mereHills`), lays its ground before its finest bumps (`mereGround`, `mereShore`) and its water (`mereWater`, `mereWet`); the near land's five paints lay the share of those its piece is too coarse for (`meresOver`). Without `world_.meres_`, today's. And (part 11, B6): where today's picks how the air's steps lean along a ray by whether the eye is inside the air, in one frame, the lean goes from the one to the other through even steps as the eye rises from a quarter of the air's height to its top; under that and outside the air it is today's.

What it does not know stops it and is said: a line where it is named. A module taken over by hand moves out of `made/`, and its name out of what `modules.mjs` writes (`TAKEN`: `pass/classify`, and `pass/copy`, gone; the grass's six, `made/grassy` and its five passes' bodies, moved as they were into `draw/shaders/grass/` on 2026-12-22 for the plant maker's slice 1 to make anew: [grass](grass.md); the things' seven, gone on 2026-12-23 with today's plants and rocks: [things drawn](things-drawn.md)). A function a rule of `world/rules/` tells is left out of what it writes (`grassed`, in `grassSeen.wgsl` the same day); a made module that calls one, or one of what the grass's passes share in `draw/shaders/grass/` (not a pass's body, which is that pass's own), names its module in its uses. `nearPacked.mjs` makes one module from two of those: today's near program with its numbers read from the packed picture as the far colour's are (`made/near_packed`), and from it the near ground painted from above (`made/ring_paint`) and the near colour that reads the rings it is kept in (`made/near_kept`: [a world on the card](a-world-on-the-card.md)); run at the end of `modules.mjs`.

## What must hold

- Today's numbers and vectors are written as they are: `numbers, vectors and their parts`.
- What it does not know is said: `what it does not know, said`.

## Why so

Ours in place of naga's own reader of GLSL: that one knows no macro of ours, and loses every name. 4,300 lines of modules stand where the trial had 20,000 of whole programs.

## Cost

A second for all.

## State

Works for the land, the sky and the air: 102 of today's 116 shader texts. It goes when phase 6 is done.

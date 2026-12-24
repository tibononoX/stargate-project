# 15, part 01. The light as it is today

A part of [15, the new light](../15-the-new-light.md). Read in the code of `rust-conversion` on 2026-12-23, **read again and put right on 2026-12-24** (L1), nothing run. Paths are from
`rust/`. What the first reading had wrong is mended in its place; what L2a does with it: [part 04](04-what-l2a-needs.md).

## In one paragraph

Light is already worked out in true amounts, in the eye's own units: what the sun, the sky, the ground and the lamps give, times the exposure the eye
has chosen, as plain numbers that can pass 1. Nearly every program keeps it so to its last line, and there calls one curve, `asSeen`, then adds a
noise, and writes the screen's numbers into a picture of 8 bits. **What is missing is not a light but a place**: the curve is called on 40 lines
of 21 files (some have one of their own besides: the far trees' dots, the smoothing under water; the gate's lines, the horizon's sheet and the kawoosh for the air before them), and all that is laid over a thing after its own curve (a glow, a pane, a glare, the next frame) is mixed in the screen's numbers.

## The eye

| What | Where | How |
|---|---|---|
| How much light is let in | `world/src/sky/eye.rs` | Metered from the light itself on the processor (the sky, what is below, the ground, the land in view, the sun), no picture read: by day (0.2 / light)^0.9; below 10^1.9 cd/m² by thresholds of cones and rods; never under 0.005 nor over 10^7. Closes with a time of 0.3 s (0.18 in a lit room), opens with 0.9 s; from world to world handed over, 6 s for 20 s |
| Where the exposure goes | `world/src/sky/given.rs`, `light.rs` | Into the light's own numbers before any shader has them (`u_direct`, `u_ambient`, `u_groundLight`, the air's); the land's own light, the far air's and the aurora's take it in the shader (`u_eye`, `u_globe.z`). `u_adapted` = (how far adapted, the sun's cd/m² over how open: the cd/m² of one unit) |
| The curve | `world/rules/made/globe.wgsl` `asSeen`; a copy, `asSeen_ship`, in `draw/shaders/made/flora.wgsl` | A night's blue-grey first (rods, under 3.16 cd/m², by `u_adapted.y`); then 1 − e^−x, mixed 25 to 85 % with the same on the brightest of the three and the others scaled, which keeps the hue; then the screen's encoding, a fit of three roots and the light itself. No toe, no contrast added |
| The noise against bands | same file, `dithered` | Even, half a step of 255 each way, to each colour apart, still; in 17 files, at each program's end |
| The screen's numbers back to light | same file, `reflects` | A fit; used where a painted colour is read |

## Who tones where

| What is drawn | Files | Up to the curve | After the curve, in the screen's numbers |
|---|---|---|---|
| The land, near and far, the sea | `draw/shaders/made/pass_colour.wgsl`, `near_kept`; `draw/shaders/open_sea.wgsl` (`near_packed`, `pass_near` and `ring_paint` hold the curve too, in no program that shows it) | Light, the air added | **A fade between two airs** (near and far) mixes two toned colours by `u_globe.x`, between 500 and 4,500 m up alone |
| Things, stones, specks, the person, grass | `stones/lit.wgsl`; `made/pass_specks`, `pass_person`; `grass/blade_pixels`, `card_pixels` | Light, the air added | nothing |
| Trees, plants, far trees | `made/flora.wgsl` `aired` | Light, the air added | nothing |
| Far trees as dots | `made/pass_dots`, `pass_dots_corners` | Light | The curve at a dot's corners, the encoding at each pixel |
| The jumper, its glass, its glows | `made/flora.wgsl` (`paint_ship`, `seen__ship`, `asSeen_ship`), `made/pass_ship` | Light, all of it: its lamps are true amounts (headlight and nozzles 20,000 cd/m², a lit panel 4,000, the drive 3,000) | The glass and the glows are laid over, each toned first; the ramp and the windshield's frame mixed of two toned colours |
| The gate, the DHD | `made/pass_gate`, `pass_dhd` | Light | **The chevrons' and keys' glow is added after the curve**, held under 1 |
| The gate's engraved lines | `made/pass_gateLines` | Its own ratio of light | Laid over by a share (alpha), with a stand-in for the air's curve (`airSeen`, a square root) |
| The sky | `made/pass_sky`, `pass_skyview`; `world/rules/made/sky.wgsl` | Light, the air added | **From 500 m up, the planet's own air laid over by "screen"** (`globeOver`, `throughAir`), mixed in by `u_globe.x`; **the aurora by "screen" only from above it**: from the ground it is added in light, with the stars. The sun's glare is laid at the end alone (`pass/shafts.wgsl`) |
| The worlds beside | `pass/others.wgsl` | The air alone is light: **what the other world's scene drew comes toned already**, by its own eye | What is behind × what the air lets through, then the air's light by "screen" |
| The aurora over the land | `pass/over.wgsl` | Light | Laid by the blend itself (one, one less the source) |
| The event horizon, its foam, the kawoosh | `made/pass_sheet`, `pass_puffs`, `horizon.wgsl` and theirs | **Never light**: painted colours of the screen, times a gain | Laid over by a share; the kawoosh into a picture of its own first |
| The trip through the gate | its own programs | Never light | Added, with a noise of its own |
| The HUD, the cabin's displays and holograms, the grains one flies by | `pass/hud`, `sped`, `solid` and theirs | Never light | Laid over the view by a share (one, one less the source's share), after the glare |
| The smoothing over frames | `pass/smooth.wgsl` | Works on toned colours: the old one clamped to the 3 × 3 round the new, 0.9 kept. The scene's fourth number tells it how fast what sways goes, and what goes with the jumper (`swift.wgsl`) | Under water, a rough way back to light (`lightOf`, held under 0.98) to lose each colour with depth, and toned again (`seenOf`, a power) |
| Rays through the leaves | `pass/rays.wgsl` | Finds the light by **the screen's brightness** (between 0.8 and 0.96 of white), 32 steps at a quarter of the size | |
| The glare and the rays laid on | `pass/shafts.wgsl`, `draw/src/shafts.rs` | The glare toned | Laid by "screen" |
| Shown | `pass/show.wgsl` | A copy to the window, the encoding undone where the window does it itself | |

Already added before the curve, as it should be: the lamps, the fires' glow, the water's glint, the mist.

## The frame's pictures

19 passes ([the list](../../../rust/docs/made/frame.md)): air, pack, coarse, sort, mark, things, early, trees, afar, dots, colour, sky, through, smooth,
rays, shafts, hud, keep, show (since 2026-12-23 what stands is drawn first, the land's colour only where none of it is nearer). `Colour`, what all of them draw into up to `through`: **8 bits, 4 bytes a pixel**, the screen's numbers. `View`, what is
shown: the same. `Smoothed` and `History`, the smoothing's: 16-bit floats already, holding toned colours. `Shafts`: 8 bits, one number. No pass tones:
[the frame list's page](../../../rust/docs/systems/frame-list.md) says "No tone apart (phase 10)". No bloom is built: the DHD's and the horizon's pages say "not yet".

## The light that comes in, and each material's answer

**As counted before L3a, which made one text of it on 2026-12-24** ([the light that falls](../../../rust/docs/systems/the-light-that-falls.md)): `world/rules/falls.wgsl` (the four sets, each by its maker), `falls/shade.wgsl` (the shadows), `falls/lamps.wgsl`, `falls/leaves.wgsl`,
`draw/shaders/falls/ship.wgsl`. `made/light.wgsl`, `made/lamps.wgsl` and every copy named below are gone; what the copies did otherwise is told to the one text by who asks it, till L3b.

| What | Where | |
|---|---|---|
| The sun's, the sky's, the ground's | `fr.u_direct`, `u_ambient`, `u_groundLight` (`landDirect_`, `landAmbient_`, `landGround_`) | **Four sets, not one**: the frame's, at the eye (all things); the land's own at each pixel, by the star's height there (`starLitAt`); the jumper's block (the frame's, or its place's out of the air: `sim/src/aboard/lamps.rs` `space_lit`); the DHD's block, its light from straight up bent to the sun, and the gate's lines, toned on the processor (`seen_grey`) |
| The sun's shadows | `draw/shaders/made/light.wgsl`: `openAt` (three pictures: 4096² over 30 m, 90 in flight; 2048² over 170 m and more; one's own, 1024²: trees, rocks, the gate, the DHD, the ship, the person cast), `landOpen` and the sea's `seaOpen` (the land's own, 2048², 40 km each way up to 28 km high, then 1.4 × the eye's height, 2,600 km at most; made only while that light is over the eye's own level). All aimed along one way, the strongest light's at the eye. **`landOpen`'s 15 copies are not one text**: the land reads it softened and by its own width; trees, far trees, dots and things with a hard step; grass, the gate, the DHD, people and the ship with a hard step and 30 m off the ground at any width; the sea has its own | The jumper has a sun picture of its own, 2048² |
| The lamps | `made/lamps.wgsl`: a torch, the gate's disc as 12 points, the kawoosh as a ball, up to 9 chevrons, patches of lava; the ten nearest volcanoes' fires apart, painted into the ground's own glow (no campfire is a lamp yet) | **21 copies** of its two functions besides their two originals, one a program (`lampsOn_1_afar`, `_blades`, `_cards`, `_dhd`, `_dots`, `_gate`, `_gateLines`, `_person`, `_plant`, `_ship`, `_specks`, `_things`, `_trees`, and `lampsOn_2_…`), made by the translator from the web game's one. **Not alike either**: the land's has no lava in it (it paints its own glow), the others' have |
| The gate's lights, dimmed | `sim/src/gate_light.rs` `DIMMED` (the owner, 2026-12-20) | The one place: the horizon × 0.03 (300 cd/m², a bright screen's), the kawoosh × 0.06, a chevron × 0.01 (1.5 cd). **It dims what they cast**; what is drawn of them is still painted |
| A lamp by night, since 2026-12-24 | `world/src/moment/light.rs` `used_to` (`USED`); `lampSeen_` in `made/blocks`, set by `lampsSeen` of `falls/lamps.wgsl` | The gate's, the flashlight's and the headlight's light are told for an eye used to each, not by the night's opening; `asSeen` adds `lampSeen_`, how many cd/m² more the lit thing truly is, before it lays the blue-grey. The eye is used to it on the land round it, its snow told (`Light::gives_back`); what stands nearer in a beam than where it lands is told dimmer (`torch.rs` `nearer`) |
| The land's answer | Written out in `pass_colour`, `near_kept`, `ring_paint` and in `world/rules/made/globe.wgsl` `litBy`; `world/rules/fromHigh.wgsl` `bandsOver` | Its bands: four texts of one answer. Its shine beside them, in light too: `wetShine`, and since 2026-12-24 clear ice's glint and what is seen in it (`draw/shaders/ground/ice_deep.wgsl`: `iceGlint_`, `iceDeep_`) |
| Leaves and crowns | `world/rules/made/crowns.wgsl`: `litLight` (a sunlit leaf's yellow-green glow, the light through it, `richer`, 1.1 of saturation), `crownLight` (a wood lit as one mass) | `litLight` has six copies (trees, plants, afar, dots, specks, things), `litBy` five, `litTree` two |
| Stone | `stone` | Six copies: `stone_gate`, `_person`, `_specks`, `_things` (no program takes it), `_blades`, `_cards` |
| Skin and cloth | `world/rules/made/ground.wgsl` `person` | Four tones, a rim |
| A hull | `made/flora.wgsl` `paint_ship` | |

**More than one light**: the strongest (with those within 3 degrees of it) is the one that shines and casts; every other, moons and suns alike, up to six, is folded into the sky's by its height
(`world/src/sky/light.rs` `land_light` for things, `starLitAt` for the land). No surface sees a second light with a way of its own. **The air does**: `airLight` lights each step of it by the star and by each of
the six (`u_bodyLight`, `u_bodyAt`) along its own way, for the far air, the sky's tables, the limb, the dots and the worlds beside.

**Lit differently from the land, as counted on 2026-12-24** (L3's list, from the code):

- Grass: the eye's light, plain bands, half the land's contrast between them. Stones: as wood, with a sheen, not `stone`; far off, without the sheen. Bushes and ferns far off: as leaves; the rest there (stumps, tufts, flowers, heather): two narrow steps.
- The ground under a closed wood: strongly blue in the shade, as if the open sky lit it though crowns close over it (told by World - Rust game on 2026-12-24, before world 3000's gate at 10 h and at 13 h: `--from=0,14,1.8,180,12`; not looked into).
- People: four tones; their clothes two hard steps. The far trees' dots: lit at their corners, by the land's shadow alone.
- The gate: `stone` with a hard edge. The DHD: two tones, its highlights painted; not as the gate.
- The jumper: plain. The hills' shade falls on it (asked at its corners), not that of trees, rocks or the gate; its lamps do not light its pilot; its cabin has a sun picture of its own.
- The open sea's own program has no lamps, and needs none: `sort` gives the land's every tile the torch reaches, or within 110 m of the open gate. The horizon, the kawoosh, the trip: painted, as bright on the screen at noon as at midnight, a rule of their own for the night in all but name.

Tickets 97 (the jumper black in space) and 91 (the frozen sea, by the land's shadow on it) are mended.

## The shaders are still made from the web game's

`world/rules/made/` and `draw/shaders/made/` were written by `tools/today/modules.mjs` from the web game's GLSL ("Made from the game's shaders"). **It must not be run any more**: it deletes the made files before it
writes them, since 2026-12-23 it stops in between, and sixteen of them hold changes it knows nothing of. They are their own source now; what the Rust game changes in them is laid in by `tools/today/lean.mjs` (the look from high up went in so, with `desk --old-look` as its way back:
[part 11](../11-planets-from-space.md)). The new light's own modules are written as the game's own from the first; what it changes in a made one goes in
by `lean.mjs`, or the module leaves `made/` for good ([the recipe](../../../rust/docs/recipes/leaving-todays-game.md)). The web game itself is not touched.

## What there is to compare with

**The new light's own views**: `node tools/today/light.mjs` ([part 03](03-the-steps.md), "The 16 views of L1"). Besides:

`desk <view> --shot=out/<view>.rgba` and `tools/today/compare.mjs` (a picture against another, number by number); `--tries` (one view with several
versions of its shaders from one start); `bench::timed` and `--time`; an open copy driven by orders, `shot a.png view`
([the recipes](../../../rust/docs/recipes/a-view-of-today.md); [benches and pictures](../../../rust/docs/systems/benches-and-pictures.md)).

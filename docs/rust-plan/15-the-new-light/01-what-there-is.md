# 15, part 01. The light as it is today

A part of [15, the new light](../15-the-new-light.md). Read in the code of `rust-conversion` at 3f15d6c9 (2026-12-23), nothing run. Paths are from `rust/`.
**What was read**: the eye and its curve whole; each program's last lines (where it tones, mixes, glows); the blend states; the pages of each system.
**Not read whole**: each program's own lighting from its first line. The list of who is lit differently from the land (below) is therefore the plan's
part 03's and the web game's, not a fresh count: step p7-03 begins by counting it again.

**Since then**, the same day (looked at again in the evening's code):

- **The scene's fourth number is used**: what sways in the wind writes there how fast it goes, in 8 bits, for the smoothing (`draw/shaders/swift.wgsl`, `pass/smooth.wgsl`). The float picture
  must keep a fourth number, so no format of three; and the smoothing in light must go on reading it.
- Ticket 97 is mended (the jumper out of the air lit by where it is) and so is 91 (the frozen sea: the land's shadow on it, not its mesh's slope).
- The copies of the lamps' two functions are 21, no longer 23: two programs went with the old models. The open sea has a small program of its own (`draw/shaders/open_sea.wgsl`).
- No time is left on the card: [15](../15-the-new-light.md), "What was found", 6.

## In one paragraph

Light is already worked out in true amounts, in the eye's own units: what the sun, the sky, the ground and the lamps give, times the exposure the eye
has chosen, as plain numbers that can pass 1. Nearly every program keeps it so to its last line, and there calls one curve, `asSeen`, then adds a
noise, and writes the screen's numbers into a picture of 8 bits. **What is missing is not a light but a place**: the curve is called on some 45 lines
of 25 files, and all that is laid over a thing after its own curve (a glow, a pane, a glare, the next frame) is mixed in the screen's numbers.

## The eye

| What | Where | How |
|---|---|---|
| How much light is let in | `world/src/sky/eye.rs` | Metered from the light itself on the processor (the sky, what is below, the ground, the land in view, the sun), no picture read: by day (0.2 / light)^0.9; below 10^1.9 cd/m² by thresholds of cones and rods; never under 0.005 nor over 10^7. Closes with a time of 0.3 s (0.18 in a lit room), opens with 0.9 s; from world to world handed over, 6 s for 20 s |
| Where the exposure goes | `world/src/sky/given.rs`, `light.rs` | Into the light's own numbers before any shader has them (`u_direct`, `u_ambient`, `u_groundLight`, the air's): `u_adapted` = (how open, the sun's cd/m² over it) |
| The curve | `world/rules/made/globe.wgsl` `asSeen`; a copy, `asSeen_ship`, in `draw/shaders/made/flora.wgsl` | A night's blue-grey first (rods, under 3.16 cd/m², by `u_adapted.y`); then 1 − e^−x, mixed 25 to 85 % with the same on the brightest of the three and the others scaled, which keeps the hue; then the screen's encoding, a fit of four roots. No toe, no contrast added |
| The noise against bands | same file, `dithered` | Even, half a step of 255 each way, to each colour apart, still; in 18 files, at each program's end |
| The screen's numbers back to light | same file, `reflects` | A fit; used where a painted colour is read |

## Who tones where

| What is drawn | Files | Up to the curve | After the curve, in the screen's numbers |
|---|---|---|---|
| The land, near and far, the sea | `draw/shaders/made/pass_colour.wgsl`, `near_packed`, `near_kept`, `ring_paint`, `pass_near`; `draw/shaders/open_sea.wgsl` | Light, the air added | **A fade between two airs** (near and far) mixes two toned colours by `u_globe.x` |
| Things, stones, specks, the person, grass | `made/pass_things`, `pass_specks`, `pass_person`; `stones/lit.wgsl`; `grass/blade_pixels`, `card_pixels` | Light, the air added | nothing |
| Trees, plants, far trees | `made/flora.wgsl` `aired` | Light, the air added | nothing |
| Far trees as dots | `made/pass_dots`, `pass_dots_corners` | Light | The curve at a dot's corners, the encoding at each pixel |
| The jumper | `made/flora.wgsl` (`paint_ship`, `asSeen_ship`) | Light | nothing; its glass, its glows and its HUD are laid over in the screen's numbers |
| The gate, the DHD | `made/pass_gate`, `pass_dhd` | Light | **The chevrons' and keys' glow is added after the curve**, held under 1; the DHD's halo and veil too |
| The gate's engraved lines | `made/pass_gateLines` | Its own ratio of light | Laid over by a share (alpha), with a stand-in for the air's curve (`airSeen`, a square root) |
| The sky | `made/pass_sky`, `pass_skyview`; `world/rules/made/sky.wgsl` | Light, the air added | **The sun's glare and the aurora laid by "screen"**, each toned apart; the look from high up mixed in by `u_globe.x` |
| The worlds beside | `pass/others.wgsl` | Light | What is behind × what the air lets through, then the air's light by "screen" |
| The aurora over the land | `pass/over.wgsl` | Light | Laid by the blend itself (one, one less the source) |
| The event horizon, its foam, the kawoosh | `made/pass_sheet`, `pass_puffs`, `horizon.wgsl` and theirs | **Never light**: painted colours of the screen, times a gain | Laid over by a share; the kawoosh into a picture of its own first |
| The trip through the gate | its own programs | Never light | Added, with a noise of its own |
| The jumper's glass, glows, HUD; the holograms | blend states in `draw/src/programs.rs` | Never light | Laid over by a share (one, one less the source's share) |
| The smoothing over frames | `pass/smooth.wgsl` | Works on toned colours: the old one clamped to the 3 × 3 round the new, 0.9 kept | Under water, a rough way back to light (`lightOf`, held under 0.98) to lose each colour with depth, and toned again (`seenOf`, a power) |
| Rays through the leaves | `pass/rays.wgsl` | Finds the light by **the screen's brightness** (between 0.8 and 0.96 of white), 32 steps at a quarter of the size | |
| The glare and the rays laid on | `pass/shafts.wgsl`, `draw/src/shafts.rs` | The glare toned | Laid by "screen" |
| Shown | `pass/show.wgsl` | A copy to the window, the encoding undone where the window does it itself | |

Already added before the curve, as it should be: the lamps, the fires' glow, the water's glint, the mist.

## The frame's pictures

19 passes ([the list](../../../rust/docs/made/frame.md)): air, pack, coarse, sort, mark, colour, things, early, trees, afar, dots, sky, through, smooth,
rays, shafts, hud, keep, show. `Colour`, what all of them draw into up to `through`: **8 bits, 4 bytes a pixel**, the screen's numbers. `View`, what is
shown: the same. `Smoothed` and `History`, the smoothing's: 16-bit floats already, holding toned colours. `Shafts`: 8 bits, one number. No pass tones:
[the frame list's page](../../../rust/docs/systems/frame-list.md) says "No tone apart (phase 10)". No bloom is built: the DHD's and the horizon's pages say "not yet".

## The light that comes in, and each material's answer

| What | Where | |
|---|---|---|
| The sun's, the sky's, the ground's | `fr.u_direct`, `u_ambient`, `u_groundLight` (`landDirect_`, `landAmbient_`, `landGround_`) | One set of numbers for all |
| The sun's shadows | `draw/shaders/made/light.wgsl`: `openAt` (two pictures, near and far: trees, rocks, the gate, the DHD, the ship, the person cast), `landOpen` (the land's own, 2048², 40 km each way) | The jumper has a sun picture of its own, 2048² |
| The lamps | `made/lamps.wgsl`: a torch, the gate's disc as 12 points, the kawoosh as a ball, up to 9 chevrons, patches of lava; the ten nearest fires apart | **23 copies** of its two functions, one a program (`lampsOn_1_afar`, `_blades`, `_cards`, `_dhd`, `_dots`, `_gate`, `_gateLines`, `_person`, `_plant`, `_ship`, `_specks`, `_things`, `_trees`, and `lampsOn_2_…`), made by the translator from the web game's one |
| The gate's lights, dimmed | `sim/src/gate_light.rs` `DIMMED` (the owner, 2026-12-20) | The one place: the horizon × 0.03 (300 cd/m², a bright screen's), the kawoosh × 0.06, a chevron × 0.01 (1.5 cd). **It dims what they cast**; what is drawn of them is still painted |
| The land's answer | `world/rules/made/globe.wgsl` `litGround`; `world/rules/fromHigh.wgsl` `bandsOver` | Its bands |
| Leaves and crowns | `world/rules/made/crowns.wgsl`: `litLight` (a sunlit leaf's yellow-green glow, the light through it, `richer`, 1.1 of saturation), `crownLight` (a wood lit as one mass) | Two copies, `litTree_afar`, `litTree_plant` |
| Stone | `stone` | Six copies: `stone_gate`, `_person`, `_specks`, `_things`, `_blades`, `_cards` |
| Skin and cloth | `world/rules/made/ground.wgsl` `person` | Four tones, a rim |
| A hull | `made/flora.wgsl` `paint_ship` | |

**Lit differently from the land, as known** ([part 03](../03-the-drawing.md), "One light"; [the real sky's plan, 09](../../real-sky-plan/09-one-light-for-everything.md)):
no shadows fall on the ship; its lamps do not light its pilot; the DHD is not lit as the gate is. **The jumper is lit by the land's light under it,
wherever it is** (ticket 97, told by the docs' session on 2026-12-23: black in space over the night side; the web game lights it out of the air by the
sun's own from where the ship is, no sky's, the planet's by how much of the view it fills: `glTrial.ts` `spaceLit`; being mended as the web has it).
Near sea ice may be lit by its mesh's slope and show its triangles (ticket 91; `near_kept.wgsl` takes the mesh's own normal: a lead, not proved). The event horizon, the kawoosh, the trip and all that
glows are not lit at all: they are painted, as bright on the screen at noon as at midnight, which is a rule of their own for the night in all but name.

## The shaders are still made from the web game's

`world/rules/made/` and `draw/shaders/made/` are written by `tools/today/modules.mjs` from the web game's GLSL ("Made from the game's shaders"); what the
Rust game changes in them is laid in by `tools/today/lean.mjs` (the look from high up went in so, with `desk --old-look` as its way back:
[part 11](../11-planets-from-space.md)). The new light's own modules are written as the game's own from the first; what it changes in a made one goes in
by `lean.mjs`, or the module leaves `made/` for good ([the recipe](../../../rust/docs/recipes/leaving-todays-game.md)). The web game itself is not touched.

## What there is to compare with

`desk <view> --shot=out/<view>.rgba` and `tools/today/compare.mjs` (a picture against another, number by number); `--tries` (one view with several
versions of its shaders from one start); `bench::timed` and `--time`; an open copy driven by orders, `shot a.png view`
([the recipes](../../../rust/docs/recipes/a-view-of-today.md); [benches and pictures](../../../rust/docs/systems/benches-and-pictures.md)).

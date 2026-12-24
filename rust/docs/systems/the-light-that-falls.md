# The light that falls

## Job

What light falls on a place, one text for all that is drawn: the strongest light's way and colour, the sky's, the sunlit ground's; what stands in its way; the lamps' ([the plan](../../../docs/rust-plan/15-the-new-light.md), L3a).
**Not its job**: how strong those lights are ([a moment](a-moment.md), [the air's light](the-airs-light.md)); drawing the pictures of the shade ([the land's shadow](the-lands-shadow.md), [plants made](plants-made.md)); what a thing makes of its light (its own program's); how it is shown ([the light shown](the-light-shown.md)).

## Owns

- `world/rules/falls.wgsl`
- `world/rules/falls/shade.wgsl`
- `world/rules/falls/lamps.wgsl`
- `world/rules/falls/leaves.wgsl`
- `draw/shaders/falls/ship.wgsl`
- `draw/shaders/carries.wgsl`

**Door**: in the shaders, `Falls_` and who makes one: `fallsHere_`, `fallsAt_`, `overGround_`, `fallsShip_`; what stands in its way: `openAt`, `hillOpen_`, `landOpen`, `seaOpen`; the lamps': `lampsFall_`, `lampsBare_`, `gateOn` with `gateWaved_`, `gateFalls_`; the answers many share: `plainLit_`, `thinLit_`, `litTree`, `litLight`; `carries_`.

Door sum: `4fd0bfc1`

## In and out

In: the frame's block (`fr.u_direct`, `u_ambient`, `u_groundLight`, `u_sunTo`), the jumper's (`shp`), the lamps' (`torch_`, `gate_`), the sun's three pictures and the land's own. Out: a `Falls_` (a light's way, `direct`, `ambient`, `ground`), how open a place is to it (1: nothing in the way), the lamps' light on what faces a way.

## How it is built

- **Which light**: `fallsHere_`, where the eye is, for what stands near it; `fallsAt_`, at a way of the planet and a height, for the land lit pixel by pixel and all that is seen as part of it from afar; `fallsShip_`, where the jumper is, in the air or out of it. The same four numbers, so that a sum is written once for all three.
- **What stands in its way**: `openAt`, the sun's pictures (two round the eye, one of what stands far and tall), and how far they hold the place (`sunMapped_`: past them a pass has a shade of its own for what stands close); the land's shadow, `hillOpen_` at a corner (yes or no at four points, so far up from it), `landOpen` at a pixel of the land, softened, `seaOpen` on level water.
- **The lamps**: the flashlight or the headlight, the gate's disc, plume and chevrons, molten rock. The gate's in two halves for what is drawn by the thousand: `gateOn` at a corner, `gateWaved_` at a pixel, its waves thrown over it. `lampsBare_` is the land's, whose molten rock lights it by itself.
- **`carries_`**: what goes from a corner to its pixels with it: the air between it and the eye, and the hills' shade.
- **In this order**: `openAt` before `sunMapped_`, the lamps before `asSeen` (which reads how much brighter they truly are).
- Two tell their light on the processor, and are told it here as numbers: the DHD (`dh.u_light`, `u_shade`, by `forms/src/dhd/told.rs`) and the gate's engraved lines (`sim`'s `seen_grey`).

## What is modular

- **A light more, or a shade more** (a second sun, a cloud's shadow): here alone, for all.
- **A material**: a sum of its own out of a `Falls_`, in its own program. It asks for its light, never for the numbers.
- **A leaf's own slope and shade**: `litTree`'s `its`, nought for all yet, for [how plants look](../../../docs/rust-plan/22-how-plants-look/07-on-the-light-and-the-ground.md).

## What must hold

- No other text reads how strong the lights are, the pictures of the shade or the lamps' numbers: `the_light_that_falls_is_read_in_one_place`.

## Why so

- Told as a value, not read as variables: the same leaf is lit where one stands and on a planet seen from space, by one sum.
- The rules (`world/rules`) hold it, not `draw/shaders`: the land seen from afar is a rule, and lights itself.

## Cost

The same sums as before it, in one text, and the same time: with the switch off, L2 and this together take 0.02 to 0.1 ms more than the game before them (2026-12-24, five views).

## State

Step L3a of the plan. What still differs from one thing to the next (the jumper takes no shade but the hills', the DHD is painted in two tones): L3b.

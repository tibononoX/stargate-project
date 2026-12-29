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
- `sim/src/lamps.rs`
- `desk/src/small_lamps.rs`
- `desk/src/lava_light.rs`
- `sim/tests/lamps.rs`
- `draw/shaders/carries.wgsl`
- `desk/tests/soft_shade.rs`

**Door**: `sim::lamps` (a small lamp told: `Lamp`, how far it lights at the most among it; `block`: all of them as the card has them, `Block`; `reach`, `face_reach`: how far a light shows; `light_at`, `asked`: the shader's own sum, for a test). In the shaders, `Falls_` and who makes one: `fallsHere_`, `fallsAt_`, `overGround_`, `fallsShip_`, `underCrowns_`; what stands in its way: `openAt`, `hillOpen_`, `landOpen`, `seaOpen`, `standsOpen_`, `shipOpen_`; the lamps': `lampsFall_`, `lampsBare_`, `lavaMore_` for the land's molten rock; `gateOn` with `gateWaved_`, `gateFalls_`; the answers many share: `plainLit_`, `thinLit_`, `litTree`, `litLight`; `carries_`.

Door sum: `f640c0de`

## In and out

In: the frame's block (`fr.u_direct`, `u_ambient`, `u_groundLight`, `u_sunTo`), the jumper's (`shp`), the lamps' (`torch_`, `gate_`), the sun's three pictures and the land's own. Out: a `Falls_` (a light's way, `direct`, `ambient`, `ground`), how open a place is to it (1: nothing in the way), the lamps' light on what faces a way.

## How it is built

- **Which light**: `fallsHere_`, where the eye is, for what stands near it; `fallsAt_`, at a way of the planet and a height, for the land lit pixel by pixel and all that is seen as part of it from afar; `fallsShip_`, where the jumper is, in the air or out of it. The same four numbers, so that a sum is written once for all three.
- **What stands in its way**: `openAt`, the sun's pictures (three round the eye, each wider and coarser), and how far they hold the place (`sunMapped_`: past them a pass has a shade of its own for what stands close); the land's shadow, `landOpen` at a pixel of the land, softened, `seaOpen` on level water, `hillOpen_` the same at a corner.
- **The jumper** is in the sun's near picture itself: `shipOpen_` asks for what stands in its light from where that light has left the box that holds it (`standsOpen_`); while it moves, of the wide picture alone, which it is never in. Its own shade on itself is its own picture's (`sunny_ship`).
- **Who sits in it** is lit by what comes in to him and by its lamps, the sum the cabin's walls have (`fallsAboard_`, `shutIn_`, in `made/flora.wgsl`); in the Tel'tak by its own (`fallsTeltak_`). The sun reaches him by the picture of whichever ship he is in (`Scene::ship_lights_him`).
- **The ground under closed crowns** (`underCrowns_`): a quarter of the sky's light, and what the leaves let through, by their colour.
- **The lamps**: the flashlight or the headlight, the gate's disc, plume and chevrons, molten rock. The gate's in two halves for what is drawn by the thousand: `gateOn` at a corner, `gateWaved_` at a pixel, its waves thrown over it. `lampsBare_` is the land's, whose molten rock lights it by itself.
- **The gate's disc at its own foot** (`gateFoot_`): its light is summed from twelve points of it, which gave the ground right by it 3 % of what falls there. Within some 4 m and 1.2 m high it is at least what a wall of light standing on the ground gives, by its form factor (held by hand against the disc cut in 260 x 260: within 2 % before its middle, the two sums the same from 2 m on). `sim::gate_light::light_at` has not that part: it is asked 5 m off and at the eye.
- **The small lamps** (`lampsNear_`, `sim::lamps`): the chevrons, [plants that glow](what-glows-by-night.md), and whatever else is told in the one list (`Flown::lamps_told`), 128 at most, each a point or as spread as it is (`Lamp::soft`, m² more under its light), each lighting as far as its light shows (`reach`). The ground they light is cut in 24 x 24 boxes, each with the list of its own, a bit a lamp: a place asks those alone. The disc and the kawoosh, which are no points, are asked for as far as theirs shows (`as_far_as_it_shows`). Without it, today's: nine chevrons, 100 m.
- **Molten rock** (`desk/src/lava_light.rs`, 2026-12-26, ticket 154; today's `lavaLight.ts`): up to 8 patches of it round the eye (`world::patch::fires::molten_round`: squares of 48 m laid on the volcano, each a lamp in the middle of what is molten in it, the nearest within 96 m, so that as one walks only far ones change), looked for again every 8 m or 2 s, each coming and going over 0.9 s, a new one once there is room, on worlds with no gate too, none from 300 m up. Told for an eye used to it (`lavaOn_.y`, `.z`), as the camp's fires are, and so is the rock itself; the land has its own share where it is (`made/firePaint`), and what the lamps throw over that (`lavaMore_`).
- **`carries_`**: what goes from a corner to its pixels with it: the air between it and the eye, and the hills' shade.
- **Another sun's own side** (`besideFalls_`, `besideLand_`; `falls/suns.wgsl`, [the suns](the-suns-in-a-sky.md)'s): what a place that faces it gets more, or less, than level ground, where the lamps' light is added. On the gate's and the DHD's metal, which has the sky's light by how far it looks up, no more is taken off than came with that (`besideMetal_`, as the hull's `besideShip_`). Or the northern lights', where no other sun is stronger: half a sky wide, so it goes round what it falls on and has no sharp shade (`besideTo.w` -1, `besideSoft_`; `besideFaces_`, `suns_told.wgsl`).
- **In this order**: `openAt` before `sunMapped_`, the lamps before `asSeen` (which reads how much brighter they truly are).
- One tells its light on the processor, and is told it here as a number: the gate's engraved lines (`forms/src/gate/told.rs` `seen_grey`): how much, never its colour, which is that of all the light there. The DHD is lit as the gate beside it.

## What is modular

- **How soft a shadow's edge is** (`softShade_`, 2026-12-28): the near picture is asked twice, eight places each (four in grass: `softLooks_`; not a second time where all are open or all in the shade): what stands in the way about there, and how far off it is on the mean; then how open a round is as wide as the light's body makes it from there (`LandLight::wide`: the world's own sun, moon or giant, told in `u_shaded`, 1 more). Crisp at a foot, 2.5 cm each way at 6 m, never over 6 (`SOFT_MOST_`): at a true sun's 14 cm under a crown 30 m up the spots of light on a wood's floor were gone. The places turn with the pixel (`grainAt_`, set by each program that asks, first thing) and with each frame, which the frames together smooth out. Each is held to the plane it is asked for, so a slope does not shade itself. Unlit places ask the second time, those with nothing in the way do not.
- **A shade more** (a cloud's shadow): here alone, for all.
- **A lamp more** (a fire, a torch in a wall): a `Lamp` pushed in the list by `lamps_told`, told as open as the eye is (`used_to`).
- **A material**: a sum of its own out of a `Falls_`, in its own program. It asks for its light, never for the numbers.
- **A leaf's own slope and shade**: `litTree`'s `its`, nought for all yet, for [how plants look](../../../docs/rust-plan/22-how-plants-look/07-on-the-light-and-the-ground.md).

## What must hold

- A shadow's edge is the wider the farther what casts it is, whole shade on one side and none on the other; a slope does not shade itself: `a_shadow_is_softer_the_farther_its_caster`, `a_slope_does_not_shade_itself` (desk/tests/soft_shade.rs).
- A patch of lava comes and goes by degrees, there from the first beat of a place: `a_patch_of_lava_comes_and_goes_by_degrees`; its lamps stand on molten rock and stay where they are as one walks: `what_is_molten_is_a_few_lamps_that_stay_where_they_are`.
- No other text reads how strong the lights are, the pictures of the shade or the lamps' numbers: `the_light_that_falls_is_read_in_one_place`.

## Why so

- Told as a value, not read as variables: the same leaf is lit where one stands and on a planet seen from space, by one sum.
- The rules (`world/rules`) hold it, not `draw/shaders`: the land seen from afar is a rule, and lights itself.

## Cost

The same sums as before it, in one text, and the same time: with the switch off, L2 and this together take 0.02 to 0.1 ms more than the game before them (2026-12-24, five views).

## State

Steps L3a and L3b of the plan.

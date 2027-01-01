# The gate drawn

## Job

The gate where it stands on its world, drawn as today's Play in 3D draws it (`tuner/camera/gateWorld.ts` `GateWorld.draw`): its model's faces in the land's light and air, under its trees' shade, its foot in its ground; then the lines engraved in it, while the eye is within 90 m. With the things, on the land's colour, at their depth.
**Not its job**: its shapes ([the gate and its DHD made](the-gate-made.md)); what it does (the machine: to come); its DHD, its event horizon, its kawoosh, the light it casts (phase 6, steps c to e: to come).

## Owns

- `draw/src/gate.rs`
- `draw/src/gate_waves.rs`
- `draw/shaders/gate.wgsl`
- `draw/shaders/metal.wgsl`
- `draw/shaders/noised.wgsl`
- `draw/shaders/soft.wgsl`
- `forms/src/soft.rs`
- `draw/shaders/worn.wgsl`
- `draw/shaders/kept.wgsl`
- `draw/shaders/wear.wgsl`
- `draw/shaders/ship_worn.wgsl`
- `draw/shaders/ship_glass.wgsl`
- `draw/shaders/ship_scratches.wgsl`
- `draw/shaders/ship_aged.wgsl`
- `forms/tests/worn.rs`
- `world/src/moment/ship_worn.rs`
- `world/src/moment/ship_aged.rs`
- `desk/src/ships_worn.rs`
- `draw/src/worn.rs`
- `draw/shaders/pass/gate_corners.wgsl`
- `draw/shaders/pass/gate_early.wgsl`
- `draw/shaders/pass/gate.wgsl`
- `draw/shaders/pass/gateLines_corners.wgsl`
- `draw/shaders/pass/gateLines.wgsl`
- `draw/shaders/pass/gateshade_corners.wgsl`
- `desk/src/gated.rs`
- `desk/src/stands.rs`
- `desk/src/weathered.rs`
- `forms/src/gate/told.rs`
- `forms/src/gate/told/stone.rs`
- `forms/src/gate/told/lamps.rs`
- `forms/src/gate/told/called.rs`
- `world/src/moment/gate_foot.rs`
- `world/src/moment/gate_worn.rs`
- `world/tests/gate_foot.rs`

**Door**: `draw::gate`: `Gate` (`put`, `tell`, `count`), `Told` (`put`: a uniform laid by today's name), `Piece`, `Cuts`, `BLOCK`, `DRAWN`; `Scene::gate_cast` (its shadow into the sun's near map, or another sun's), `gate_light` (its light's block written), `small_lamps` (the list of [the small lamps](the-light-that-falls.md), in the same block), `torch_light` (the block `Torch_` written: his flashlight or the jumper's headlight, `desk/src/torch.rs`), `gate_put` (its pieces, room for its block, the waves its water throws, `gate_waves`: a scene has none till then, and its programs draw nothing), `gate_has`, `gate_told`, `lips_told` (the lips of soil round the rocks near the eye, `Mounds_`: [a world flown over](a-world-flown-over.md)). `desk::gated`: `Gated` (`new`, `of_seed`, `beat`, `doing`, `dial`: how many of its chevrons are locked and how long it stays open, for [the jumper's displays](the-jumpers-hud-displays.md), `foot`, `hand`: its DHD used by hand; `triangles`), `Doing`, `Seen`, `BALL`; `world::moment::gate_foot`: `GateFoot` (`high_at`, `high_under`: how high the land is drawn at a place, by the chart or by its way). `desk::stands`: `Flown::gate_beat` (whether it is here and in the view, how it is seen; its DHD with it). `forms::gate::told`: `draws` and `told` (the same, each draw given to a `Sink` as it comes, in a `Room` kept; `Table`) (`Now`, `Light`, `Foot`, `Counts`, `Count`, `Draw`, `Program`, `Piece`), `Lamps`, `lit_sectors`, `CHEVRON_SECTORS`, `slid_of`, `swung_of`, `light_on`, `centre_of`, `centre_for`, `Footing`, `reflects`, `seen_grey`, `LINES`, `GLASS`, `stone` (`STONES`, `PATCHES`, `WORN`, `NUMBERS`, `palette`, `shades`). `world::moment::gate_foot`: `GateFoot` (`new`, `foot`, `high_at`: the land's height at a place of the gate's chart), `foot_of`, `tones_of`, `north_of`, `GROWS`, `LEGS`.

Door sum: `df31c2d0`

## In and out

In: the gate's four pieces ([made](the-gate-made.md)); what it does now (`Doing`: its ring's turn, its locking chevron, how many are lit); the eye in its land's frame, the window, the land's light, its ground at its foot. Out: two draws of the things' pass, `gate` and `gateLines`.

## How it is built

**Its depth first, then its light** (`gate_early`, `dhd_early`, `ship_early`, in the `early` pass, first of the frame's things; 2026-12-28), as the trees': the gate, the DHD and the ships are lit where theirs is the nearest depth, once a pixel. Their hidden sides, their inside and what a leaf stands before were lit too: 0.8 ms of a frame at world 3000's gate, 2 from a ship's seat. The first pass writes the depth's mark too (the gate's lines and the land go by it): a second one that marked and might leave a pixel out was run for every hidden pixel, a third dearer. What the first leaves out (`discard`) the second need not ask: the trees' and the plants' second pass no longer asks what is cut out of a leaf. A new kind of draw of theirs that writes depth goes the same way (`programs.rs` `lit_after`).

**What it is told is today's, by today's names.** `forms::gate::told::draws` gives every draw call `GateWorld.draw` makes, in its order, each with every uniform its program has been told by then: nine ninths of the frame (the top one's chevron slid as it locks), their nine sides, the ring turned, nine ninths of the back; then the lines of each, those of the front left out from behind, those of the back from before, all of them past 90 m. The stone's 44 colours, its patches and its worn edges' are the owner's saved ones (`told/stone.rs`); the chevrons' lamps come on and go out by the clock (`told/lamps.rs`).

**The address one goes to glows on its ring, where the DHD does not work** (`told/called.rs`, `gate.wgsl` `called_`; `Gated::on_its_ring`, `Dhded::works`): kept for a ring turned by hand, which is not in the game yet; every DHD works today, so no ring glows (the owner, 2026-12-31: "if the DHD works there's no need to highlight the gate's symbols, it kills the look"). The seven symbols in the blue of the DHD's next key, never a chevron's orange; the next to dial brightest, those dialled hardly; wholly from 120 m, out at 150. Which they are and how many are dialled is the machine's (`Dialled::called`), so the ring and the DHD agree. A sign is found by where it is round the ring, in its own frame: it glows as the ring turns, and the model has nothing of it. Far off its strokes are under a pixel: one glow as wide as the sign stands for them. It lights nothing round it.

**On the card it is one block** (`gate.wgsl` `Gates`), where today's sets uniforms before each of some thirty draws: all its front is told, all its back is, then for each of the 28 things drawn its turn and its chevron's slide, which it is and how it is lit. A thing drawn bears its number: a piece's corners are drawn once for each time it goes round, each time with the next number (`gate` : four draws in all); a piece's lines are laid on the card once for each time it goes round, each with its number (`gateLines`: four draws at the most). `desk::gated` lays the draw list in the block by the uniforms' names (`made::Gate::PARTS`).

**The two programs are today's, translated, but its metal and its light** (`tools/today/modules.mjs`, from `worlds/places/gate-faces` and `gate-lines`, written out by `programs.mjs`), but: its place is a whole matrix; it is seen from the eye as all is here; `u_relief` is `u_carved` (the rocks' grain has the name). The lines are blended over the stone and tell no depth.

**Its metal** (`metal.wgsl`, `metal_`): rubbed paler in soft swipes of three ways and smudges, a cast grain in tone and in slope, as fine as half a millimetre up close, each its mean where a pixel is too wide for it; laid on the gate as it stands, on its ring as that turns, none on its glass. **Its light** (`metalLit_`) is the jumper's (`paint_ship`): the sky's, the lit ground's, the strongest light's, a dull gloss, in it the sky that way and the trees round it ([mirrored.wgsl](the-sea-seen.md)). [The DHD](the-dhd-drawn.md) has the same light and a bronze of its own (`bronze_`).

**Its foot is its ground's** (`world::moment::gate_foot`, today's `groundAtGate`; `highs_apart`: many heights of its ground, read on a job's thread): the colour the land draws for its covers at the gate, how high the land is under its legs, and what its years laid on it (moss and lichens where anything lives, varnish in deserts), read once from its land; the colours follow the season each frame. `GateFoot::along` gives the ground's height at so many places along the plane of its water (`WATER`: how far that goes), read once with the rest and kept in `Gated::along`: where [the water](through-the-water.md) thins out into the ground.

**Its place's wear** (`worn.wgsl` `wornOn_`, its paint `wear.wgsl` `wearsBy_`, [the ships'](the-jumper.md) too; the owner, 2026-12-26: [the plan's page](../../../docs/rust-plan/22-how-plants-look/10-the-gate-s-wear.md)): a green film and moss, dust or sand, rime, snow, over all of it and its DHD, over what its ground lays at its foot. How much of each and in what colours is `world::moment::gate_worn` `lain`, by its covers, its warmth and its season, each frame; where its plant's leaves are, by thirty-two parts of the way round, `Traces` of [what creeps at it](what-creeps-at-a-gate.md): one block for the gate, its lines and the DHD (`wrn`, `draw::worn`), told by `desk/src/weathered.rs`. It all lies by one noise in six sizes (`wearGrains_`), a metre to a millimetre, each turned its own way (`noised.wgsl` `roundNoise_`; its sizes under 10 cm read from a block where that noise was worked out once, `soft.wgsl`, `forms::soft`, put on the card with the rocks' grain and carried from world to world), with its own relief; dust is a veil, never an edge. Its patches turn with its ring; its signs take less, its chevrons' glass less still and next to none while lit; what is covered is dull.

**Its shadow** is its own pieces drawn into the sun's near map, their depth alone, each time that map is drawn again (`gateshade`, `Scene::gate_cast`, after the trees and the rocks): where today's lays one mesh of all its triangles there (`glTrial.ts` `built`), never turned; here its ring casts as it is turned and its top chevron as it has slid.

**Left out when unseen**: on another world, on a chart that is not its own, or with its ball (today's `STONES`, 9.5 m round it and its DHD) out of the view, nothing of it is drawn; out of the view alone, it still casts its shadow.

**What a ship bears of the places it stood in** (the owner, 2026-12-29; [the plan's page](../../../docs/rust-plan/22-how-plants-look/12-the-ships-wear.md)): what the gate bears, by the ground under each ship (`gate_worn::lain`), laid and gone in hours (`ship_worn.rs` `goes_on`), told on twice a second for the ships here (`ships_worn.rs`), kept by its ID with the moment it was last told (`fleet.rs`), so that the time away or shut counts. One seen for the first time bears all of it. Painted on the outside of both hulls (`ship_worn.wgsl`: `paintWorn_`; `teltak_lit.wgsl` `skinWorn_`), in the ship's own frame; its noise worked out once a pixel. **Under it, what the ship keeps for good** (`ship_aged.rs`): paint faded, edges rubbed, stains, scratches, 0 to 1 each, a few of its own to begin with; faded and rubbed as it flies, stained where it is green or rained on, scratched by what it strikes (`Stops::blows`); kept beside the rest in `fleet.rs`, painted by `ship_aged.wgsl` `scarred_`.

**What it and its DHD keep for good** (`kept.wgsl` `keptOn_`, how much by `gate_worn.rs` `kept`; the owner, 2026-12-30): scuffs, a few shallow marks, edges and keys rubbed smooth, stains; nothing chipped.

## What is modular

Another gate's ring: `Gated::new` with its address and point of origin. Another stone: `stone::Numbers`.

## What must hold

- Its legs as the ground's shader has them are the ring's own: `the_ground_meets_the_gate_s_legs_by_their_own_outline` (forms' `gate.rs`).
- Its foot is its own ground, on eight worlds: the height under its legs is the ground's along its water, its covers whole, its colours light it gives back in every season: `a_gate_s_foot_is_its_own_ground`.
- Beside a DHD that works the ring stays dark: `the_ring_is_dark_beside_a_dhd_that_works` (`desk/src/gated.rs`).
- The address glows by the gate alone, its next symbol brightest: `the_address_glows_by_the_gate_its_next_symbol_brightest` (`called.rs`); ticked off one by one as it is dialled: `a_dialling_lights_its_chevrons_one_by_one` (`desk/src/dialled.rs`).
- A frame with it asks for no memory: the draw list is told in a room kept from one frame to the next (`told::Room`), each draw laid as it comes: `a_beat_of_a_whole_world_asks_for_no_memory`.
- What a ship bears is gone in twelve hours at the most, ice in minutes where it is warm; another place lays its own over it: `all_is_gone_in_twelve_hours`, `a_place_lays_its_own_over_what_was`. Each its own, through the gate too: `a_jumper_flown_through_the_gate_stands_beside_the_one_there` (`desk/tests/by_the_gate/ships.rs`).
- Nothing in a ship's rooms bears any of it: what is dark and sunk there is `mat::SLOT`, not the hull's `mat::GAP`: `nothing_in_a_ship_s_rooms_bears_the_weather` (`forms/tests/worn.rs`).
- What is folded away (a pod, its bay, a weapon bay) is told apart from the hull, and bears only what was laid on it as it was out: `what_is_folded_away_is_told_apart`; each part's own is read again as written: `what_one_bears_is_read_again_as_written` (`desk/src/ships_worn.rs`).
- The marks for good only ever grow, never over all there is, and no two ships begin alike: `what_a_ship_keeps_only_grows`, `each_ship_begins_with_its_own_marks`.

## Why so

One block and numbered instances, not thirty small blocks: one write a frame, eight draws.

**Not today's, on purpose, since 2026-12-25** (the owner: "improve the gate's textures and the DHD texture too"; then "the way the jumper reflects light isn't the same as the rest"): its metal and its light. Its engraved lines are round where they curve and cut edge to edge where they meet (`joined`, [its shapes](the-gate-made.md)), a groove's lit side turning with it. In tones alone, no line drawn: a scratch would end in the middle of the stone (docs/GATE_PLAN.md, "Its lines").

## Cost

Some 75,000 triangles and, near, some 33,000 lines; eight draws. Its place's wear: some 0.3 ms, 0.6 at the most (2026-12-26, 2560 x 1440, the gate filling the view or 12 m off).

## State

Written on 2026-12-20 (phase 6, step b). Seen on world 3000 from 14 m and 6 m: the gate stands with its signs, its chevrons and its engraved lines, in the tone of today's picture of the ground view at 10 h; from above, its ring of shadow lies on the ground. Not compared pixel for pixel with today's (the views' pictures have a man and a DHD ours has not yet). Frozen lakes under its legs are not read; a canon world's address is not known here (its seed's own is used); its footing is always the buried one; nothing makes it dial yet.

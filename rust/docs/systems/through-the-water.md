# Through the gate's water

## Job

What one meets and sees between the open gate's water and the tunnel, going in and coming out: the place behind the water (bright, pale, no floor nor far end), where one may look round and step back out as long as one's body is not all through the water; the water from its edge as the eye goes through; what crosses the water cut at it, nothing of it shown on its other side; the outline of one's body left in it as one comes out.
**Not its job**: when the wormhole takes one, and the world there ([the trip through the gate](the-trip-through.md)); the tunnel, and that place drawn out into lines ([the tunnel](the-tunnel.md)); the water itself ([the event horizon drawn](the-horizon-drawn.md)).

## Owns

- `desk/src/crossing.rs`
- `desk/src/stirring.rs`
- `draw/src/through.rs`
- `draw/shaders/through.wgsl`
- `draw/shaders/stirred.wgsl`
- `draw/shaders/beyond/place.wgsl`
- `draw/shaders/beyond/him.wgsl`
- `draw/shaders/pass/beyond_corners.wgsl`
- `draw/shaders/pass/beyond.wgsl`
- `draw/shaders/pass/imprint_corners.wgsl`
- `draw/shaders/pass/imprint.wgsl`

**Door**: `desk::crossing`: `Crossing` (`within`, `told`, `leaves`), `Seen`, `Limbs`, `CLOSES`; `Flown::crosses`, `Flown::eye_by_the_water`, `Flown::eye_before`, `Flown::beyond_beat`, `Flown::out_of_sight`, `Flown::is_led`, `Flown::led_way`, `Flown::out_in`; `desk::stirring`: `cut`, `Cuts`, `Stir`; `draw::through`: `Block`, `Look`, `LOOK`, `Shown`, `Cut`, `LIMBS`, `Scene::through_told`; `cutAway_` (`through.wgsl`).

Door sum: `26abf3fd`

## In and out

In: where one on foot is from the gate at each frame, whether its wormhole is calm and takes one, the eye the frame is drawn from, one's body as it stands. Out: one block, `thr`, and which of the frame's programs draw (`Shown`); the camera's place by the water; walls round the place (`sim::met::within_built`).

## How it is built

**Which side** (`crossing.rs`). One's body is before the gate, within (gone through its water from before it) or round its back: known by how it went, not by where it is, since the ground behind the gate is both. The eye is worked out from that each frame: past the water where it is behind the gate's plane and one is in there, or the way from one's own eyes to it goes through the ring (`sim::passing::eye_within`). By one's own eyes the two go together; from behind one, the camera comes in after one, held 2.4 m behind there, and follows one out, then is kept before the water as before a wall (`eye_held`: never a jump, whatever the view's distance); as the gate opens or shuts behind one it takes 0.3 s to come round, with none of the place shown on its way. What the card is told is worked out from plain figures (`Crossing::told`, `Seen`), so that a viewer may ask it with the eye anywhere.

**Whose say** (`Flown::is_led`, `Flown::led_way`). To 0.5 m past the water (`THROUGH`) one goes as one likes, and back out; from there on one is led, to 1.3 m in, where the wormhole takes one; coming out one is led to right outside. Led, nothing is taken from the player (`Flown::step`), as in the tunnel. The view stays as the player has it.

**The place** (`pass/beyond.wgsl`), last over all that is behind it, in the scene's own picture, before its edges are smoothed: straight streaks on three tubes round the way ahead, so that they go by one another as the eye moves; the water's back from its picture, with no rim: it thins out from its middle to the ring by the angle it is seen at, not by the metres (near the water its last metre is seen as a line); an eye less than 0.4 m past it still sees the world through it, one less than 0.5 m before it sees it pale: at the plane both sides are the same picture, so that going through has no cut. The person's own pixels bear a mark (`OF_HIM`): the place is laid round him, and a thinner share of it over him (`beyondHim`). Its colours are the screen's: the light that shows as them (`paintedOn`), and its share over him is worked out by the screen's colours too: a share laid over light would lose a man in shade in it. Its colours and strengths are numbers told (`Look`), none in the shader's text. Once nothing of the world shows, only he and the place are drawn (`Shown::alone`).

**The cut** (`cutAway_`): a thing's program tells where its pixel is, and how the thing stands to the water (`Cut`): not in it; gone in from before it (seen on the eye's own side alone); behind the gate (nothing of it out of the water's face). His shadow keeps to the world's side the same way (`pass/personShade.wgsl`). **For another thing** (the jumper): a `Cut` of its own in the block, one line at the head of its pixels, the same in its shadow's.

**The outline** (`pass/imprint.wgsl`): his limbs as he stood as he came out, sixteen lines laid flat in the water (`Personed::outline`), drawn as one shape, a hollow of deeper water with a thin glint round it, its limbs melting into one another as it draws in, gone in 0.6 s.

**Its foot** (`pass/sheet.wgsl`, `waterFoot_`): the water goes down into the ground and thins out there over 7 cm, a little unevenly, its light a little farther down than itself, and the ground behind it, drawn before it, shows through; seen from the place behind it, none of that. What is drawn of the ground near is level, its relief seen as lying 2 to 6 cm under it: the water goes as far under it (less from afar, where no relief is seen), and its corners up to 20 cm under are drawn as near as where the view goes through the ground's level, no nearer (`pass/sheet_corners.wgsl`): what stands before it hides it still. How high the ground is comes along the water, 16 heights from its left to its right (`Block::ground`, `groundBy_`), read once from the land as it is drawn there (`GateFoot::along`, `Gated::along`).

**The ripples** (`stirring.rs`, `stirred.wgsl`): for as long as anything of one is in the water, moving or not, small waves stand close round it: 8 cm long, a rim or two along the body's outline, nothing of them 0.3 m away; through one's own eyes, whose view one's own cut is under, they reach farther (`STIR_OWN`, by `stir.z`) (the owner's clip; waves over the whole of it were "WAAAY too strong"). They tilt the water its picture's glints and blue are made by, as a touch's waves do (`touchedAt`): nothing is drawn over it, and its sheet is not lifted. Each limb is cut by the water's plane (`cut`: an arm held through it a spot, one along it a line), its cut comes up in 0.07 s and goes in 0.35; the shader has one distance to all of them, the softer the farther out. Seen from both sides, the water's back being the same picture. The one wave one's touch sends over it as one crosses is a quarter of a click's in the 2D game (`horizoned.rs`, `TOUCHES`). **For another thing** (the jumper): its own lines given to `cut`.

## What is modular

Whatever crosses the water: a `Cut` each.

## What must hold

- One goes in from before it only; half through one may step back; all through, one goes on by oneself and it takes one, further in: `one_goes_through_it_from_before_it_only`, `it_takes_one_only_further_in`, `one_steps_through_the_gate_to_the_world_dialled`.
- The camera goes through after one, in and out, with no jump: `the_camera_goes_through_after_one`.
- What is behind the gate and out of the view is not drawn: `every_renderer_asks_the_sight`.

## Why so

The owner's two clips and words (2026-12-25): [In and out of the wormhole](../../../docs/wormhole-plan/in-and-out.md). The body's side is kept, not worked out from its place: one who walks round the gate is behind it too, in the world.

## Cost

Two draws over the whole view while the eye is within half a metre of the water or past it; past it nothing of the world, so that its frames are the lightest there are.

## State

Written on 2026-12-25 (Through the gate, W3). The jumper goes through since 2026-12-28 (`watered.rs`, `sim::flown_through`): left half through with nobody in it, it stays cut by the water, and is taken when it is flown on; on his feet in it, one is the ship's, never told dead by the gate's back (ticket 247).

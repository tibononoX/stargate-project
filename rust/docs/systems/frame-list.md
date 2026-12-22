# The frame list

## Job

The passes of a frame, in their order, each saying what it reads and writes: from that alone come which passes run, what shares memory, what is kept after a pass.
**Not its job**: what a pass draws ([land](land.md), [sky and air](sky-and-air.md)); how programs are made ([programs and shaders](programs-and-shaders.md)).

## Owns

- `draw/src/lib.rs`
- `draw/src/list.rs`
- `draw/src/frame.rs`
- `draw/src/pictures.rs`
- `draw/src/times.rs`

**Door**: `FRAME`, `Pass`, `Res`, `needed`, `life`; `Scene::draw` (told the queue too: each frame is seen a hair aside, `Aside`, `Scene::smoothing`, `Scene::shaken`: [smooth edges](smooth-edges.md); it holds the trees' pictures too, [trees drawn](trees-drawn.md), and the things' with those far off by the tile, a world's own kinds' by their own programs (`sown`, `sownFar`), [things drawn](things-drawn.md); before the things' pass it has the card work out the grass's tufts, [grass](grass.md)), `screens::Screens` (what the [screens](screens.md) laid out, drawn over the frame before it is sent), `map::Mapper` (the star map under them, [screens](screens.md), told the world's ground on a cube: `globed`, [a world on the card](a-world-on-the-card.md)); `Marks` (who is told which pass is being drawn: [crash reports](crash-reports.md)); `Times`; `pictures::read` (`read_layer`, `read_layer_at`: a layer of several, one of its smaller sizes); `NEEDS`, `USES`, `limits`; `hud`, the jumper's HUD, drawn by a pass of its own after `shafts`, onto the view, and `holo`, its hologram's own picture, drawn first in a frame it is told in ([the jumper's HUD](the-jumpers-hud.md)).

Door sum: `f904e726`

## In and out

`Scene::draw` takes an encoder, the screen's picture if there is one, and the card's clock if it is wanted; false where a program is still missing: nothing is drawn then. On the frame's thread. The list as it is now: [frame](../made/frame.md).

## How it is built

- When a pass runs: `Always`; `Climbing`, only when the eye's place changed; `Shown`, only with a screen. `needed` starts from `Screen` in the window, from `View` without one (`--shot`, `--time`): what a picture written out holds is `View`, and only what leads to it is timed. A pass after it is seen in the window, and timed by P there; it runs `Shown`.
- `FRAME` is a constant. `needed` goes through it from its end: a pass whose results nobody wants does not run.
- `life` tells from which pass to which a thing is in use: two alike that never are at once lie in one memory (`places`); after its last use it is not kept.
- `frame.rs` opens each pass by what the list says, then draws its programs: the land's pieces, a triangle over the window, or squares the card counted itself.
- `Times`: two marks a pass (the jumper's hologram's too), read some frames later, never waited for.

## What is modular

A pass: [its recipe](../recipes/a-pass.md). What a pass makes: a line in `Res`, its format in `pictures::made`. The order is the list's; nothing else knows it.

## What must hold

- A pass reads only what an earlier one made: `each_pass_reads_what_is_already_made`.
- A pass says all that its programs read, and no more: `each_pass_says_what_its_programs_read`.
- A pass nobody reads does not run: `a_pass_nobody_reads_does_not_run`.
- What shares memory is never in use at once: `what_is_never_in_use_at_once_shares_its_memory`.
- A frame, once loaded, asks for no memory of its own: `a_frame_asks_for_no_memory`.

## Why so

- No pass is put in order by a tool: ten read well as they stand, and the tests hold the order.
- wgpu itself asks for some 260 small pieces of memory a frame (names, lists of what is bound). Not ours to mend; a pass alone can go to the card directly if a bench ever names it.

## Cost

2026-12-17, 2560 x 1440, RTX 4060 Ti, ms, Direct3D 12 (Vulkan within 0.2): the land 7.3 at 1 km up, 7.7 at 1.5, 8.1 at 2.5, 8.6 at 37, 10.7 from 3,000, 10.8 standing on it, 4.7 over a moon; the sky 0.3 to 2.9. Today's game at the same, nothing standing there: [part 06 of the plan](../../../docs/rust-plan/06-the-phases.md), phase 3. The frame's pictures take 430 MB there.

## State

Works by both. What a world draws besides, some beats or before these passes (its pieces, its pages, its shade, its tables), is not in the list: each has its own page, and is not timed pass by pass yet. No tone apart (phase 10).

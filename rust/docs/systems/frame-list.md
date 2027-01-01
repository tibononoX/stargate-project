# The frame list

## Job

The passes of a frame, in their order, each saying what it reads and writes: from that alone come which passes run, what shares memory, what is kept after a pass.
**Not its job**: what a pass draws ([land](land.md), [sky and air](sky-and-air.md)); how programs are made ([programs and shaders](programs-and-shaders.md)).

## Owns

- `draw/src/lib.rs`
- `draw/src/list.rs`
- `draw/src/frame.rs`
- `draw/src/layers.rs`
- `draw/src/pictures.rs`
- `draw/src/times.rs`
- `draw/src/laps.rs`

**Door**: the land behind a cave's mouth, drawn where its hole was made, before the land's tiles are sorted (`hollowed`, `behindIt`, only where a cave near is drawn: [caves](caves-made.md)); `pictures::ask_with_the_frame` (layers of pictures asked back of the card, with the frame's own orders); a ship's map drawn first, only as what it is told is another ([its own screen](the-ships-own-screen.md)); the lines that pass under it in space drawn before the jumper's HUD, in its pass (`sped`: [the feel of speed](the-feel-of-speed.md)), and before them what it lays on the land (`onland`: [marks on the land](marks-on-the-land.md)) and the line round what one can use (`outlined`: [things to use](things-to-use.md)); the caves near and the hole in the land over each, before the land (`cave`, `caveLid`, `caveHole`: [caves made](caves-made.md)); `When::Watered`, `Res::Behind` and `Into::Copied` (the view copied whole before the water's top is laid over it, [the sea seen](the-sea-seen.md)); `When::Clouded` and `Res::Cast` (their shade, asked first at half the size: [the clouds from high up](clouds-from-high-up.md)); `layers` (`Layer`, `LAYERS`, `NONE`, `Layers`, `of`, `programs`: the Ascended Editor's layers, below), `FRAME`, `Pass`, `Res`, `pictures::Size` (what the frame is drawn at, and the window: every pass up to `smooth` at the first, those after it at the second, `Res::Near` the depth at that size, `When::Smaller`: [drawn at fewer](smooth-edges.md)), `needed`, `life`; `Scene::lacks`, `Scene::draw` (told the queue too: each frame is seen a hair aside, `Aside`, `Scene::smoothing`, `Scene::shaken`: [smooth edges](smooth-edges.md); it holds the trees' pictures too, [trees drawn](trees-drawn.md), and the things' with those far off by the tile, a world's own kinds' and its stones' by their own programs (`sown`, `sownFar`, `stones`, `stoneFar`), [things drawn](things-drawn.md); before the things' pass it has the card work out the grass's tufts, [grass](grass.md)), `screens::Screens` (what the [screens](screens.md) laid out, drawn over the frame before it is sent), `map::Mapper` (the star map under them, [screens](screens.md), told the world's ground on a cube: `globed`, [a world on the card](a-world-on-the-card.md)); `Marks` (who is told which pass is being drawn: [crash reports](crash-reports.md)); `Times`; `pictures::read` (`read_layer`, `read_layer_at`: a layer of several, one of its smaller sizes; waited for: for tools and tests, never a frame) and `pictures::ask_layers_at` (`Asked`, `Asked::read`: the same asked for and taken once it has come, all that a page can do); `NEEDS`, `USES`, `limits`; `hud`, the jumper's HUD, drawn by a pass of its own after `shafts`, onto the view, and `holo`, its hologram's own picture, and `solids`, its displays', both drawn first in a frame they are told in ([the jumper's HUD](the-jumpers-hud.md)), `Times::several` (passes timed as one), `Standing::open` (how open the eye was); `laps::Laps` (`begin`, `lap`, `whole`: the frame's orders told by stretches; the queue's own `laps`, opened by `Times::opens`, read in `Times::all`).

Door sum: `583b404f`

## In and out

`Scene::draw` takes an encoder, the screen's picture if there is one, and the card's clock if it is wanted; false where a program is still missing: nothing is drawn then (`Scene::lacks` tells it before). On the frame's thread. The list as it is now: [frame](../made/frame.md).

## How it is built

- When a pass runs: `Always`; `Climbing`, only when the eye's place changed; `Shown`, only with a screen. Its end gives [the light](the-light-shown.md) to the screen. `needed` starts from `Screen` in the window, from `View` without one (`--shot`, `--time`): what a picture written out holds is `View`, and only what leads to it is timed. A pass after it is seen in the window, and timed by P there; it runs `Shown`.
- `FRAME` is a constant. `needed` goes through it from its end: a pass whose results nobody wants does not run.
- `life` tells from which pass to which a thing is in use: two alike that never are at once lie in one memory (`places`); after its last use it is not kept.
- `frame.rs` opens each pass by what the list says, then draws its programs: the land's pieces, a triangle over the window, or squares the card counted itself.
- `layers.rs`: the frame's programs by family, 16 layers (land, gate, DHD, person, jumper, rocks, plants, far things, grass near and far, trees near, with their depth first, and far, the world beside, the sky, the wormhole, the sun in the eye), each hidden by a bit (`Scene::hide`; the Ascended Editor's Light and layers, A4; the game hides none): a hidden one's programs draw nothing, their passes begun and ended all the same, no memory asked, no program made again. The air, the land's lists, the sun's disc seen, the northern lights from above, smoothing, the HUD, the last frame kept and the screen belong to none (`NONE`).
- The land's corners come first (its depth, its marks), its colour late: what stands on it (the gate, the jumper, stones, grass, the trees near and far) is drawn between, and clears the land's mark wherever it is the nearest (`programs::deep`), so the ground under it is never worked out (2026-12-23; the owner's rule: what the player cannot see is not drawn). The gate's lines, laid over their stone, come after.
- Before the list, the sea's waves are made, then the water worked out near the eye ([the water simulated](the-water-simulated.md)), by the picture from above of the frame before. The water near the eye comes after all that stands in it, where the land in view may have any (`When::Watered`), in five passes: it from above, its waves' depth, the view copied, its light, then its depth in the frame's own ([the sea](the-sea-seen.md)).
- `Times`: two marks a pass (the jumper's hologram's too), read some frames later, never waited for.

## What is modular

A pass: [its recipe](../recipes/a-pass.md). What a pass makes: a line in `Res`, its format in `pictures::made`. The order is the list's; nothing else knows it.

## What must hold

- A pass reads only what an earlier one made: `each_pass_reads_what_is_already_made`.
- A pass says all that its programs read, and no more: `each_pass_says_what_its_programs_read`.
- Whatever is drawn before the land's colour takes the place of what is there, never laid over it, and clears its mark: `the_land_is_left_out_under_what_stands_on_it`.
- A pass nobody reads does not run: `a_pass_nobody_reads_does_not_run`.
- What shares memory is never in use at once: `what_is_never_in_use_at_once_shares_its_memory`.
- A frame, once loaded, asks for no memory of its own: `a_frame_asks_for_no_memory`.
- Every program of the frame is in one layer or among those of none: `every_program_of_the_frame_has_its_layer_or_none`; a layer hidden changes only what it drew, the land hidden leaving the sky: the editor's `a_layer_hidden_changes_only_what_it_drew`.

## Why so

- No pass is put in order by a tool: ten read well as they stand, and the tests hold the order.
- wgpu itself asks for some 260 small pieces of memory a frame (names, lists of what is bound). Not ours to mend; a pass alone can go to the card directly if a bench ever names it.
- The stretches' marks (`laps.rs`) are the queue's own, and go with it: [memory on the card](memory-on-the-card.md) says why no thread keeps them.

## Cost

2026-12-17, 2560 x 1440, RTX 4060 Ti, ms, Direct3D 12 (Vulkan within 0.2): the land 7.3 at 1 km up, 7.7 at 1.5, 8.1 at 2.5, 8.6 at 37, 10.7 from 3,000, 10.8 standing on it, 4.7 over a moon; the sky 0.3 to 2.9. Today's game at the same, nothing standing there: [part 06 of the plan](../../../docs/rust-plan/06-the-phases.md), phase 3. The frame's pictures take 430 MB there.

## State

Works by both. What a world draws besides, some beats or before these passes (its pieces, its pages, its shade, its tables), is not in the list: each has its own page. What of it is in the frame's own orders is timed by stretches (`laps.rs`: the land's pieces, their pages, its shadows, the ground's textures, the near ground's tiles, the sky's tables, the land baked for afar, the weather, the worlds beside, the grass's numbers), told beside the passes in a run's log, the developer's panel and F8: `a_frame_s_other_work_is_told_by_stretches`. What goes in orders of its own (the shade) is not told there. One tone apart, behind a switch: [the light shown](the-light-shown.md).

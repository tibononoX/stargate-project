# A world on the card

## Job

A world drawn whole by what each moment tells: its air's tables, the sky's picture, the northern lights, its ground's textures made by the card, and what comes back of them.
**Not its job**: the passes of a frame ([the frame list](frame-list.md)); its land ([the land on the card](the-land-on-the-card.md)); what a moment is ([a moment](a-moment.md)).

## Owns

- `draw/src/whole.rs`
- `draw/src/tables.rs`
- `draw/src/aurora.rs`
- `draw/src/paint.rs`
- `draw/shaders/pass/many.wgsl`
- `draw/shaders/pass/skylight.wgsl`
- `draw/shaders/pass/skyview.wgsl`
- `draw/shaders/pass/aurora.wgsl`
- `draw/shaders/pass/over.wgsl`
- `draw/shaders/pass/paint.wgsl`
- `draw/shaders/pass/halve.wgsl`

Their sums are today's: `made/pass_many` and so on ([today's shaders](todays-shaders.md)).

**Door**: `Scene::over`, `Scene::stars`, `Scene::told`, `Scene::sent`, `Scene::painted`; `Tables`, `Aurora`, `Paint`.

Door sum: `21fa8431`

## In and out

`Scene::over` takes an `Over` once. Each beat: `Scene::land`, then `told` with its `Moment` and its shade, `draw`, and, the frame sent, `sent`: what has come back goes into `over.back`, some beats late, never waited for.

## How it is built

- Once a world: `many` (the light scattered many times, 32 by 32), then `skylight` (what the sky sends down, 64 by 16), read back for the land's light. Each is drawn with a picture of one point in its own place: nothing reads what it draws into.
- Each beat: `skyview`, the sky all round, 256 by 128, its upper and lower halves' mean light read back every six beats: the eye opens by it. `aurora`, at half the window's size, if the eye could see it; the sky adds it, and `over` lays it on the land from above it.
- The ground's textures: eleven materials, two ways each, 512 points a side, a layer a beat with its nine half sizes; each layer's mean read back, and from then on they are drawn with.

## What is modular

A table more: a row in `ALL` (`tables.rs`), its picture's name in `bound.wgsl`, its row in `programs.txt`.
A texture of the ground more: its branch among those of `u_paint_material == k` in `world/rules/made/inputs.wgsl` (what `made/groundPaint.wgsl` paints by; `pass/paint.wgsl` only calls it), and one more in `LAYERS` (`world/src/moment/mod.rs`), which sets how deep `u_ground` is and how many means `u_groundMeans` holds (`draw/src/paint.rs`). Both files are today's, moved as they are: [today's shaders](todays-shaders.md).

## What must hold

- The ground's textures are today's, all sizes: `the_ground_s_textures_are_today_s`.
- A number of 16 bits is read right: `numbers_of_16_bits`.
- Its sky is today's, day, dusk and night: `whole_worlds_are_drawn_as_today`. The northern lights flow: theirs is held by `whole.mjs` (`aurora`).

## Why so

**Kept as players see it, though it is a fault**: the browser's Direct3D compiler drops a factor in three of the ground's cracks (earth, gravel, mud: `t (3 - 2 t)` for `t t (3 - 2 t)`), so they are fainter than written. `tools/today/places.ts` (`asSeen`) writes them so. Phase 10 may take the written ones.

## Cost

2026-12-17: the tables and the sky's picture under 0.3 ms (guessed, not timed apart); the textures 22 beats. Reading the sky's picture back: 0.1 ms of the processor's, one beat in six.

## State

Works. Other planets are drawn as plain balls: their grounds (`u_planetGrounds`, `u_planetNear`) come with the worlds near the eye, phase 5.

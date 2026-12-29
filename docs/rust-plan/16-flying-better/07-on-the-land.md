# 16, part 7: on the land, step by step

Part of [16. Flying better](../16-flying-better.md), its phase 5, the last, after [the displays](06-the-displays.md). **Begun on 2026-12-25, on the owner's word, without the way to the target.** The ideas: [part 2](02-the-ideas.md#on-the-land). Every figure is a first guess.

**The rule: it lies on the land if it speaks of a place. If it speaks of the jumper, it stays on the edge.**

## What there is to build on

- **Whether it may set down, and why not**: `rust/desk/src/hud_relief.rs` (`Relief::landing`: what stands in its room, water, a slope over 15°), and cell by cell for the hologram (`hud_holo.rs`, `held`). Read from the ground's own heights, near the jumper, while hovering.
- **Marks laid on the land**: the HUD's lines on the ground, taken off on 2026-12-23 (the owner), were laid on the planet's ball as the frame draws it (`hud_track.rs`, `seen_from`, in git before then), hidden past the planet's edge and behind hills and woods (`rust/desk/src/sight.rs`).
- **The HUD's pass reads the frame's depth** (the cockpit hides it): the same can hide what lies behind land, to the pixel.
- **Places**: `hud_places.rs` finds them on the planet's map (lakes, volcanoes, craters, mountains, great rivers' mouths), each a point, 24 at most.
- **How well the eye sees**: how wide it has opened to the sky's light (`opened`, `rust/draw/src/tables.rs`), and the hour; fog and cloud are not in it, the haze is asked beside it.

## The steps

| | Step | What it does | Ends when | Time |
|---|---|---|---|---|
| 1 | **Where one can set down** | **Done.** Hovering under 60 m, the jumper's own outline on the true ground under it, following its bumps: green where it fits, amber and hatched where not, the reason beside it once. It leads by where one drifts to in 1 s | a landing among the trees of world 3000, the outline true to where the feet stand, within 20 cm; the hologram and it always agree | 1 to 2 h |
| 2 | *The way to the target* | **Let go.** A gold ribbon through the air to the target: a path again, of the kind the owner had taken off ("You can get rid of the orbital path display as is, same as the calculated ground direction/until line", 2026-12-23); the go for this phase is without it. The target keeps its mark on the glass | | |
| 3 | **Seeing in the dark** | **Done.** At night (in fog or cloud too, once the weather is worked on: there is no haze over the land since 2026-12-22), the land's shape: a light line where one ridge stands before another and along its breaks, a faint shade by how steep it is. As strong as the eye lacks light, nothing by day. A pass of its own over the frame's depth, cut to the glass | flown at 200 m by a moonless night on a mountain world, the ridges are met with the eyes, not the figures | 2 h  **Asked on 2026-12-29**: "should faintly "color" the things themselves, not just their outlines (outlines are fine as is)": written that day (`pass/onland.wgsl` `thing_`), to be looked at in both ships. Looked at that day over the jungle, made stronger; the owner over snow: "too bright, the land should really be only faintly lit, in a "holo" effect": a fourth of it since, seen over snow and jungle; what stands on the land then told from it by how steeply it goes, and the console's cream face let down with the whites, seen that day. The owner then: "Outline should work for close objects too", and after it "Nevermind, leave the nightvision as it is for now": left so, no line on what is nearer than some 25 m; not to be taken up again but on the owner's word. **Asked the same day**: "Turning night vision on should automatically dim the cockpit's lights, only the bright, whiter ones (with a togglable option nested under the nightvision toggle)": written (`dimmed_`, `whites_asked`, "Dim white lights"), to be looked at. |
| 4 | **Names that lie on things** | **Done**, a range's seen on 2026-12-27, deep blue where it lies on snow (`brightBehind_`, `pass/hud_corners.wgsl`). From high up, along a river's course and a range's crest, large, faint, turned to be read; gone under some 5 km. What is said is what it is and one true figure ("RIVER 2,140 km", "MOUNTAINS 4,810 m"): nothing on a world has a name of its own yet. A place's own mark stays as it is | read from 100 km without one crossing another | 1 h |
| 5 | **A sweep** | **Done.** THE LAND called: one ring of light goes out over the ground to 3 km in 1.9 s, farther from high up; what it crosses lights up for 2 s: water, cliffs, the gate; no leaves | seen once and gone; nothing left on the land | 30 min |

In all some 4 to 6 h.

## What must hold

- **Never clutter**: the middle of the view clear; never more than two of these at once, in this order: the landing's outline, the dark's lines, the sweep, the names. No path to follow, no ribbon, no line with "until" on it. **All fade in the last 60 m but the outline**: NASA's cure against staring at the marks.
- **No lines of equal height on the land**: the first idea said "closer lines where steeper", which are contour lines, and the owner wants none such. The dark's lines follow ridges and breaks alone; straight, thin, never wavy.
- **Hidden by what stands before it**, as the world is: the land by the depth, not only by the sight's rough hills.
- **From outside**, the landing outline is shown too: it lies on the world, not on the glass ([phase 1](03-the-outside-camera.md), its step 4).
- **A key for less**, with the comfort of the choice kept: all, the outline alone, none. L at first, among the displays' keys; the options have it too, under "The jumper".
- **What the depth does not tell**: the land far off is drawn from pictures of itself; if its depth is too rough for step 3's lines, they end where it begins rather than tremble.
- **Its cost**: the dark's pass under 0.3 ms at 2560 x 1440, none by day; no memory asked a frame. Timed on 2026-12-27: 0.047 ms.

## How it is tried

By orders, one open copy, on world 3000 and a mountain world: noon, dusk and a night without a moon; from 20 km down onto a spot picked by the marks. Then the phase's own end: the owner lands at night on a spot of their choice.

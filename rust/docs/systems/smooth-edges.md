# Smooth edges

## Job

One sample a pixel for everything, its edges smoothed: over several frames (the default), in each frame alone, or not at all, changed while it runs. Today's four samples a pixel are gone.
**Not its job**: what is drawn into the frame ([land](land.md), [sky and air](sky-and-air.md)); DLSS (phase 9: it will take what this makes).

## Owns

- `draw/src/smooth.rs`
- `draw/shaders/pass/smooth.wgsl`
- `draw/shaders/smoothing.wgsl`
- `draw/shaders/smoothing_told.wgsl`
- `draw/shaders/pass/keep.wgsl`
- `draw/shaders/pass/near.wgsl`
- `draw/shaders/near_there.wgsl`
- `draw/shaders/swift.wgsl`

**Door**: `Edges` (`Off`, `Simple`, `Frames`), `Smooth` (`edges`, `step`, `turned`, `anew`, `begins`: anew, from the first place within a pixel, for a picture that is to be alike each time, `as_with`: as far aside as another's; `ahead`: the next frame's shift told before it, by the size drawn at and how many of the window's points one stands for (`points`); `grain`: how far the noise between two levels of detail is moved this frame), `Block`, `Ridden`; `Scene::smoothing`; `Scene::aside_as`: a scene drawn beside another, its frame seen as far aside as the other's next ([a world flown over](a-world-flown-over.md)); `Scene::shaken`: the shift for what draws by a view of its own (the jumper, 2026-12-21: drawn unshifted, its edges were never smoothed); `packet::Stood`, `packet::eye::shifted`; the passes `smooth` and `keep`; told: `--edges=off|simple|frames`, E in the window; `Smooth::open`, `Smooth::kept_of` (how open the eye was over the picture kept: [the light shown](the-light-shown.md)).

Door sum: `2dc98d5f`

## In and out

In: each frame, where the eye stands (`Stood`: its place and its right, up and back in a frame that stays, the tangents of half its window), told with the frame's numbers (`Scene::look` for a view of today's, `Scene::told` from a `Moment` for a whole world). Out: `View`, the frame as it is shown; `History`, the same in 16-bit floats, kept from frame to frame.

## How it is built

- **A hair aside** (`Scene::aside`, as a frame is drawn): one of sixteen places within a pixel (Halton's run by 2 and 3), by which the eye's ways are told again, the pieces' and the sky's alike (`eye::shifted`): no shader knows of it.
- **`smooth`** reads the frame (`Colour`, the sky in it), its depth, and the picture before. Where a pixel was a frame ago is worked out from the eye alone, by its depth (the nearest of its four neighbours and itself, so that an edge goes with what stands in front): the land and the sky do not move. The past is read sharply there (`before_`: Catmull and Rom's curve through its points, in five readings): read plainly between its four nearest, each frame of flying blurred it a little more, and a far tree's dot, a pixel or two wide, was smeared in a few frames (2026-12-20; standing still the place is a point's own middle, and nothing changes). It is taken at nine parts in ten, held within what the pixel's eight neighbours show now: what came into sight, or changed, does not keep the old picture. No past where the place was off the window, at a first frame, after a window's size changed or the setting did.
- What is seen from under water goes through it here, last, in what is shown and not in what is kept ([the sea](the-sea-seen.md)): this pass has the picture and its depth both.
- **Two levels of detail are mixed by it** (ticket 152, 2026-12-25): a plant, a stone, a tree gives way to its next level by some of its pixels, and those are others each frame (`Smooth::grain`, told with the frame in `u_light.y`; `made/flora.wgsl` `shownNow`; `pass/blades.wgsl` for the grass; a far tree's bare twigs, as much of a pixel as they cover, the same way), so that the frames together show both melted; always the same ones, they showed as dots. The same ones still (`shownBy`) in what is drawn once and kept (the shadow's maps, a tree's pictures) and in what is a few pixels wide, which would flicker. With no past to lay it over (`Simple`, `Off`) the dots stay.
- **`keep`** copies the smoothed frame for the next one, over `Frames` alone: the two other ways read none of it, and turned back to `Frames` the first begins anew. `Simple`: a pixel whose four neighbours differ enough to be an edge takes up to half of the two across it. `Off`: the frame as it is.
- **A star's pixels are taken as they are** (`STAR_IS_`, the fourth channel's 254 in the open sky; the owner, 2026-12-29): laid over their past the stars were blurred, and would not shimmer. Beside anything nearer they are smoothed with it.
- **The world drawn at fewer points than the window has** (`pictures::Size`, `Scene::drawn_as`; ticket 295, 2026-12-31: a player's RTX 2070 on a 4K screen, eight to twenty frames a second, at Low as at High): every pass up to `smooth` is drawn at `Scene::drawn_size`, `smooth` brings it up to `Scene::size`, the window's (`brought_`): each frame's points fall at other places among the window's (sixteen places for each of the window's points one stands for, up to 64), and count there as much as they are near, so that the frames together have them all; what goes fast over the window holds its past nearer to what this frame shows, and counts more. Trees and plants change to their simpler forms by the points drawn, so sooner than at the window's own. A fast thing's leading edge is dotted for a frame, as at every size, its dots as large as the points drawn; so are night vision's lines. Past `smooth` all is the window's own: the glow, the sun's rays, the last pass, the HUD, the screens. What is laid over the view goes by the depth at its size (`near`, `near_there.wgsl`), run only then. With no frames together (`Simple`, `Off`) it is only made larger, soft. The Graphics setting "Drawn at" (`ui::settings::Drawn`): 1080p, 1440p, or the window's, which every quality has (fewer at Low and at Medium waits for the owner's word) and where nothing of this runs and the picture is what it was. What is told by how wide a pixel is (the land's pieces, a far tree's dot, a ship's model) goes by `drawn_size`; what is written on the window by `size`.
- Colours are smoothed as [the light they are](the-light-shown.md), by a root (`evened`: the root of x / (1 + x)), which leaves an edge nearly as it is shown (3.5 of 255 on the mean, by sums) with no exponential; `smoothed` (`smoothing.wgsl`) does it, for `pass/smooth.wgsl`.
- **The smoothed picture's fourth channel is how much of a pixel is open sky** (`openThere_`; 2026-12-30), smoothed over frames as the picture is, told only while a sun has a halo out in space, 1 else: the last pass lays that halo there alone. Cut by the depth of one frame, each a hair aside, its edge along a cockpit's frame would shimmer.

## What is modular

What sways in the wind says how fast it goes along it, m/s (and 0.45 of that up: `SLANT_`), in the picture's fourth channel (`swift.wgsl`: eight bits, 0 and 255 what stays still, all the rest of the frame; from -1.5 to 1.5 m/s between, the finer the slower): `smooth` takes the way it went since the last frame off its place, by the wind's own clock (`Block`'s `later`; none when that clock was moved by hand). The grass does not say it yet. The jumper's hull and cabin, and who is aboard, say in the same channel that they go with it (254): where the jumper is is told before each frame (`Smooth::ridden`, from `desk/src/jumpered.rs`), and what goes with it is looked for where it was in it (`Block`'s `rides_turn`, `rides_went`; ticket 135, 2026-12-24: the cabin shivered in flight, looked for as far off as the jumper had flown). What of it moves by itself (its ramp, its door, a hand) is taken as going with it. Its glass and its glows, laid over what is behind them, are carried with that. What else moves by itself (people on foot, a gate) will say how it moved, with its depth: one more picture read by `smooth` in the place of the eye's own sum, as each comes. Rain, sparks and glass are to be marked so that the new frame counts for more.

## What must hold

- The places within a pixel fill it evenly: `the_places_within_a_pixel_fill_it_evenly`.
- Begun again, it goes through the same places: `begun_again_it_goes_through_the_same_places`.
- Two levels of detail half way from one to the other show near half of each over the frames together: `the_frames_together_mix_two_levels`.
- What goes with the jumper is looked for in it, whatever it flew between two frames: `what_goes_with_the_jumper_is_looked_for_in_it`.
- A frame is carried to where the last one saw it: `a_frame_is_carried_to_where_the_last_one_saw_it`.
- The shift moves the land and the sky alike: `a_shift_moves_the_land_and_the_sky_alike`.
- Drawn at a quarter of the points, the frames together show the whole view: `a_quarter_of_the_points_is_brought_up_to_the_window`; held to so many, none more, and a window of no more left as it is: `a_frame_is_held_to_so_many_points`.
- Flying fast and turning, the smoothed frame is the frame alone but for its edges and a pixel's grain: `a_moving_eye_leaves_no_trail`.

## Why so

- **The four samples go** (the owner, 2026-12-17: "today's method must go anyway"): 32 bytes a pixel less, 16 more for the two kept pictures; and all that comes after (woods, grass, people) is drawn once a pixel.
- The shift is told in the eye's own matrices on the processor, not added in each shader: forty shaders taken from today's game would each have had to know.
- A copy (`keep`) and not two pictures taken in turn: the frame's list stays a fixed list, and the copy is one read and one write a pixel.
- 16-bit floats for what is kept: in 8 bits a tenth of a difference of under five levels rounds to nothing, and the picture never settles.
- Measured against today's pictures, which have four samples: without smoothing 0.01 to 0.19 of 255 on average, 0.16 % of pixels over 3 at most (a moon's edges); over several frames 0.04 to 0.28, and 0.9 % a kilometre up, where the grain of the ground and the dither are smoothed too.
- Tried with the past not carried: flying, the frame was 1.9 of 255 from the frame alone and 1.7 % of its pixels over 24, where it is 1.0 and 0.4 % carried (0.4 and 0.06 % standing still): the test fails then.

## Cost

2026-12-20, 2560 x 1440, RTX 4060 Ti, Direct3D 12: `smooth` 0.17 ms (0.10 not smoothing), `keep` 0.07; the pass that filled the four samples took 0.30, and the sky is 0.06 quicker with one. The land, before and after, one run after the other: standing 11.0 and 11.0 ms, 1 km up 7.4 and 7.3, 37 km 8.65 and 8.55. On the card: 16 bytes a pixel less (59 MB at that size).

## State

Works for the land and the sky, by Direct3D 12. To come with what moves by itself: how each thing moved. Not yet: films in motion looked at by the owner (leaves in the wind, a ridge in fast flight, rain, the land past the cockpit: there is nothing of those to film before the woods and play); Vulkan tried by the tests.

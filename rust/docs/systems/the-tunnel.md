# The tunnel between two gates

## Job

What one sees on a trip through the gate: today's trip moment by moment (the last view, the place behind the gate's water, drawn out into lines;  the tube along the way dialled, the stars closing to a slit, the light at its end, all white), and its drawing in the place of the world's frame. It lasts as long as its way's turns take and hides the making of the world there; nobody arrives before that world is ready.
**Not its job**: who goes through and when ([the trip through the gate](the-trip-through.md)); its sound ([the ride heard](the-ride-heard.md)).

## Owns

- `sim/src/trip.rs`
- `sim/src/trip/params.rs`
- `sim/src/trip/goes.rs`
- `sim/src/trip/view.rs`
- `sim/src/trip/tunnel.rs`
- `sim/src/trip/vectors.rs`
- `sim/src/trip/rings.rs`
- `sim/src/trip/slit.rs`
- `sim/src/trip/clouds.rs`
- `sim/src/trip/told.rs`
- `sim/src/trip/told/made.rs`
- `sim/tests/trip_told.rs`
- `sim/tests/trip_foretold.rs`
- `rules/src/galaxy/place/way.rs`
- `rules/tests/wormhole_way.rs`
- `draw/src/trip.rs`
- `draw/shaders/trip.wgsl`
- `draw/shaders/whiten.wgsl`
- `draw/shaders/pass/tripWhole_corners.wgsl`
- `draw/shaders/pass/tripTube_corners.wgsl`
- `draw/shaders/pass/tripTube.wgsl`
- `draw/shaders/pass/tripStreak_corners.wgsl`
- `draw/shaders/pass/tripStreak.wgsl`
- `draw/shaders/pass/tripSlit_corners.wgsl`
- `draw/shaders/pass/tripSlit.wgsl`
- `draw/shaders/pass/tripStar_corners.wgsl`
- `draw/shaders/pass/tripStar.wgsl`
- `draw/shaders/pass/tripLight.wgsl`
- `draw/shaders/pass/tripShown.wgsl`
- `draw/shaders/pass/tripLines.wgsl`
- `draw/shaders/pass/tripHalf.wgsl`
- `draw/shaders/pass/tripWhite_corners.wgsl`
- `draw/shaders/pass/tripWhite.wgsl`
- `desk/src/tunnelled.rs`

**Door**: `sim::trip`: `Trip` (`new`, `expect`, `ready`, `step`, `view`, `state`, `over`, `seed`, `bands`, `bends`), `View` (`from_within`), `Lines`, `LINES`, `WORMHOLE`, `seed_of`, `bands_of`; `sim::trip::told`: `Room`, `draw`, `white`, `tube`, `Step`, `Drawn`; `rules::galaxy::Galaxy::wormhole_way`; `draw::trip`: `put`, `Onto`, `Shape`, `Scene::trip_put`, `Scene::trip_from` (taken over by the scene of the world there, with no seam), `trip_has`, `trip_begun`, `trip_ways`, `trip_walled`, `trip_left`, `trip_drawn`, `trip_covers`, `trip_white`; `WormholeParams::values`; `desk::tunnelled`: `Tunnelled` (`new`, `with` (other numbers than the game's, a world that takes so long, less motion: an editor's), its `numbers` and `lines`, `between`, `ready`, `begin`, `beat`; `trip` and `goes_to`, its trip taken to another moment, [the Wormhole Viewer](the-wormhole-viewer.md)'s; for its sound: `riding`, `passes`, `seed`), `Shows`.

Door sum: `ba879265`

## In and out

In: the two worlds' addresses (the way between them through the galaxy, the trip's seed), the frames' own time, when the world there is ready, the view as one steps in. Out: the view's picture each frame; then so much white over the world there, until none.

## How it is built

`sim::trip` is today's `lib/wormhole` (`trip.ts`, `tunnel.ts`, `slit.ts`, `clouds.ts`) and `sim::trip::told` its renderer's draw list (`glWormhole.ts`): each draw call in today's order with what its program is told. Today's seven programs are translated (`tools/today/modules.mjs`, their sources written out of `WORMHOLE_SOURCES`), all told through one block, `trp` (struct `Trip`); three of today's names are another's here and have their own (`u_drawn`, `u_picture`, `u_rings`). The wall's light is drawn into a picture of halves (the tube three times, the soft slit, the light, the streaks), its smaller sizes made by halving (`tripHalf`), then the view's picture gets it shown, the stars, the crisp slit and the last view. **That one is ours since 2026-12-25** (`tripLines`; the owner's clips: [In and out](../../../docs/wormhole-plan/in-and-out.md)), told by `View::from_within`: no flash, the view as it was, broken up into fine level lines from the first moment (all lines at 1.15 s, gone at 1.95 s: `LINES`), each keeping the picture's colours. Today's (`made/pass_tripPicture`: bleached by the flash) stays among the made shaders, drawn no more; `ENTRY`'s own moments still turn the eye and time the sound. The way's rings are a picture of whole numbers holding each number's bits. While it covers, the frame draws nothing of the world: only the view's picture is put on the screen (`Scene::trip_covers`). Its end, all white going, is drawn over the world there by a program of its own (`tripWhite`), since that world has a scene of its own.

**Straight round the stars** (ours since 2026-12-25, by the 1994 film: `straight` of `WormholeParams`, 0 is today's): from the first star the rings ahead are laid straight on from where one is (`Along::drawn`), and the eye, turned after them, stands upright, so that the slit lies level (`Trip::view`); from 4.7 to 7.0 s after it (`slit::BENDS`, at the show's pace) the way's own bends come back, and before that, from 3.5 to 4.9 (`GOES`), the stars that stream out of the slit go out one after another. How fast one goes on along the way is as before, so the trip lasts as long.

## What is modular

Another look of the tunnel: a `WormholeParams`.

## What must hold

- The trip's numbers and all the card is handed are today's: `a_trip_goes_and_is_told_as_today_s`, `its_mesh_and_its_clouds_are_today_s`, `its_pure_parts_are_today_s`.
- The way through the galaxy is today's: `a_wormholes_way_is_todays`.
- The bands stand straight while the stars spread, and the way bends again as the last of them go, with no jump: `the_way_is_straight_while_the_stars_spread_and_bends_as_they_go`.
- A trip ends in the world dialled: `one_steps_through_the_gate_to_the_world_dialled`.
- The white at its end comes when it was foretold, within a twentieth of a second, whenever the world there is ready (ticket 86): `the_white_at_a_trip_s_end_comes_when_it_is_foretold`.

## Why so

One block for seven programs: their uniforms agree in kind where they share a name, and each draw is a pass of its own on the card, its block written before it.

## Cost

Some eight passes a frame and the wall's smaller sizes, for the ten seconds or so of a trip; a block of clouds of 64 each way and a picture of the wall at 0.6 of the window, kept with the scene left.

## State

Written on 2026-12-20 (phase 6, step f). To the bit: every 32-bit number the card is handed (3,607,152 over 8 trips, 6,811 frames), the order and state of 41,277 draws; of the trip's own 64-bit numbers 6 % are a last place off (the sine), the worst 8.8e-10 of itself; the way's points within 4.4e-16. Seen in six frames of a trip from world 3000: streaks, the blue tube, stars, the light at its end. Not yet: its sound; the calm tunnel (a setting); the wall where a card has no halves to draw into.

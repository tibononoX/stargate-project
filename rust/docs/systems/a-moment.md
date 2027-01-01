# A moment

## Job

Where an eye is over a world, which way it looks, and every number the shaders are given then: the land's, the sky's, the light's put together.
**Not its job**: what a sky is ([a sky at an hour](a-sky-at-an-hour.md)); moving a player (phase 5); sending it to the card ([a world on the card](a-world-on-the-card.md)).

## Owns

- `world/src/moment/mod.rs`
- `world/src/moment/place.rs`
- `world/src/moment/under.rs`
- `world/src/moment/cells.rs`
- `world/src/moment/woods.rs`
- `world/src/moment/suns.rs`
- `world/src/moment/things.rs`
- `world/src/moment/light.rs`
- `world/tests/lamp.rs`

**Door**: `Moment::waves` and `Over::waves` (the sea's waves: what makes them and what reads them, [the sea seen](the-sea-seen.md)), `Moment::ran` and `Over::ran` (the water worked out near the eye, told once its waves are, [the water simulated](the-water-simulated.md)), `Moment::suns` (its suns as they are looked for, for what counts how much of each is seen), `Over::woods`, `Woods` (the crowns wet ground mirrors, how closed they are round what shines, [the sea seen](the-sea-seen.md)), `Over::air_shade` and `Moment::air_sees` (the land's shade in the far air, [the land's shadow](the-lands-shadow.md)), `Blows` (the one wind on the chart, [weather](weather-and-ground.md); its `fronts`: the gusts at a place, for who hears them), `Lamp` (`from`, `light`, `over`), `LAMP_SKY`, `LAMP_LOWEST`, `Light::lamp`, `Light::carried`, `CARRIED`, `Light::used_to` (how a lamp's own light is told by night, below), `Used`, `USED`, `Light::gives_back`, `Light::no_northern`, `Light::no_hills`, `Light::casts`, `Light::beside_out_there` (the strongest other sun out in space, by the air its light came through), `Light::aboard` (the light on a ship in the air, at its own height), `Light::shine` (what its world's lit side sends up to it), `Moment::faces`, `Over::shaded_anew` (after a lost card), `When::played`, `When::hold_clear`, `When::held_clear` (the Ascended Editor's Light and layers, below); `At` (`on_chart`, `gone`, `flown`, `in_sky`, `overhead`), `Chart` (`frame`, `flat`, `way`, `follow`, `moved`: what was laid on another chart carried onto it, a turn and a step), `moved_by`, `LOOKS`; `View::narrowest` (how wide its narrowest pixel is, a share of how far off it sees); `trodden` (one's way through the grass: [grass](grass.md)); `Moment::apart` (a body whose own land is drawn beside this one's left out of its sky, its radius told below nought, its way kept for its air laid in round it: [a world flown over](a-world-flown-over.md)); `Over` (`new`, `at`, `seen`, `follow`, `place`, `radius`; `told_so_far`: its clock put at a second of its own, what came by it moved with it, its shadows drawn again, `afresh`: its land and its shadows made from nothing for the eye there is now: a picture's, the same whatever was seen before; `under`, `light`, `land`, `shade`, `back`, `suns`); `suns::Suns` (`beat`, `give` (with half the width of what lights the land, `LandLight::wide`: how soft its shadows' edges are), `moved`; `every`: its maps drawn every beat, the wide one (`WIDE`, 800 m round) with them, `--suns-timed`; `on`, `stood`, `reach`, `draws`: the sun's maps of what stands on the land, where each is and when it is drawn again; the third, of another sun, `beat_beside`, `beside_there`, `crowded`; `cast`: which of those near is drawn this beat), `suns::Draws`, `NEAR_POINTS`, `FAR_POINTS`; `Reach` (`Under.reach`: how far the near ground, the parallax, the grass and the trees go, as the [screens](screens.md)' settings ask); what the things among the trees are told each beat (`things.rs`, inside it, its `Paint` worked out once a world; `Under.time`, the world's own time, which the wind in its grass goes by ([grass](grass.md), `meadow.rs`): the rocks' paint by bedrock, which side is shaded there, a metre's pixels, the eye's frame); `Light` (`carried`: the lamps one carries, his flashlight's or the jumper's headlight's pool on the land, a share of the Sun's, told each frame by whoever has them; the eye closes for them only a share of the way, `CARRIED`, so the land outside the beam stays as seen; `room`: a room the eye is in, the jumper's cabin, told each frame by whoever has one, the eye metered by it as much as it sees of it, as today's glSky360.ts `room`; `clear_air`: the ground's fog and dust left out, the rest of the weather kept, the Ascended Editor's Weather menu's, never the game's), `Room`; `Under` (`floor`, `read`, `here`, `high`; `grass`, `grass_by`: the grass's own chart, laid anew only 6 km from its middle, and how far the chart now is from it at the eye: its tufts' chances and gusts read it, so a chart laid anew moves none); `View`, `When`, `Back`, `Moment` (with `stood`: where the eye stands, for [smooth edges](smooth-edges.md)), `Crowns`, `LAYERS`.

Door sum: `b508a39c`

## In and out

In: a `Placed`, once (some 0.2 s: aside); each beat an `At`, a `View`, the world's `Squares`, a `When` (its world's moment; what is played, real ms, which the grass's gusts go by: [play](play.md)), and what the card has read back (`Back`). Out: a `Moment`, kept and filled again. Its pieces are chosen before (`over.land.beat`, by `over.seen`).

## How it is built

- `At`: the way to the eye from the planet's middle, its height over the gate's ground, where it looks by the land's own axes there (round, down, and rolled to its right: in a ship that banks). Going on, its way ahead goes round the world with it; among the stars, from 200 km, it stays. The chart laid anew (`Chart::follow`) has its axes made a unit long and square again each time: in a ship it is laid anew every 1.5 km, and what the sums lost doubled each time (after some 400 the chart had shrunk to a quarter).
- `Chart`: near land is told on a flat sheet, x and z from its middle: the gate's till 3 km from it, then laid anew each 1.5 km, its axes carried there. Nothing on the planet moves by it: what was laid on the last one is moved onto it (the far tiles of trees and things, the sun's maps: `Over::follow`), not made again.
- `cells.rs`: the triangles one stands on, walks to or flies low over, their corners kept once read (32 by 32 of them): the jumper asks for the same some four times a beat, 120 beats a second, and working each out anew was a tenth of a frame flown low (2026-12-26).
- `Under`: the ground under the eye, the finer squares coming in over 0.6 s, what the land's programs are told whatever the piece. `Light`: the sky at the time, how far the eye has opened, the light on the land. Where [the Tel'tak](the-teltak.md) stands on the chart is told it too (`landed`), for the grass.
- Two `Frame`s: on foot the sky's own pass is told otherwise than the land's.

**A lamp by night is seen by an eye used to it** (`Light::used_to`, `USED`; the owner, 2026-12-24: "fix the gate's overly bright issue and the flashlight at night too", "mend the jumper's headlight too"; ticket 139). The eye opens some 300,000 times to a night without a moon, and all light was told by that: the ground 5 m before an open gate came out eleven times brighter than white. To close the eye for the lamp made all else black (the owner, 2026-12-22: "not make anything outside the beam dark"; `CARRIED`). So a lamp's light alone is told by how far an eye used to it is open (`Sky::opened_by_lamp`, on the land round it, as pale as that is, its lying snow told, eased as he walks: `Light::gives_back`; by one strength for all, a jungle's floor was lost in the beam or snow white in it), most of the way; the rest of the night stays as it is, and by day, when the eye is less open than that, nothing changes, to the bit. With it goes how many cd/m² more what it lights truly is (`Used::cd`), which the shaders add (`lampSeen_`, set by `lampsSeen` of `falls/lamps.wgsl`) before the night's blue-grey is laid: told dimmer, a lamp-lit thing would lose its colours as one in starlight does. Told so: the event horizon's and the kawoosh's light, the chevrons' apart (both read on the ground 5 m before the gate: `sim::gate_light`), his flashlight's where its beam's middle meets the land, the headlight's where its rays land (`sim::torch`).

**The Ascended Editor's Light and layers** (2026-12-22, its phase A4; never in the game, whose path is the same): a `Lamp` over the world's light on its land, only the frame's numbers changed (`Light::give`: the land's `LandLight` replaced by the lamp's, from its way, its colour times its strength times its star's light, as strong as the eye is open; its sky's light a quarter of it or the world's); the eye meters it as a lamp round it (`Round::lamps`) and opens no wider than to land lit by it alone (`Sky::opened_by_lamp`: at night as by day, not opened by the dark sky), but in a room (`Light::room`, the jumper's cabin) as much to that as it sees of it; the sky's own pass is told the world's light, so its sun, its disc and its air stay the world's. Its shadows: the hills' and the sun's maps follow its way, being `LandLight::from`; without them `Light::casts` is false and none are read (`u_landShaded` 0; `Flown` turns the sun's maps off). The northern lights and the hills' shadow left out (`u_auroraOn`, `u_landShaded` 0); the weather held clear (`When::hold_clear`). `Suns::give` off writes `u_shaded` 0 and its maps are drawn anew once on: turned off in a run they were frozen as last read.

## What is modular

A number all passes read: give it in `Under` or `Light`. An option of today's, such as how far grass goes: the constants of `under.rs`, till settings come (phase 8).

## What must hold

- A chart laid anew moves nothing: `a_chart_laid_anew_moves_nothing`. Round the world, one is back: `round_the_world_and_back`.
- One stands on the triangles that are drawn: `a_floor_goes_through_its_points`.
- A world opened after another, its frame that one's still, waits for its own ground's textures: `a_world_opened_after_another_waits_for_its_own_ground`.
- Maps of the sun's shadows that are not made yet shade nothing: `maps_that_are_not_there_shade_nothing`.
- A lamp lights as told, at night as by day: `a_lamp_lights_as_told`; casts its own shadows: `a_lamp_casts_its_own_shadows`; without them reads none: `a_lamp_without_shadows_reads_no_map`; the sky keeps its sun: `the_sky_keeps_its_sun_under_a_lamp`; shadows switched off are gone, not frozen: `shadows_switched_off_are_gone`; a room opens the eye under it too: `a_room_opens_the_eye_under_a_lamp_too`.

## Why so

- A flat sheet that is laid anew: 32-bit numbers near the eye, in shaders that are today's.
- Low down the ground's textures are laid to where a pixel is 2.6 m wide, from 700 m up (3 km on a dry world) to 294 m only: today draws its land two ways, and both show.

## Cost

2026-12-17, one core, all of a beat but the card's: 1.1 ms, 99 % under 1.6 (`desk --tour`).

## State

Works. The woods' colour from afar is today's first guess; their trees' own pictures give it in phase 4 (`Crowns` borrows a view's, to compare). The ground round the eye reflects by its one strongest cover.

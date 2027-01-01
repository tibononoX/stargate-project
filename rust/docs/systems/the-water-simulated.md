# The water simulated near one

## Job

Works out how the water round the eye runs: waves that break on a beach, run up the sand and drain off it; what a beach throws back. [Rust-plan 28](../../../docs/rust-plan/28-water/07-real-waves-and-simulated-water.md), WA12, its try since 2027-01-01.
**Not its job**: the sea's own waves and what light any water gives back ([the sea as it is seen](the-sea-seen.md)); rivers, which have no bed drawn yet; water in the air.

## Owns

- `world/src/moment/ran.rs`
- `draw/src/ran.rs`, `draw/src/by_itself.rs`
- `draw/shaders/ran.wgsl`, `draw/shaders/ranAt.wgsl`
- `draw/shaders/pass/ran.wgsl`
- `desk/tests/ran.rs`

**Door**: `Ran::beat` (`world::moment::ran`: the sea's waves, the eye's chart and way, how high it is, whether it is under water, the planet's round and pull, the seconds since; out: `Ask`, told with the moment), `Done` (what the card has done of it: each beat's `Ask` as its passes are to have it), `draw::ran::Ran` (held with the waves: `told`, `beat`, `again` for a timing), `ranAt_` and `ranLeans_` (a place off the eye; out: how high it stands, how deep, how white, how much of the ruled waves is kept there).

Door sum: `05835911`

## In and out

In: the sea's waves made this frame (`waveMovedOf_`, their first two pictures, 8 m long and more), the water as the land's pieces last drew it from above (`bedAt_`), by where the eye then was. Out: `u_ran`, 512 by 512 points, read by the water's top: its corners, its light, its depth.

## How it is built

- **512 by 512 points half a metre apart**, on the eye's chart, that stay where they are as it goes: each row that comes in is written over the one that went out. Its bed is kept where one looks away; where none was ever seen, or it may be ice, or a river's, stands a wall.
- **Only what the ruled waves do not have.** In deep water that is what a beach threw back; in shallow water all of it. As less of the ruled waves is kept (`ranKeep_`: from 2.1 to 1.6 times as deep as they are high, a short way, or they come in out of step with themselves, and lower, and the last 18 m before its rim), just what they lose comes in, pressing and flowing as they do, so nothing is thrown back there. Two players see the same sea; each has their own small eddies.
- **The shallow water equations** (Stelling and Duinmeijer 2003): speeds kept between the points, what flows taken from where it comes, over the higher of two grounds. No water is made or lost, still water stays still over any bed, a dry point is one. Held 4 m deep at the most (under the Earth's pull): its waves then run slowly enough for a step of 0.02 s. A frame is a step, three at the most: a slower one leaves it behind the clock.
- **White where its top rises too fast for its depth** (Kennedy and others 2000), carried with it, gone in some 4 s on the sand and 2 over deep water, torn into patches by the sea's own field.
- None from over 60 m up, over 60 m/s, or under water; none at all where the player has the surf off (`Reach::surf`; "Surf on beaches" among the graphics options, off at Low): the sea is then as the ruled waves have it, as it was before.

## What is modular

Its reach, its steps, how deep it holds: the constants of `moment/ran.rs`. Where it takes over: `Ask::comes`. When it breaks white: `filled`. How rough the sand is: `RAN_ROUGH_`.

## What must hold

- Ten minutes over hollows and islets, not a millimetre: `still_water_stays_still`. None made or lost: `no_water_is_made_or_lost`.
- A front runs as fast and stands as high as Stoker's: `a_front_runs_as_a_real_one` (2 % slower, 1 % lower).
- The sea's waves come in as high as they should, little goes back, they run up the sand: `the_sea_s_waves_come_in`. Over a reef's steep edge, handed over across a few points at the least, with no teeth: `a_reef_s_edge_has_no_teeth`.
- A place gone to has none of the water of the place left: `the_water_of_the_place_left_stays_there`. Not each beat is drawn, and under a loading screen no water from above is: read as the frame before's all the same, the level by the gate stood over a hill by the shore gone to (2027-01-01).
- No water is laid by coarse land (`COARSE_`, `pass/bed.wgsl`: points over 5 m apart), whose one triangle goes from the sea to a hill's top, its sea told as high as it: a heap ten metres high ran down over the hill, and out to sea, as the finer came. Nor does any stand higher over its still level than a wave could bring it (`TALLEST`). `land_that_comes_finer_is_not_flooded`.
- It follows the eye by whole points, and no wave outruns its step: `it_follows_the_eye_by_whole_points`, `a_step_is_short_enough_on_any_world`.

## Why so

A hard line between the two waters was the plan's largest risk. Handed over this way there is none to see: what comes back from the beach goes out through it.

## Cost

2560 by 1440, RTX 4060 Ti, 2027-01-01, one step a frame: 0.52 ms at a beach (58 frames a second; 59 with the moved sea alone), 0.56 over deep sea at 2 m (96; 102), 0.29 over a windy sea from 20 m (85; 87), none from 200 m; handed over wider on reefs since, 0.50 and 0.54 (56 and 94 frames a second, the rest of the game a little dearer too). Two steps, under 50 frames a second, cost more: not timed. 14 MB on the card. First to try when it is made cheaper: none where all the sea in its reach is deep and nothing moves in it.

## State

How deep it is seen goes over to the ruled water's little by little too (`pass/water.wgsl`): told apart at a point, a saw's teeth stood along its end. The try, in the game since 2027-01-01 on the owner's word, to be judged by them: one beach and its reef looked at from 1.7, 8 and 40 m, a calm shore, a lake. Waves reach the sand 0.60 m high for 0.64, and run up it some 60 % as far as measured ones. Nothing that stands or moves in it presses it yet: no legs, no stone, no jumper.

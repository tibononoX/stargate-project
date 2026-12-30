# The ways to the ear

## Job

How a sound reaches the ear from where it is: its level by how far and how wide, the air's impedance (none without air), its highs taken by the air, late by the speed of sound there; what hides it (leaves, trunks, a ridge it comes over); what the place round the ear sends back (its first echoes, its tail). The ear's frame on the planet, and the wind asked by place and hour.
**Not its job**: what is heard ([what is heard](what-is-heard.md)), mixing the echoes ([the sound mixer](the-sound-mixer.md)).

## Owns

- `sound/src/place.rs`
- `sound/src/frame.rs`
- `sound/src/wind.rs`
- `sound/tests/place.rs`

**Door**: `Air` (`carries`, `impedance_db`, `speed`, `absorbs`, `keeps`), `EARTH`, `NO_AIR`, `THINNEST`; `Stuff` (`acts`; a cave's lava and limestone among them), `Met`, `Around` (`ray`, `ground`, `things`: a proposition's, [sounds proposed](the-lands-voices.md)), `Nothing`; `Way`, `UNHEARD`, `way`; `RAYS`, `FARTHEST`, `rays`, `room`; `Frame` (`at`, `local`, `turn`, `planet`, `planet_way`, `head`), `KEPT`; `Spot`, `Wind`, `wind`, `crown` (how high a wood's crowns stand), `rough_of`, `BREEZE`, `Fronts`, `BREEZE_AT`.

Door sum: `ab408de5`

## In and out

`way` takes where a sound is from the ear (m), its level at a metre, how wide, the air and what is round (`Around`: the first thing a ray meets within so far; how high the ground is at a place, if it is known), and gives its level at the ear, the way it comes from, the highs kept, how late, how hidden. `room` gives the place's echoes from 64 rays out of the ear. `Frame::at` takes a place on the planet and its up: metres east, up and north of it. `wind` takes a spot (how hard it blows over open ground, 6 m/s in the game till the weather says; how high, how rough the ground, how far it stands over the land round it, the planet's way of the wind there) and an hour.

## How it is built

The level falls by 20 dB a tenfold of distance from a sound's width on; the air's impedance against Earth's at sea level (Mars some 19 dB down), none below a density of 1e-4; ISO 9613-1 for the highs; under water what is in the air above faint and dull. Hidden: a ray to it; leaves and stuff that lets some through dull and quieten it; a solid thing sends it over the top (Maekawa's, the way tilted up to the first clear one). Half hidden: two rays to its sides. The room: 64 Fibonacci rays, each what it meets scattered back by Lambert and the mirror, the first taps split near (under 50 ms) and late, the tail by Eyring from the free path and what swallows; the sky swallows all. A cabin's own stuff for the cockpit. The wind: today's breeze (6 m/s at 10 m) by a log profile, a crest's lift, under a wood's canopy Cionco's fall, never past 2.5 times the breeze; its way the world's.

## What is modular

Another stuff: a line in `acts`. A room's tail: `room`, its length from the free path (Eyring, 0.08 to 6 s) and its gain `0.35·shut^2.5`; a wood's by what `Trunk` and `Leaves` swallow and scatter. The weather will change the wind's answer alone: `wind(spot, hour)`.

## What must hold

- Eyes shut, a valley, a wood and a cockpit are told apart by their echoes: `eyes_shut_a_valley_a_wood_and_a_cockpit_are_told_apart`.
- Behind a ridge a sound comes over the top, duller and quieter: `behind_a_ridge_a_sound_comes_over_the_top_duller_and_quieter`.
- No sound goes without air, thin air is quiet and dull: `no_sound_goes_without_air_and_thin_air_is_quiet_and_dull`.
- The wind is stronger high, on a crest and over open ground, never past the free air's: `the_wind_is_stronger_high_on_a_crest_and_over_open_ground_and_never_past_the_free_air` (in [what is heard](what-is-heard.md)'s tests).

## Why so

Rays, not a model of the room: the world is open land and woods, and rays ask only what is there. Few rays a second (the room each second, what hides a sound a sixth of them a beat) keep it off the frame.

## Cost

Not timed in a world. The room: 64 rays, each up to some 25 looks at the ground in desk's (`round.rs`), once a second.

## State

Works, by its tests. In desk the rays meet the land's coarse heights alone, not its trees, rocks or the gate.

# The ride heard

## Job

What the way through the wormhole sounds like from inside: the plunge, the tunnel's roar all round one, a whoosh for each band of light that goes by, far voices, the stars closing in, the blow of its end as all turns white; the world left gone silent, the one there coming up out of the white.
**Not its job**: the ride itself and what is seen of it ([the tunnel between two gates](the-tunnel.md)); the gate's own sounds ([sounds made](sounds-made.md)).

## Owns

- `sound/src/ride.rs`
- `sound/src/ride/parts.rs`: what is heard at set moments, stroke by stroke
- `sound/src/ride/now_and_then.rs`: its tones and its sweeps, played
- `sound/src/ride/whoosh.rs`: one band of light going by
- `sound/tests/ride.rs`
- `sound/examples/ride.rs`: a whole ride written to listen to, with no window

**Door**: `ride`: `Ride` (`new`, `told`, `run`, `live`, `world`; `out`, `deep`, `alone`), `Told` (`Begins`, `Goes`, `Passes`, `Over`), `Riding`, `STILL`, `Band`, `around_stars`, `parts`.

Door sum: `79cc1dbe`

## In and out

Desk tells it by `Hearing::ride`: that it begins (the trip's seed, and the gate's sound as one steps through), each frame how the trip stands (`Riding`: its time, how the tube leans and bends, how white, how near the stars' closing), each band of light some 10 s ahead of its passing, and that it is over. It gives the mixer four directions (W, X, Y, Z, in the view's frame) and what goes to the deep way, and says how much of the world outside is let through.

## How it is built

After the web's trip (`web/src/lib/wormhole/sound.ts`, `tunnelSound.ts`), whose measures come from the films and whose levels are the owner's own (`web/src/defaults/wormholeSound.ts`); there one stream in the middle, here all round one. **The roar**: four sides, each its own noise in three depths that swell each by itself, a jet's comb that follows the bends, and nine soft notes of the tube slowly turning round one. **A band of light**: a whoosh that comes from ahead, passes on every side and is gone behind, its pitch falling as it goes by, timed on the band that is drawn. **Set moments** (`parts`): the plunge, the stars, the end's rise and its blow, which falls on the white itself; when it falls is told by the trip, so that a longer loading stretches the roar and never the blow. All of it is held under a ceiling by one gain, in 5 ms.

## What is modular

A level: `DB`. The tube's notes: `NOTES`. A set moment: its strokes in `parts.rs`.

## What must hold

- Each part is as loud as said: `each_part_is_as_loud_as_said`; it rises over the world, ends on its white and gives the world back: `a_ride_rises_over_the_world_ends_on_its_white_and_gives_the_world_back`.
- A frame that takes long makes no click, on any ears: `a_ride_held_up_a_moment_goes_on_with_no_click_on_every_kind_of_ears`; a band of light goes from ahead to behind: `a_band_of_light_goes_by_from_ahead_to_behind`; cut short, the world is there at once: `a_ride_let_go_of_gives_the_world_back_at_once`.
- The tube's closing is heard out though the trip has done with it: `the_tube_s_closing_is_heard_out`; a picture that stands still is waited for: `a_ride_whose_picture_stands_still_waits_for_it`; taken up on its way by another device, one does not step in again: `a_ride_taken_up_on_its_way_does_not_begin_again`.

## Why so

The owner, 2026-12-24: "Bring back the sound of the wormhole (webgl version had a decent one you can improve upon)". Made and not recorded: a ride lasts as long as the world there takes to load, and never sounds twice the same.

## Cost

Only while one rides, the world's own voices silent meanwhile.

## State

Works, by its tests, and wired to the trip in the game; its parts measured against the web's. **Not yet heard by the owner.** Its look is to be bettered later ([W3](../../../docs/rust-plan/14-finishing-the-game.md#through-the-gate)): its sound follows what the trip tells, whatever is drawn.

# The ride heard

## Job

What the way through the wormhole sounds like from inside: the water as one goes through it, the place behind it, that place torn into lines and the plunge, the tunnel's roar all round one, a whoosh for each band of light that goes by, far voices, the stars closing in, the blow of its end as all turns white; the world left gone silent, the one there coming up as one walks out of the water.
**Not its job**: the ride itself and what is seen of it ([the tunnel between two gates](the-tunnel.md)); the gate's own sounds ([sounds made](sounds-made.md)).

## Owns

- `sound/src/beyond.rs`: the place behind the water, the water touched
- `sound/src/ride.rs`
- `sound/src/ride/parts.rs`: what is heard at set moments, stroke by stroke
- `sound/src/ride/now_and_then.rs`: its tones and its sweeps, played
- `sound/src/ride/whoosh.rs`: one band of light going by
- `desk/src/heard/water.rs`: both told from the game
- `sound/tests/ride.rs`
- `sound/tests/beyond.rs`
- `sound/tests/through/mod.rs`: a gate gone through and back, then in for good, for its test and to listen to
- `sound/examples/ride.rs`: a whole ride and that scene written to listen to, with no window

**Door**: `beyond`: `Behind` (`set`), `Water`, `Beyond`, `THROUGH_WATER`; `ride`: `Ride` (`new`, `told`, `run`, `live`, `world`; `out`, `deep`, `alone`), `Told` (`Begins`, `Goes`, `Passes`, `Over`), `Riding`, `STILL`, `Band`, `around_stars`, `parts`.

Door sum: `975b91d7`

## In and out

Desk tells it by `Behind::set` each frame (`Water`): how much of what the ear has round it is the place behind the water, whether one's body is there, how near the wormhole is to taking one, how long ago it did. And by `Hearing::ride`: that it begins (the trip's seed), each frame how the trip stands (`Riding`: its time, how the tube leans and bends, how white, how near the stars' closing), each band of light some 10 s ahead of its passing, and that it is over. It gives the mixer four directions (W, X, Y, Z, in the view's frame) and what goes to the deep way, and says how much of the world outside is let through.

## How it is built

**The water gone through**, each way, the moment one's body goes through it: one of the gate's own seven recordings of it, whole and as it is, all round one (`events::through`); it is heard there and not again as the wormhole takes one. Each has 0.22 to 0.26 s of near silence before its splash (`events::splashes`, measured): coming out one is led, so that the moment is known (`Flown::out_in`), and it is begun so much ahead that its splash falls as the body goes through; a picture late, so much further into that silence. Going in, by one's own keys, it begins at the touch. **Behind the water** (`beyond.rs`, 2026-12-25): the open water's own calm recording to each side of one, from two other moments of it, dulled over 650 Hz (`CALM`, `DULLED`). Under it, made, four sides, each its own: a soft hush, streaks of air that come and go, never a note, and something very low that draws; next to nothing (`AT_REST`) till the wormhole nears (the picture's own measure, 0.7 to 1.3 m in), then a rush, which gives way to the tunnel in 0.9 s. **The world is all but gone there** (`Hearing::beyond`, `score/shut.rs`): 34 dB down and nothing over 400 Hz, but the gate's own sounds, dulled, 14; what one's own body does is as clear as ever, or as dull as the world while it is on the other side of the water than the ear (seen from behind one, the camera comes after). One's boots meet nothing one could name (`Ground::Pale`): a soft low give.

**The ride.** After the web's trip (`web/src/lib/wormhole/sound.ts`, `tunnelSound.ts`), whose measures come from the films and whose levels are the owner's own (`web/src/defaults/wormholeSound.ts`); there one stream in the middle, here all round one. **The roar**: four sides, each its own noise in three depths that swell each by itself, a jet's comb that follows the bends, and nine soft notes of the tube slowly turning round one. **A band of light**: a whoosh that comes from ahead, passes on every side and is gone behind, its pitch falling as it goes by, timed on the band that is drawn. **Set moments** (`parts`): the place torn into lines, no flash, all lines at 1.15 s, where the tunnel's roar is up and has one; the plunge, the stars, the end's rise and its blow, which falls on the white itself; when it falls is told by the trip, so that a longer loading stretches the roar and never the blow. All of it is held under a ceiling by one gain, in 5 ms.

## What is modular

The place's figures: `CALM`, `DULLED`, `AT_REST`, `DRAWS` in `beyond.rs`, its rows `horizon from behind` and `behind the water`; how much of the world is left: `WATER_OUT`, `ITS_OWN` in `score/shut.rs`. A level of the ride's: `DB`. The tube's notes: `NOTES`. A set moment: its strokes in `parts.rs`.

## What must hold

- The place is soft, its sides unlike, and rushes as the wormhole nears: `it_is_soft_and_rushes_as_the_wormhole_nears`; the world all but gone in there, one's steps not: `the_world_is_all_but_gone_in_there_and_one_s_own_steps_are_not`; the water heard once each way: `the_water_is_touched_each_way_once`; from there into the ride no hole and no click: `one_goes_in_and_out_and_on_into_the_ride_with_no_hole_and_no_click`.
- Each part is as loud as said: `each_part_is_as_loud_as_said`; it rises over the world, ends on its white and gives the world back: `a_ride_rises_over_the_world_ends_on_its_white_and_gives_the_world_back`.
- A frame that takes long makes no click, on any ears: `a_ride_held_up_a_moment_goes_on_with_no_click_on_every_kind_of_ears`; a band of light goes from ahead to behind: `a_band_of_light_goes_by_from_ahead_to_behind`; cut short, the world is there at once: `a_ride_let_go_of_gives_the_world_back_at_once`.
- The tube's closing is heard out though the trip has done with it: `the_tube_s_closing_is_heard_out`; a picture that stands still is waited for: `a_ride_whose_picture_stands_still_waits_for_it`; taken up on its way by another device, one does not step in again: `a_ride_taken_up_on_its_way_does_not_begin_again`.

## Why so

The owner, 2026-12-24: "Bring back the sound of the wormhole (webgl version had a decent one you can improve upon)". Made and not recorded: a ride lasts as long as the world there takes to load, and never sounds twice the same.

## Cost

Only while one rides, the world's own voices silent meanwhile.

## State

The times the owner saves for the lines (`all`, `gone`: `rust/saved/wormhole/drawn-out-into-lines.json`, by [the Wormhole Viewer](the-wormhole-viewer.md)) are not followed by the sound yet: they are to be told in `Riding`. `ride::parts::LINES` is held to the code's `sim::trip::LINES`, not to what is saved.

Works, by its tests, and wired to the trip in the game; its parts measured against the web's. **Not yet heard by the owner.** Its beginning made again and the place behind the water made on 2026-12-25, after [the new way in and out](../../../docs/wormhole-plan/in-and-out.md): its sound follows what the trip and the crossing tell, whatever is drawn.

# The body heard

## Job

One's own body: a boot on each of 23 grounds, its heel, its ball, its push, a scuff, a skid, a landing; cloth, gear, a leg through grass; breath. By rule, but where a real boot was recorded.
**Not its job**: the real boots, on nine grounds ([real sounds](real-sounds.md)); what the body does and when ([the person](the-person.md): `Did`, `Cue`); which ground lies there and how it reaches the ear ([what is heard](what-is-heard.md)).

## Owns

- `sound/src/grains.rs`: small sounds in their hundreds, as they come
- `sound/src/treads.rs`: a boot on each ground
- `sound/src/worn.rs`: cloth, gear, a leg through grass, breath
- `desk/src/footfalls.rs`: what the body does kept to be heard, each part of a step as it is seen
- `sound/tests/steps.rs`: each ground's step loud as it is struck
- `sim/tests/steps_told.rs`: a foot told down against its drawn boot

**Door**: `grains`: `Take` (`new`, `heard`, `cut`, `length`, `between`, `scaled`, `burst`, `knock`, `bubble`, `rub`, `shower`, `fill`), `Shower`, `Each`, `Shape`; `treads`: `Act` (`loud`), `ACTS`, `loud`, `tread`; `worn`: `cloth`, `gear`, `brush`, `Breath` (`new`, `length`, `fill`); desk's `footfalls`: `Footfalls` (`keeps`, `since`, `anew`).

Door sum: `977920b6`

## In and out

In: a ground (`foley::Ground`), an act, a seed. Out: a `Take`, which the mixer plays as any made sound (`Gen::Take`, `Gen::Breath`). `events::body` says which take each thing the body did has, a real one if there is (`Hearing::trod`), how loud by its force; `events::brushed` a leg through what grows; `events::stride` a whole step, for a tool or a measure where no body says what its feet do.

## How it is built

A step is the weight coming down, a dull thud, then what is under it giving way as the load comes on. Loose ground is all in the second, hard ground in the first. **And it settles** (`settles`, 2026-12-29): held against the real boots there are, the made ones were over in a third of the time, with a hole from 200 to 700 Hz where a real step is loudest, and too bright on rock; now the sole gives there, what was moved comes to rest over a quarter of a second, and hard ground keeps no more highs than rubber leaves (`keeps`). A `Take` holds a few things struck, up to four rubs (noise between two pitches, along a shape, catching and slipping) and up to four showers of grains: stones each at its own note, stems, bubbles, chips. The grains are drawn one by one as it plays, few loud and many faint, up to 22 at once: nothing is prepared, no step is heard twice, and none of it asks for memory.

The figures are the web game's (`web/src/lib/ambience/foleySounds.ts`), which prepared some seven takes of each on a loop. What is new here is that they are live, and come from where the foot is.

**Levels**: every ground and act is first brought to one level (`EVEN`, measured), then given its own: moss 7 dB under packed soil, gravel 4 over; a run some 7 dB over a walk. A soft step has no edge.

**By the walker's own feet** (`desk/src/heard.rs` `body_heard`): the world moves by fixed beats, sometimes two to a picture, so what the body did is numbered as it is done (`Walking::did`), and each is heard once. Whether a foot is on the land or on what stands on it (a boulder, the gate's steps) is told by who walks (`footfalls.rs`: what holds it there against the land there, not the foot's own height, which is its toes'), not reckoned from the view's height: seen from behind, every step up a slope was on rock. Cloth, gear and grass are left out where fewer than seven voices are free; no breath is heard under the sea.

**In time with the feet** (`footfalls.rs`, 2026-12-24): the body tells a heel as it lands, but the sole after it only as the heel leaves again, a third of a second on: half-way to the next step, so that a walk had twice the steps its legs made. Here the sole is told as the drawn toes come within a centimetre of what they come down on, some 70 ms after the heel, and the body's own late one is left out. What was done in a picture's beats is told to the sound right after that picture (`window.rs`), not before the next.

## What is modular

A new ground: a `Ground` in `foley.rs`, its recipe in `treads.rs`, its level in `loud`, its row of `EVEN` (printed by the test below). Which cover has which: `sound::covers`.

## What must hold

- Every ground and act is as loud as the others before its own level is given: `each_ground_and_act_is_as_loud`.
- A foot is told down as its drawn boot touches the ground, 0 to 25 ms after, at four paces: `a_foot_is_told_down_as_its_boot_comes_to_the_ground`.
- Every step heard is a foot coming down, its sole right after its heel, nothing between two feet, on the level and on slopes: `a_walk_has_the_steps_its_legs_make`.
- Every ground's step is loud as it is struck: `a_step_is_loud_as_it_is_struck`.
- No step twice alike, none begins or ends with a click: `no_step_is_heard_twice_alike_and_each_begins_and_ends_with_no_click`.
- Hard ground is struck, loose ground gives way: `hard_ground_is_struck_and_loose_ground_gives_way`.
- What is done in two beats of one picture is all heard, and once: `what_he_did_in_two_beats_of_one_picture_is_all_told_and_once`.
- No step is without a voice where much is heard: `no_step_is_lost_where_much_is_heard`.
- A foot is heard on what it stands on: `a_foot_is_heard_on_what_it_stands_on`; where one stepped before, firmer, fresh snow as packed (`trod_again`, by [the prints](play.md)): `trodden_ground_sounds_firmer`.

## Why so

The owner, 2026-12-24, on the steps as they were until that evening: "footstep sound was off last time I tried it, not synced with actual footsteps". Those went by the distance walked; the ones by the feet had the sole's fault above, found by looking for theirs.

The owner, 2026-12-24: "redo a pass to improve how the current ones sounds". Before, a step was one burst of noise each 0.75 m, at the ear: five a second at a run, where legs make three. The web game's had been worked at with the owner; bringing them over beat inventing others.

## Cost

A step costs while it sounds, some 0.3 s. Not timed alone.

## State

Works: in open copies on gravel, snow, wet leaves and the jumper's floor (2026-12-24), one footfall each 0.36 s at a run and 0.27 at a sprint. **Not yet heard by the owner.** Not done: rain's wet on hard ground (the web's `film`), which waits for the weather; hands and knees, which wait for climbing; a voice in an effort.

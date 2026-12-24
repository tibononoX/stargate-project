# The body heard

## Job

One's own body: a boot on each of 22 grounds, its heel, its ball, its push, a scuff, a skid, a landing; cloth, gear, a leg through grass; breath.
**Not its job**: what the body does and when ([the person](the-person.md): `Did`, `Cue`); which ground lies there and how it reaches the ear ([what is heard](what-is-heard.md)).

## Owns

- `sound/src/grains.rs`: small sounds in their hundreds, as they come
- `sound/src/treads.rs`: a boot on each ground
- `sound/src/worn.rs`: cloth, gear, a leg through grass, breath

**Door**: `grains`: `Take` (`new`, `heard`, `cut`, `length`, `between`, `scaled`, `burst`, `knock`, `bubble`, `rub`, `shower`, `fill`), `Shower`, `Each`, `Shape`; `treads`: `Act` (`loud`), `ACTS`, `loud`, `tread`; `worn`: `cloth`, `gear`, `brush`, `Breath` (`new`, `length`, `fill`).

Door sum: `dedd5f1f`

## In and out

In: a ground (`foley::Ground`), an act, a seed. Out: a `Take`, which the mixer plays as any made sound (`Gen::Take`, `Gen::Breath`). `events::body` says which take each thing the body did has, how loud by its force; `events::brushed` a leg through what grows; `events::stride` a whole step, for a tool or a measure where no body says what its feet do.

## How it is built

A step is the weight coming down, a dull thud, then what is under it giving way as the load comes on. Loose ground is all in the second, hard ground in the first. A `Take` holds a few things struck, up to four rubs (noise between two pitches, along a shape, catching and slipping) and up to four showers of grains: stones each at its own note, stems, bubbles, chips. The grains are drawn one by one as it plays, few loud and many faint, up to 22 at once: nothing is prepared, no step is heard twice, and none of it asks for memory.

The figures are the web game's (`web/src/lib/ambience/foleySounds.ts`), which prepared some seven takes of each on a loop. What is new here is that they are live, and come from where the foot is.

**Levels**: every ground and act is first brought to one level (`EVEN`, measured), then given its own: moss 7 dB under packed soil, gravel 4 over; a run some 7 dB over a walk. A soft step has no edge.

**By the walker's own feet** (`desk/src/heard.rs` `body_heard`): the world moves by fixed beats, sometimes two to a picture, so what the body did is numbered as it is done (`Walking::did`), and each is heard once. Whether a foot is on the land or on what stands on it (a boulder, the gate's steps) is told by who walks (`walking.rs` `Done`: what holds it there against the land there, not the foot's own height, which is its toes'), not reckoned from the view's height: seen from behind, every step up a slope was on rock. Cloth, gear and grass are left out where fewer than seven voices are free; no breath is heard under the sea.

## What is modular

A new ground: a `Ground` in `foley.rs`, its recipe in `treads.rs`, its level in `loud`, its row of `EVEN` (printed by the test below). Which cover has which: `sound::covers`.

## What must hold

- Every ground and act is as loud as the others before its own level is given: `each_ground_and_act_is_as_loud`.
- No step twice alike, none begins or ends with a click: `no_step_is_heard_twice_alike_and_each_begins_and_ends_with_no_click`.
- Hard ground is struck, loose ground gives way: `hard_ground_is_struck_and_loose_ground_gives_way`.
- What is done in two beats of one picture is all heard, and once: `what_he_did_in_two_beats_of_one_picture_is_all_told_and_once`.
- No step is without a voice where much is heard: `no_step_is_lost_where_much_is_heard`.
- A foot is heard on what it stands on: `a_foot_is_heard_on_what_it_stands_on`.

## Why so

The owner, 2026-12-24: "redo a pass to improve how the current ones sounds". Before, a step was one burst of noise each 0.75 m, at the ear: five a second at a run, where legs make three. The web game's had been worked at with the owner; bringing them over beat inventing others.

## Cost

A step costs while it sounds, some 0.3 s. Not timed alone.

## State

Works: in open copies on gravel, snow, wet leaves and the jumper's floor (2026-12-24), one footfall each 0.36 s at a run and 0.27 at a sprint. **Not yet heard by the owner.** Not done: rain's wet on hard ground (the web's `film`), which waits for the weather; hands and knees, which wait for climbing; a voice in an effort.

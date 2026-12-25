# The jumper heard

## Job

The puddle jumper's sounds: its hum and its pods' drive, its turbines winding, the air torn over its hull, its cabin's own air; and what is heard of it once: its power up and down, its pods out and in, its ramp, its lamps. From its cabin (sat or on foot), from behind it as one flies it seen from outside, and from the ground beside it; how fast and how hard it goes told by ear.
**Not its job**: how it flies, strains and is pressed on ([play](play.md), [the feel of speed](the-feel-of-speed.md)); its walls to the rest of the world's sounds, its voices' places and levels ([what is heard](what-is-heard.md)).

## Owns

- `sound/src/craft.rs`: what lasts, as it is heard; what is heard once, and when
- `sound/src/craft/made.rs`: its recordings, made as the game starts
- `sound/tests/craft.rs`
- `desk/src/heard/ship.rs`: the ship flown read into it, each frame

**Door**: `craft`: `Engine` (`new`, `as_it_is`, `fill`; its fields `strain`, `press`, `up`, `pods`, `moves`, `open`), `Shot` (`told`, `from_within`), `Does` (`heard`), `THROUGH_WALLS`, `MADE`, `recording`. What tells it: `events::Jumper` (`set`, `more`, `does`, `mode`, `gone`), `JumperNow`, `More`, in [what is heard](what-is-heard.md).

Door sum: `c019a7b5`

## In and out

Each frame desk says where it is, how far its engine is wound up, how hard it strains and is pressed on (`JumperNow`), which way its left and its nose are, how far its pods and its ramp are out and how much it moves about in hover (`More`), and what of it is on or on its way (`Does`). Out: two lasting voices, one a side, each a point in the mixer, and one or two voices for what is heard once.

## How it is built

**What it is made of** (`made.txt`, from the web's `lib/ambience/craftMade.ts`): the notes and the noise measured in the show and in the owner's reference, as the web's app made them; no recording. Hum and drive last 5.9 s, their two sides drawn from the same notes with other phases, each note wandering a little: no seam, and never the same in both ears. They are played some thousandths apart in pitch, so that they turn slowly round one. Made at the start of the game on the threads that read the recordings (0.5 s of one thread; all of them read and made in 0.33 s, 2026-12-24).

**How it follows the ship** (`Engine::fill`, each value eased): its pitch climbs as its power comes up; its hum sinks as its pods go out and its drive comes up; coasting, its drive falls to a fifth however fast it goes; pushed, it labours, some twenty beats a second. The air over its hull goes by how hard it presses, in gusts.

**From inside**: its walls keep most over 1 kHz out (to 6 kHz with its ramp down), one is between its two sides, its cabin's air is round one; the world outside is kept out, 20 dB and its highs, 5 with its ramp down. In space its engine is heard through its body. **From outside**: all of it, from where it is, its two sides apart by its own width; followed by who flies it, by a level of its own (`FOLLOWED` in `events.rs`). At a change of view it goes on as it was.

**What is heard once** (`Shot`): its power and its pods from both its sides at once, its ramp from aft and never muffled aboard, its lamps from over one, aft then fore, then its sides, then its dashboard, each a row of small clicks and hums as they light.

**No room of its own put on it**: each of its two sides is heard from where it is, as it is, and nothing widens it; outside, the place it is in sends it back as it does the rest. On 2026-12-25 the owner found it "a bit too "reverby", sound tincanny": its width and its air had been made by short delays, which ring; its cabin's own air was all in the middle pitches, as in a tin, and is now low (90 to 700 Hz); its whine, a near note, is a breath now, and half as loud.

## What is modular

Another sound of it: a line in `made.txt` (or notes in `made.rs`), a `Shot` with its row, its level aboard and its place, and what sets it off in `Does::heard`. How far its walls muffle: `WALLS`, `OPEN`, `HULL`. How loud it is aboard and beside it: the rows `cabin`, `engine` and `jumper's …` of `TABLE`.

## What must hold

- Each is made whole, its two sides unlike: `each_of_its_sounds_is_made_whole_and_unlike_from_its_two_sides`; what lasts has no seam and does not come back: `what_lasts_has_no_seam_and_does_not_come_back`.
- Wide from its seat, whole from outside, heard in space: `it_is_wide_from_its_seat_and_whole_from_outside_it_in_space_too`.
- Heard once as it does each thing: `it_is_heard_once_as_it_does_each_thing`; from the cabin too: `its_moments_are_heard_from_the_cabin`.
- No start again at a change of view: `it_goes_on_from_one_view_to_the_other`.
- Its speed is told by ear: `the_jumper_s_speed_is_told_by_ear` ([what is heard](what-is-heard.md)).
- What is over is let go: `what_is_over_is_let_go`.

## Why so

The owner, 2026-12-24: "Jumper sounds will need improvement too"; and of the web's, 2026-12: that it should sound all the time, muffled in the cockpit and whole outside. One place in the middle was why it sounded shut in: the two ears heard the same (alike 1.0; now 0.3 hovering, 0.5 flown hard, 0.7 from behind it).

## Cost

[The sound mixer](the-sound-mixer.md#cost) has its two voices' cost. 4 MB of memory for what is made.

## State

Works; tried in an open copy (2026-12-24, world 3000: sat in it, powered, hovering, its pods out, at 1490 km/h from inside and from behind), measured from what it sends out: -33 dB hovering, -25 at that speed. Heard by the owner on 2026-12-25: "nice, but a bit too "reverby""; mended since, not heard again. The door between its two rooms makes no sound.

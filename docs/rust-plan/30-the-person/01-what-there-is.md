# The person, 1: what there is today

Part of [the person made anew](../30-the-person.md). Read in the code on 2026-12-27 **[C]** and in our pages **[D]**. Nothing was looked at in the game.

## What he is

| | Today | Where |
|---|---|---|
| **The models** | A man and a woman (1.68 m), in olive fatigues, vest, boots, cap, pack: made by our own code from distance fields, in flat tones, no picture laid on them. Some 14,000 corners, 28,000 triangles; 167 and 160 KB packed | [C] `web/src/assets/characters/*.pack`; [D] [character-plan/02](../../character-plan/02-phase-4-better-people-done-2026-12-07-fo.md) |
| **Who made them** | `web/src/tuner/people/`, run by `web/scripts/people.ts`: the web game's tree. The Rust game reads their files as they are (`include_bytes!`) | [C] `desk/src/personed.rs` `MODEL`, `MOTION` |
| **His bones** | 28, by the standard names (hips to head, and a side's shoulder, arm, hand, leg, foot, toes). **A hand is three bones**: thumb, fingers, fingertips: a mitten. No bone in his face. 41 joints with his straps and hair; the card holds 72 a model | [C] `forms/src/person/skeleton.rs`, `model.rs` `MOST_JOINTS` |
| **His parts** | Named pieces of his mesh (jacket, boots...): they can be told apart, none is changed or left out today | [C] `model.rs` `Part` |
| **Only the man** is in the program. The woman's files are there, with no way to choose her | [C] `personed.rs`; [D] [the person](../../../rust/docs/systems/the-person.md), "What is modular" |

## How he moves

| | Today | Where |
|---|---|---|
| **The rules** | Walk 1.5 m/s, run 3.8, sprint 6.2, crouched 0.95. He is at his speed in a third of a second (14 m/s²), stops at 15, turns back at 20. A jump leaves at 4.65 m/s: 1.1 m high on the Earth, by each world's pull. A press 0.12 s early or 0.09 s late still jumps. Steps of 0.22 m are walked up | [C] `sim/src/foot.rs` `MOVES`, `EARLY`, `LATE`, `STEP` |
| **He faces the way he goes.** No sidestep, no walking backwards: asked to go left, he turns left | [C] `foot.rs` `faced` |
| **Slopes** slow him, up and down; too steep, no sprint | [C] `sim/src/rig/speeds.rs` `on_slope`, `too_steep` |
| **His body** | Walks, jogs, sprints, starts, stops and turns as people were recorded (Carnegie Mellon's for her, Ohio State's Male 2 for him): some 7,500 moments at 30 a second, the nearest picked ten times a second. A foot down stays down | [C] `sim/src/person/`; [D] character-plan/02 |
| **By formula still** | Standing, steps, the edges of slopes, crouching, jumps, landings; sitting in the jumper | [D] [backlog 04](../../backlog/04-from-the-older-sessions.md); [C] `person/holds.rs`, `sim/src/seated.rs` |
| **Over the walk** | Breath, tiredness, six things his hands do when he stands, his pack and hair swinging, hands kept out of walls | [C] `person/gestures.rs`, `springs.rs`, `body/finish.rs` |
| **Not there** | Climbing up or over anything (the web game had it; "Play in 3D never asks it"), ladders, swimming (he walks on the bed), the cold's and the wind's gestures, a sharp turn back recorded, looking round as he walks, stumbling, falling | [D] the person's page, "State"; backlog 04 |

## How he is seen and played

| | Today | Where |
|---|---|---|
| **Four views**, V: near, middle, far behind him, and through his eyes (the first) | [C] `sim/src/rig.rs` `View::ALL` |
| **Through his eyes he has no body.** Nothing of him is drawn: no hands, no legs; only his shadow | [C] `sim/src/person/told.rs` `shown`: `!eyes` |
| **The view** | 91.5 degrees wide at first, a setting; it moves with his head at 0.75, and one setting, "motion", quiets that and the jumper's sway together | [C] `ui/src/settings.rs` `WIDE`, `motion`; `desk/src/walking.rs` `HEAD_BOB` |
| **Keys** | W A S D, Shift sprints, Left Alt walks, Space jumps, C crouches; F uses, V the view, T the flashlight, M the map. All bound as one likes: the eight of walking, and the game's own keys beside them. A controller does all of it | [C] `sim/src/binds.rs` `FootKeys`; `ui/src/controls.rs` `own` |
| **Using things** | F, on what one looks at: the jumper's ramp, door and seats; the Tel'tak's doors; the DHD (F held frees the cursor over its dial). The corner says what F would do | [C] `desk/src/boarding.rs` `looked_at`, `says`; `sim/src/dhd_use.rs`; `desk/src/hinted.rs` |
| **Each thing its own way.** The jumper's parts, the DHD and the Tel'tak each have their own code for being looked at and used: nothing is shared | [C] the same |
| **His hand** never goes to what he uses | [C] `desk/src/dhd_hand.rs` moves a pointer, no arm |
| **Things carried** | One: the flashlight on his chest. No hands holding anything, nothing picked up, put away or kept | [C] `sim/src/torch.rs` `ON_BODY` |
| **His state** | He tires and breathes. Nothing hurts him: no fall, no cold, no airless world, no death found in the Rust game's rules | [C] searched `sim/src` |
| **Others** | One person is given to the card. [Playing together](../23-playing-together.md) plans a list of them, each sent as his mover alone, some 30 bytes | [D] plan 23 |

## What he costs

No figure a frame is in our pages [D: plan 23, part 5]. What is known: 28,000 triangles; 41 joints of 12 numbers told to the card a frame; a search among 7,500 moments ten times a second; his files read once a run in 0.6 s; by a gate the whole pass of things, him in it, took 0.41 ms without its grass [D: `rust/docs/systems/grass.md`, 2026-12-22]. **The first step measures him**, alone and as eight.

## The faults, the largest first

By reading, and by what the owner asked: nobody looked at him for this.

1. **No body through one's own eyes**, the view one starts in: no hands on what one uses, nothing when one looks down.
2. **Hands that are mittens and a face with nothing in it.** They are what one sees most of a person from near, and in one's own view.
3. **Nothing can be held, carried or picked up.**
4. **Using things has no one way**: each new thing would be written from nothing.
5. **He cannot get up on anything**, and many moves are formulas.
6. **No sidestep and no step back**, which a body seen through its own eyes cannot do without (part 3).
7. **The woman cannot be chosen; no other face, build or skin.**
8. **Nothing of a world touches him**: its cold, its thin air, a fall.
9. **Those who make him live in the web game's tree.**

## Pages found behind the code

- [CHARACTER_PLAN](../../CHARACTER_PLAN.md) and its parts tell the web game's character: climbing, prints, other players, the kawoosh that kills. Of those the Rust game has the prints alone.
- [The person](../../../rust/docs/systems/the-person.md) says "41 joints" where his skeleton is 28 bones: both are true (13 are straps and hair), the page does not say so. It still says "Not yet: compared with today's picture of him", which the owner's rule of 2026-12-26 ended.

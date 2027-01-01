# One destination

## Job

Where the player goes, one place at a time and at any depth: a system, a body, a spot of its ground, the gate, a ship, one of one's marks. It is set on any card of the star map, in the address book or in a ship's list;
from it and from how one travels, the way there is worked out each frame, a few legs, and the leg in hand is told by what already tells such a thing: the compass on foot, a ship's glass, the DHD's lit symbols.
**Not its job**: a line, a path or a light laid on the land (the owner took one off, 2026-12-23; "Yes, use the compass, no column of light", 2026-12-29); flying a ship there ([the arrival](the-arrival.md)); dialling
([the gate dialled](the-gate-dialled.md)); keeping it in its file ([one's own places](ones-own-places.md)).

## Owns

- `sim/src/way.rs`
- `desk/src/placed/destined.rs`
- `desk/src/placed/destined/*`
- `ui/src/map/going.rs`
- `desk/tests/by_the_gate/places.rs`: that a spot picked is on its ground

**Door**: `sim::way`: `To` (`new`, `same`, `line`, `read`), `What`, `way` (from a `From`, a `By`, a `Route`) and the `Way` it gives (`legs`, `first`, `goal`, `there`, `no`, `one_way`), `Leg`, `Goal`, `No`;
`desk::placed::destined`: `Destined` (`at`, `way`, `came`), `Aimed`, `Flown::goes`, `goes_to_system`; `ui::going`: `Going` (told to the screens), `Sign` (what a place is shown by), `speaks`, `in_corner`.

Door sum: `14ba32a5`

## In and out

In: the store's `to`; where one is, on which body, by what one travels (`fits`: whether the ship goes through a gate), how far the gate is, whether it is open and to where, the route in its book; what the screens and a
ship's list ask (`Placing::Go`, `go::Marks::Go` and `Came`). Out: the address lit on the DHD (`Dialled::lights`), what a ship's list has picked (`go::State::goes_to`), the compass's `Pointed`, the card's legs and the
corner's line, a short tone as one comes there.

## How it is built

- **The destination is kept whole; only the leg in hand changes.** A spot on another world is a walk to the gate, an address, the gate, then a walk again: through the gate, it is on the compass as one steps out.
  It is a line of `places.txt`, so it is there again at the next start.
- **The way is worked out anew each frame** from where one is (`Destined::step`), not kept: nothing has to be told of boarding a ship or stepping out of one. The route in the book (`destined/routed.rs`) is looked up once for two systems, the
  spot's place on the ground once a world. How high it is comes from the whole map at first, then is read off the ground there by a job (`OwnPlaces::grounded`): the map's cells are
  kilometres wide, and a glacier was marked 1,480 m inside its mountain, where no ship could be brought (ticket 282).
- **How far** is from one's feet, or the ship one flies (`stands_at`), never from the eye: that goes up and about with the ground's map.
- **On foot** the compass points at where the leg goes: the gate, the ship to take, the place; by its own sign, how far, an arrow if it is higher or lower by some metres and by a twentieth of how far it is.
- **In a ship** its own list has it picked (`destined/listed.rs`). What no row of the list is (another world's ship, a mark too far to be among the nearest) is `Of::Spot`. A place on another body is that body till one is in its air. A key picks what the ship's nose points at (`destined/ahead.rs`, `binds::AHEAD`, R; the owner, 2027-01-01), by the ship's own place and nose, not the eye's. What it would pick is marked more than the rest each frame (`Flown::ahead_told`, `Places::points`).
- **On the gate's ring** its symbols glow only where the DHD does not work, which is nowhere yet ([the gate drawn](the-gate-drawn.md)): `Dialled::called`.
- **On the DHD** the address is lit while one goes to another system and the gate is not open; a symbol off it puts it out for that dialling alone, but one the gate does not take (pressed twice, or too soon: ticket 248).
- **It lets go** on foot 10 m from it (300 m from a sight's middle, a whole lake or a mountain), in a ship as its list has it (60 and 300 m), and only once one has been twice as far; a mark taken off lets it go too.
- **The corner** says the leg in hand for 8 s as it begins; an address with its symbols (`Symbols`, with the seed of the world they are dialled from, for its point of origin), ticked off as they are dialled, and once begun it stays till the gate has them all: on foot, or where there is no way; on a walk of more than 20 km, one's ship on that world and how far it is.

## What is modular

A thing to go to: a variant of `What`, its line in `To::line` and `read`, its place in `Destined::aimed`, its `Sign`. A leg: a variant of `Leg`, where `way` gives it, its icon, words and figure in `going.rs`.

## What must hold

- Every row of the plan's table gives its legs: `the_table_of_the_ways`; a place on another world, leg by leg down to none: `a_place_nested_deep_is_reached_leg_by_leg`.
- It is written and read the same: `a_destination_is_written_and_read`; a mark taken off lets it go: `a_destination_goes_with_its_mark`.
- What is gone to is what the ship's list has picked: `where_one_goes_is_what_is_picked`. What the nose points at is chosen, what stands on a planet before it: `what_the_nose_points_at_is_chosen`.
- The compass has it while one goes there, and not after: `where_one_goes_is_on_the_compass`; higher or lower once it is so: `higher_or_lower_is_said_once_it_is_so`.
- A spot picked is on the ground really there, not on the coarse map's: `a_place_high_in_the_mountains_is_on_its_ground`.
- An address begun stays in the corner: `an_address_begun_stays_in_the_corner`.
- One figure a leg: `a_leg_has_one_figure`; the icons in their box: `the_icons_keep_in_their_box`.

## Why so

- One destination and not a list: the owner's plan ([part 4](../../../docs/rust-plan/31-the-maps/04-one-destination.md)). Until 2026-12-29 the address lit, the ship's pick and the gate on the compass were three things,
  and all three were forgotten at the gate.
- On foot the compass alone, with no mark in the view: the owner's answer to the plan's question.

## Cost

A few sums a frame, no memory asked for but as it changes: a frame at a ship's controls asks for none.

## State

Not told: how far the legs after the one in hand are, on a world one is not on; the hour on another world. A ship too big for the gate is told so: jumps are not in the game.

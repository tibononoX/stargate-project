# The air in a ship's rooms

## Job

Each room of a ship as one body of air: how much of each gas, how warm; what goes through its hatch and its doors, as they open; the ship making its own again; and the ear told which room it is in. The groundwork of [plan 16, part 9](../../../docs/rust-plan/16-flying-better/09-the-air-in-a-ship.md).
**Not its job**: a world's own air ([sky and air](sky-and-air.md), `sim/src/air.rs`); how a hatch or a door goes ([play](play.md)); how an air carries a sound ([the ways to the ear](the-ways-to-the-ear.md)); what the ship itself sounds of ([the ships heard](the-jumper-heard.md)).

## Owns

- `sim/src/airs.rs`, `sim/src/airs/tests.rs`: the rule: rooms, openings, the flow between them
- `sound/tests/rooms.rs`: the ear in a room with its own air

The air outside each ship, its rooms' carried on, what the ear is told: `desk/src/airs.rs`, of [a world flown over](a-world-flown-over.md).

**Door**: `sim::airs::{Airs, Room, Hole, Gas, Held, thin, KEPT, VOID}`, `Held::{settles, empties}`; a ship's own, `Plan::{airs, air_at, aft, room_of}`; `Boarding::{airs, sends, waiting, warning}`, `Who::out`; `Hearing::in_air`, `Jumper::leaks`, `More::behind`.

Door sum: `dcd7e4a1`

## In and out

In, each beat, for every ship there is, the one at hand and those that stand by: how far its hatch and its door are on their way, the world's air at its height (none in space; under water nothing goes in or out), whether its power is held off. Out: each room's air, what goes through each opening, kg/s. To the ear, each frame: its room's air, how open the way outside is, what rushes, how much of a shut door is before the hatch.

## How it is built

**A room** (`Gas`) is so many moles of each gas a cubic metre, and a warmth: its pressure, its density, how fast sound goes in it all come of those.
**An opening** (`Hole`) lets air through by the flow through a hole: at the speed of sound where the one side has less than some half of the other's pressure, slower as they come near. How much goes in a beat is never past what would make the two as one (`through`), so it holds however wide the hole and long the beat, with no smaller steps. With as much on either side, the two mix slowly (0.15 m/s each way): a ramp left down gives the room the world's air in a minute or two.
**The ship's own air** is the Earth's at its sea, 20 °C. It is made again in a room that nothing opens on the outside, by two thirds in 15 s, too much of it let out as well; not with its power held off.
**Too thin** (`thin`): from under 540 hPa to 300, where one faints. Before an opening is opened it is known what each room would come to (`settles`): the outside's pressure where there is a way there, else one for all that are open to each other. A room one lives in that would come under 300 hPa (`empties`) has the opening asked for twice (`Boarding::sends`, from the page, a key or the use key), its rooms named and striped on [the ship's screen](the-ships-own-screen.md).
**The ear** goes by the air of the room it is in: one's steps, and all that the ship does, heard aboard. What is outside comes by the world's air, then the hull, then the room's. In less than half the Earth's air what the ship does comes more and more through its floor, dull; with none that is all there is. The hatch heard from the next room, the door shut, is 14 dB quieter and dull. Outside, the air thins with height for all that is heard there.
**The rush** (`sound/src/craft/leak.rs`): its level by how much goes, its pitch by how wide the opening is.

## What is modular

A ship's rooms and openings: two lists in its `PLAN`, in its own file, held to its model by `each_ships_are_as_its_model_has_them`. A base's: an `Airs` of its own. Another gas needs nothing. More than four rooms, or openings: `ROOMS`, `HOLES`.

## What must hold

- Nothing is lost between rooms, which come to one pressure: `nothing_is_lost_and_two_rooms_come_to_one_pressure`; a shut door holds: `a_shut_door_holds`; never under nothing, nor past what is outside: `it_never_goes_past`.
- A room empties as fast as its hole lets it: `a_room_empties_as_fast_as_the_hole_lets_it`.
- A world's air comes in, the ship makes its own again: `a_worlds_air_comes_in_and_the_ship_makes_its_own_again`; under water it keeps its air: `under_water_it_keeps_its_air`.
- It is known before which rooms an opening would empty, and that is what then comes: `it_is_known_which_rooms_a_door_would_empty`; it is asked for twice, in every ship: `what_would_empty_a_room_is_asked_for_twice`.
- In a room of ordinary air all is heard as ever: `a_room_with_the_earths_air_is_heard_as_ever`; emptied, only what comes through the floor: `a_room_emptied_leaves_what_comes_through_the_floor`; what is outside needs both airs: `what_is_outside_comes_by_the_air_of_both`; a shut door muffles the hatch: `a_shut_door_muffles_the_hatch`; the rush is heard while there is air to carry it: `air_is_heard_to_rush_out`.

## Why so

The owner, 2026-12-28: "Do you think you can simulate a per-room atmosphere? Pressure etc, influencing sound travel for example? And death for later features? Could be a good groundwork". One body a room, not a flow drawn through it: a room of ten cubic metres is one pressure within some hundredths of a second.

## Cost

Some tens of sums a beat a ship; no memory asked for. Not timed.

## State

Written on 2026-12-28: the rule and what is heard, tried in space in both ships (the hatch open: that room empty in a second or two, the one behind a shut door as it was; shut again, half its air back in ten seconds). Seen on the ship's own screen since that night. Nothing of it is felt yet, and no one breathes it.

# 16, part 9: the air in a ship's rooms

Part of [16. Flying better](../16-flying-better.md). **The owner's idea, 2026-12-28, begun the same evening on the owner's word ("Start it"): steps 1 and 2, the groundwork; the steps after them wait for another.** "Do you think you can simulate a per-room atmosphere? Pressure etc, influencing sound travel for example? And death for later features? Could be a good groundwork".

Yes: a room's air is one body of it, the same everywhere in the room, and an opening is a hole it goes through. That is some tens of sums a beat for a whole ship, nothing to draw, and it stays true from a calm landing to a ramp opened in orbit.

## What there is already

- **The rooms and their openings**: each ship's rooms, and how far its door and its hatch are open at each moment (`sim/src/rooms.rs`, `Doors::open`); the ship's own state and its screen ([part 8](08-engineering.md)), a ship's `PLAN` in its own file.
- **The air outside**: each world's pressure at the ground and its gases (`rules/src/environment/air.rs`), thinner with height (`sim/src/air.rs`, `pressure_at`), none in space.
- **The sound's side**: the ear is in an air (`sound/src/place.rs`, `Air`), how thick it is sets how loud and how far a sound carries, and with none only one's own body is heard. Till then it was told the world's air at its ground, never a room's, nor thinner with height (`desk/src/round.rs`, `There::of`).

## How it would go

**A room** has its volume, its pressure, its warmth and its gases (as a world's). **An opening** joins two rooms, or a room and outside, so wide as its door is open now. Each beat, air goes from the higher pressure to the lower by the flow through a hole: as fast as sound there at the most, slower as the two come near. What leaves one room comes into the other, so nothing is lost or made.

What that gives for the jumper (its aft cabin 9.9 m³ and its cockpit 10.9 by its model, a hole letting 0.65 of its size through), the cabin door shut:

| Opened on the void | Size | The room down to a third of its air |
|---|---|---|
| A hole a finger wide | 1 cm² | 13 min |
| The ramp, as it begins to open | 200 cm² | 4 s |
| The ramp, 10 cm open | 0.4 m² | 0.2 s |

So the cabin door shut is what keeps the cockpit's air: the first thing a player would learn of it.

**The ship's air** is let in or made again by the ship itself while its power is up; its power off, it keeps what it has.

## The steps

1. **The rule**, done on 2026-12-28 (`sim/src/airs.rs`; [its page](../../../rust/docs/systems/the-air-in-a-ship.md)): rooms, openings, the flow; each ship's volumes and what each door joins in its `PLAN`. Held by tests: nothing lost, two rooms come to the same pressure, a shut door holds, never under nothing however wide the hole. Made for any place with rooms, a base as well as a ship.
2. **Heard**, done the same day (`sound/src/score/shut.rs`, `sound/src/craft/leak.rs`, `desk/src/airs.rs`): the ear in its own room's air; a sound from another room through the door between them, or its wall; as a room empties, all of it fades till only what comes through the floor and one's own body is left; the rush of it. With "Game - Sound".
3. **Seen**: on the Ship screen's map, a room losing its air says so, its pressure beside it; a warning before a door is opened on the void, in place of today's bare "again".
4. **Felt**: drawn towards the opening while it empties; the mist that forms in air so suddenly thin.
5. **Later, the owner's to decide**: what one breathes. Too little oxygen, too much of another gas, too little pressure: the sight narrows, then one falls. How long one stays awake by the pressure, from a source named then; what dying does in the game (taken up again at the gate, in the ship) is a choice to be made first.

What step 3 needs: each room's air is `Boarding::airs` (`Held::rooms`, `Gas::hpa`; what goes through each opening, `goes`), its rooms' names and which openings it has `Plan::airs`; the map is `rust/desk/src/displays/deck.rs`, the "again" before a door is in the same list.

Steps 1 and 2 are the groundwork and stand by themselves. Nothing changes for one who keeps the doors shut.

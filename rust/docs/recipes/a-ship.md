# Another ship

What is a ship's own is told in one file, its `Spec` (`sim/src/craft/<ship>.rs`); all that flies, walks in, draws or shows a ship asks that by the craft its body is of (`ship::Body::craft`), and never which ship it is (the owner, 2026-12-27: "Make the spaceships coding modular, we'll add more ships in the future so make it with scaling in mind"). `craft/jumper.rs` is the shortest to look at, `craft/teltak.rs` one with rooms.

1. Its model: `forms/src/<ship>.rs`, a level of detail in, a `forms::jumper::hull::Jumper` out, nose +z, port +x ([the Tel'tak's](../systems/the-teltak.md)): what never moves is its `fore`, what does its `moved`, by a `Moves` of its own. Its paints: numbers in `mesh::mat`, their lines in `draw/shaders/teltak.wgsl`'s way.
2. Its file, `sim/src/craft/<ship>.rs`: its name; its numbers in flight (the jumper's, `..FLIGHT`, with what differs; whether it keeps off the ground at first, `avoids`, kept with the player's settings as `avoids_<ship>`, `ui/src/settings.rs`); its size, its feet, its weight's place, its hull as balls; where it is parked by a gate; its seats, the ones it is flown from with a pilot in their name; the pilot's eyes; its headlight.
3. Its name in `Craft` and in `ALL` (`sim/src/craft.rs`). `each_ship_is_told_whole` then says what does not hold together, or whom it stands in.
4. If it is walked in: its `Rooms`: what is solid of them, the floor under a place, their ceiling and walls, its hatch, what slides from before it, and its door ([the Tel'tak's](../systems/the-teltak.md), "What is solid of it"). A ship without them is not entered.
5. What it is by its feel: `cargo test --profile live -p sim --test heavy` tells each ship's speeds, turns and landing side by side; its own lines there.
6. Seen: in the Model Viewer (`ascended/src/models/shown.rs`), then in an open copy, `be "in the <ship>'s pilot's seat"` ([driving one](driving-an-open-copy.md)).
7. Nothing for its ID, nor for where it is kept: each gate has one of every craft of `ALL`, each its own (`sim::craft::ShipId`, `desk/src/fleet.rs`). Whether it fits through the gate is told by its width (`sim::flown_through::goes_in`).
8. A page of its own, or its line under [the Tel'tak](../systems/the-teltak.md)'s "Owns"; what every ship shares stays [play](../systems/play.md)'s ([a system](a-system.md)).

# The world one goes to, ready before one is there

Part of [16. Flying better](../16-flying-better.md). **Asked by the owner on 2026-12-30**, of the free camera, whose world aimed at is made before any other: "This should be the case when going there by ship too, have Game - Spaceships look into it. The way we prioritize load etc, with the goal of making it seamless should be the same in a ship or in freecam. And include neighboring bodies like moons etc". The free camera's own plan is [32](../32-the-free-camera.md), by Tool - Ascended Editor.

## What there is

- `rust/sim/src/near.rs` says which worlds are made ahead (`worlds_near`), and in what order (`worlds_wanted`); `rust/desk/src/switching.rs` (`near_now`, `others`) has them made. One at a time, four held at the most beside one's own, three with a scene on the card: up to 1.6 GB of its memory at 2560 x 1440.
- A ship tells nobody where it goes: a planet is made only within 3,000 of its radii, a moon within three of its spheres of pull, the ship heading for it. In a cruise that is the last moments before one is there.
- The free camera tells what it points at while it goes ahead: that one is made first, however far.
- Moons are made only as one nears each: never because one goes to their planet.

## How it is to be

One rule for the ship and the camera, in `near.rs`; only who says where one goes differs:

- **By ship**: the destination set on its list, if it is in this system: from the moment it is set. With none, what its nose points at in space, once held on it for a second: turning past a world makes nothing begin, nor anything half made be let go of.
- **By the camera**: what it points at, as now.

The order, the first of these not made yet being the one that is made:

1. the world gone to;
2. one so near that it is about to take the ship, whatever is aimed at;
3. once the first is whole, its neighbours: a planet's moons; of a moon, its planet and the other moons; two at the most, the largest as seen from the world gone to. A giant with no ground has nothing to be made: its moons are then first;
4. the others, as now, by how near they are; the last, out in space with nothing gone to, the neighbours of one's own world (added as it was built: once arrived, the planet's moons go on being made), kept while one is in a ship.

Held and drawn as many as now, so no more of the card's memory at the most.

## The steps

1. **Built 2026-12-30.** The rule in `sim/src/near.rs`, with its tests: the order; no neighbour before the world gone to is whole; a giant's moons; nothing let go of by a nose that sweeps past.
2. **Built 2026-12-30.** The ship's destination and its nose told in `near_now`; the camera by the same way.
3. Flown in an open copy: to a planet with moons and to a moon, by the list and by the nose, in a ship and by the camera: when each world is whole, against when one is there.
4. The long frames met on the way ("the card's orders written", told by Tool - Ascended Editor on 2026-12-30, in turns beside other jobs, so a hint alone: 0.8, 1.1 and 2.0 s in the first flight after shaders new to the card were merged; in a later build with none new, 0.7 s at the most, many of 0.1 to 0.35 s; its guess, programs made the first time, not checked): what they are, whether a copy played before has them, timed alone; mended if they are ours.

The free camera is in `rust-conversion` since 2026-12-30 (ca84b1eb0). Step 4's timing waits, as all do, till the owner lets the timings go.

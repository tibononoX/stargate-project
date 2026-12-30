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
3. **Flown 2026-12-30** (on turns beside other jobs, so no figures of time): by the camera to planet 3 of world 3000 and beside its small moon, ready while still beside world 3000; by the jumper's nose to the moon 4b; planet 5 and its moons ready from the list, in both ships. A small moon was never ready, its landing place looked for as finely as a planet's: mended (`world/src/tiles/finest.rs`). Not flown: the Tel'tak all the way to a moon (the same code). In an open copy: to a planet with moons and to a moon, by the list and by the nose, in a ship and by the camera: when each world is whole, against when one is there.
4. **Put off, 2026-12-30**, by the owner: "Don't work too much on optimization, just make sure the framework is good, we'll optimize later". What is known, for then, all of it from turns beside other jobs, so hints alone:
   - Done before it was put off: the shaders of the sort of world one is not on (with air, without) are made while one plays (`desk/src/kinds.rs`); out in space a world made ahead goes before the squares of the land one is by (`switching.rs` `others`).
   - With no shader kept (a first start after an update) those shaders take some two minutes to come, four at a time: gone to sooner than that, the first airless world comes late.
   - Long frames: up to 5.2 s, "sent to the card" or "shown", as a new world's scene is first drawn or just after its frame takes one; 2 to 4 s, "the card's orders written" and "the woods", in the first moments of a start. Their cause is not looked for. ascended-editor saw 0.8 to 2.0 s after shaders new to the card.
   - To be timed alone, with `--salt` for a card that has kept nothing, once the owner lets the timings go.

The free camera is in `rust-conversion` since 2026-12-30 (ca84b1eb0). Step 4's timing waits, as all do, till the owner lets the timings go.

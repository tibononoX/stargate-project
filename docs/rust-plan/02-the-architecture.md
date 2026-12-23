# 02. The architecture

Part of [RUST_PLAN](../RUST_PLAN.md). It binds every other part.

## The laws

Each is held by the compiler, a lint or a test, named in part 05; a law nothing holds is not one.

1. **No global that changes.** No `static mut`, no lazily filled static, no thread-local state. What a function needs comes in, what it makes goes out. (Since 2026-12-23, two files of `base` apart, for the page alone: whether a thread may wait, the memory it let go of. Nothing of the game's.)
2. **Crates use only those under them** (the table below). No cycle is possible between crates.
3. **No allocation, lock, file, compile or wait in a frame**, once a place is loaded. Buffers are sized at the start; what comes late is drawn coarser.
4. **A rule of the world is written once** (section "Rules once").
5. **What a player can touch is worked out by the processor alone**, by sums that give the same bits on every machine.
6. **The renderer reads the frame's packet and its own caches, nothing else.** It never asks the game, and the game never asks it.
7. **All that is on the card can be made again** from what the processor has: a card lost is a pause, not a crash.
8. **Every cache has a size, an owner and one policy**; every long job a priority and a way to be dropped.
9. **Data before objects**: arrays of plain values, by field where a loop reads one field; no tree of boxes, no dynamic dispatch in a loop that runs per thing.
10. **`unsafe` only in `base`, `draw` and the program's own crate**, each with its reason; forbidden elsewhere.
11. **No system without its page, none entered but by its door, no file or function past its length** (part 07).

## The crates

In `rust/`. The trial's `draw` and `desk` grow into the two of those names. Each line may use only those above it.

The table is the plan's; **what is there now** is [MAP](../../rust/docs/MAP.md)'s (looked at on 2026-12-23): all but `net` (playing together waits), `game` (its loop is in `desk`)
and `site` (the browser's session). Beside them came `today` (today's answers, for tests), `frames`, `ascended` and `overview` (programs of the owner's own).

| Crate | Holds | Knows nothing of |
|---|---|---|
| `base` | Vectors, the sums with fixed bits, hashes and streams, frames and positions, ids, tables, arenas, caches, the job pool, the profiler | the game |
| `make` | What runs as the others are built: the rules' generator, shaders joined by name, their structs, their tables. Added in phase 1: `world` and `draw` both need it, and neither may know the other's | the game, a card |
| `rules` | `packages/shared`'s part that 3D reads: a seed's planet, its system, calendar, palette, gate's machine | land, card |
| `world` | Map, plan, tiles, relief, water, climate, covers, what stands where; the rules' generated half | card, player |
| `forms` | Shapes made by code: trees, rocks, jumper, gate, DHD; their levels; their solids; the rig, its motion files | card, world |
| `packet` | The frame's packet: plain types alone | everything else |
| `sim` | The fixed beat: people, ships, gate, travel, cameras, what is used by hand, other players | card, sound device |
| `sound` | What is heard and how (score, ways, echoes); the mixer | card, window |
| `draw` | The renderer, its passes, its caches; `shaders/` | sim, window |
| `ui` | Menus, hints, HUD's and nav's pictures, the star map's layout: into lists of shapes and letters | card, window |
| `net` | The messages, their packing, the connection behind a trait | window |
| `game` | The whole: the loop, what to load next, sim to packet, settings, defaults | window, device |
| `desk` | Windows: window, keys, pads, raw HID, sound device, files | |
| `site` (later) | The browser: the same for WebAssembly | |
| `tools` | Benches, pictures, worlds' statistics, what is compared with today's game | never shipped |

**Not used**: an engine; an entity framework (kinds are few and known: tables by id do it, some 300 lines); a physics engine (the ground is a function and solids are few: ours fits; looked at again
if things are to pile up).

## A world is a value

```
System { seed, star, bodies: [Body], world: [Option<WorldId>] }
World  { facts, map, plan, tiles: Cache, places: Cache, forms: Arc<Forms>, look: WorldBlock }
Worlds { table: Table<World>, budget }          // several systems' at once
```

- Facts, map and plan never change once made, and are shared by `Arc`; only caches grow. All functions take `&World`.
- It is made in stages (`Facts`, `Mapped`, `Placed`, `Ready`), each its own type: what needs the plan cannot be called before there is one.
- A gate trip makes the other world while the tunnel is drawn, in the same program; a ship's trip the same. The limit becomes memory, not code.

## One position

```
Frame    = System(id) | Body(id) | Turning(id) | Ship(id) | Room(id)     // each with its place and turn in its parent, as a function of time
Pos      { frame: FrameId, p: DVec3 }        // 64-bit, metres
Motion   { pos, v: DVec3, q: DQuat, w: DVec3 }
Ground   { face: u8, cell: IVec2, in: Vec2 } // a place on a planet: whole numbers and what is left
```

- From one frame to another by one function over the frames' tree. Going from air to space is one change of frame, at one place in the code, with hysteresis.
- A planet's frame holds better than a hundredth of a micron at its ground; no moving origin in the game. Walking is on the ball, up is away from its middle: small moons need nothing more.
- A ship or a building is a frame: one walks in it as it turns.
- 32-bit only in the packet, from the eye. The land's shaders get cell and remainder, as today.

## Rules once

A rule of land, water, cover or placing is a WGSL module in `world/rules/`. The card uses it as it is. The processor uses Rust made from it as the crate builds.

- **Our own generator**, from naga's reading of WGSL (naga comes with wgpu): functions, structs, constants, branches, loops, 32-bit floats and whole numbers, vectors; buffers by a trait. Textures, derivatives and
  bindings are refused. Guessed 1,500 to 2,000 lines, made in some 1,100 (phase 1). Looked at first: `naga-rust` (does this, but early, without storage buffers), `rust-gpu` (its authors: not ready for production, a pinned nightly compiler).
- It makes each rule twice: one point at a time, and eight at a time (AVX2 here, four for WebAssembly), from the same text.
- **Its own sin, cos, exp, log, acos**, as polynomials in the rules' text: the card's built-in ones are each maker's own, and looser. To draw, the card takes its own in their place (`sums_card.wgsl`): written out they cost 1.2 ms more over a moon's craters, and
  the answers lie as near the processor's either way (phase 1).
- **Checked by itself**: every rule on 100,000 points, card against processor (part 05). The relief: 0.2 mm apart on average, 6.4 at most; a crater at the edge of its cell may go to one side or the other (one point in 100,000, 34 cm): what is touched is the processor's. Today that is a comparison by hand in a browser's console.
- Where 64 bits are needed (the map's plan, orbits), it is Rust alone and the card gets the result, never a second writing of it.

## What must be the same for every player

| | Made by | Same on every machine |
|---|---|---|
| Facts, map, plan; which plate, river, lake, crater, volcano | processor, 64-bit, our own functions | yes, to the bit |
| Tiles (to some 0.5 km) | processor, many at once, 8 points at a time | yes, to the bit |
| The ground stood on, trunks and stones in reach, doors, water's depth | processor, the generated rules | yes, to the bit |
| The land as drawn, grass, flowers, far trees | card, the same rules | to a hair: under 1 mm aimed at, as today |

- **What chooses is settled on the processor; the card only shapes between.** Near trees and stones drawn are the very list that stops the player, sent to the card; the far ones the card places itself.
- **Tiles on the processor are a bet**: 55 to 90 ms each in JavaScript today. Aim: 10 ms a core, eight cores. Missed, they go back to the card, the plan's choices still made here.
- The map's numbers are today's where the functions allow; a world may change once at the move (the owner's rule lets it).
- The server needs no land today. The day it does, it runs `world` as WebAssembly, not a third writing.

## A frame, and the threads

```
main     window, keys, pads -> a queue
frame    input -> sim beats (0..n at 1/120 s) -> what to load -> packet -> passes recorded -> sent
pool     (physical cores - 2, under normal priority) maps, tiles, forms, solids, sounds, voices' far echoes; and short loops of the frame itself
sound    the device's own call: takes orders from a ring, never waits
```

- One frame thread at first: today's page does its beat in 4 to 5 ms of JavaScript, and Rust's should take under 2. The packet allows recording on a second thread the day a measure asks for it.
- The view's turn is read again just before the packet is closed: the mouse shows in the same frame.
- **Jobs**: four priorities (this frame, under the feet, ahead, idle), cut into pieces of under 2 ms, dropped when no longer wanted. The pool leaves the computer usable (the owner, 2026-12-15).
- In a browser the same pool on workers with shared memory.

## Memory

- A frame's arena, emptied each frame. Tables with ids that tell when their thing is gone. Hot fields each in their array.
- **One `Cache`** for all that is made by place: tiles, land pieces, blocks of trees, pictures of trees, meshes, sounds. Slots fixed, the least useful let go first, `get` answers at once with the best there is
  (its parent meanwhile). Today each module has its own.
- **One director** decides what is wanted: from where the eye is, where it goes and how fast, it writes one list by usefulness; caches fill from it, so much a frame by measured cost. Land, trees, sound and the next world
  compete in one list, so flying fast cannot starve the ground underneath.
- Tiles packed: heights 32 bits, the other 19 numbers of a cell 16: some 185 KB for today's 350.

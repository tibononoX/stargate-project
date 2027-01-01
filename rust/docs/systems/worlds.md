# Worlds

## Job

Several worlds at once, each from what it is alone (a gate's seed, or another body of its system): made in stages beside the frame, its map's finer squares made round whoever looks at it, kept while they are of use; let go whole.
**Not its job**: what a stage works out (each its own page: [MAP](../MAP.md)); which worlds are wanted (who flies, who dials); anything on the card.

## Owns

- `world/src/worlds/*`
- `world/tests/worlds.rs`

**Door**: `view`: `Land`, `Panorama`, `View`, `score`, `PARTS`, `Rays` (`AHEAD`, `ROUND`: over how much one looks) (what one sees as one comes out of a gate, scored: [the gate's place](the-gates-place.md)), `Stand::Unturned` (a gate as its seed drew it, turned to nothing); `Worlds::keeper` (who keeps what takes its worlds' rules long, `Placed::kept`: [a world's load](a-worlds-load.md)); `Worlds::saved`, `Worlds::with_saved`, `Facts::saved` (what the Ascended Editor saved: [a world's numbers](a-worlds-numbers.md)); `Worlds` (`ask`, `ask_at`, `begins` and `begun` (what a world begins with, `Begun`, made on any thread, then asked for: `ask` does both at once, some ms), `find`, `again`: one made again beside itself, from what was saved since; `today_s`; `beat`, `get`, `let_go`; `pin`: squares held whatever the eye, a still view's, for the reference drawing: its finest level then not wanted round the eye, its coarser still, which its pieces are made from), `World` (`stage`, `placed`, `ready`, `squares`; a `Placed`'s `wind` and `clock`, and its `weather`, made only when asked: [the weather](weather-and-ground.md)), the stages `Facts` (`orbits`, `with_today_s_orbits`, `bodies_of`), `Mapped` (`square`: a square of its land, made once for all who read it, in lists lent to it; its `trees`: its species by kind; its `grass`: its kinds of grass, `numbers::grass`; its `mushrooms`, `numbers::fungi`; its `stones`, `numbers::stones`), `Placed` (`warmth`: its year's at a place and so high; its `ground_frame`: its ground laid on its ball in the star map, today's groundFrame.ts), `Eye`, `Squares` (`get`, `best`, `pin_room`: how many may be pinned, its room less its gate's and what its pieces wait for), and `Ground`: the ground under a way, `hold` (or `hold_for` a tile of things), then `bed`, `here`, `read`, `covers` (a place's covers as the grass on it reads them: `Covered`; with them how much of it is bare rock, `rock`, 0 to 1, and how high its hump stands there, `hump`, m), `bottoms` (eight at once: `Bottom`, its `bed` and how `deep` its water), `river` (the river nearest it and that one's number: what a walk along one goes by), `runs` (how that river runs there: `Runs`, its fall, speed, how far it has to go (`further`, round `FAR_ROUND`), its bend and which bank is the `inside`). `Here`: what the ground is there, its `river` with the rest, the nearest of the two its rules keep (`River`: how far off its middle, half its width; `away`, `flow`); `Ground::lent`: a reader of a map's ground, 8 MB, lent to who works a tile out while that lasts; the map keeps six and they go with it.

Door sum: `958177c1`

## In and out

In: which world (`Which`: [other worlds](other-worlds.md)), how soon, and where one stands on it if that is told (`Stand`: where its seed draws its gate; where one comes down; or where its gate is said to be, for a comparison with today's game; the finest relief, 1.9 km and under, is read in that stand's own frame, so a spot found from one stand is not there from another: in play it is always the gate's, `--at` moves it); each beat, the eyes on each world (`Eye`): their way from its middle in radii, the map's frame (`Globe::to_map`), how high, m, how far its levels reach, times their own. Out: at once its facts; some 0.5 s later its map, then its gate placed (`Placed`: all its rules are given, never changed, shared by `Arc`); then its squares, as they come.
`ask` answers none when there is no room for one more: let one go first; and where there is no such world to stand on. A stage that failed stays so (`Stage::Failed`), and the same world asked again is that one: let it go, then ask.
`Ground` is one reader's own (the feet's, a job's): a place as a way in the gate's frame; heights over the gate's ground, m, in 64 bits. Many places of one tile (`one_tile`) are read eight at a time: `beds`, `bottoms`. `hold` first, each time: false, a square is not there yet, and nothing may be read (`bed` and `here` would tell of where one was): whoever lands waits above it. It knows another world by its `Which`: two bodies of one seed are two.
`runs` is asked apart from `here`: it reads the river at seven places round the one asked for its bend, and only what lives by a river wants it. Its speed is Manning's, by its depth and its fall (`rules/runs.wgsl` `speedOf_`).

## How it is built

1. `ask`: facts now, the map asked of the pool. `beat` takes each stage as it is done and asks for the next. Each is a type: what needs the map cannot be called before there is one.
   Both stages share their loops out with whichever threads have nothing more needed to do (`Pool::asker_for`): by one alone until 2026-12-29.
2. `Placed::new` draws the gate's place, makes the finest squares under it, and sets the sea as far below as the gate's ground stands over it: the gate is at height 0 and nothing is levelled for it.
3. Each beat a world wants its gate's own squares always (one may come through), and round each eye every level that can be seen, as far as 34 of its own cells. A finer level's farthest comes after a coarser one's nearest, so that there is always land to stand in.
4. `Makers`: a few hands for all the worlds, each in a room of its own; the best square wanted by any world goes first. A square let go gives its room to the next.

## What is modular

More kept of a world by place: a `Cache` beside `squares`, filled by hands in the same way.

## What must hold

- Eight worlds are made at once from their seeds, each gate at 0: `a_gate_stands_at_nought`.
- Any seed's world is whole, its gate on its ground, its squares meeting: `any_seed_s_world_is_whole`.
- Worlds come and go, no more than there is room for, the one gone taking all its own with it: `worlds_come_and_go`.
- Squares are asked for where the pool has no threads too (a page), eight at a time: `squares_are_asked_for_with_no_threads_too`. Until 2026-12-23 none was there, and a page's land stayed as coarse as it began.
- A beat asks for no memory, but as a stage ends, though squares are made and let go: `a_beat_of_worlds_asks_for_no_memory`.

## Why so

Today's game has one world, the page's: another is another process or a swap of it all. Here a trip's other end, a moon ahead and the ground below are the same thing, three times.

A world's `Facts` say whether its land has its mountains' ranges (`ranges`) and its system its oval, tilted orbits (`orbits`, 2026-12-22, docs/planet-plan/03-orbits.md; its sky's bodies by `Facts::bodies_of`): both the game's own, both off for what is held to today's game (`Worlds::as_today`, `--old-look`, `with_today_s_orbits`).

## Cost

Timed alone, 2026-12-29, eight gates' worlds one after another, each its map and its gate's place (looked for till its sight is good): 4.2 s by one thread, 2.2 with six, 2.1 with fourteen. The game opening world 1021: 1.0 s, now 0.6. A world holds some 33 MB, and 0.35 a square (64 to 128 squares: 22 to 45 MB); a `Ground` 4. The ground at a place 14 us with all it tells.
Squares kept as 32-bit numbers: packed, as the plan has it, they would take half.

## State

Works; nothing shows it yet (phase 3). Heights from the seed alone: 2 mm from today's on average over 384 places, 9 cm at most. The director that shares one budget among squares, pieces of land and trees comes with the second of them: until then `worth` in `squares.rs` is the only judge.

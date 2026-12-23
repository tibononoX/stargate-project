# 05. Fast, and sure to stay so

Part of [RUST_PLAN](../RUST_PLAN.md).

## Budgets

Targets, not promises: on the owner's machine (RTX 4060 Ti, 16 threads), 2560 x 1440, High. The trial and each phase put measured figures beside them.

| | Today, measured | Aim |
|---|---|---|
| Frames | 60 in most places; low and fast in flight 40 on average, 20 at worst | 60 everywhere, the slowest in a hundred under 20 ms |
| The card, a frame | land alone 5 to 13 ms. In Rust after phase 3: 7.3 at 1 km, 8.6 at 37, 4.7 over a moon, 10.8 standing on it | 10 ms in all; the land standing under 5, before grass (phase 4: [part 08](08-better-land.md), 3) |
| The frame's thread | 4 to 5 ms (34 at worst in flight) | 2 ms, 4 at worst |
| A sim beat | not apart | 0.3 ms |
| Memory asked for in a frame | the browser's, with its pauses | none: held for our own code since phase 1; wgpu asks for some 260 small pieces a frame, its own way, left unless a bench names it |
| First load, programs never compiled | 49 s (world 3000); the land's eight: 51 s in the game, 2.7 to 8 in the trial | 15 s |
| Load again | 12.7 s, before later gains | 4 s |
| To another world | 22 to 34 ms the longest frame, by ship; a page, by gate | no frame over 20 ms, either way |
| Memory on the card | never counted whole: 295 MB the once-a-pixel buffers, up to 365 the trees' pictures. In Rust after phase 3: 430 MB a frame's pictures, some 118 less once the four samples go (phase 4) | under 2.5 GB, counted by cache |
| Sound | aim: a few percent of a core | 5 % of a core, never late |

## How the speed is got

- **Compiler**: the whole program as one at release (`lto = "fat"`, one unit), AVX2 asked for (checked at the start, said plainly where missing), then guided by a recorded flight (PGO) at the end. No fused multiply-add
  in the rules (`mul_add` forbidden there): results would differ by machine.
- **Eight at a time** where a loop runs over points: rules, noise, voices, what is in view.
- **Work once**: what hangs on the place alone is made once a piece; on the hour alone, once a table; on the pixel, the least left. It is the rule that paid most so far (docs/frame-rate-plan/01).
- **No copy on the way**: sim's tables to packet to the card's ring, one write.
- **Build times** matter as much to us: crates small, generics few across them, the biggest generated files apart. Aim: under 10 s for a Rust change, 1 s for a shader or a number.

## What watches it

- **The profiler** always there, costing nothing when off: each pass on the card, each job, each stage of the frame; a ring of the last 10 s written out when a frame is late (what ran, what was made, where the eye was).
- **`tools bench`**: recorded flights (on foot by the gate, forest, low and fast, 700 m to space, through the gate, small moon) played again beat for beat, the same each time. Out: medians, the slowest in a hundred,
  memory by cache. Compared with the last kept; a worse figure than 5 % is said. Run by hand on this machine, one game at a time (CLAUDE.md).
- **Tests that hold a law**: an allocator that counts (none in a steady frame); no program asked for after loading; crates' dependencies against the table in part 02; no `static` that changes; no `unsafe` outside its three crates.

## When something goes wrong

| What | Then |
|---|---|
| The card is lost (driver, sleep) | All of `draw` made again from the processor's side, the game held still meanwhile. Tested by losing it on purpose |
| A shader or a shape fails | Cannot happen for shaders (checked in the build); a job that fails marks its thing as failed, a plain one stands in, the log says it once |
| A number goes wrong (not a number, out of range) | Checked each beat for bodies; the last good state is taken back, the log keeps both |
| Memory on the card runs short | Caches shrink by one rule, the farthest first, before anything fails; then the quality step, said to the player |
| A job never ends | Dropped by its time, asked again once, then given up and said |
| The sound device goes away | The mixer goes on in silence, taken up by the next device |
| A file is broken or from a newer version | Set aside, defaults, said once |
| A crash | Its report beside the log, first thing in phase 4 ([part 09](09-edges-and-crash-reports.md), 1): the fault, the world and place, the card and driver, the log's last seconds. `desk --from-report` opens the game there. Nothing personal, nothing sent |

Results that can fail say so in their type; no `unwrap` outside tests and start-up (a lint).

## Tests

| Kind | How |
|---|---|
| **Today's answers** | A script runs the TypeScript at one named commit and writes inputs and outputs: facts of 1,000 seeds, 8 stored worlds' maps as raw values (today's test keeps sums only, which say that something differs, not where), tiles, climate, covers, places, flight, walking, binds, gate. Rust is held to them within a tolerance written beside each. Thrown away once parity is had, our own stored copies in their place |
| **Rules, card against processor** | Every rule, 100,000 points, in the plain test run; on a card here, on Windows' software card on GitHub (the job is written, `.github/workflows/rust.yml`; not run yet) |
| **Same to the bit** | A world's sum and a minute's play's sum, the same on two machines and in WebAssembly |
| **Always true** | Many seeds: no hole in the land, rivers go down, nothing grows where nothing can, no place off its planet, no number wrong |
| **Pictures** | 30 views against today's game (not in phase 9: the owner, 2026-12-21, "Skip that step for phase 9"); then each change against the last kept. Bounds as today: 0.2 of 255 on average, 3 at the 99.9th in a hundred; the new tone and leaves looser, by eye |
| **Play** | Recorded asks played again: where one ends up |

Today: 127 test files name Play in 3D. Some 40 test rules alone and cross over as cases; 72 read source text, whose text checks die with the text, the rules in them sorted file by file; 3 run GLSL, as JavaScript.

## Written for speed and for the next session

The owner: it need not be readable by people. So: no prose in the code, dense data, generated code where it is faster. What stays, since sessions without memory must change it safely: exact names, types that say units and
frames, the lengths no file or function passes, and the tests above. What a system is and why goes in its page (part 07). None of it costs anything at run time.

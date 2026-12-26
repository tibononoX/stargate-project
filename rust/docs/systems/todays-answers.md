# Today's answers

## Job

What today's TypeScript answers, at one commit, written down as it is: what the Rust rules are held to as they are moved.
**Not its job**: holding them: each rule's own test, with its tolerance ([relief](relief.md), [streams and sums](streams-and-sums.md)).

## Owns

- `tools/today/answers/*`
- `today/src/lib.rs`
- `today/src/kept.rs`

**Door**: in tests, `today::lines`, `value`, `list`, `differs`, `lists`, `Within`, `gate` (where today's game has a seed's gate); `Kept`, `keeping` (a file of answers kept in git, the Rust's own where a rule left today's on purpose); to write them, `npx tsx --conditions=development rust/tools/today/answers/main.ts [seeds] [folder]`, from the root.

Door sum: `db632d0d`

## In and out

Out: `rust/answers/`, some 320 MB out of git, and a few kept in git for the tests (`base/tests/given/`, `world/tests/given/today/`):

| | What |
|---|---|
| `streams`, `sums/` | runs of numbers; 20 sums of JavaScript at 1,024 numbers |
| `facts.jsonl` | 1,000 seeds and the eight kept: planet, system, bodies, gate, year, climate; sky, weather, wind at three moments |
| `gate.jsonl` | three trips dialled: every state, cue and outcome |
| `more.jsonl`, `earth.jsonl` | 300 seeds: rock, colours, history, where every body is and what it does next, ground, gusts, flashes, a world set by hand; Earth's system |
| `dials.jsonl` | four gates driven at random, 1,600 events |
| `bodies.jsonl`, `lands.jsonl` | other planets and moons as worlds: what each is, 792 of them; of six their places (their maps in `maps/<seed>-<which>`, their numbers in `rules/<own seed>`) |
| `airs.jsonl`, `heavens.jsonl`, `discs.jsonl`, `nights.jsonl`, `nights/` | light through the airs of 64 worlds, the bodies of 708 skies, what hides what, where 1,200 gates are and three systems' night skies |
| `hours/<own seed>.jsonl` | 14 worlds' skies at 16 hours each: what the sky's program is told, the eye, the land's light, its leaves |
| `trees.jsonl` | the plants of 66 worlds: covers of a small map, each kind's place, its species |
| `maps/<seed>` | the eight kept worlds, 32 cells a face, and 3000 at the game's 96: every list of numbers, some ten tiles with their waters |
| `places/<seed>` | 48 places: ground, climate, covers, waters, relief; trees and stones of eleven tiles |
| `rules/<seed>` | relief and craters at 4,000 points, with the world's numbers |
| `gate3d*.jsonl`, `gate3d/`, `dhd*.jsonl`, `origin*.jsonl`, `vortex.jsonl` | the gate's and the DHD's shapes (modes `gate3d`, `dhd`), its side and back (`gateBack`), what its programs and the DHD's are told (`gateDrawn`, `dhdDrawn`), its foot's colours (`gateFoot`), the DHD's symbols' picture from a browser (`node rust/tools/today/symbols.mjs`: `dhdSymbols/`), rings and points of origin (`origin`), the wormhole opening and closing (`vortex`) |
| `walked.jsonl`, `rocksMet.jsonl`, `shipFlown.jsonl`, `shipAloft.jsonl`, `shipViews.jsonl`, `bindsRead.jsonl`, `spaceRules.jsonl` | play, on made-up grounds (modes `walk`, `ship`, `binds`, `space`): 6000 beats on foot, a rock met; the puddle jumper flown 9000 beats twice, and 3000 twice from its planet's middle; the controls read 2400 beats; the space rules, 200 cases each |

## How it is built

A process a world, since today's world is the page's. Text whose numbers read back to the same bits; long lists in files as the machine holds them (`.f32`, `.i32`). It refuses to run when `packages/shared/src` or `web/src` are not those of its commit (`COMMIT` in `main.ts`).

## What is modular

[An answer more](../recipes/an-answer-of-today.md): flight, walking, the binds are still to add, each with the phase that moves it. Thrown away once a part passes and the owner accepts it.

## What must hold

- What differs is told with its way: `what_differs_is_told_with_its_way`.
- What differs is kept where it was found: `what_differs_is_laid_where_it_was_found`.
- Streams written down are the Rust's: `a_stream_is_today_s`.
- The relief written down is the Rust's: `the_relief_is_as_its_long_sums_have_it`.

## Why so

serde and serde_json (MIT or Apache): ours is told by its names and compared with theirs whole; settings and saved games will need them too. Today's own test keeps sums of the maps: they say that something differs, not where. tsx was in the repository already.
Where a rule leaves today's game on purpose, the tests hold the Rust's own: a copy of the kept file in `given/ours`, written by `STARGATE_KEEP`
([the recipe](../recipes/leaving-todays-game.md)); a list of the files read lives in the tests' own code (a changing global is for tests alone).

## Cost

2026-12-17: 3 min 16 s for all, 8 s of it the facts.

## State

Works, at 0f9e809b (43fd97a1, the same rules). When the game's rules change, its commit is put right and all is written again.

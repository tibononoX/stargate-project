# The map

Stargate Galaxy (Play in 3D, until 2026-12-17) in Rust. Read this first; then the page of each system you touch; then the recipe, if there is one. What is meant to come is in the plan (RUST_PLAN.md, in the docs at the root of the repository). Here is what is. Words used in a sense of our own: [the words](WORDS.md).

**Today (end of phase 2)**: any seed's world is made, several at once, and answers for its ground, its water, its covers, its trees, as today's game does. One program opens a window and draws the land of a view still taken from today's game. The two are not joined yet, and nobody walks (phase 3).

## The crates

In `rust/`. Each may use only those named in its last column: checked.

| Crate | Holds | May use |
|---|---|---|
| `base` | positions, streams, sums, numbers by eights, tables, arena, caches, jobs, profiler | |
| `today` | for tests alone: today's answers read, and compared with ours name by name | `base` |
| `rules` | what a seed is: its planet, its star system, calendar, weather, the gate's machine | `base`, `today` |
| `make` | what runs as the others are built: shaders joined, rules turned into Rust, structs, tables | |
| `world` | the rules of land: `rules/*.wgsl`, and Rust made from them; a planet's map | `base`, `today`, `rules`, `make` |
| `packet` | what the renderer is told of a frame | |
| `draw` | the passes, the programs, `shaders/`, memory on the card | `base`, `make`, `world`, `packet` |
| `desk` | the program: window, keys, card, files, benches | `base`, `make`, `world`, `packet`, `draw` |
| `tools` | the docs' check and pages; `today/`: scripts that read today's game | `base`, `make`, `world`, `packet`, `draw` |

How large each is: [crates](made/crates.md). To come, when a phase needs them: `forms`, `sim`, `sound`, `ui`, `net`, `game`, `site`.

## A frame, from key to picture

1. `desk`, window: the keys move the eye (`Fly`); files that changed are taken in (`Watch`); a lost card is met.
2. The eye goes into a `Packet`: all `draw` is told.
3. `Scene::look`: what hangs on the eye is worked out and written to the card.
4. `Scene::draw`: the passes of [the list](made/frame.md), in order: air (if it climbed), pack, classify, relief, sort, mark, colour, edges, copy, sky, show.
5. Sent; the card's times come back some frames later (`Times`).

Beside it, on the pool: programs made, files read.

When it is built: `make` joins the modules of `draw/shaders/` and `world/rules/` into [the programs](made/programs.md), checks each, writes their structs; and turns the rules of `world/rules/land.wgsl` into Rust.

## The laws

In brackets, what holds it; "read" means nobody but the one who reads the change.

1. No global that changes. What a function needs comes in, what it makes goes out. (the docs' check)
2. A crate uses only those the table lets it. (the docs' check)
3. Once loaded, a frame asks for no memory, takes no lock, reads no file, compiles nothing, waits for nothing; but as a world's stage ends, when another is asked for or comes. (memory: `a_frame_asks_for_no_memory`, `a_beat_of_worlds_asks_for_no_memory`, of the frame's own thread; the rest: read)
4. A rule of the world is written once, in `world/rules/`. (`the_card_answers_as_the_processor`) Two are still twice, till today's game need not be matched: [the gate's place](systems/the-gates-place.md).
5. What a player can touch is worked out by the processor alone: the rules as Rust, and `base`'s `sums`. (read; nobody walks yet)
6. `draw` reads the packet and what it was given, nothing else. (law 2: it knows no other crate)
7. All that is on the card can be made again. (`a_lost_card_is_met`)
8. Every cache is a `Cache`; every long job goes by the `Pool`. (read)
9. Plain values in lists; no call by a table of functions in a loop that runs per thing. (read)
10. `unsafe` in `base`, `draw`, `desk` alone, each with its reason. (the compiler, the docs' check)
11. Each file has one page; 800 lines a file, 100 a function; a system is used by its door. (the docs' check)

No prose in the code: exact names, and a line of why where something would look like a mistake.

## I want to change

| | Read |
|---|---|
| the land's shape: hills, craters | [relief](systems/relief.md), [a rule of land](recipes/a-rule-of-land.md) |
| how a rule is run by both sides, or eight at a time | [rules once](systems/rules-once.md) |
| a volcano's lava, its ash, its hot springs | [its plates and its sea](systems/plates-and-sea.md), State |
| a world made, kept, let go; several at once | [worlds](systems/worlds.md) |
| the ground at a place: its height, its water, its cover | [worlds](systems/worlds.md) (`Ground`), [the ground](systems/ground.md) |
| where a tree or a stone stands | [where things stand](systems/where-things-stand.md) |
| a planet's map, the order it is made in | [a planet's map](systems/a-planets-map.md) |
| a tile of its finer levels, its streams | [the map's tiles](systems/tiles-of-the-map.md) |
| its plates, its sea, its coasts, its volcanoes, its big craters | [its plates and its sea](systems/plates-and-sea.md) |
| its warmth, its rain, its winds | [climate](systems/climate.md) |
| its rivers, its lakes, its valleys, its old shores | [water and rivers](systems/water-and-rivers.md) |
| where the gate stands, what biome it is there | [the gate's place](systems/the-gates-place.md) |
| the land's colours, its passes | [land](systems/land.md), [a pass](recipes/a-pass.md) |
| the sky, the air | [sky and air](systems/sky-and-air.md) |
| a number, a table of tones | [a number](recipes/a-number.md) |
| a shader, a program, what compiles slowly | [programs and shaders](systems/programs-and-shaders.md), [a shader module](recipes/a-shader-module.md) |
| numbers or a list that change each frame | [their recipe](recipes/a-list-each-frame.md) |
| something made by place and kept | [its recipe](recipes/something-kept-by-place.md), [caches](systems/caches.md), [jobs](systems/jobs.md) |
| something away from how today's game has it | [leaving today's game](recipes/leaving-todays-game.md) |
| the order of passes, what they share | [the frame list](systems/frame-list.md) |
| what is on the card, a lost card | [memory on the card](systems/memory-on-the-card.md) |
| what the renderer is told | [the packet](systems/packet.md) |
| a place, a frame, the planet's cube | [positions and frames](systems/positions-and-frames.md) |
| what a seed is: its biome, air, year, rock, history | [a seed's world](systems/a-seeds-world.md) |
| the sky's, the light's and the seasons' numbers, how the eye opens | [a sky at an hour](systems/a-sky-at-an-hour.md) |
| how light goes through an air, an aurora | [the air's light](systems/the-airs-light.md) |
| where a sky's bodies are, from any world | [the bodies of a sky](systems/the-bodies-of-a-sky.md) |
| the night's stars, the Milky Way | [the galaxy's sky](systems/the-galaxys-sky.md) |
| another planet of a system, a moon, as a world | [other worlds](systems/other-worlds.md) |
| stars, planets, moons, where they are, an eclipse | [star systems](systems/star-systems.md) |
| the weather, the wind, lightning, wet ground | [weather and wet ground](systems/weather-and-ground.md) |
| what a gate does, a glyph, an address | [the gates' engine](systems/the-gates-engine.md) |
| the colour of a world's plants, rock and soil | [the land's colours](systems/the-lands-colours.md) |
| a number every rule of land reads, a world's trees' species | [a world's numbers](systems/a-worlds-numbers.md) |
| what a seed draws, a sum | [streams and sums](systems/streams-and-sums.md), [numbers](systems/numbers.md) |
| work beside the frame | [jobs](systems/jobs.md), [caches](systems/caches.md) |
| a list, an id | [tables and the arena](systems/tables-and-arena.md) |
| what a late frame did | [profiler](systems/profiler.md) |
| the window, a key, an option, a file | [the window and the devices](systems/window-and-devices.md) |
| a comparison with today's game, a time | [benches and pictures](systems/benches-and-pictures.md), [a view](recipes/a-view-of-today.md) |
| a rule of today's, to be moved | [moving a rule](recipes/moving-a-rule-of-todays.md) |
| what today's rules answer | [today's answers](systems/todays-answers.md), [one more](recipes/an-answer-of-today.md) |
| the shaders taken from today's game | [today's shaders](systems/todays-shaders.md) |
| these docs, a limit, a new system or library | [the docs' check](systems/docs-check.md), [a system](recipes/a-system.md) |
| a test of the card | [a test against the card](recipes/a-test-against-the-card.md) |

## To run

From `rust/`: `cargo run --release -p desk -- --help`. It shows views of today's game, which a new machine has not: [a view](recipes/a-view-of-today.md). All tests: `cargo test --release --workspace`, and
`node --test tools/today/toWgsl.test.mjs tools/today/compare.test.mjs`. Before a commit: `cargo fmt`, `cargo clippy --workspace --all-targets`, the tests of what changed, `cargo run -p tools -- docs` (nearly any change moves a made page), `cargo run -p tools -- docs --check`.

Out of git: `target/`, `cache/` (programs' code), `out/` (pictures) are made again by themselves; `worlds/` (views) and `answers/` by their recipes, in minutes.

**The phases**, named on many pages: 0 the trial, 1 the ground floor, 2 worlds (all done), 3 land and sky, 4 what grows and lies, 5 play, 6 gate, 7 sound, 8 screens, 9 evenness with today's game, 10 gains that move the look, 11 the web.

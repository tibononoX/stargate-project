# The map

Stargate Galaxy (Play in 3D, until 2026-12-17) in Rust. Read this first; then the page of each system you touch; then the recipe, if there is one. What is meant to come is in the plan (RUST_PLAN.md, in the docs at the root of the repository). Here is what is. Words used in a sense of our own: [the words](WORDS.md).

**Today**: `desk --world=<seed>` makes any seed's world and draws it whole, its land, its air, its sky and its light, its trees, grass, plants and stones, at any hour, from its ground to space. Its gate is dialled by its DHD, opens with its kawoosh and takes one through its tunnel to the world dialled; one walks as today's man, seen through his eyes or from behind him, walks up into the jumper by its ramp, sits in its pilot's seat and flies it.

## The crates

In `rust/`. Each may use only those named in its last column: checked. How large each is: [crates](made/crates.md). To come, when a phase needs them: `net`, `game`.

| Crate | Holds | May use |
|---|---|---|
| `base` | positions, streams, sums, numbers by eights, tables, arena, caches, jobs, profiler, the black box of a run | |
| `today` | for tests alone: today's answers read, and compared with ours name by name | `base` |
| `rules` | what a seed is: its planet, its star system, calendar, the gate's machine | `base`, `today` |
| `make` | what runs as the others are built: shaders joined, rules turned into Rust, structs, tables | |
| `forms` | what grows on a world: its species, all the numbers their trees are made by | `base`, `today`, `rules` |
| `packet` | an eye, and how the window sees by it | |
| `sim` | play at a fixed beat: the worlds' clock, walking | `base`, `today`, `rules`, `forms` |
| `land_given` | the Rust made from the rules of land (`world/rules`), by its build; what they are all given | `base`, `make` |
| `land_ground` | of it, the ground at a point, compiled beside the others | `base`, `land_given` |
| `land_places` | of it, what stands where | `base`, `land_given` |
| `land_rest` | of it, all the rest; `world` has the three by its own names | `base`, `land_given` |
| `world` | the rules of land: `rules/*.wgsl`, a planet's map; its weather; its sky; a moment over it | `base`, `today`, `rules`, `make`, `forms`, `packet`, `land_given`, `land_ground`, `land_places`, `land_rest` |
| `draw` | the passes, the programs, `shaders/`, memory on the card | `base`, `make`, `rules`, `world`, `packet` |
| `ui` | the menus, the settings, the hints, the star map: laid out into lists of shapes and letters | `base`, `packet`, `rules` (the star map's systems and galaxy), `sim` |
| `sound` | the mixer, the ways to the ear, the sounds made, what is heard | `base`, `rules` |
| `desk` | the program: window, keys, pads, card, files, benches | `base`, `make`, `rules`, `forms`, `world`, `packet`, `sim`, `draw`, `ui`, `sound` |
| `site` | the game in a page: built to WebAssembly, started on a canvas | `base`, `sound`, `desk` |
| `tailor` | what the person wears, made: flat pieces cut, sewn and let fall on him, the picture of their folds; run by hand, never shipped | `forms` |
| `tools` | the docs' check and pages; `today/`: scripts that read today's game | `base`, `make`, `world`, `packet`, `draw` |
| `frames` | the frame tiles: a program of its own, a video's frames as tiles, decoded by ffmpeg (for the kit of tools to come) | `packet`, `draw`, `ui` |
| `ascended` | the Ascended Editor: a program of its own that runs the game inside, its windows, tabs and tools; never shipped | `base`, `make`, `rules`, `forms`, `world`, `packet`, `sim`, `draw`, `ui`, `sound`, `desk`, `frames` |
| `overview` | the overview: the owner's own window on the project, what goes on, what waits, what is ahead; never shipped | `ui`, `painted` |
| `painted` | what a window of ours that is no game is drawn with, by the processor alone: egui's triangles, the gate, an icon | `ui` |
| `launcher` | the launcher a friend downloads: a program of its own, which brings the game and starts it | `ui`, `painted` |

## A frame, from key to picture

1. `desk`, window: the keys held, the files that changed (`Watch`), a lost card met. From its start a fault on any thread leaves its report ([crash reports](systems/crash-reports.md)).
2. `Flown::beat`: what was made taken in, the trip through the gate on (`Flown::trip`: the tunnel drawn in the place of the frame while it covers); the eye carried on (`At`), the frame drawn from where the camera is (`Walking::drawn`: behind him, or his eyes with his head's bob); the world's squares asked for round it (`Worlds::beat`); its pieces chosen (`Land::beat`).
3. `Scene::land`: the squares that came put on the card, the pieces and pages that are wanting made there.
4. `Over::at`: the `Moment`: where the sun and the moons are, how open the eye is, every number the shaders read. `Scene::told` writes it, and draws what hangs on it alone: the hills' shadow, the northern lights, the sky's picture.
5. Before it, the gate's horizon and kawoosh pictures and the jumper's sun picture are drawn, and the casts by the gate (gate, DHD, person, jumper) go into the sun's near map. `Scene::draw`: the passes of [the list](made/frame.md), in order: air, pack, coarse, sort, mark, walls, colour (with the things: the gate, the DHD, the person, the jumper, its glass and glows, the horizon's sheet, the kawoosh laid), sky, water (its top near the eye, over a copy of the view), smooth, the jumper's HUD, keep, show. Over it, what the screens laid out ([screens](systems/screens.md)).
6. Sent; what the card read back (the sky's light, the passes' times) comes some beats later, never waited for.

A view of today's (`desk 1km`) has its numbers from its files in place of 2 to 4: `Scene::look` moves its eye. Beside it, on the pool: a world's stages, its squares, its stars, programs made, files read.

When it is built: `make` joins the modules of `draw/shaders/` and `world/rules/` into [the programs](made/programs.md), checks each, writes their structs; and turns the rules of `world/rules/land.wgsl` into Rust.

## The laws
In brackets, what holds it; "read" means nobody but the one who reads the change.

1. No global that changes. What a function needs comes in, what it makes goes out. (the docs' check; apart: what a thread keeps as its own in a page, where the standard library does it on a computer, `base`'s `held.rs` and `memory.rs`, nothing of the game's)
2. A crate uses only those the table lets it. (the docs' check)
3. Once loaded, a frame asks for no memory, takes no lock, reads no file, compiles nothing, waits for nothing; but as a world's stage ends, when another is asked for or comes, and while a screen is open (its layout). (memory: `a_frame_asks_for_no_memory`, `a_beat_of_worlds_asks_for_no_memory`, `a_beat_of_a_whole_world_asks_for_no_memory`, of the frame's own thread; the rest: read)
4. A rule of the world is written once, in `world/rules/`. (`the_card_answers_as_the_processor`) What is still held twice, each with its reason: [the gate's place](systems/the-gates-place.md) (the rolling land's search), [a world's numbers](systems/a-worlds-numbers.md) (the trees' kinds, till phase 4 moves them).
5. What a player can touch is worked out by the processor alone: the rules as Rust, and `base`'s `sums`. (`docs --check` refuses the machine's own sums in `rules` and `world/src/map`; the ground one stands on: `a_floor_goes_through_its_points`)
6. `draw` reads the packet and what it was given, nothing else. (read: it may know `rules` and `world` for their types, never ask them for anything)
7. All that is on the card can be made again. (`a_lost_card_is_met`)
8. Every cache is a `Cache`; every long job goes by the `Pool`. (read)
9. Plain values in lists; no call by a table of functions in a loop that runs per thing. (read)
10. `unsafe` in `base`, `draw`, `desk`, `launcher` alone, each with its reason. (the compiler, the docs' check)
11. Each file has one page; 800 lines a file, 100 a function; a system is used by its door. (the docs' check)
12. No prose in the code: exact names, and a line of why where something would look like a mistake. (read)
13. The same seed makes the same world for every player: the crates that make or move it (`rules`, `world`, `sim`, `forms`, the `land_` ones) read no clock and no chance, nor go through a hash in its own order, another at each start. The moment is handed in, chance is the seed's own streams. (`cargo clippy --profile live --no-deps -p rules -p world -p sim -p forms -p land_given -p land_ground -p land_places -p land_rest`, by `clippy.toml` and the top of each one's `lib.rs`: a `for` through a hash is refused, a chain of calls through one is not: read. Their tests may time themselves)

## I want to change

| | Read |
|---|---|
| a sound: what is heard and from where; its level, its clip; echoes, muffling, the wind; speakers, headphones, loudness | [what is heard](systems/what-is-heard.md), [sounds made](systems/sounds-made.md), [the body heard](systems/the-body-heard.md), [real sounds](systems/real-sounds.md), [the jumper heard](systems/the-jumper-heard.md), [the ride heard](systems/the-ride-heard.md), [the recordings](systems/the-recordings.md), [the land's voices](systems/the-lands-voices.md), [the animals' voices](systems/the-animals-voices.md), [the ways to the ear](systems/the-ways-to-the-ear.md), [the sound mixer](systems/the-sound-mixer.md) |
| the land's shape: hills, craters, gullies | [relief](systems/relief.md), [the shapes water makes](systems/water-s-shapes.md), [a rule of land](recipes/a-rule-of-land.md) |
| how a rule is run by both sides, or eight at a time | [rules once](systems/rules-once.md) |
| a volcano's lava, its ash, its hot springs | [its plates and its sea](systems/plates-and-sea.md), State |
| a world made, kept, let go; several at once | [worlds](systems/worlds.md) |
| the ground at a place: its height, its water, its cover; the patch of it the grass stands on | [worlds](systems/worlds.md) (`Ground`), [the ground](systems/ground.md); [grass](systems/grass.md) |
| where a tree or a stone stands | [where things stand](systems/where-things-stand.md) |
| a planet's map, the order it is made in | [a planet's map](systems/a-planets-map.md) |
| a tile of its finer levels, its streams | [the map's tiles](systems/tiles-of-the-map.md) |
| its plates, its sea, its coasts, its volcanoes, its big craters; the sea's waves and the light off them; surf, water simulated near one | [its plates and its sea](systems/plates-and-sea.md); [the sea as it is seen](systems/the-sea-seen.md); [the water simulated](systems/the-water-simulated.md) |
| its warmth, its rain, its winds; its rivers, its lakes, its valleys, its old shores | [climate](systems/climate.md); [water and rivers](systems/water-and-rivers.md) |
| where the gate stands, what biome it is there | [the gate's place](systems/the-gates-place.md) |
| which pieces are drawn, how fine | [the land's pieces](systems/the-lands-pieces.md) |
| how a piece is made, its finer relief kept; the land seen from afar, baked once a square and read at a pixel's size | [the land on the card](systems/the-land-on-the-card.md); [the land baked for afar](systems/the-land-baked-for-afar.md) |
| the land's colours, its passes; how edges are smoothed | [land](systems/land.md), [a pass](recipes/a-pass.md); [smooth edges](systems/smooth-edges.md) |
| what light falls on a place, for all that is drawn; the hills' shadow; how light is given to the screen | [the light that falls](systems/the-light-that-falls.md); [the land's shadow](systems/the-lands-shadow.md); [the light shown](systems/the-light-shown.md) |
| where one is over a world, what the shaders are told | [a moment](systems/a-moment.md) |
| the northern lights, the ground's textures, an air's tables | [a world on the card](systems/a-world-on-the-card.md) |
| the free camera (F6): [its page](systems/the-free-camera.md); flying over a world, walking on it, `--world`; how long a world takes to load, what of it is kept on disk | [a world flown over](systems/a-world-flown-over.md); [a world's load](systems/a-worlds-load.md) |
| the sky, the air; how light goes through an air, an aurora | [sky and air](systems/sky-and-air.md); [the air's light](systems/the-airs-light.md) |
| a number, a table of tones; a shader, a program, what compiles slowly | [a number](recipes/a-number.md); [programs and shaders](systems/programs-and-shaders.md), [a shader module](recipes/a-shader-module.md) |
| numbers or a list that change each frame; something made by place and kept | [their recipe](recipes/a-list-each-frame.md); [its](recipes/something-kept-by-place.md), [caches](systems/caches.md) |
| something away from how today's game has it | [leaving today's game](recipes/leaving-todays-game.md) |
| the order of passes, what they share; what is on the card, a lost card; what the renderer is told | [the frame list](systems/frame-list.md); [memory on the card](systems/memory-on-the-card.md); [the packet](systems/packet.md) |
| a place, a frame, the planet's cube; what a seed draws, a sum | [positions and frames](systems/positions-and-frames.md); [streams and sums](systems/streams-and-sums.md), [numbers](systems/numbers.md) |
| what a seed is: its biome, air, year, rock, history | [a seed's world](systems/a-seeds-world.md) |
| the sky's, the light's and the seasons' numbers, how the eye opens | [a sky at an hour](systems/a-sky-at-an-hour.md) |
| the night's stars, the Milky Way; another planet of a system, a moon, as a world | [the galaxy's sky](systems/the-galaxys-sky.md); [other worlds](systems/other-worlds.md) |
| what a star looks like, its colour, its flares; how a sky's suns are drawn and light it, a corona, the eye's white; stars, planets, moons, where they are, an eclipse; where a sky's bodies are, from any world | [a sun's face](systems/a-suns-face.md); [the suns in a sky](systems/the-suns-in-a-sky.md); [star systems](systems/star-systems.md); [the bodies of a sky](systems/the-bodies-of-a-sky.md) |
| the weather, the wind, lightning, wet ground | [weather and wet ground](systems/weather-and-ground.md), [its sheets](recipes/a-sheet-of-the-weather.md); [its map on the card](systems/the-weathers-map.md); [its clouds from high up](systems/clouds-from-high-up.md) |
| what a gate does, a glyph, an address | [the gates' engine](systems/the-gates-engine.md) |
| the colour of a world's plants, rock and soil | [the land's colours](systems/the-lands-colours.md) |
| a number every rule of land reads; a world's trees' species; one tree's wood; a world's rocks, the plants among them; a cave's shape; what glows by night | [a world's numbers](systems/a-worlds-numbers.md); [a world's species](systems/a-worlds-species.md); [a tree grown](systems/a-tree-grown.md), [meshed](systems/a-tree-meshed.md), [drawn](systems/trees-drawn.md); [rocks made](systems/rocks-made.md), [caves made](systems/caves-made.md), [plants made](systems/plants-made.md), [drawn](systems/things-drawn.md); [what glows by night](systems/what-glows-by-night.md) |
| work beside the frame; a list, an id | [jobs](systems/jobs.md), [caches](systems/caches.md); [tables and the arena](systems/tables-and-arena.md) |
| what a friend downloads: how the game is brought to a player's computer, and started; what a late frame did; what a run leaves when it fails | [the launcher](systems/the-launcher.md); [profiler](systems/profiler.md); [crash reports](systems/crash-reports.md) |
| the window, a key, an option, a file; the game rebuilt live, opened in given conditions; used by a session while open, by orders; a ticket from a recorded video; each session's build played (the launcher); a menu, a setting, a bind, the hints, the star map, the encyclopedia, a pad; a command typed in the console; one's own marks and bookmarks; the game in a browser | [the window and the devices](systems/window-and-devices.md); [screens](systems/screens.md); [the encyclopedia](systems/the-encyclopedia.md); [the console](systems/the-console.md); [one's own places](systems/ones-own-places.md); [what stands on a world](systems/what-stands-on-a-world.md); [one destination](systems/one-destination.md), and the way there; [a change seen live](recipes/a-change-seen-live.md); [driving an open copy](recipes/driving-an-open-copy.md), [a ticket from a video](recipes/a-ticket-from-a-video.md), [a copy driven](systems/a-copy-driven.md); [every build tried](recipes/every-build-tried.md); [the page](systems/the-page.md) |
| a comparison with today's game, a time | [benches and pictures](systems/benches-and-pictures.md), [a view](recipes/a-view-of-today.md) |
| a rule of today's, to be moved; what today's rules answer; the shaders taken from today's game | [moving a rule](recipes/moving-a-rule-of-todays.md); [today's answers](systems/todays-answers.md), [one more](recipes/an-answer-of-today.md); [today's shaders](systems/todays-shaders.md) |
| the gate's shape, the DHD's, a ring's signs; the plants that creep up them; the gate and the DHD drawn; how the wormhole opens and closes | [the gate and its DHD made](systems/the-gate-made.md); [the gate drawn](systems/the-gate-drawn.md); [the DHD drawn](systems/the-dhd-drawn.md); [the wormhole opening and closing](systems/the-wormhole-opening.md); [the gate dialled](systems/the-gate-dialled.md); [the event horizon drawn](systems/the-horizon-drawn.md); [the kawoosh drawn](systems/the-kawoosh-drawn.md); [the trip through the gate](systems/the-trip-through.md); [through the gate's water](systems/through-the-water.md); [what creeps at a gate](systems/what-creeps-at-a-gate.md); [the tunnel between two gates](systems/the-tunnel.md); [the person](systems/the-person.md); [the tailor](systems/the-tailor.md); [the jumper](systems/the-jumper.md) |
| the person one plays, their clothes and the cameras on foot; what the use key acts on, the line round it; the Tel'tak's model; the jumper drawn, walked aboard, its seats, its lamps; its HUD, the Tel'tak's; a ship's own screen, its lights by groups; the air in its rooms; the grass laid flat under it; the shade in a ship's corners; another ship | [another ship](recipes/a-ship.md); [a ship's nooks](systems/the-nooks.md); [the air in a ship](systems/the-air-in-a-ship.md); [what a ship presses down](systems/what-a-ship-presses-down.md); [the person](systems/the-person.md); [things to use](systems/things-to-use.md); [the jumper](systems/the-jumper.md); [the Tel'tak's model](systems/the-teltak.md); [play](systems/play.md) (`rig`, `bob`, `aboard`, `seated`); [flying low](systems/flying-low.md); [the jumper's HUD](systems/the-jumpers-hud.md), [in space](systems/the-jumpers-hud-space.md), [places](systems/the-jumpers-hud-places.md), [its displays](systems/the-jumpers-hud-displays.md); [the Tel'tak's HUD](systems/the-teltaks-hud.md); [a ship's own screen](systems/the-ships-own-screen.md); [its marks on the land](systems/marks-on-the-land.md); [the view from outside](systems/the-outside-view.md); [the feel of its speed](systems/the-feel-of-speed.md); [its arrival](systems/the-arrival.md) |
| these docs, a limit, a new system or library; a test of the card | [the docs' check](systems/docs-check.md), [a system](recipes/a-system.md); [a test against the card](recipes/a-test-against-the-card.md) |
| the owner's overview of the project; the frame tiles: a video's frames as tiles, to find a shot of the show; the Ascended Editor, the owner's editor running the game inside; its Planet Viewer, a planet step by step as its map is made; its Model Viewer, the game's models one at a time; its Spaceship editor, a ship's sheet, its seats; its Texture Viewer, a kind of ground alone, a texture proposed; its Audio Tuner, a place's sound alone; its Wormhole Viewer, the way through on a bar; its families, tried and Saved a thing at a time; its worlds loading, its window answering | [the overview](systems/the-overview.md); [the frame tiles](systems/frame-tiles.md); [the Ascended Editor](systems/the-ascended-editor.md); [the Planet Viewer](systems/the-planet-viewer.md); [the Model Viewer](systems/the-model-viewer.md), [the Spaceship editor](systems/the-spaceship-editor.md); [the Texture Viewer](systems/the-texture-viewer.md), [a texture proposed](recipes/a-ground-texture-proposed.md); [the Audio Tuner](systems/the-audio-tuner.md); [the Wormhole Viewer](systems/the-wormhole-viewer.md); [its families](systems/ae-families.md); [its loading](systems/ae-loading.md) |

## To run

From `rust/`: `cargo run --release -p desk -- --help`. A world: `--world=3000`. Views of today's game are for comparing, and a new machine has none: [a view](recipes/a-view-of-today.md). All tests: `cargo test --release --workspace`, and
`node --test tools/today/toWgsl.test.mjs tools/today/compare.test.mjs tools/today/light.test.mjs tools/today/tries.test.mjs`. After a change to any `Cargo.toml`: `node tools/options.mjs`. Before a commit: one's own new files formatted (`rustfmt <file>`, never the workspace: it rewrites hundreds of files others work in, so nothing checks it), `cargo clippy --locked --profile live --workspace --all-targets -- -D warnings` (it passes since 2027-01-01: a fault is the change's own), the tests of what changed, `cargo run -p tools -- docs` (nearly any change moves a made page), `cargo run -p tools -- docs --check`. Out of git: `target/`, `cache/` (programs' code), `out/` (pictures) are made again by themselves; `worlds/` (views) and `answers/` by their recipes, in minutes.

**The phases**, named on many pages: 0 the trial, 1 the ground floor, 2 worlds, 3 land and sky (all done), 4 what grows and lies, 5 play, 6 gate, 7 sound, 8 screens, 9 evenness with today's game, 10 gains that move the look, 11 the web.

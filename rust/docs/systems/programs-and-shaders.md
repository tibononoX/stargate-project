# Programs and shaders

## Job

Shaders joined from modules by name, checked as the crate is built, made into programs beside the frame, made again when their files change.
**Not its job**: what a shader says ([land](land.md), [sky and air](sky-and-air.md), [relief](relief.md)); rules run by the processor ([rules once](rules-once.md)).

## Owns

- `make/src/lib.rs`
- `make/src/join.rs`
- `make/src/tables.rs`
- `make/src/programs.rs`
- `make/src/bound.rs`
- `draw/build.rs`
- `draw/src/bound.rs`
- `draw/src/programs.rs`
- `draw/src/all_made.rs`
- `draw/src/making.rs`
- `draw/src/apart.js`
- `draw/src/laid.rs`
- `draw/src/dxil.rs`
- `draw/shaders/bound.wgsl`
- `world/rules/kit.wgsl`
- `world/rules/kit_airless.wgsl`
- `desk/src/kept.rs`
- `desk/src/watch.rs`
- `desk/src/weigh.rs`
- `tools/steady.test.mjs`

**Door**: `Library`, `Joined`, `make::programs::Programs`; `draw::programs::Programs` (`ask`, `take`, `ready`; `come`: how far those asked for have come, for a loading screen; `making`: how many are still being made; `let_go`: one as before it came, for a test; `binds`: what a program binds of its own, all that any of its kinds does, so that one group serves them all; `share`: another scene's, of the same texts, taken as they are; `lent`, `Lent`; `there`: how many of how many; `few_by_few`: all of a sort of world's made, so many at a time), `Trust`, `Texts`, `BAKED` (the formats the land baked for afar is drawn into, [its page](the-land-baked-for-afar.md)); `Dxil` (`kept`, `made`: none where its compiler cannot be run, and wgpu does it; `took`, `told_took`: how long each program took its compilers the last time); `bound::made` (the blocks' structs, what each program binds; a picture's shape: flat, of layers, a cube, several cubes, `Shape::CubeArray`, [the weather's map](the-weathers-map.md)'s, or a block, `Shape::D3`, the rocks' grain's); those named `weather_` are asked for by that map alone; `Watch`, `Kept`, `weighed`.

Door sum: `31143d51`

## In and out

Files in `draw/shaders/` and `world/rules/`; the table `draw/shaders/programs.txt`. The build gives each program's text, Rust's structs of the same blocks, what is bound where. The list now: [programs](../made/programs.md).

## How it is built

1. A module names those it uses on its first line (`//! uses: bound, relief`). `Library::joined_with` takes what a program's entry reaches, item by item, and no more. It goes by the words: a local value named as another module's function brings that function in, and the blocks it reads (`rubbed`, the bamboo's and the jumper's, 2026-12-22: no tree had its picture where no jumper was; draw `a_thing_s_numbers_are_asked_by_its_own_programs`).
2. A program of a kind (a world with no air, a tile with no volcano) is the same with some modules in the place of others: told in `programs.txt`, nowhere else; one program's own, on its row (`paint.3 … ground/faces=ground/parts/broken`).
3. A table of numbers (`const X = array<...>`) is moved to a block the card reads (`tables`): left in the text, it makes a compiler slow, and a change to it a new program.
4. naga checks each text in the build, all of them after a change to any shader or rule, on as many threads as cargo builds with (`bound::checked`), `make` and naga made fast for it (`Cargo.toml`, the profile `live`: what a build step uses is not optimised there unless it is named). A fault names the module and its line. So does the build where a program's pixels ask for what its corners do not give (`programs.rs`, `passed`): each text is right alone, and the card made no program of the two.
5. Run: `Programs::ask` makes each on the pool, what makes the land first, then those that took the longest the last time, and last those whose text another says already (`same_last`: the jumper's three; that one's code is kept by then); the frame takes those that came. A program asked again is drawn with as it was until the new one is there. Of the ground's nine (`colour`, a kind of tile each) the last, open sea's (`open_sea`), is small and waited for. Of the other eight, two thirds of all the compilers' time, two are waited for: a tile's kind 3 draws for 0 to 2, 7 for 4 to 6 (`stand_in`), having all they have and what they leave out, so the same picture. The six others are asked for once nothing waits (`more`, two at a time, while one plays); in a page never: the card drew the same view in 5.2 ms with and without them, another in 4.9 and 5.0 (world 3000 at its gate, then in the woods 150 m south, 1600 x 900, 2026-12-23).
6. Direct3D 12: wgpu keeps nothing between starts. `dxil.rs` writes the card's text itself, by the registers wgpu gives, has it compiled once, and hands wgpu the code from then on. A program of no frame's list that has groups of its own (`Order::runner`: the weather's map) says what they bind, and is kept the same way. Kept in `rust/cache/`, a file named by the text, what it binds, and `MADE_BY`: another wgpu or other rows there, and all are made again. What another checkout of the repository compiled is taken from its folder, not compiled again (`files::elsewhere`: git's worktrees). A folder keeps 400 MB, the last read (`kept.rs` `MOST`). It may be deleted. Then the card's driver compiles that code to its own, as long again, and keeps it by the program's **file name**: a copy of the game named otherwise compiles all of it anew (29 s, 2026-12-23), so every copy is named `desk.exe`, each in a folder of its own (`tools/dev.ps1`). On Vulkan the card's driver keeps its own. **A release brings them ready-made** (the owner, 2027-01-01): `desk --shaders=<folder>` compiles every program of both sorts of world, every look and what works out the weather's map (`all_made.rs`) and lays each one's code there (`kept::laid`), [a release](../../../docs/RELEASES.md) puts that folder in the game as `shaders/`, and `Kept` reads it there where the player has none of their own. The card's driver has its own part still to do on each computer.
7. `Watch` looks at the files' dates 20 times a second while the window is open, on a job's thread (on the frame's own, every third frame took 2.5 ms more than the others: 2026-12-25); at `rust/saved/` too, what the Ascended Editor saved read again and given to the world here, made again from it where it grows it (`Watch::look`'s answer, `Flown::saved_anew`). A rule of `world/rules/` saved changes the card's land at once, the processor's only once built again.
8. In a page the browser compiles them, several side by side (`making.rs`): asked for by the frame's thread, a program is not waited for but taken once the browser has it. wgpu has only the browser's other way, which compiles a program as it is first drawn with, all else of the card waiting; `apart.js` turns its calls into this one, the longest first, no more at a time than leave the computer a twentieth of its threads, the game's own at work beside them.

## What is modular

[A module or a program](../recipes/a-shader-module.md), [a number or a table](../recipes/a-number.md). Not alone: the blocks of `world/rules/made/blocks.wgsl` and what is bound (`bound.wgsl`): the program must be built again.

## What must hold

- Only what is reached is joined: `only_what_is_reached_is_joined`.
- Each text is in the program once, its list a `static`: `a_text_is_in_the_program_once`.
- A table is read from its block: `a_table_is_read_from_its_block`.
- A text with a table left in it is refused: `a_table_left_in_a_text_is_refused`.
- A kind holds only its own modules: `a_kind_holds_only_its_own_modules`.
- A name told twice, or missing, is said: `a_name_told_twice_or_missing_is_said`.
- Code kept is of the wgpu in use: `code_kept_is_of_this_wgpu`.
- What another checkout compiled is taken from it: `what_another_checkout_compiled_is_taken_from_it`; the oldest go once there are too many: `the_oldest_go_once_there_are_too_many`.
- What a release brings is read where it lies, neither copied nor changed (the launcher holds each file to its sum): `what_a_release_brings_is_read_and_left_as_it_is`. That it leaves none out is looked at as each release is made: a new player's first start, which must compile nothing ([releases](../../../docs/RELEASES.md)).
- A kind that draws for another has all of the other's: `a_kind_that_stands_in_has_all_of_the_other_s`; the same picture to a bit: `a_lost_card_is_met` (desk, drawn again by those two alone).
- Code kept draws the same picture as wgpu's own way, but for a step of a colour in under a byte of a thousand (the two compilers round a sum the other way here and there: 31 bytes of 921,600 since the gate's water): `kept_code_draws_the_same`.

## Why so

- Modules by name, ours, in place of naga_oil: that one asks for its own words in the text, which no other tool reads.
- Code handed over by wgpu's `create_shader_module_passthrough`. If wgpu numbers its registers otherwise one day, nothing says so as it runs: a program would read the wrong things. So `MADE_BY` names the version, and that test is to be run at each new one; `--by-text` does without.
- Tried and put back: the edges' two programs cut by kind as the tiles' are. They compiled quicker, but a frame took 0.6 ms more.
- `weighed` (`--weigh=colour.living.7`; with `--world=3000`, of that world's; `colour.living.7:groundAt,iceSeen_`, those functions alone): in the biggest, no function is the fault. The covers cost a third, the far colours as much, 7 s each of the 19 it takes alone (2026-12-26).
- **A large rule is asked for at one place.** (No setting of the compiler's keeps a function whole: tried on the land's longest and the ships' on 2027-01-01, `[noinline]` changes nothing or does not compile, `-O1` gives as much code in as long, and `-O0`, a quarter quicker for the land alone, nearly twice the code for the driver to compile after it.) Both compilers copy a function in wherever it is called: twice the calls, twice the text and more than twice the time. What several places need is worked out before them and kept in a variable of the module (`wearsHull_`), or the branches are joined round one call (`farGround`).
- **But time it on the card.** The land's ice told once, before the near ground and the far that both lay it, gave the same picture and 2 s less to compile, and cost every pixel at one's feet more, 0.6 to 0.9 ms a frame at 2560x1440, though none of them took that branch: put back (2026-12-26). What a program could do weighs on all it does.

## Cost

Every program of a world at Ultra with nothing kept, 2026-12-26: 40 to 44 s, then 37: the land's longest text a fifth shorter, the jumper's by half, its three programs compiled once. The longest, `colour.living.7`, takes 19 s alone and 37 beside thirteen others (the processor's memory is what they share: first in line, or favoured by Windows, it takes as long); eight at once in place of fourteen would save some 4 s more.

2026-12-17. All 18 programs one world needs (25 with both kinds), nothing kept: 5.7 s by Direct3D 12, 3.0 by Vulkan; kept: 0.3 s both. One changed, from its file saved to the screen, Vulkan: sky 0.6 s, relief 0.25, colours 1.2 to 2.0, `near` 2.2; Direct3D 12: 1.2, 0.3, 3.8,
4.6. A module six use: the first on the screen in 1.25 s, the last in 2.7. A table: 0.07 s, no program made.

## State

Works by both. Not met: one second for the biggest. It takes the covers worked out in a pass of their own, which phase 3's kept surface does. Work on shaders by Vulkan until then.

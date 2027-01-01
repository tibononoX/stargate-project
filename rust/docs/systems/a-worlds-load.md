# A world's load

## Job

From the click to the player standing in the world with nothing missing, as fast as the machine can: how a world opened is made, what of it is kept from one start to the next, what each part takes.
**Not its job**: its loading screen's picture ([the screens](screens.md)); a world made ahead while one plays ([the trip through](the-trip-through.md)).

## Owns

- `desk/src/stood.rs`
- `desk/src/fallen.rs`
- `world/src/kept.rs`
- `desk/tests/load.rs`

**Door**: `desk::stood::keeper`; `world::kept`: `Keeper`, `Keeps`, `Kept`, `kept`, `map_sum`, `sum`. How much a beat makes and what each part of a load took are `desk::loading`'s ([a world flown over](a-world-flown-over.md)).

Door sum: `d89356ed`

## In and out

`desk --world=3000 --load` opens the window, tells what each part of the load took and from when to when, then closes: the parts; the jobs' threads' time by where in the code it was asked; what the frame's own thread did. As if every shader had just been changed: a copy of the program under another name (the card's driver keeps by it what it compiled), `cache/dxil/` empty, run from a copy of `rust/` that is no checkout (or the others' are read); `--salt=1` changes the texts of most, not all.

`desk --world=3000 --warm` opens it without a window, for what that leaves behind: its shaders compiled, by us and by the card's driver, its slow parts kept. Run once after the shaders or the rules changed, by any copy named `desk.exe`, the next start finds all of it (`shot.rs` `warmed`).

## How it is built

1. One after another, for each needs the last: the window and the card; the map; the gate's place; the sky and the land; the scene, its programs asked for.
2. Beside the programs (`Flown::meanwhile`; a ship's shade, where the world is a gate's, as soon as the land is asked for: `Shipped::ahead`): the squares round the eye, the trees grown, then their tiles and the things' far off. A tile is asked for once its trees are all grown (`Asks::grown`): how high each reaches goes into it.
3. Once the programs are there, a beat makes as much as is ready (`Haste::Hidden`), not the little it does in play (`Played`): all the jobs' threads at work (`Pool::all_hands`), 64 of the land's pages, 8 baked for afar (`Land::hurried`), and what comes is there at once, not eased in, each beat a second for the eye. `Whole`: all of it in the beat, for a picture.
4. Its loading screen's bar goes by time: each step's part of it is about as long as it takes (`loading::SHARES`), the shaders' step filled as they come (`Programs::come`: how long it has been, of that and what is left by what each program took the last time, `rust/cache/took.txt`; by its text's length where none is known).
5. It is ready when nothing of `Flown::waited` waits, its frame with every program it is drawn with (`Scene::lacks`) as much as its land, its trees and its light ([`opening.rs`](the-trip-through.md): the one rule of it, each wait by its name) for 30 beats in a row.
6. The same haste with no loading screen, while a driven copy waits for all of it by order (`Flown::hurry`, said again each frame; the clouds, which fade in over 1.5 s as one plays, there at once): nobody watches those frames. Its far tiles: as 7 says.
7. Of the trees' and things' tiles far off, a loading screen, the wormhole once the world there is under it, and such an order wait for those alone that the view may hold (`Flown::one_view`, `Sight::alone`, `Spread::only`, `Sight::may_hold`); the others are asked for from the next beat on, as one plays, how many told in the log. The copy one tries the game in by hand (a development build not driven: `Opening::far_after`) waits for none, those in its view come before one's eyes; a driven one waits as a player's does, or its pictures would lack them. `wait settled` always waits for the view's.

**Kept from one start to the next** (`world::kept`, told where by `desk::stood`): what stands on each tile (`trees-…`, `lies-…`), the coarse squares' heights (`heights-…`), how open the places by each ship are (`nooks-…`, [its nooks](the-nooks.md): of no world, `stood::nooks`), a file each in `rust/cache/worlds/`, 480 MB of them at the most, the last read kept; read from the repository's other checkouts too. Its name begins with the sum of the world (its map, its gate, its numbers, what the Ascended Editor saved) and of the rules' text (`desk/build.rs` `RULES_SUM`: `base`, `forms`, `make`, `packet`, `rules`, `world`), so what other rules made is never found. And the first ones read of each kind are made again and compared: one that differs, and none is believed. The folder may be deleted. The shaders' code is kept beside it ([programs](programs-and-shaders.md)).

## What is modular

Another thing kept: a kind of its own, its name, and `kept` round what makes it. Another wait: a line of `Flown::waited`.

## What must hold

- What is kept is what would be made, or is not believed: `what_is_kept_is_believed_only_while_it_is_what_is_made`; a file spoilt is none: `what_is_kept_is_read_back_and_a_spoilt_file_is_not`.
- A square read back is the square made: `a_square_kept_is_the_square_made`.
- A world is waited for as long as its jobs go on, 60 s without one done or four minutes at the most (`made::Patience`), however little of the processor other programs leave it: `a_world_is_waited_for_while_its_jobs_go_on`.
- What falls is not waited for without end: a tile of trees or of things, near or far, and a square's cave whose job fell is asked for once more, then left bare, said in the log (`Fallen`): `a_thing_whose_job_falls_is_asked_for_once_more`. Anything else: a ride ends without it, 30 s after the third job that fell in it (`Hung`), and where the world there is what cannot be made, one is put back before the gate one went into: `a_wait_is_given_up_once_jobs_keep_falling_and_not_for_one_or_two`. A world opened in place that cannot be made is not opened (`Flown::not_opened`): one stays on the one one is on. What is made round one behind a loading screen has its own end, 120 s.
- Its ships are waited for too, as they are seen from where one stands (`Shipped::waits`): a parked jumper used to come whenever its jobs were done, on a busy computer after the loading screen: `a_load_holds_to_its_parts`.
- Hidden, the land comes whole at once, its shadow with it: `a_land_that_nobody_sees_comes_whole_at_once`.
- No piece of the land, no page of it, nor its shadow is asked for before the card can make it (`Land::lacks`, `Scene::lacks_land`): held as made once told, those a page's card could not make yet stayed flat and white for good (2026-12-23): `a_land_that_nobody_sees_comes_whole_at_once`. What makes them is asked of the compiler first.
- A loading screen stays till a frame of its world can be drawn, every program of it there: `a_picture_shows_the_hour_asked_however_long_it_waited`, its end. A page's programs come one by one, on a computer all of them before its world.
- A load is no longer than its parts, none of them grown by much, and the eye is used to the light, by night too, as its loading screen lifts: `a_load_holds_to_its_parts`.
- A player's loading screen lifts on a view whose far trees are all in, 2 % of it at the most another five seconds later: `a_load_holds_to_its_parts`; a copy tried by hand opens without them: `a_copy_tried_by_hand_opens_without_its_far_trees_and_a_player_s_does_not`.
- What cannot be in the view is known before it is made, and what may be is never left out: `what_cannot_be_in_the_view_is_known_before_it_is_made`.

## Why so

The owner, 2026-12-23: "it became SUPER long and I'm pretty sure we can shrink it a lot". It had grown with what a world has: the beats' budgets were all meant for play, where a frame must not be late, and the world was made by six threads of sixteen, after its shaders and not beside them.

The owner, 2027-01-01 (ticket 260), asked whether a world should open before its far trees: "yes for testing builds. And yes but compromised for normal play: let trees the player will see load, but the ones he can't see can load after loading".

## Cost

World 3000 from the click till all is there, the owner's machine with nothing else on it, 2026-12-23:

| | before | now |
|---|---|---|
| Nothing changed since the last start | 22.8 s | 4.4 s |
| Every shader changed | 57.7 s | 25.3 s |
| Nothing kept at all | 57.7 s | 29.6 s |

- **Nothing changed**, 4.4 s: the window and the card 0.5, the maps 0.5, the gate, the sky and the land 0.4, then all beside one another: the trees' models till some 2.5 s, the pieces, tiles, grass and shadow, each done within the last half second.
- **Shaders changed**: one program's compiling, 22 s (`colour.living.7`: 7 of ours, 15 of the driver's), which nothing divides; it took 7 before 2026-12-22. (Not for F4's tint, which asks for the far land's ground a second time: asked for once, it took as long.) `--warm` beforehand leaves 4.4.
- 2026-12-26, the world's shaders grown: nothing kept, 50 s, of which 44 its shaders; now 43, of which 37 ([programs](programs-and-shaders.md), Cost).
- The jobs' threads work 29 s in place of 128: a tile of trees is read in 7 ms, made in 57. The first load after the rules changed makes them all: some 10 s.
- The dev runner's build before it, a file touched: some 6 s.

## State

Works. 2027-01-01: the ships' shade made ahead and kept, their program cut in three, the sea and the meadows asked for at one place in the land's (the longest to compile); not timed yet. In the loads seen since, what comes last is the far trees' tiles and the land baked for afar. Not yet: the trees' models kept (a second); `--warm` run by itself after each merge.

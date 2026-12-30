# Benches and pictures

## Job

Today's game and ours at the same views: written out, drawn, compared pixel by pixel, timed.
**Not its job**: today's rules' answers ([today's answers](todays-answers.md)).

## Owns

- `desk/src/bench.rs`
- `desk/src/shown.rs`
- `desk/src/tries.rs`
- `desk/src/views.rs`
- `desk/src/views/alone.rs`
- `tools/today/game.mjs`
- `tools/today/inPage.js`
- `tools/today/writeOut.mjs`
- `tools/today/shots.mjs`
- `tools/today/cards.mjs`
- `tools/today/whole.mjs`
- `tools/today/told.mjs`
- `tools/today/compare.mjs`
- `tools/today/compare.test.mjs`
- `tools/today/png.mjs`
- `tools/today/light.mjs`
- `tools/today/light.test.mjs`
- `tools/today/timeGame.mjs`
- `tools/today/compileGame.mjs`
- `tools/today/tries.mjs`
- `tools/today/tries.test.mjs`
- `world/examples/spots.rs`
- `world/examples/cold_seas.rs`, `world/examples/star_seas.rs`
- `world/examples/walls.rs`
- `desk/examples/sights.rs`
- `desk/examples/underfoot.rs`
- `world/examples/waters.rs`
- `world/examples/sea_winds.rs`
- `world/examples/gates_to_test.rs`
- `world/examples/rivers/*`
- `world/examples/plants.rs`

**Door**: `tries::gone_through` (one view with several versions of its shaders, from one start: `--tries`), `tries::each` (the same with whatever a test asks of each version), `views::listed`, `views::seen` (many views from one start: `--views`, each what it says stands in it: `views::With`; with `--time`, each timed; `views::Asks`: what for, whether each as if alone, with which versions of the shaders), `bench::timed`, `bench::picture` (a still picture: 48 frames of it where edges are smoothed over several), `bench::next` (the frame after it), `bench::seen` (the frame as it was last drawn); `Card.shown`, by `shown::begins`, `loads`, `anew`, `frame`, `ends`: that run's window, if the owner asks for it (a program with several cards gives them one); the scripts and the examples with no game (`rivers`, `walls`), each told at its head.

Door sum: `f3ffa6da`

## In and out

A view is a folder of `rust/worlds/`: what the game gave its card (`frame.json`, its textures), the picture it made, and `card/`, the same laid out for ours. Out of git: some 300 MB each. Twenty: the trial's five, `1km`, `1500m`, `2500m`, `37km`, `moon`; `night`, `space`, `cold`, `dry`, `late` (a low sun), `auroras`, `suns`; three seen wide, `fly-1km`, `fly-5km`, `fly-37km`; and low down, where today draws its land another way and only their pictures are of use, `ground`, `dusk`, `aurora`, `giant`.

## How it is built

`shots.mjs` takes a view's picture again with more than the land in it: `trees.rgba` (the land, the sky and the forest's programs alone: what the Rust's trees are held to) and `all.rgba` (all the game draws), and writes the forest's programs' texts as the game compiles them (`worlds/places/forest-*`). `writeOut.mjs` opens today's game at a view and takes down each call it makes to its card; `cards.mjs` lays them out by the shaders' own block; `desk --shot` draws; `compare.mjs` tells how far apart, and writes the two side by side. `timed`:
so many frames, two on their way at once, the middle time of each pass. None is told in an ordinary turn (`bench::counts`; the owner, 2026-12-26: "you reserve a timing slot"): `an_ordinary_turn_tells_no_frame_figures`.

**The flights that tell pops** (`desk --pops`, `--pops-finer`: `desk/src/pops.rs`, [a world flown over](a-world-flown-over.md)) go straight down by the gate, or, with `--at=<latitude>,<longitude>`, over that place, as `--shot` stands there: their heights are then over its ground, as it was read standing over it before the flight (a line says how high that is over the gate's). So `--world=3000 --at=-45.952,-43.094 --hour=14 --now=1765000000000 --clear --size=640x360 --pops-finer=31` is the second measure over the owner's ponds. A `--shot` with `--at` lays the chart under the eye there, as a flight there lays it (`Flown::new`): before, it stayed at the gate, and a shot drew only the far look, never the near land's disc round the eye. Among trees it counts what is no pop: under 32 m by the gate the eye goes down through a crown, and each leaf that sweeps past it counts (ticket 27: 87 frames of 389 by day, 11 with no trees, next to none by night). Fly the same eight times slower (`--pops=240`): what sweeps by changes less by as much, a true pop no less (4 frames of 1,327, one part each).

**Many pictures from one start** (`desk --views=<list> --shot=<start of their names>`: `desk/src/views.rs`): a world opened once, then each view of the list drawn whole and written, `<start>-<name>.rgba`. A line a view: its name, a latitude and longitude (or `gate`), its hour, then how high, m, how far left and how far down it looks, degrees, as `--from` has them: `shelf-400 1.16,41.20 13 400000,0,90`; `stone` for how far left: 2.5 m from the sunk stone there whose soil shows best, looking at it; `#` begins a remark. Nineteen views took some 90 s on the owner's card (2026-12-23), where each alone opens its world again. After those four words, what else is there: `on=foot` (one stands there, as the game is mostly played: in flight the air, the near shadows and the sky are drawn another way), `world=12` (another world), `worlds=beside` (those near enough waited for, each drawn by its own land), `dialled=13000` (its gate's first key pressed so long ago, ms), Drawn at High, as a game just installed, and timed so, unless told otherwise: `--quality=ultra`, as the owner plays (2026-12-26; every timing before it was at High).
`jumper=inside` or `jumper=31` (one at its controls there, flying, looking from the seat or from outside, so far off, m), `fires=30` (so many fires' light laid before the gate, nothing of them drawn), `near=12` (out in space, so many of its sun's radii from it, which 88.8 degrees up looks at), `trip=2.5` (so many seconds into the wormhole, the gate open: `dialled=20000`), with `--tries` `slides=1.4` (the eye carried to its right so fast, m/s, for a second before its picture, and the frame after it, `.next`: what is kept from frame to frame, on the move); `gate:4,13` for a place: so far to the gate's side and before it, m.
**With `--alike`** (and wherever more stands in a view than its place), each begins as if it were alone: its world opened in place again, its clock at `--now`'s, what goes by the frames' own clock (the sea, the northern lights, the gate's water) at one moment of it, its land made from nothing for that eye, at the first of a few shares of its detail (`SHARES`) with room for all it wants, in sight and in its shadow, so that its picture is the same whatever was seen before it, within 1 of 255, for twice the time; beside each, the frame after it (`<start>-<name>.next.rgba`), the eye and the clock still: what differs between the two is what flickers. It is read as the window has it, the jumper and the worlds beside in it; but what a window alone gives the sky's balls, their own grounds (`skyward.rs`), is not there: a moon or a planet not drawn by its own land is a plain ball. Where a land is short of room, as in a wood or among mountains, its mesh is so a little coarser than play's: play keeps what it can, which goes by the order things came in (the snow's picture moved by 64 of 255). Timed, it is as play has it. With `--time=200` each is timed in the place of its picture (its own scene alone, its eye and its clock still), its passes' middle times in `<start>-<name>.json`.

**Seen while they are drawn** (`desk/src/shown.rs`; the owner, 2026-12-25: "a switch somewhere to have all sessions show what they do"): while "Show runs" is lit on the overview's page Turns (`show.json`, beside the turns, told by `STARGATE_SHOW`), what a run with no window draws is copied into one, behind the others, titled as an open copy's; the last picture stays 3 s. Till the first, the game's own loading screen, by a thread of its own (the owner, the same day, of a window black for three minutes: "Did it hang?"): the steps the run is at (`shown::loads`, told by `Flown::new`, `Flown::settled` and `views/alone.rs`, forward only), its pulse going whatever is waited for. The pictures written are the same to the bit. A test that draws nothing shows nothing. A timing's too (the owner, 2026-12-26): with no loading screen, which would be drawn beside what is timed, and with nothing drawn in it while `bench::timed` counts its frames; a flight's is drawn between its beats, after each is timed. It opens before the first of them (`shown::stands`): opened with it, the longest took some 1 ms more; as it is, a view and a flight of world 3000 give the same figures seen or not. On Windows, never in a player's build.

**The new light's views** (`tools/today/light.mjs`; [the plan](../../../docs/rust-plan/15-the-new-light/03-the-steps.md), L1): the seventeen of `light.views`, taken (`take <folder>`), timed (`time <folder>`, in a turn of `--timing`), one alone again by its name after the folder, as when a merge moved it; a folder a set, out of git: a PNG a view, `figures.json`, which names the commit and the options each was taken by (the checkout's: build first). `compare.mjs --sets <before> <after>` then tells in one run how far apart each view is (the mean, the worst, the share of its pixels more than 2 apart, a picture of where), how still each is, what each takes the card, ends with 1 where one is more than `--worst` apart, and stops where one set lacks a view of the other's. The game's own options go at the end of `take` or `time`: `--glow=0`, none of the glow ([the light shown](the-light-shown.md)).

**The ground's detail by its size** (`desk --scales=150,400,1000`: `desk/src/scales.rs`; 9b, l, the owner's even rule, 2026-12-22: each size from 1 to 32 km within 1.5 times its neighbours, no size standing out, judged on the land's colour before the air): straight down at so many heights (km) over the place `--at` names (or by the gate), the land drawn without its air (`--before-air`, the frame's `u_albedo` told -1: `pass_colour` and the near land's passes give its colour as it is lit, through the eye's curve), in the middle half of the picture: how much its lightness ((2 R + 5 G + B) / 8) varies at 1, 2, 4, 8, 16 and 32 km, each the difference of two blurs an octave apart (three boxes each way, their widths not whole pixels), its water left out by its colour and read round, never across; a band finer than 6 pixels is not read. A line a height, and the most uneven neighbours. With `--shot=out/scales`, each height's picture. A view whose middle is mostly sea reads the star's glint as land: over land only.

**The reference drawing** (`desk --reference=250,400,1100`: `desk/src/reference.rs`; rust-plan/13, step 0, the owner, 2026-12-22: "start the plan"): straight down at so many heights (km) over the place `--at` names (or by the gate), the view as the game draws it against the same view drawn 4 x 4 as fine (`TIMES`), its mesh too, and averaged back in linear light, lit as the window's own pixels are (`bandsOver`), both once its land's shadow owes nothing more, every pixel of it from its map's finest level as if one stood there (each level read wherever it is held, as the bake reads its own: `every_level`), no page baked shown (`Afar::off`). Its finest squares are far more than the room's 128: the window is drawn a part at a time, halved till each part's squares (found under its pixels every 8, between 4 km under its ground and 9 over) fit in what may be pinned (`Made::pin`), the rest of each picture left. Compared in 144 parts by CIELAB's ΔE (1976): of each part's mean colour (as seen from afar) and the mean of its points' (as seen up close); the aim, under 3 (`AIM`). With `--shot=out/ref`, each height's two pictures, `-drawn.rgba` and `-reference.rgba`, the window's size; with `--again` too, the references read from there as they were written before, not drawn again (minutes each): only against one taken at the same `--now` and `--hour`, the light not being the same otherwise. With `--bare` a view from high up settles in seconds (its trees too small to see). With `--levels` the reference is all red (the finest level): its check. What is finer than a pixel of the reference is as the land's rules give it at that size: the game's own land four times as fine, not a truth finer than that.

**A sea by its wind** (`world/examples/sea_winds.rs`, 2026-12-30): each world told, its pull and its air, then where its open seas are most and least stirred, with the wind, its room, the waves and the swell there. In a turn,
`cargo run --profile live -p world --example sea_winds -- 4 3000 20` (threads, worlds).

**A river or a shallow sea of a world** (`world/examples/waters.rs`, 2026-12-25): the tests by water keep their places by latitude and longitude too. In a turn, `cargo run --profile live -p world --example waters -- 6 3000` (threads, world) tells warm rivers wide enough to walk into, with their banks, and sea shallow enough to stand in: put in `desk/tests/sea.rs` when it says there is no river. **The gates to test on** (`world/examples/gates_to_test.rs`, 2026-12-29): in a turn, `cargo run --profile live -p world --example gates_to_test -- 4 100000 300` (threads, first seed, how many) looks at those the file has and at so many worlds more, some 2 s each on four threads, and writes `world/src/tried/gates.tsv`: for each biome and each ground the gate best inside it, then the mildest, no world for two; `… 4 103000 7000 swamp,jungle` at these biomes' worlds alone, for what is rare. Done when `world/tests/tried.rs` says the land has moved.

**Whether its rivers run down** (`world/examples/rivers`, 2026-12-26, rust-plan/24): in a turn, `cargo run --profile live -p world --example rivers -- 6 3000 60` (threads, world, squares of its map; `open` in place of these: brooks and rivers of its warm open land and which way each runs, to stand a test by; `troughs 30`: how much of a U its glaciers' valleys are; `falls 30`: the widest falls into them; `cones 40`: how far its rivers run under its volcanoes or over them) walks along rivers wide enough
to see, some 20 km each way, on the land as it is drawn near, and tells how far each one's water climbs on its way down and where the worst are; then how far the squares' own land lies under their beds, and what the rivers say of themselves against what was walked (their fall, their length, their bends; their speed by how steep they are). **Its places lie between 45 degrees either side of the equator** unless told otherwise (`… 6 3000 250 45 90`: from 45 to its poles), picked by their squares' own numbers (`walk::picked`), so that two versions of a land are walked from the same ones: two walks from other places are no comparison. `… 6 3000 at <lat,lon> <lat,lon>`
tells every step of one walk; `… 3 3000 square <lat,lon>` prints a finest square's land, and its rivers' beds; `… 8 3000 steep 40` how much of the mountains' rivers (so many places) is how steep, the widest of each kind to look at, and how many stand on a bank of their own, the land 30 and 60 m off lower than their water; `… 8 3000 across <lat,lon> …` the land across the river nearest each place, from 400 m above it to 400 below; `… 3 3000 lakes` the forty lakes most water runs to, and where the greatest river of each comes to it: places to look at one.

**Where plants stand thickest** (`world/examples/plants.rs`, 2026-12-25): in a turn, `cargo run --profile live -p world --example plants -- 5 3000 500 7` (threads, world, places, told a family) goes over a world's
land evenly and tells, of bushes, small plants, cacti and mushrooms, the places with the most within 40 m, each with its latitude, longitude and hour as a list of views takes them; and where most sorts of plant are in flower within 9 m on the pictures' day. 90 s for world 3000; world 27 not done in 8 minutes, stopped.

**A place of each kind, to look at and to time** (`world/examples/spots.rs`, 2026-12-23): a change of the land's rules moves every place kept by its latitude and longitude. In a turn,
`cargo run --profile live -p world --example spots -- 5 3000 12 4 250` (threads, world, places, km a side, step) looks a world's most mountainous places over, no window, in half a minute: of each cover and each band of slopes, the most even ground, with the `--at` and the `--hour` (late morning there) that `desk` takes. Of the sea so, by how warm its water is, the deepest all round: `--example cold_seas -- 8 3000` (`world/examples/cold_seas.rs`).

**Walls left in the land by a rule** (`world/examples/walls.rs`, 2026-12-26): in a turn, `cargo run --profile live -p world --example walls -- 2 28 300` (threads, world, places) looks along lines over places spread round a world, 40 s,
for ground that jumps by 2 m and more within a quarter of one, its glaciers' cracks counted apart; `-- 2 28 42.058 162.244 2000 40` (place, m a side, m between its lines) goes over one.

**What the jumper tells of** (`desk/examples/sights.rs`, 2026-12-26): in a turn, `cargo run --profile live -p desk --example sights -- 5 3000 1` (threads, worlds) lists each world's places ([places](the-jumpers-hud-places.md)): name, fact, latitude and longitude as `go` takes them, how far each moved to its true summit or its ice; how long finding and reading them took. **Where each kind of ground lies** (`desk/examples/underfoot.rs`, 2026-12-27): in a turn, `cargo run --profile live -p desk --example underfoot -- 4 0.0 3000`: the flattest places of each kind the boots tell apart, for `go` and `spot`.

**One view with several versions of its shaders** (`desk --tries=<folder>`, 2026-12-23): what a change costs, or a part taken out, from one start of the game in place of a build and a world's
loading each. `node tools/today/tries.mjs <folder> <versions.mjs>` lays the versions out (each a list of changes over the shaders as they are, or a commit); with `--views` so at each view of a list; with `--time=100` each is timed, with
`--shot=out/x` each one's picture is written, those built in first and last. Not for a new binding or table (told so), nor for what is painted once and kept (the ground's rings, the pages baked for
afar): that stays as it was painted. Run it once for the pictures first: its shaders are then compiled, and the timing after takes a minute.

**Flying, not standing** (`desk --level=8,60,60`, 2026-12-23; `tour::level`): what a beat takes the card, first standing still, then level over the land from `--at`'s place northward, for so many seconds, so high over
its ground (m), at so many m/s; and how many tiles of the near ground were painted meanwhile. A still view (`--time`) has none of what comes in as one moves: it told 9 ms where flying took 20.

**`whole.mjs`** is the one to use: each view made wholly by us, from its seed, its place and its hour, and compared; `told.mjs` then says which of the numbers told differ from today's. Only the woods' colours are borrowed from the view (phase 4).

## What is modular

A view: [its recipe](../recipes/a-view-of-today.md). The 30 views of phase 9 begin with these.

## What must hold

- How far apart two pictures are is told right: `how far two pictures are apart`.
- A version of the shaders has its changes, each told once and once only: `a version has its changes, its line ends as they were, and none that is not there once`.
- A PNG is written whole: `a picture begins and ends as a PNG does`; read again the same: `a picture written is read again the same, and one of another making refused`.
- Two sets of views are told apart right: `two sets of views told: how far apart, how still, what each took`.
- What a list says is read, and a wrong word refused: `a_list_s_views_are_read_and_a_wrong_line_refused`; the new light's list is whole: `the new light has its views, each named once, and one is taken again by its name`.
- A picture shows the hour asked, its world's clock held while all of it is waited for: `a_picture_shows_the_hour_asked_however_long_it_waited`.

## Why so

The calls taken down, not the game's code asked: the same for any of its passes, and nothing in the game is changed for it.

**How much is too much?** `compare.mjs` only tells. The figures of [land](land.md), "State", are to be had again. The plan's bounds: 0.2 of 255 on average, 3 for 99.9 % of the pixels. `ground` and `giant` are over them by what stands there and throws its shadow (the gate, trees: phases 4 and 6).

## Cost

A view written out: some 20 s. Compared: 1 s. One copy of either game at a time when anything is timed.

## State

Works. All views written 2026-12-17 from the game this branch holds, as are the rules' answers.

# A world flown over

## Job

The program's own use of all this: a world made from its seed, flown over from its ground to space, walked on plainly, or drawn at a place and an hour to compare.
**Not its job**: playing (phase 5 moves it to `sim`); the window ([its page](window-and-devices.md)).

## Owns

- `desk/src/made.rs`
- `desk/src/flown.rs`
- `desk/src/start.rs`
- `desk/src/shot.rs`
- `desk/src/tour.rs`
- `desk/src/live.rs`
- `desk/src/pool.rs`
- `desk/src/forest.rs`
- `desk/src/afield.rs`
- `desk/src/groups.rs`
- `desk/src/crowns.rs`
- `desk/src/canopy.rs`
- `desk/src/blossom.rs`
- `desk/src/lying.rs`
- `desk/src/quarry.rs`
- `desk/src/sprigs.rs`
- `desk/src/specked.rs`
- `desk/src/turfed.rs`
- `desk/src/meadowed.rs`
- `desk/src/underfoot.rs`
- `desk/src/walking.rs`
- `desk/src/beats.rs`
- `desk/src/controls.rs`
- `desk/src/piloting.rs`
- `desk/tests/jumper.rs`
- `desk/tests/whole.rs`

**Door**: `Flown` (`new`, `again`, `beat`, `later`, `high`, `now`, `since`, `settled`, `wide`, `let_go`; `bare`: its land alone; its beats, `beats.rs`: `go`, `held`, `step`, `keep`, `kept`, `play`, `walk`, `sit`; `ship`, `seated`), `Hands`, `beats::BEAT`; `controls::Controls` (`read`, `let_go`), `Held`, `Seen`, `named`; `piloting::Piloting` (`parked`, `beat`, `eye`, `off`, `beside`, `bodies`; `flying`), `SPOT`, `REACH`; `Made` (`new`, `beat`, `squares`, `stars`, `waits`); `start::From`; `shot::whole`; `tour::flown`; `live::made`; `forest::Forest` (`new`, `beat`, `taken`, `waits`, `layer`: its trees, [trees drawn](trees-drawn.md)), `pool::Grown` (`new`, `taken`, `looks`, `model`, `waits`; `layer`: which of the trees' pictures is one of the pool's, each made as it comes onto the card; `near`, `want`: the larger pictures of those standing nearest; `afar`, `dots`: what the trees drawn by their pictures and as dots are told; `own`), `afield::Afield` (`beat`, `waits`; `Asks`, `stood`: its far trees by the tile, made on the jobs' threads), `groups` (`page`: the trees of the far groups' pictures; `PAGES`, `PICTURES`, `PAGE`, `CONIFERS`, `SHARES`), `crowns` (`crowns_of`, `cover_crowns`: the woods' colour from afar read off the trees' pictures; `Crowns`, `Read`, `Now`, `CoverCrowns`, `VIEWS`), `canopy::Canopy` (`read`, `tell`, `told`, `kind`: those kept for a world), `Forest::crowns` (what the land is told of them, when it has changed), `Forest::stood` (a number that changes as its trees come: the sun's maps are drawn again then), `Afield::within`, `there`, `Grown::there`, `Grown::canopy`, `Flown.crowns_told`, `blossom` (`KIND`, `colour`, `flowering`: the small blossoming trees' flowers through their year), `lying::Lying` (`new`, `beat`, `taken`, `waits`: what lies among its trees, [things drawn](things-drawn.md)), `quarry::Quarry` (its rocks made on a job's thread, with their grain), `sprigs::Sprigs` (`new`, `put`, `looks`: the plants' models and their year; `sprigs::made`, `Sprig`; `Sprigs::painted`, `ball`: a kind's own numbers as its pictures are painted), `Quarry::paint`, `unpainted`, `specked::Specked` (`new`, `beat`, `waits`: the tiles of the things far off, big or small; `specked::Asks`, `lain`), `Lying::waits_far` (the grass near is its own too: `turfed::Turfed`, `new`, `beat`, `waits`, and the grass far off, `meadowed::Meadowed`, the same: [grass](grass.md)), `Lying::big` and `walking::Walking` (`step`: who walks, by [play](play.md)'s step), `walking::EYES`; `underfoot::met` (what whoever walks meets near him: [play](play.md)), `Lying::cast` (those that throw a shadow into one of the sun's maps), `pool::Model`.

Door sum: `b3550953`

## In and out

`desk --world=3000` (or `3000,planet-3000-3-moon-3`), with `--from`, `--hour`, `--now`, `--pace`, `--clear`, and `--gate` (where its gate is said to stand: a view of today's is compared at today's gate, `whole.mjs` and the test tell it from today's answers): `--help` tells them. A picture without a window: `--shot=<file>`; so `--world=114 --hour=15 --clear --from=0,0,500,0,5 --shot=out/x.rgba` is seed 114 at 15:00, 500 m over its gate (`--from`: east and south of the gate, up, m; turned left and down, degrees: all five). In the window: the keys of `Fly`, F on foot and back, PageUp and PageDown an hour later and sooner. `--tour=20`: a flight without a window, each beat timed.

## How it is built

One beat: squares asked for round the eye, pieces chosen, what they lack made, the moment told, the frame drawn; what came back of the last ones taken in. Flying goes by the eye's height: a share of it a second. On foot one stands 1.7 m over the triangles drawn.

Its beats (`beats.rs`): each frame, as many beats of 1/120 s as are due, each told what is asked in it (`sim::beat::Asked`): from the window's keys and mouse through the player's binds (`controls.rs`, `Flown::held`), from a test's hands (`go`), or from a file kept before (`play`). On foot by `walking.rs`; a free eye by its hands; or sat in the puddle jumper's pilot's seat (`piloting.rs`): it is parked by the gate once the ground there is at hand (today's `SHIP_SPOT`), sat in with the use key from within 8 m of it, on foot, and left by its leave key held, to stand behind its ramp. Each beat `Piloting::beat` tells `sim::flying` the world it is by (its pull, its air, its sea, its highest land, its turning: none while the clock is held), the land under it (the bed itself for its legs, the sea's top too for its radio altimeter) and the sky's bodies as play meets them (`told`, from the hour's heavens: today's `bodiesOf` and `moonGroundsOf`); the chart laid anew under it, its turn and its speed are told on the new one. The eye is the pilot's, the jumper's turn and its speeding up felt very faintly, rolled with it.
`live`: a view of today's with its land alone made here, under its own recorded light.

## What is modular

Nothing: it is the plainest use there is, and goes when `sim` and `game` come.

## What must hold

- The land, the sky and the light of ten views, from a seed, a place and an hour alone, are today's: `whole_worlds_are_drawn_as_today` (on a machine that has them).
- On foot one is always as high over the ground, with no jump: `one_walks_on_the_ground`.
- A beat asks for no memory: `a_beat_of_a_whole_world_asks_for_no_memory`.
- The jumper is walked to, sat in by the use key, powered, lifted, put in flight mode, flown up and round, the eye with it and banked, and left; all of it kept and played again ends at the same place to the bit: `the_jumper_is_sat_in_flown_and_left`.
- Nose up at full throttle it leaves the air, is kept from the planet's middle, goes into space mode by itself (its drive past 100 km/s) and out among the stars past thirty radii, the eye with it: `it_flies_up_into_space`.

## Why so

It waits for its world before it opens: a trip that shows nothing to wait for is phase 6's.

## Cost

[A moment](a-moment.md); [the land on the card](the-land-on-the-card.md).

## State

Works. A free eye goes through water as through air. The jumper is flown (2026-12-20) but not drawn, nor its cabin walked in: one sits in it from beside it, the pilot's eyes a set height over his seat till his body is moved; no HUD, no view from outside, no controller read; another world's frame does not take it yet (`sim::near` says when; the worlds are not made ahead here); a small moon is a ball to it.

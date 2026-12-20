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
- `desk/tests/whole.rs`

**Door**: `Flown` (`new`, `again`, `beat`, `go`, `walk`, `later`, `turn`, `high`, `now`, `since`, `settled`; `bare`: its land alone), `Hands`; `Made` (`new`, `beat`, `squares`, `stars`, `waits`); `start::From`; `shot::whole`; `tour::flown`; `live::made`; `forest::Forest` (`new`, `beat`, `taken`, `waits`, `layer`: its trees, [trees drawn](trees-drawn.md)), `pool::Grown` (`new`, `taken`, `looks`, `model`, `waits`; `layer`: which of the trees' pictures is one of the pool's, each made as it comes onto the card; `near`, `want`: the larger pictures of those standing nearest; `afar`, `dots`: what the trees drawn by their pictures and as dots are told; `own`), `afield::Afield` (`beat`, `waits`; `Asks`, `stood`: its far trees by the tile, made on the jobs' threads), `groups` (`page`: the trees of the far groups' pictures; `PAGES`, `PICTURES`, `PAGE`, `CONIFERS`, `SHARES`), `crowns` (`crowns_of`, `cover_crowns`: the woods' colour from afar read off the trees' pictures; `Crowns`, `Read`, `Now`, `CoverCrowns`, `VIEWS`), `canopy::Canopy` (`read`, `tell`, `told`, `kind`: those kept for a world), `Forest::crowns` (what the land is told of them, when it has changed), `Forest::stood` (a number that changes as its trees come: the sun's maps are drawn again then), `Afield::within`, `there`, `Grown::there`, `Grown::canopy`, `Flown.crowns_told`, `blossom` (`KIND`, `colour`, `flowering`: the small blossoming trees' flowers through their year), `lying::Lying` (`new`, `beat`, `taken`, `waits`: what lies among its trees, [things drawn](things-drawn.md)), `quarry::Quarry` (its rocks made on a job's thread, with their grain), `sprigs::Sprigs` (`new`, `put`, `looks`: the plants' models and their year; `sprigs::made`, `Sprig`; `Sprigs::painted`, `ball`: a kind's own numbers as its pictures are painted), `Quarry::paint`, `unpainted`, `specked::Specked` (`new`, `beat`, `waits`: the tiles of the things far off, big or small; `specked::Asks`, `lain`), `Lying::waits_far` (the grass near is its own too: `turfed::Turfed`, `new`, `beat`, `waits`, and the grass far off, `meadowed::Meadowed`, the same: [grass](grass.md)), `Lying::big` and `walking::Walking` (`step`: who walks, by [play](play.md)'s step), `walking::Paced` (its beats and its asks kept), `walking::asked`, `BEAT`, `EYES`; `Flown::keep`, `kept`, `play`; `underfoot::met` (what whoever walks meets near him: [play](play.md)), `Lying::cast` (those that throw a shadow into one of the sun's maps), `pool::Model`.

Door sum: `3ba8606e`

## In and out

`desk --world=3000` (or `3000,planet-3000-3-moon-3`), with `--from`, `--hour`, `--now`, `--pace`, `--clear`, and `--gate` (where its gate is said to stand: a view of today's is compared at today's gate, `whole.mjs` and the test tell it from today's answers): `--help` tells them. A picture without a window: `--shot=<file>`; so `--world=114 --hour=15 --clear --from=0,0,500,0,5 --shot=out/x.rgba` is seed 114 at 15:00, 500 m over its gate (`--from`: east and south of the gate, up, m; turned left and down, degrees: all five). In the window: the keys of `Fly`, F on foot and back, PageUp and PageDown an hour later and sooner. `--tour=20`: a flight without a window, each beat timed.

## How it is built

One beat: squares asked for round the eye, pieces chosen, what they lack made, the moment told, the frame drawn; what came back of the last ones taken in. Flying goes by the eye's height: a share of it a second. On foot one stands 1.7 m over the triangles drawn.
`live`: a view of today's with its land alone made here, under its own recorded light.

## What is modular

Nothing: it is the plainest use there is, and goes when `sim` and `game` come.

## What must hold

- The land, the sky and the light of ten views, from a seed, a place and an hour alone, are today's: `whole_worlds_are_drawn_as_today` (on a machine that has them).
- On foot one is always as high over the ground, with no jump: `one_walks_on_the_ground`.
- A beat asks for no memory: `a_beat_of_a_whole_world_asks_for_no_memory`.

## Why so

It waits for its world before it opens: a trip that shows nothing to wait for is phase 6's.

## Cost

[A moment](a-moment.md); [the land on the card](the-land-on-the-card.md).

## State

Works. One goes through water as through air, and up any slope.

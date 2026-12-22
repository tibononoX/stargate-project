# A world flown over

## Job

The program's own use of all this: a world made from its seed, flown over from its ground to space, walked on plainly, or drawn at a place and an hour to compare.
**Not its job**: playing (phase 5 moves it to `sim`); the window ([its page](window-and-devices.md)).

## Owns

- `desk/src/made.rs`
- `desk/src/flown.rs`
- `desk/src/played.rs`
- `desk/src/start.rs`
- `desk/src/shot.rs`
- `desk/src/tour.rs`
- `desk/src/pops.rs`
- `desk/src/live.rs`
- `desk/src/pool.rs`
- `desk/src/forest.rs`
- `desk/src/afield.rs`
- `desk/src/sight.rs`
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
- `desk/src/switching.rs`
- `desk/src/ahead.rs`
- `desk/src/beside.rs`
- `draw/shaders/pass/others.wgsl`
- `desk/tests/jumper.rs`
- `desk/tests/whole.rs`
- `desk/tests/trees.rs`

**Door**: `Flown` (`new`, `again`, `respawn`, `beat`, `later`, `high`, `now`, `since`, `settled`, `wide`, `let_go`; `bare`: its land alone; its beats, `beats.rs`: `go`, `held`, `step`, `keep`, `kept`, `play`, `walk`, `sit`; `ship`, `seated`; `motion`, `paced`, `widen`, `detailed`, `detail`: the [screens](screens.md)' settings), `Hands`, `beats::BEAT`; `controls::Controls` (`read`, `let_go`, `using`: the use key down; `own`, `speed`: the keys and the mouse as set), `Held`, `Seen`, `named`; `piloting::Piloting` (`parked`, `beat`, `eye`, `off`, `beside`, `bodies`, `over_to`; `flying`), `SPOT`, `REACH`; `switching::Others` (`gone`); `ahead::Making` (`ask`, `beat`, `has`, `take`, `ready`, `made`, `held`, `let_go`), `Ahead`, `WorldId`; `Made::ahead`, `placed`, `let_go`, `enter`, `made::OTHERS`; `Made` (`new`, `beat`, `squares`, `squares_of`, `stars`, `waits`); `beside::seen_there`, `Beside`, `Flown::drawn_beside`, `Flown::beside_took` (what the scene beside took on the card, ms), `Flown::sent` (what was sent read back, its scene's and the one's beside it); `start::From`; `shot::whole`; `tour::flown`; `pops::flown`, `told`, `Pop` (the flight that tells pops: plan, part 11; `--pops`, `--pops-see`), `pops::finer` (its second measure, `--pops-finer`: down the same flight, at a few heights, the view against the same drawn with its land twice as fine, its pieces by `Flown::detail`, its map's levels asked for from twice as high by `Flown.finer`: what it lacks there); `pops::Over` (`GATE`, `there`: both flown by the gate, or over the place `--at` names, as high over its ground there); `live::made`; `forest::Forest` (`new`, `beat`, `taken`, `waits`, `layer`: its trees, [trees drawn](trees-drawn.md)), `pool::Grown` (`new`, `taken`, `looks`, `model`, `waits`; `layer`: which of the trees' pictures is one of the pool's, each made as it comes onto the card; `near`, `want`: the larger pictures of those standing nearest; `afar`, `dots`: what the trees drawn by their pictures and as dots are told; `own`), `afield::Afield` (`beat`, `waits`, `occlude`; `Asks`, `stood`: its far trees by the tile, made on the jobs' threads), `Forest::occlude`, `Forest::trunks`, `Forest::trunk` and `Grown::feet` (the trees' trunks near a place, posts for whoever walks, as thick as each model's trunk is drawn, `pool::Model::foot`: [play](play.md)), `sight::Sight` (`look`, `stands`, `rise`, `in_view`, `hidden`, `shows`, `shows_under`: what the player can see this beat), `Grown::tops`, `groups` (`page`: the trees of the far groups' pictures; `PAGES`, `PICTURES`, `PAGE`, `CONIFERS`, `SHARES`), `crowns` (`crowns_of`, `cover_crowns`: the woods' colour from afar read off the trees' pictures; `Crowns`, `Read`, `Now`, `CoverCrowns`, `VIEWS`), `canopy::Canopy` (`read`, `tell`, `told`, `kind`: those kept for a world), `Forest::crowns` (what the land is told of them, when it has changed), `Forest::stood` (a number that changes as its trees come: the sun's maps are drawn again then), `Afield::within`, `there`, `Grown::there`, `Grown::canopy`, `Flown.crowns_told`, `blossom` (`KIND`, `colour`, `flowering`: the small blossoming trees' flowers through their year), `lying::Lying` (`new`, `beat`, `taken`, `waits`: what lies among its trees, [things drawn](things-drawn.md)), `quarry::Quarry` (its rocks made on a job's thread, with their grain), `sprigs::Sprigs` (`new`, `put`, `looks`: the plants' models and their year; `sprigs::made`, `Sprig`; `Sprigs::painted`, `ball`: a kind's own numbers as its pictures are painted), `Quarry::paint`, `unpainted`, `specked::Specked` (`new`, `beat`, `waits`: the tiles of the things far off, big or small; `specked::Asks`, `lain`), `Lying::waits_far` (the grass near is its own too: `turfed::Turfed`, `new`, `beat`, `waits`, and the grass far off, `meadowed::Meadowed`, the same: [grass](grass.md)), `Lying::big` and `walking::Walking` (`step`: who walks, by [play](play.md)'s step; `map`, `panned`, `is_panned`, `map_eye`: the star map's ground, the camera raised over him and moved by hand; `aloft`: the same over the free camera, flying, as today's `groundView`), `walking::EYES`; `underfoot::met` (what whoever walks meets near him: [play](play.md)), `Lying::cast` (those that throw a shadow into one of the sun's maps), `pool::Model`.

**The world's frame** (`played.rs`, 2026-12-22): `played::beat` (with `played::With`): play told what is held, the reports and the grounds told, the world's beat, its parts timed, the worlds' grounds; one door for the game's window and the Ascended Editor, so a step added is the editor's at once. The holder meets a lost card first, draws the scene after it and calls `Flown::sent`.

Door sum: `bb232c4c`

## In and out

`desk --world=3000` (or `3000,planet-3000-3-moon-3`), with `--from`, `--hour`, `--now`, `--pace`, `--clear`, and `--gate` (where its gate is said to stand: a view of today's is compared at today's gate, `whole.mjs` and the test tell it from today's answers): `--help` tells them. A picture without a window: `--shot=<file>`; so `--world=114 --hour=15 --clear --from=0,0,500,0,5 --shot=out/x.rgba` is seed 114 at 15:00, 500 m over its gate (`--from`: east and south of the gate, up, m; turned left and down, degrees: all five). In the window: the keys of `Fly`, F on foot and back, PageUp and PageDown an hour later and sooner. `--tour=20`: a flight without a window, each beat timed.

## How it is built

One beat: squares asked for round the eye, pieces chosen, what they lack made, the moment told, the frame drawn; what came back of the last ones taken in. Flying goes by the eye's height: a share of it a second. On foot one stands 1.7 m over the triangles drawn.

Its beats (`beats.rs`): each frame, as many beats of 1/120 s as are due, each told what is asked in it (`sim::beat::Asked`): from the window's keys and mouse through the player's binds (`controls.rs`, `Flown::held`; on foot and in a free eye the arrows and the right stick turn the view at the player's speeds, the mouse's up and down turned if asked, the left stick along its curve; the camera on foot follows as softly as set, `Walking::soft`), from a test's hands (`go`), or from a file kept before (`play`). On foot by `walking.rs`; a free eye by its hands; or sat in the puddle jumper's pilot's seat (`piloting.rs`): it is parked by the gate once the ground there is at hand (today's `SHIP_SPOT`), sat in with the use key from within 8 m of it, on foot, and left by its leave key held, to stand behind its ramp; put back where it was, one sat in it or not, by `--resume` (`resume.rs`). Each beat `Piloting::beat` tells `sim::flying` the world it is by (its pull, its air, its sea, its highest land, its turning: none while the clock is held), the land under it (the bed itself for its legs, the sea's top too for its radio altimeter) and the sky's bodies as play meets them (`told`, from the hour's heavens: today's `bodiesOf` and `moonGroundsOf`); the chart laid anew under it, its turn and its speed are told on the new one. The eye is the pilot's, the jumper's turn and its speeding up felt very faintly, rolled with it.

From world to world (`switching.rs`, each frame, sat in the jumper in space): `sim::near` says which of the system's worlds are to be made ahead, to have a scene, to be let go. One wanted is asked of the worlds' store (`Made::ahead`: four held beside its own, `OTHERS`, as many as `sim::near::HELD_MOST` lets it hold; with two, a third world near was never made, its choice asking each frame of a full store), made on the jobs' threads; the nearest that is to have a scene gets its sky and its land (`Over`, on a job) and its scene with its programs (asked on the card's thread, compiled aside). The gate's planet is among the worlds near too (its moons' planet: the way back to it). One's own moon's reach is never under the one at which it took the jumper (its Hill sphere, or six of its radii: `sim::near`'s), or its planet would take it back at once. When its frame takes the jumper and all of that is ready, it is this world from that beat on: the `Over`, the scene and the forest change hands, the world left stays held, its sky and its land kept as made, with a scene opened anew (`Making::keep`: the one that drew it till then holds what was near its eye, the jumper, its woods, which a scene beside is never told); the new sky's hour is told at once and the jumper passed over (`Piloting::over_to`: `sim::flying`'s `seen_from` and `gone_over`). Nothing waits on a cover: till it is ready the jumper stays in the frame it was in, kept out of the body.

Another world's land beside one's own (`beside.rs`, phase 9a, step 4; today's `heldWorlds.ts` `others`): the nearest moon or planet the jumper nears whose scene is ready, with air or without, its relief wider than half a pixel (`sim::near::LAND_PX`), or the world left at the last switch (`Others.left`: drawn till then by its own scene, it stays so, no pop to its ball, and is not let go of while it is), at any height (the owner, 2026-12-22: "Remove that limit completely"; under 100 km the sky's bodies are where they are from the ground under the eye, the ring of its air told the sky from there). The worlds near are chosen in space, the jumper flown (`sim::near`), and on the chart and on foot from the eye, none taking it there. The world left goes back to its ball once its relief is under half a pixel and its ball's ground is kept as the sky asks for it (`Others.balls`, told by `Skyward::tell`; the finer one too if it is drawn 250 px wide or more), and only while it is out of the view: a ball and its world's own scene are not lit alike yet, seen at a crescent with air (BUGS.md), so it changes where none sees it. The eye is carried over to it each beat as the jumper is at the switch (`seen_there`: its place from the moon's middle and its ways, out of this land's frame into the system's, then into the moon's, `heavens.axes` each); that world's squares are asked round it in the same beat as one's own (`Made::beat`: a world whose eye is not told keeps none), its pieces chosen, its moment told, and its scene draws a whole frame of its own, seen as far aside as this one's next (`Scene::aside_as`). This one's sky then leaves its ball out (`Moment::apart`: its radius told below nought) and its sky's pass lays the other's colour in first where the other's depth is nearer than all of its own land (`pass/others.wgsl`: both depths are 0.05 m over how far, the eye the same), and round it, where the way passes through its air (as far as its `u_planetLight` reach), the sky its own scene drew there: its air as it draws it, over the stars behind, at the farthest depth there is; this one's sky is drawn only where neither drew anything. Both are seen through this world's own air between the eye and them (`airOver`, 2026-12-22, the owner: a nearer world's air over a farther body): from in its air as its sky lays its air over what shines beyond (its light that way as seen, laid over them by `throughAir`, as through its mist), from space as `globeOver` lays it round its ball, along the way only as far as what is beside (how far from its depth and the way's length). Far out (199 radii), where its ball is among the sky's bodies, none. No gate world's moon comes near enough today for its land to be drawn beside from in its planet's air, so that case was not seen. Told to the scene only as it changes (`Scene::beside`, which of those made and at what size). When the moon's frame takes the jumper, that scene, which drew all of it the beat before from the same eye, is the one drawn: nothing of the moon changes at the switch. Its light and its ground's colours read back as its own scene's are (`Flown::sent`). Its land as fine as one's own (`Making::ask` is told the player's `Detail`). Out of the view (`beside::in_view`: its land and its air, with room for a window as tall as wide and a tenth of a radian more) it is not drawn, its squares still asked round its eye, so that it is drawn the beat it comes in; its ball is then in the sky, out of the view too. Its scene has no near ground's rings (`Scene::ground_rings`, made the first time an eye comes within 50 km of its land: some 320 MB of the card's).
`live`: a view of today's with its land alone made here, under its own recorded light.

**What is not seen is not drawn** (`sight.rs`, the owner, 2026-12-13 and 2026-12-21: "proper culling should ALWAYS apply"). Each beat, before anything is listed, the sight is told the eye and its view, then what hides: every far tile's patches of 90 m, each its ground at its lowest, 8 m higher where its wood is thick (`Afield::occlude`). It rises them, nearest first, into a skyline round the eye (`sim::skyline`, 512 ways), each lowered by the planet's fall and by how loosely the land drawn may lie under the true ground (0.4 of its points' spacing, as today's `LOOSE`). Then every renderer asks `shows` (a ball) or `shows_under` (a ball no higher than a top) of all it lists: the near trees one by one, the far tiles' dots by the tile and their pictures by the patch, the rocks and plants near one by one and far by the tile, the grass's cards by the cell and its blades by the patch, the gate with its lines, DHD, horizon and kawoosh by the gate's ball, the jumper by a ball of 12 m (left out, it still casts its shadow), the walker by his. The leaves are drawn depth first, then lit once a pixel. Not the GPU's depth of the last frame: what comes into view would show a frame late; the same frame's would need every list made on the card. It errs only toward drawing: what hides is taken as low as it may be, what is hidden as high, so the picture is the same.

## What is modular

Nothing: it is the plainest use there is, and goes when `sim` and `game` come.

## What must hold

- The land, the sky and the light of ten views, from a seed, a place and an hour alone, are today's: `whole_worlds_are_drawn_as_today` (on a machine that has them).
- On foot one is always as high over the ground, with no jump: `one_walks_on_the_ground`.
- A beat asks for no memory: `a_beat_of_a_whole_world_asks_for_no_memory`.
- What the player cannot see is not drawn: every program of the frame drawn over the land is listed by a renderer that asks the sight, the skyline is risen before any of them, the leaves are drawn depth first; a new one that does not fails: `every_renderer_asks_the_sight`. The land hides what stands behind it: `the_land_hides_what_is_behind_it`.
- The jumper is walked to, sat in by the use key, powered, lifted, put in flight mode, flown up and round, the eye with it and banked, and left; all of it kept and played again ends at the same place to the bit: `the_jumper_is_sat_in_flown_and_left`.
- From the gate's world to its biggest moon: up clear of its world, at the moon, whose own world is made ahead as it is neared; its frame takes the jumper, which comes down and lands on it: `it_flies_to_a_moon_and_lands_on_it`.
- A small moon's land (seed 107's smallest, 180 km) is drawn beside the planet's from the same eye, its ball out of the sky, and taken over at the switch with no pop: the first frame after differs from the last before no more than the frames before did from one another: `a_small_moon_s_land_is_drawn_beside_and_taken_over_unchanged`, and then the planet left, with its air, drawn beside the moon's from the first frame after (the same test). The eye over another world is the same place and the same ways: `an_eye_seen_from_its_own_world_is_where_it_was`, `an_eye_over_another_world_is_the_same_place_and_ways`; the moon's ball is left out of the sky: `a_body_drawn_beside_is_left_out_of_the_sky` (`world/src/moment/mod.rs`).
- Nose up at full throttle it leaves the air, is kept from the planet's middle, goes into space mode by itself (its drive past 100 km/s) and out among the stars past thirty radii, the eye with it: `it_flies_up_into_space`.

## Why so

It waits for its world before it opens: a trip that shows nothing to wait for is phase 6's.

## Cost

[A moment](a-moment.md); [the land on the card](the-land-on-the-card.md).

## State

Works. A free eye goes through water as through air. The jumper is flown (2026-12-20) but not drawn, nor its cabin walked in: one sits in it from beside it, the pilot's eyes a set height over his seat till his body is moved; no HUD, no view from outside, no controller read; a moon's land is drawn beside the planet's and taken over unchanged (phase 9a, 2026-12-21), and the planet left beside the moon's, with its air (seed 107's and 3000's: looked at), but one world beside one's own at a time, only from over one's own air (`ORBIT_FROM`: down at a moon, its planet becomes its sky's ball again under 100 km), not a big moon's whose frame takes the jumper before its relief is half a pixel wide (seed 3000's, at 320 pixels: none of the flight to it is drawn beside), and the gate's worlds have no moon with air (none in 600 seeds: those go round giants); what was kept of a flight is not the same to the bit across a switch (when a world is ready is not said by the beat). The scene beside draws a whole frame of its own, its sky too, of which its land and its air are laid in: 0.9 ms on the card at 1600 x 900 (f70074db).

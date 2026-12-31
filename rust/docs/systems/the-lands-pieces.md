# The land's pieces

## Job

Which pieces of land an eye sees, each as fine as it is near; which are to be made, in which order, and what their rule is given; which pages of finer relief they read.
**Not its job**: making and drawing them, which the card does ([the land on the card](the-land-on-the-card.md)); the land's heights ([relief](relief.md)); the squares they are made from ([worlds](worlds.md)).

## Owns

- `world/src/pieces/mod.rs`
- `world/src/pieces/nodes.rs`
- `world/src/pieces/bounds.rs`
- `world/src/pieces/round.rs`
- `world/tests/pieces.rs`
- `world/tests/dry_ground.rs`

**Door**: `Land` (`new`, `beside`: one drawn only beside another world's, room for `BESIDE_ROOM` pieces at first, no pages held; `room`, `whole_room`; `pages_room`: how many pages it holds at the most; `beat`, `paged_most`: how many pages a beat that is seen may ask, `PAGING` or fewer; `hung`: how far walls hang from its edges, `apart`: how far off its water is drawn apart from its bed, told it by the waves, `lacks`: whether the card cannot make them yet, none asked for till then; `give`, `waiting`, `clear`: how far round the ground under the eye none of its coarsest pieces lies, m, `paged`, `hold_pages`: whether its scene holds its pages, none while it is drawn only beside another's; `pages_soon`: whether an eye may want one soon, within 1.25 times the reach of the coarsest depth that has them; `pages_missed`: the beats it would have wanted one it did not hold; `apart`: how far apart the points of its nearest pieces are, of the planet's radius; `quarters`, `told`: its mesh in words, `pages_of`, `near`, `fine`, `making`, `paging`, `wanted`, `broad`; `share`: to what share of its detail it is drawn for want of room; `share_from`: grown again from one; a picture's alone: `hold_share`: held at one whatever room it wants, `afresh`: made from nothing for the eye there is now, `all_there`: whether it had room for all its eye and its shadow want; `hurried`: a beat nobody sees, behind a loading screen: `PAGING_HURRIED` pages in it, what is made there at once in its own shape); `Seen`; `Detail`; `Node`; `Making`, `Paging`, `Quarter`, `Pages`; `ROOM`, `BESIDE_ROOM`, `PAGES`; `round::give`; `nodes::{GRID, LEAF, across}`; `bounds::Bounds`.

Door sum: `86e52c69`

## In and out

In: a `Placed`, its `Squares`, a `Seen` (where the eye is, its axes, the sides of what it sees), the seconds, how many pieces may be made. Out: lists, kept and filled again: the quarters in the order they are drawn, what is to be made now, the squares it waits for (`Worlds::also`). On the frame's thread.

## How it is built

- Each face of the planet's cube is cut three by three, each piece in four where the eye is nearer than `k` times its side, down to 16 depths. Every one is the same grid, 32 steps a side, drawn by quarters of 16.
- `Choice` goes down from the 54: past its range its parent draws it; hidden, nothing does; not made yet, its parent stands in. As it nears the end of its range a piece turns into its parent, by `start` and `range`, so no step shows.
- **Walls while it comes** (`Land::hung`, ticket 162): a parent standing in, or a piece still turning into its own shape, does not follow the finer ones beside it: from 25 km over a cratered moon the dark showed between them. Till all has come a wall hangs from every quarter's edge, twice as far as the coarsest such piece's points are apart, of the edge's own ground (`draw/src/given.rs` `walls`, `pass/pack_corners.wgsl`). Once all is there none is drawn: `walls_hang_from_its_edges_till_all_has_come`.
- Hidden: outside the eye's sides, or past the horizon of the planet's lowest ground, by each piece's lowest and highest (`Bounds`, from the map).
- A piece is made once its squares are there, the coarsest first, then the nearest; a slot of the card is its own till it is let go (`Cache`).
- `Part`: near pieces, far ones, then the coarsest three depths: three programs.
- **Pages**: a quarter's finer relief is kept in a page; as it turns into its parent it reads the parent's too. Not there yet: a coarser one over the same ground (`page_for`). The coarsest have none.
- Drawn 1.75 times finer than on the ground or more (from some 900 m up, or by the player's own setting), a page holds a whole piece (`Paged`, `WHOLE_FROM`): its quarters are then half as wide on the screen, a fourth of a page as sharp there. A page a quarter, more than twice as many as there are were wanted from 12 km up (2026-12-24): the ground under the eye, the last served, had none, lost its fine relief in the light and its young craters' dust, and each of its pixels worked its height out again. Those of one sort are drawn till the other's are made.
- From 500 m up its mesh is finer, by as many times as the eye is higher, up to three (`Detail::high`; `FINER_FROM`; rust-plan/13, step 4): its light, its shade and its outline from high up are its mesh's, whose points were some ten pixels apart. Held back while drawn beside another's, then a hundredth more a beat (`FINER_BY`).
- Room short: `share_for` draws the land in detail less far at once, and back by a hundredth a beat.
- A world drawn beside another's (`beside`) holds room for 256 pieces (`BESIDE_ROOM`; seed 107's moons from 28 to 3,000 km used 50 to 227), all 1,024 once one more is wanted (`Cache::growing`, which takes the same slots as a cache with all its room, so its land is chosen and made as it would have been), the card's lists grown in the same beat (`Scene::room_for`), or once it is made whole (`whole_room`).
- Pages not held (`hold_pages`, a world drawn beside another's): none wanted, `pages_of` all none. A piece finer than the three coarsest is drawn only within its depth's range of the eye, measured on the ball through the ground under it, so none is drawn while the eye is higher over that ground than the range of the coarsest depth that has pages: `pages_soon` tells it, ahead by a quarter.

## What is modular

How fine: `Detail`. How many are held: `ROOM`, `PAGES` (or fewer, `Detail::pages`: a small card's, [the window](window-and-devices.md); and a page's number has 12 bits in `bound.wgsl`).

## What must hold

- The highest land told round a place is no lower than any of it: `the_highest_land_round_a_place_is_no_less_than_any_of_it`.
- One land gone over from place to place far apart comes whole at each, whatever those before left it holding: `a_land_comes_whole_at_each_place_far_apart`.
- Fewer pages than it wants: a coarser one read over the same ground, none left without: `a_land_of_fewer_pages_reads_coarser_ones`.
- A beat asks for no memory: `a_beat_of_a_whole_world_asks_for_no_memory`.

## Why so

- Its choice is today's, so that the land comes out the same; its waits are not: today asks for each beat anew, here `Cache` holds them.
- Pages hang on pieces, not on the window: a pixel's relief was worked out again at each frame, half the frame's time from high up.

## Cost

2026-12-17, one core: a beat 0.6 ms over 1,110 quarters. Its share on a wood's ground and from high up, all there, 2026-12-25: 1.0 to 0.6 ms and 2.5 to 1.4, the same pieces chosen: each piece's shape (its corners, its edges' circles, its ball) kept from beat to beat (`nodes.rs` `Shapes`), the pieces put in order in place of their quarters, a page looked up once for those that read it. Pages wanted, 2026-12-24, of the 1,024: some 720 on a moor of world 3000, 880 from 1.5 km up, 930 from 12.

## State

Works. What squares, pieces and pages may take of a frame is each its own number: one budget for all, with the trees' (phase 4).

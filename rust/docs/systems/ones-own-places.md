# One's own places

## Job

The one store of what the player keeps of where they have been: marks on the ground of any world, systems bookmarked in the address book; each a place written one way at every depth
(a system, a body of it, a spot of its ground, a point in space beside it), with a name, an icon, what is there and when it was made.
**Not its job**: the way to the one gone to ([one destination](one-destination.md)), which is kept here; drawing the star map ([the screens](screens.md)); the list of where to go and the marks on a ship's glass ([its displays](the-jumpers-hud-displays.md)), which are told the nearest of them.

## Owns

- `sim/src/places.rs`
- `sim/src/places/store.rs`
- `desk/src/placed.rs`
- `desk/src/placed/asked.rs`
- `desk/src/placed/looked.rs`
- `desk/src/placed/on_foot.rs`
- `ui/src/map/marked.rs`
- `ui/src/map/balls.rs`

**Door**: `sim::places` (`Place`, `System`, `Star`, `Key`, `Spot`; `body_in` and `in_map`: a body of a system's map as a place names it, and back; `way`, `between`), `store` (`Marks`, `Mark`, `Icon`, `Change`, `LETTERS`);
`desk::placed`: `OwnPlaces` (`keeps`, `beat`, `make`, `does`, `star`, `near`, `told`, `last`), `Near`, `FILE`, `Flown::places_lent` and `places_asked`; `ui::Places` (lent to the screens for a frame), `ui::Placing` (what they ask).

Door sum: `4b10e465`

## In and out

In: what the screens ask (`Placing`: a system's star pressed, the place under the pointer marked, one renamed or taken off), what the ship's displays ask (`go::Marks`). Out: `places.txt`, beside the settings; the store
itself, lent to the screens; the 32 nearest of the world one is on, each with how high its ground is, for the glass and the ground's map.

## How it is built

- **A place as text**: `3000`, `3000,2`, `3000,planet-3000-3-moon-1`, `3000 12.3456789N 5.6789012E`, `system 3000`, a star with no gate by the cube it is made from. Its body as `--world` names it. Seven decimals are kept: a centimetre.
- **The store** (`Marks`) holds them by system then by body, so that one world's are found without reading the others, and a system's count is had at once.
- **The file** grows by a line a change: a mark put (the last line of its number wins), or gone. It is tidied as it is opened, when it holds many more lines than marks. A line of a later version that cannot be read is
  kept and written back; a file that is not of places is never written over. Before a line is added, what another copy of the game added is read: two open at once lose nothing. A line that could not be written (a full disk, a file held by another program) is owed: written with the next, or some seconds on (`pays_late`; ticket 245).
- **What is there** is read from the ground by a job, as the mark is made: the look met with the land (`displays::point::met_along`), its cover's name. A mark holds no height: its ground is read again each time.
- **What came before**: `marks.txt`, whose places were on the gate's own axes, is moved a world at a time as one comes to it; the stars the settings had, at the first frame.
- **On the map** (`balls.rs`): a ball 30 points or more round its middle has its marks on its near side, turned by the meridian its ground is drawn by (`Sys::zero`); a smaller one, their count by its name. Marks that would
  lie over one another are one, with how many are under it.

- **On foot** (`on_foot.rs`, 2027-01-01): a key (P) marks what the middle of the view is on, from his own head on: the ground, by the same job as from a ship, or what stands before it (a tree, a boulder, the
  gate, the ship: `between::things_in`, `Forest::stands_near`). In a cave, where he stands. The corner says its name for 8 s, or that nothing was there.
- **On the compass** (`Flown::beside`, `ui::ground::Beside`): the gate, 25 m off or more, the mark just made, then the eight nearest of the marks put there from their card (`Mark::shown`); fainter than where one goes, the one faced named. Never in the view itself.

## What is modular

An icon: a line of `Icon` (`sim/src/places/store.rs`) and its lines in `marked.rs`. What is kept of a mark: a field at the end of its line, which an older game keeps without knowing it.

## What must hold

- Marks written are read the same, at every depth: `marks_written_are_read_the_same`.
- Every body of a system's map is named in a place as `--world` names it, and found again by it: `a_body_is_named_as_its_world_is`.
- A mark adds a line; two copies open at once lose nothing of each other's; another program's file is left alone: `two_copies_open_at_once_lose_nothing`.
- The marks of before are moved, a world's at a time: `the_marks_of_before_are_read_by_world`.
- A place marked on a ball is seen where it was marked: `a_mark_is_made_and_seen_on_the_planet_s_ball`. The ground's window and the look through it agree: `the_window_and_the_way_through_it_agree`.
- A mark is made once a press, on foot alone: `a_place_is_marked_once_a_press_on_foot`; a look stops at what stands in its way: `a_look_stops_at_what_stands_in_its_way`.
- Those put on the compass are had by their body: `marks_shown_on_foot_are_had_by_their_body`; the one faced alone is named: `the_place_faced_is_named`; the nearest are kept: `the_nearest_marks_are_kept`. A level look reaches far: `a_level_look_meets_the_land_far_off`.
- Those over one another are shown as one, with their count: `those_over_one_another_are_shown_as_one`. Every icon its own: `twelve_icons_each_its_own`.
- On a ship, the one picked stays as the nearest change: `the_mark_picked_stays_as_the_nearest_change`.
- A moon neared stays drawn, and the gate's world is another's from it: `a_moon_neared_stays_and_the_gate_s_world_is_asked_for_from_it`.

## Why so

- A line a change and not the file whole: no limit is set on them (the owner, 2026-12-29: "Why 2000 limit? More if possible, but keep it light on computer").
- The store is lent to the screens behind an `Arc` for the length of a frame: a change to it then needs no copy.

## Cost

A frame: nothing, but where the world, the store or the place has changed; then the nearest of one world's, looked for among its own.

## State

Works on Windows (2026-12-29). In a browser it is kept in the page's storage, whole at each change, where some 5 MB have room; a storage that is full is not told yet. Not done yet: a spot in space made from a ship.

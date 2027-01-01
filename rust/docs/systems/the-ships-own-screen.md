# The ship's own screen

## Job

The systems, the second page of [a ship's display](the-jumpers-hud-displays.md) (SHIP, under the options' gear, till 2027-01-01): what its player sets of the ship itself (its power, its engine, its headlight, its lights by groups, its doors), beside its inside seen from above, cut open ([its mockup, the owner's words](../../../docs/rust-plan/16-flying-better/08-engineering.md)). It holds what is set, does it, keeps it with that ship, and draws both.
**Not its job**: the other displays and the keys they share ([displays](the-jumpers-hud-displays.md)); where a HUD stands and how a mark is drawn ([the jumper's](the-jumpers-hud.md), [the Tel'tak's](the-teltaks-hud.md)); how a ship powers itself, and what opens its doors for one on foot ([the jumper](the-jumper.md), [play](play.md)).

## Owns

- `sim/src/craft/plan.rs`: what a ship has to be set, and where on the map
- `desk/src/switched.rs`: what is asked on the page done; what it shows, told
- `desk/src/displays/deck.rs`, `desk/src/displays/deck/held.rs`: its rows, its keys, how it opens; the page among the displays
- `desk/src/displays/deck/rows.rs`, `desk/src/displays/deck/glass.rs`, `desk/src/displays/deck/plated.rs`: a row; the page on the jumper's glass; on the Tel'tak's screens
- `desk/src/displays/deck/map.rs`, `desk/src/displays/deck/parts.rs`: the map, its marks; what of the ship's model it is drawn of
- `desk/src/displays/deck/aired.rs`: the air of its rooms on the map, what a door would empty
- `draw/src/cutaway.rs`, `draw/shaders/cutaway.wgsl`, `draw/shaders/pass/cut_corners.wgsl`, `draw/shaders/pass/cut_hull.wgsl`, `draw/shaders/pass/cut_room.wgsl`, `draw/shaders/pass/cut_show.wgsl`: the ship drawn from above, by its own meshes on the card

**Door**: `sim::craft::plan::{Plan, Group, Way, Lamp}`, a ship's own (`Spec::plan`); `Displays::{on_deck, deck_there}`, `deck::{Deck, Now, Ask, Row}` (`Now::gear`: how far out its landing gear is, where it goes in; not shown yet); `Scene::{cutaway_sized, cutaway_told}`, `cutaway::{Block, Drawn, What}`.

Door sum: `89f5b82d`

## In and out

In: the ship at the controls (its set, its power, its engine, its doors as they are, [its rooms' air](the-air-in-a-ship.md)), the light outside, its model at the level it is drawn at, already on the card. Out: how far up each group is, to all that lights its rooms and to the eye's own reading of them (`Rooms::seen`); marks on the HUD's list, and a picture the HUD's pass lays (its kind 15); the set, to the ships' store (`Fleet::sets`).

## How it is built

**What is set** (`Set`) is a ship's, not a player's: its power (Auto, On, Off), its night dimming, a level a group. `Switches` takes each level there in half a second. The light of a level is its square, so that each tenth is a step to the eye. What a group gives is the product of three: what the ship lights by itself (someone aboard, its power), what the player set, what the night leaves (`Night`).
**A group** is a row, a sign, a colour of light, the lamps that light the map and the shapes that stand for them. Its place in the plan is its number everywhere: in the set, in the block the rooms' shaders read (`u_groups`), on the page.
**The page** (`Deck`) is the same in both HUDs, which give it a style and a place: in the jumper its rows down the display's own line, its map on the left of the glass (`glass.rs` `MAP`), the list of where to go being away whenever this display is out; in the Tel'tak its map on the left screen, its rows on the ship's own, both larger while it is open. What is under the ship is put away for it, and, called, puts the display back on its first page (`deck_later`). What it is asked goes out as `Ask`s, once a frame. Off the ground, what would drop the ship is asked for twice (`sure`; the hatch asks by itself).
**The map** is drawn in three steps, each again only as what it is told is another: the hull's shade; the rooms, seen from 17 m over the floor, all that is over the cut or looks down left out, each spot its way, its height and what it is; then both as light, at half that size: an edge where a spot is higher or lower than those beside it or turned another way, a face as bright as the lamps make it. Lamps light their own room, and the other through the door as far as it is open. The marks over it (lamps, doors, one's seat) are the HUD's own lines, put where the same eye has them (`View::on`).
**The air** (`aired.rs`): each room's pressure where its plan says (`Plan::air_at`); striped by the card as its air is too thin (`Block::airs`, in steps, or it would be drawn again each frame of a slow filling); arrows while more than 0.3 kg/s goes through an opening, a little longer than it goes, or half a second's rush would not be seen.
Its pictures are as large as the page while it is there, and let go with it.

## What is modular

- A ship's groups, doors, headlight, the size of its map: its `PLAN`, in its own file. Nothing else names them: `each_ship_has_its_plan`, `each_ship_has_its_rooms_its_door_and_its_hatch`.
- A HUD's look of it: a `rows::Style`, and where its list and its map go.

## What must hold

- Its levels go where they are set, one put out is lit again as it was: `its_levels_go_to_where_they_are_set`, `one_kept_out_is_lit_again`; the night dims what it should: `the_night_dims_each_as_it_should`; nobody having set anything, a ship is lit as it was before there was a page: `the_jumpers_are_dimmed_as_they_were`.
- Its lists open under their rows: `its_lists_open_under_their_rows`; what is in hand is in sight: `the_row_in_hand_is_seen`; its lights go where they are asked: `its_lights_are_set`; what would drop the ship is asked twice: `what_would_drop_it_is_asked_for_twice`.
- What a door would empty is told before it is asked for, in words that fit: `what_a_door_would_empty_is_told_before`; a rush is told a little longer than it goes: `the_rush_is_told_a_little_longer_than_it_goes`.
- What is drawn on the map is where the card has it: `the_marks_are_where_the_card_draws`.
- No frame of it asks for memory but as it opens: `a_frame_at_the_jumper_s_controls_asks_for_no_memory`.

## Why so

The owner refused lines alone ("Wireframe isn't good, too unreadable") and asked for the real inside from above (2026-12-28): so the meshes one walks among are drawn, and nothing is kept a second time.

## Cost

Timed alone on 2026-12-28, stood by world 3000's gate by day, 1584 by 861: 60 frames a second, the limit, in both ships, the page shut, open, and its lights turned up and down (its map drawn again each frame); the longest frame 17.5 ms. What its map alone takes on the card is not told apart.

## State

Written on 2026-12-28, as the owner said of its mockup "Build it"; tried by orders in both ships, by day and by night: its lists, its lights, its power, its doors, a lamp clicked on its map.

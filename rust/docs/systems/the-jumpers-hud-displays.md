# The jumper's HUD: displays

## Job

The three displays [the jumper's HUD](the-jumpers-hud.md) is asked for: **where to go**, **the jumper**, **Reference Body** (what is under it, or what holds it); how they are called, the cursor
in them, what one picks and marks, what is wrong told before it is asked. As the third round of their mockups has them ([its page and pictures](../../../docs/rust-plan/16-flying-better/06-the-displays.md),
`displays/mockup.html`), closely (the owner, 2026-12-23: "Build them in the game, and respect closely the mockups"). **Not its job**: the edge and what is always on the glass ([the HUD](the-jumpers-hud.md));
their keys read ([a world flown over](a-world-flown-over.md), `controls.rs`) and changed ([screens](screens.md), the Controls page); dialling: the DHD aboard does it by hand
(the owner, 2026-12-23), no display dials nor lists worlds to dial.

## Owns

- `desk/src/displays.rs`, `desk/src/displays/asked.rs`, `desk/src/displays/called.rs`, `desk/src/displays/hand.rs`
- `desk/src/displays/sheet.rs`, `desk/src/displays/ring.rs`, `desk/src/displays/small.rs`
- `desk/src/displays/hints.rs`, `desk/src/hud_signs.rs`
- `desk/src/displays/go.rs`, `desk/src/displays/go/laid.rs`, `desk/src/displays/go/tree.rs`, `desk/src/displays/go/about.rs`, `desk/src/displays/go/marks.rs`, `desk/src/displays/heights.rs`
- `desk/src/displays/go/sift.rs`, `desk/src/hud_options.rs`
- `desk/src/displays/ship.rs`, `desk/src/displays/ship/pages.rs`, `desk/src/displays/ship/settings.rs`, `desk/src/displays/ship/options.rs`, `desk/src/displays/under.rs`, `desk/src/displays/lying.rs`, `desk/src/displays/ahead.rs`, `desk/src/displays/globe.rs`
- `desk/src/displays/clear.rs`, `desk/src/displays/point.rs`, `desk/src/hud_land.rs`
- `forms/src/jumper/lit.rs`
- `forms/src/gate/lit.rs`

**Door**: `displays::clear::State::on_land` and `prints`, `Displays::swept`, `Displays::fewer` (for [the marks on the land](marks-on-the-land.md)); `displays::point::met_along`, `Ray`, `FAR` (where a way looked along meets the ground, what is there: [the developer's panel](screens.md) asks it too); `desk::displays`: `Displays` (`asked`, `begun`, `lay`, `hints`, `free`, `takes`, `named`, `point`, `click`, `wheel`, `boxes`, `let_go`, `lost`; `presses`, `hurry`), `Flown` (`of`; its ship's `Parts`: engine, lamps, ramp, landing gear), `Told`,
`Glass` (`flat`: from outside, the window's own points; `sheet`), `Hints`, `With`, `Free`, `SOON`; on the game (`asked.rs`): `Flown::hud_act`, `hud_takes`, `hud_keys`, `hud_cursor`, `hud_pointer`, `hud_click`, `hud_wheel`, `hud_keeps`, `hud_tabs` (whether one that is out has tabs), `hud_zooms` (whether the one in hand is what is under it), `hud_under` (whether that is out: the developer's Page Up and Down then change no hour), and for the tests
`hud_hurry`, `hud_list`, `hud_out`, `hud_deck` ([the ship's own screen](the-ships-own-screen.md)). `called::Called` (which are out, the ring), `hand::Hand` (what they are drawn with on the sheet), `hand::rooted` (a strength as the glass's light takes it, which goes by its square), `sheet::Sheet` (`flat`, `moves`), `sheet::Rest`, `small::Small` (their solids),
`go::State` (`aim`: where the place kept is, for [the arrival](the-arrival.md)), `go::Near`, `go::Dial`, `go::Mark` and `go::Marks` (told by [one's own places](ones-own-places.md), asked of them), `heights::Heights`, `heights::Reads`, `ahead::Ahead`, `ship::engine_does`, `under::State` (`holo`: how much of the hover's hologram there is, none over 200 m), `under::Below`, `clear::State`, `clear::reach`, `globe::falls`,
`point::Point`. `desk::hud_land`: `cover_name`. `desk::hud_signs`, for the whole HUD: `Sign` (`EVERY`, `bits`), `Bit`, `laid`, `why`, `way`. `forms::jumper::lit`: `lit` (the jumper as they draw it: `Lit`), `posed`, `HULL`, `GLASS`, `RAMP`, `PODS`, `PARTS`; `forms::gate::lit`: `lit` (the gate as they draw it), `FRAME`, `RING`, `STONES`, `LAMPS`, `PARTS`.

Door sum: `b849a313`

## In and out

In: what their bindings asked (`controls::Shown`), the cursor (the use key held), the flight (`Flown::of`), the gate's chevrons and how long it stays open (`Gated::dial`), the land's
places and the sky's bodies ([places](the-jumpers-hud-places.md)), the land itself (`Ground`, on the jobs' threads), its path in space ([in space](the-jumpers-hud-space.md)), the relief it
hovers over ([the HUD](the-jumpers-hud.md)). Out: marks on the glass; its solids' picture; the jumper's own buttons pressed (engine, lights, ramp), for the controls' next beat; one's own
marks, asked of [their store](ones-own-places.md).

## How it is built

**Signs, not words** (`hud_signs.rs`; the owner, 2026-12-26: "Prefer icons than text to pass information"): all over the HUD what a figure is of is a small sign of thin lines before it (`Sign`: how far, how high, how warm, a tick, a cross, a way), drawn as a word is, never turned about; a display's title is its icon (`Hand::title`). A fact is told once. A sign's name is read on the details screen where the cursor is on it. Words are left where no sign would do: the mode in its tab (the owner, the same day: "Keep the text labels for this however"), names, what a body is, what covers the land, and what is wrong, which is rare and pressing.

**On the mockup's own sheet** (`sheet.rs`): its picture, 1,584 by 861 points, pinned to the plane of the rail as the mockup's eye saw it: what is drawn at a point of the mockup is there
on the glass, and leans and turns with it; from the co-pilot's seat, turned about. Its pillar is the window's own edge as the pilot sees it; by the other seat, whose edge is no mirror of it, the sheet bends to that one (`Rest`'s `bend`). All of them are drawn through `Hand`, whose lines, words, marks and icons are the mockup's (`hand.rs`).

**Called** (`called.rs`): each has one value, 0 to 1, that goes to where it is asked from where it is, 0.2 s all the way. Their key tapped puts all away or brings the last ones back, one that
tells of something wrong first; held 0.2 s, the ring (`ring.rs`): pushed towards one by the mouse it is out at once, let go it stays, back to the middle all is as it was. A controller's stick (either, so that the thumb on its button need not push: `Controls::pushes`) pushed three quarters of its way, or one of the ways (its cross, the arrows, a hat), chooses: that one is out and the ring gone, the key still held (`Called::chosen`; the owner, 2026-12-26); a stick that was flying the jumper as the ring came pushes it once let back. A flight stick never pushes it, and flies on under it. A controller's sticks fly nothing from when it comes till they are let back (`lent`), and its cross is the ring's. The one in hand is put away by `DISPLAY_BACK` (a controller's B, Backspace). Its tabs (which places are listed) are clicked, or turned by keys of their own, not the arrows (`TAB_LEFT`, `TAB_RIGHT`: comma, period, the bumpers; the owner, 2026-12-25), which are theirs and slide the jumper no more while Where to go or the ship's display has the keys (`Flown::hud_tabs`, `flight_past`): `the_bumpers_are_the_tabs_while_there_are_some`. **The left one and the right one are never
out together**: one called puts the other away, by its key, the ring or the one that tells of something wrong (the owner, 2027-01-01: "opening one closes the other", for they share their keys); Reference Body may be out with either. A binding of its own for each too, unset till the player sets it.

**In light** (`small.rs`, drawn by [the HUD](the-jumpers-hud.md)'s `draw::solids`): the jumper, the gate, a piece of land, a world, drawn by the card into a picture of their own (4 samples, a depth), in three corners of it
(`Room`), then laid as a mark; formed by a line of light in 0.45 s, the words not waiting for it. The jumper is the game's own, cut down and its edges found (`forms/src/jumper/lit.rs`); the gate is made
from our own gate's measures, what is too small to be read there left out (`forms/src/gate/lit.rs`): its frame, its symbol ring with its 39 places, turned as the gate's own is now, its chevrons, each its V, its shoulders and its lamp, lit as it locks.

**Where to go** (`go.rs`): every body of the system under what it goes round (`tree::order`: each star, its planets, their moons; the owner, 2026-12-26: "Star nesting its planets nesting their moons"), and under the world the jumper is by its Stargate, one's own marks and the 24 nearest of its places, listed no higher over it than its own radius (`CLOSE`). Eight rows shown, faded where there is more. **One list** (the owner, 2027-01-01: "one single navigation tab"), no parts of it;
the icons over it are its pages: the list, its filter. **The filter** (`go/sift.rs`, `State::types`): the types there are in this system and on this world (`ALL`: the gate, marks, stars, planets, moons, eleven kinds of place), each a square, filled or hollow (`Hand::tick`), and how many, "All" first; one unticked is left out (`State::lists`), but for what is picked; what was under it stands under what is listed above (`Under`). Kept as bits (`Game::unlisted`): a new type goes last. The funnel is gold while something is left out; the list called again is on its first page. A world whose air one flies in is no place to go to (`State::goes`). A planet picked stays so on the way to another world of the system. Of a kind of place the nearest few: 24 shared among the kinds ticked, three each at the least (`EACH`), twelve at the most (`ALONE`). **What is in hand is told of on a screen of its own** on the glass's other side (`about.rs`; the owner, 2026-12-26), its key to the right (`State::told_more`) taking it away or bringing it back, once a press, `its_details_come_and_go_once_a_press`: what it is and, of a body, its figures, the star map's own, a line each: its sign, a word or two of what it is (`about::short`; the owner, 2027-01-01: "keep its icons but still have a short text label"), the figure. The row in hand is large, its fact and its time there, and it is seen in small, on that screen or, with it away, beside the list: the gate with its chevrons, a world, the land itself there (`heights.rs`, 96 by 96 heights). Picked,
it is marked gold on the glass and the list goes. One's own marks are the 32 nearest of [their store](ones-own-places.md), the last made first, the one picked among them however far (`go/marks.rs`); the key that picks one, held on it, takes it off, the row's foot lit as far as it is held.
Of marks seen one over another the nearest is named. What is picked is [the one destination](one-destination.md), asked of who keeps it and told back each frame (`State::goes_to`); what no row is, `Of::Spot`. A mark or a place picked is let go once it is come to (`comes`), its brackets opening from it.

**The ship's display has three pages** (`ship/pages.rs`, `State::page`; [its mockup](../../../docs/rust-plan/16-flying-better/ship-display.html); the owner, 2027-01-01: "reworking the right "ship status" display and move the current settings tab over there"): how it stands, its systems, its settings, each by its sign beside the title, turned as the list's pages are; called, it is on the first (`State::called`); back goes to the first, then puts it away. The page left is gone before the next comes (`State::shows`). Its systems are [the ship's own screen](the-ships-own-screen.md), their map on the left of the glass, where the list would be (the owner, the same day: "you can move the ship diagram to the left instead of above"), low, level with the rows ("have the jumper layout on the left be lower").

**Its settings** (`ship/options.rs`, `ship/settings.rs`, `hud_options.rs`; the owner, 2026-12-27: "it'll list jumper options"): ground avoidance, auto-approach, [night vision](marks-on-the-land.md), under it whether it lets the white lights down, brightness, the names over worlds, the bodies' own orbits ([in space](the-jumpers-hud-space.md)), the marks on the ground, the HUD from outside. Each row a light, its name, what it is now; the key that picks, or a click, goes to the next, left and right to less or more. What the one in hand does is told under it in two short lines, the rows after it making room. Where a HUD has screens to part, one more: where they stand. They are here alone, on no page of the menu; kept with the player's settings (`Hud::keep`, `Hud::kept`), whose Game page put back to its defaults leaves them. Over 100 % the light alone grows (`lit_`, `pass/hud.wgsl`).

**The jumper** (`ship.rs`), the first page: its engine, its lights, its ramp, worked from there (each a sign, its ring lit when it is on; the name, the key and what goes with it of the one in hand alone; off the ground the ramp asks to be pressed again: its row has a "?", the warning over the glass, the key hints; on foot and from outside, a toast, `Flown::ramp_warned`); the model from right behind, its nose always ahead, leaning as one steers (`Piloting::steers`; the owner, 2026-12-26; `it_leans_as_one_steers`), its pods, its ramp, its lamps as they are; how hard the throttle pushes, the air outside.

**Reference Body** (`under.rs`; "What is under it" till the owner, 2026-12-27: "should be renamed "Reference Body" and should display your status around the body you are "captured" by"; the pane behind its words is as wide as they are): seen from nearer or farther by keys of its own (`ZOOM_IN`, `ZOOM_OUT`: Page Up and Down, the pad's + and −; a controller's cross and the mouse's wheel while it is in hand; the owner, 2026-12-26); in flight the land ahead, 5, 20 or 60 km of it (`ahead.rs`: 256 by 256 heights round it, read on the jobs' threads, a square that goes round as it moves), seen along the jumper's nose, its lines lying on the ground and going by with it (`LINES`), the little jumper turned as the true one (`lying.rs`), its scale held still till the land outgrows it; the way it goes across it,
what it clears or when it meets the ground; looked ahead along it with left and right, that place marked with Enter. It is read with the display away too, so that the ground within 60 s is warned of (where it is met found between two places read, not by the hundred metres), but not what it goes over by itself, [flying low](flying-low.md): within 80 m of the height it keeps over the land, till it is 120 over it, nor is the land near its way red then (`State::kept`). In space the
body whose pull holds the jumper, a world, a moon or a star, by the sums that fly it (`hud_in_orbit::By`), its name over what is told: the world it is by as a ball, its own land and seas, another as the list draws it, a star lit from the eye; the path round it to scale (`globe.rs`): one whole line, strongest at the jumper, seen faintly through the ball where that is before it, fading at the display's side with an arrow where it goes on; its lowest a dot, its highest a ring (the owner, 2026-12-27: "more clear to read"). The ball is as small as all of the way needs, but from nearest, the view then from over that way, the jumper on the left; how high, and whether it stays up, comes down or leaves (`told_by`; when, only with no drive on: that slows by itself). Hovering, the hologram of the ground is the HUD's own, wider or nearer, with the clear places within 20 m on it, what stands seen through while it is out (`hud_holo::THROUGH`) (`clear.rs`:
40 of 361 tried a frame, by the landing's own rule), one taken and guided to. Hovering higher than its hologram is shown, or its engine off, it shows the land ahead as in flight (`State::mode`), warning of nothing.

**Pointed at** (`point.rs`): flying, the cursor on the land: how far, how high, what covers it; a click marks it. The way is followed to the ground by a job, on the land's true heights.

## What is modular

Another setting: `options::ALL`, and what it sets in `Hud::set`, `put`, `kept` and `keep`. Another page of the ship's: `pages::PAGES`, its sign, what `State` shows on it. Another row's kind: `go::Of`, its place in `State::make`, its picture in `go/laid.rs`. Another solid: a `Form` given in `Small::ready`. Another part of the jumper: `ship::NAMES`, `SIGNS`. Another sign: a `Sign`, in `EVERY` and `bits`. What is wrong: `wrong` in `displays.rs`.

## What must hold

- Its key brings them back and turns half way without a jump, `its_key_brings_them_back_and_turns_half_way`; the left and the right never together, `one_side_puts_the_other_away`; the ring shows one and keeps
  it, `the_ring_shows_one_and_keeps_it`; what is wrong comes first, `what_is_wrong_comes_first`, told by its own display, `what_is_wrong_is_told_by_its_display`.
- They are asked by their bindings, whatever these are, `the_displays_are_asked_by_their_bindings`, `a_way_held_goes_on_by_itself`, `the_ring_is_pushed_by_what_turns_it`; one chosen by a stick or a way is out at once, `one_chosen_is_out_at_once`, what was flying flies on, `what_flies_as_the_ring_comes_flies_on`; nearer and farther have their own keys, `nearer_and_farther_have_their_own_keys`; what is asked reaches the
  one in hand, `what_is_asked_reaches_the_one_in_hand`.
- The mockup's points lie where it has them, from either seat, `the_mockup_s_points_lie_where_it_has_them_on_the_glass`.
- A sign keeps to its square, whatever it is, `a_sign_keeps_to_its_square`.
- Each option works, is kept, and comes round to where it was, `each_option_is_put_to_work_and_kept`; one is turned from its row, `one_is_turned_from_its_row`, each under the cursor where it is laid, `its_rows_are_under_the_cursor`, its words with room, `its_words_have_room`.
- The ship's pages are turned by their signs, `its_pages_are_turned_by_their_signs`, and by the list's keys, its systems and its settings with their own, `the_ship_s_pages_have_their_own_keys`.
- A type is ticked by itself, or all at once, `each_type_is_ticked_by_itself_and_all_at_once`, from the filter's page, `the_filter_ticks_a_type`, and kept, `what_is_left_out_of_the_list_is_kept`; what is left out leaves no gap, `what_is_left_out_leaves_no_gap`.
- Every body is listed once, under what it goes round, `every_body_is_under_what_it_goes_round`; what its screen says is no wider than it, `every_body_tells_its_figures`.
- The list holds still and shows the row in hand, no kind of place fills it, `the_row_in_hand_is_always_shown`, `a_kind_of_place_does_not_fill_the_list`, `the_wheel_moves_the_list_under_the_cursor`; a mark is taken off by the key held, not by it pressed, `a_mark_is_taken_off_by_the_key_held`; what is picked is let go once come to, not beside it, `what_is_come_to_is_let_go`; no mark's name lies on another's, `names_of_marks_do_not_lie_on_one_another`; one's own marks are read as they were written, another copy's kept, `marks_written_are_read_the_same`.
- The ground ahead is met where the way goes, `the_ground_ahead_is_met_where_the_way_goes`, but where the jumper goes over it by itself, `what_it_goes_over_by_itself_is_not_met`; the land pointed at, where the cursor's way meets it, `the_land_is_met_where_the_way_goes`.
- The land in small is as the ground is: its right is on the right, `what_is_to_its_right_is_on_the_right`, `the_level_ways_are_square`; the little jumper lies as it flies, `it_lies_as_it_flies`; its scale does not breathe, `its_scale_holds_still`.
- The clear places are where it may set down, `the_clear_places_are_the_nearest_and_apart`; one is guided to until let go, `one_is_guided_to_until_let_go`.
- Once down where it was led to, the landing is over, `once_down_the_landing_is_over`.
- The small jumper lies on none of its rows, however steep, `it_never_lies_on_its_rows`; its ramp is shut when it is, `its_ramp_is_shut_when_it_is`; what marks the world is dimmed where a display is out over it, `what_lies_there_alone_is_dimmed`.
- From the co-pilot's seat the sheet is turned about, the small pictures are not: what is laid over them goes through `Small::over` or `Small::from`, and a way asked to the left or the right is turned with the sheet (`Displays::side`), `the_ring_is_pushed_by_the_ways`, `the_ball_is_held_as_it_is_outside`.
- Nothing of the world is marked over the sill's figures: beside them its words ride over them, on them it is not marked, `nothing_is_marked_over_the_sill_s_figures`.
- A warning is clear of the figures on the sill from either front seat, `a_warning_is_clear_of_the_sill_s_figures`.
- No frame of them asks for memory, `a_frame_at_the_jumper_s_controls_asks_for_no_memory`; seen from the seat in each mode, `it_shows_from_the_pilot_s_seat_in_each_mode`.

## Why so

Three, each one thing asked while flying, in place of three that shared their rows (the first ones, 2026-12-22). The solids by the card and not by lines: a jumper's 10,000 faces or a land's 25,000
points are too many to lay by hand each frame, and hide what is behind them. The land read by jobs: a height may ask for a square of the land that is not made yet.

## Cost

Room made once: the solids' picture (three corners, 4 samples), 131,072 heights (1 MB), the jobs' own readers of the land (some 6 MB each). A frame of the HUD whole: 0.26 ms with the list out in flight, 0.28 with the jumper too, against 0.20 with none;
0.43 with the list out in space, against 0.37 (the middle one of twelve, 2026-12-23, timed alone). Not timed: their solids' pass on the card; hovering or flying with Reference Body out.

## State

Built on 2026-12-23, flown three times that evening, mended after each; the owner's word on them is waited for. The mockup's soft glow of the whole HUD on itself is left out: each mark has its own light round it.

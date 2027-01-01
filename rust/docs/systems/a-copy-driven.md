# A copy driven

## Job

The game and the Ascended Editor used while open by who works on them without a hand (a Claude session): orders given, done one after the other as a hand would, answered with what the screen shows as text, and pictures (the owner, 2026-12-23: "why can't sessions use the mouse like they use to do on the browser in claude app?", "I want the game to be testable by you the same way as well"). How to: [driving an open copy](../recipes/driving-an-open-copy.md); its plan, [part 07](../../../docs/ascended-editor-plan/07-driven-while-open.md).
**Not its job**: a world opened in given conditions by options ([the window](window-and-devices.md)); pictures with no window ([benches and pictures](benches-and-pictures.md)); in no player's build (the feature `watch`).

## Owns

- `desk/src/driven/mod.rs`
- `desk/src/driven/answer.rs`
- `desk/src/driven/orders.rs`, `desk/src/driven/help.rs`
- `desk/src/driven/hand.rs`
- `desk/src/driven/files.rs`
- `desk/src/driven/in_a_page.rs` (in its place in a page: its orders by the browser's storage, [the page](the-page.md))
- `desk/src/driven/over.rs`, `desk/src/driven/person.rs` (another build or other clothes of whom one plays)
- `desk/src/driven/kept.rs`
- `desk/src/driven/look.rs`, `desk/src/driven/looked.rs`, `desk/src/driven/sides.rs`
- `desk/src/driven/finds/mod.rs`, `desk/src/driven/finds/said.rs`, `desk/src/driven/finds/cells.rs`, `desk/src/driven/finds/sights.rs`, `desk/src/driven/finds/land.rs`, `desk/src/driven/finds/waters.rs`, `desk/src/driven/finds/grown.rs`, `desk/src/driven/what.rs`
- `desk/examples/finds.rs`
- `desk/src/driven/pictured.rs`
- `desk/src/driven/sheet.rs`
- `desk/src/driven/round.rs`
- `desk/src/driven/goals.rs`
- `desk/src/driven/flies.rs`
- `desk/src/driven/things.rs`
- `desk/src/driven/walk.rs`
- `desk/src/driven/way.rs`
- `desk/src/driven/meets.rs`
- `desk/src/driven/begins.rs` (where a copy opened for a list begins), `desk/src/driven/apart.rs` (what each order hangs on and leaves)
- `desk/src/driven/sat.rs`
- `desk/tests/driven.rs`, `desk/tests/finds.rs`
- `desk/src/driven/tests.rs`
- `desk/src/window/driven.rs`
- `desk/src/ear.rs`
- `ascended/src/host/driven.rs`
- `desk/src/driven/by_gate.rs`, `desk/src/driven/skies.rs` (the sky's bodies told, and faced, for [the free camera](the-free-camera.md))
- `ui/src/told.rs`
- `tools/drive.mjs`
- `tools/drive.test.mjs`
- `tools/paired.mjs`, `tools/paired.test.mjs`
- `tools/before.mjs`, `tools/before.test.mjs`

**Door**: `desk::driven` (`Driver`, `Drives`, `Input`, `Facing` (its `sat`, a `Sat`: turned from a seat by a tap or the stick; its `open`: out in space, [the free camera](the-free-camera.md)), `Order` (`Flare`: one made on [the suns](the-suns-in-a-sky.md)), `HELP`, `Over`, `Shooting` (`wanted`: into which file), `of_card` (a picture of another window's, written), `behind`, `windows_own`; `ear::Ear` (`beat`: heard or not, each frame) and `ear::Asked` (what the owner's file says); `Driver::doing` (what it is at, for its window's title); `reads` (`--reads=<file>`: a list read and no more; `may`: whether there is one); `sat_at_once` (one in a ship's pilot's seat: the Spaceship editor's), `round::gate`, `round::seat`, `round::use_key`, `over::waits`: the gate, a seat, what the use key does and what the world waits for in words, which [the developer's panel](screens.md) tells too; `weather on` and `weather off`: [the clouds from high up](clouds-from-high-up.md); `engine on` and `engine off`, once `power`: the jumper's power is its own, [play](play.md)), `ui::told` (`Screen`: what a pass of egui shows, as text), `tools/drive.mjs` (sends orders, waits for the answer; `--do`: opens a copy, has a list done, closes it; `--build`, `--keep`, `--before`: builds it first, puts it aside, does the list in both), `tools/paired.mjs` (the two folders' pictures told pair by pair), `tools/before.mjs` (those of the old game kept); `held`: what the card's memory holds, by its names.

Door sum: `5b178358`

## In and out

In: `--drive=<folder>`, files of orders in it (`<name>.orders`, a line each, written whole under another name first, then renamed; what the copy before left there is cleared as one is opened, `cleared` in `tools/drive.mjs`). Out: `<name>.answer`, the short of it; `answer.txt`, each order of the last list with how it went, how long it took and what it tells; the pictures asked for; `ready`, whose copy it is, held open so that no other is driven from there.

## How it is built

**A door for a hand** (`Drives`): what an order does reaches the window by the function its own events go through (`App::given`, `Program::given`; the keys and the mouse's moves, which the window library lets no one else make, by the function they come to), so nothing is reached that a hand could not reach. Each program says what its screen shows, how its view turns, what it waits for.

**An order is acts in a row** (`hand.rs`), as many frames as they take. A key is down two frames at the least, or a beat would not see it. A name is looked for a while, scrolled to if it is out of sight, taken once it stands still; what leans away from the pointer, as the DHD does under a held F, is pointed at again till the pointer stays on it. A turn is asked in degrees and put right by where the view then looks. A bar is pressed and moved by halves till its figure is the one asked: the game's and the editor's bars are their own, and take no value but from a pointer.

**The screen as text** (`ui/src/told.rs`): egui tells a screen reader each control's name, kind, value and place (AccessKit, in egui already); dropdowns, bars and fields take the words of their row, left of them; a bar, the figure at its right. The words are read off the shapes drawn. The DHD's keys are found as a press is, by what is under each place of the view, seen from the eye the frame is drawn from (`Flown::eye_on_foot`; `by_gate.rs`).

**Answered in words** (`round.rs`; the owner, 2026-12-23, plan [part 08](../../../docs/ascended-editor-plan/08-driving-by-goals.md)): what an order may change is told as names and states (what one does, what the use key would do, the jumper's ramp, door and power, the gate, the screen open), compared before and after each order, and only what changed is said. What the use key would do is asked of the rules that act on it (`sim::aboard::used::looked_within`, `sim::dhd_use::part_on`), never guessed. An order gone wrong is answered with why, where one is and `wrong.png`, and the list goes on (`Batch::leaves`, `Order::begins_anew`; plan [part 13](../../../docs/ascended-editor-plan/13-driving-better.md), DG5: 93 lists of 550 had lost some 1,300 orders to 133). What is told is cut to what is of use (`answer.rs`). The compass's sliding figures are told only by `screen all` (`Words::aside`), the developer's lines by `here all`. The view is clicked before the mouse is to turn it, unless a menu, the DHD or a loading screen has it: then that is said.

**A look** (`look.rs`: its words, and the eyes they make; `looked.rs`: an eye put there; `sides.rs`: what it looks at, and from which side): `hand.rs` makes one of parts it does in a row, for each eye `Eye` (its world opened, its place, its ground read, what it looks at there and in sight by `meets.rs`, its hour, its weather clear, the clock held), all of it waited for, `Level` (its height put right by the ground as it is by then: the first read is of a coarser piece), its picture; then `Looked`, the clock and the weather as they were, and the sheet.

**A place by what it is** (`finds/`): a name is a sight, a water, a cover or a ground on any world (`said.rs`), else a plant or a stone of this one (`grown::kinds`). A job looks for it (`Finder`), from the map's cells that may have it, the likeliest first, to the ground itself as it is drawn by (`Reads`), so many squares of it at the most and never by the clock, so that a busy computer finds the same place as a quiet one: a cover where most of the 45 m round is the same; a shore by halves between a dry cell and a wet one; a river down its own distance to its middle; a kind where its world's rules placed it. What is found has a middle, a place to stand, and a way back from it over dry ground; `looked.rs` puts the eye there. `what` goes along the look till it meets the ground.

**Right or wrong** (`Order::Expect`, `hand::till`): a state of `Drives::states`, a figure of `here all`'s lines or a bar's, or words shown, within half a second; wrong, its picture, and nothing after it is left out (`Batch::alone`). The short checks kept for all are lists of them, a file each in rust/looks, put in place of `do` by the tool before the orders are sent. **A moment kept** (`kept.rs`, `Moments` in `Over`): the parts of `Flown` that make it, copied, every ship with its inside, the gate's machine; put back at once, its world opened and its ground read first, the eye there meanwhile.

**The old game's pictures kept** (`tools/before.mjs`, 2026-12-31): `--reads` tells of each order its picture and what it hangs on (`apart.rs`); the list is cut where it begins anew, and a stretch that hangs on nothing but its world and the weather is kept by itself, any other with all before it. `before/kept.json` has the program's sum, its options, its clock and each stretch's orders: what is not there by the same is taken again, that alone.

**All of it in, the eye too** (2026-12-31): while an order waits for all round the eye nobody watches, so the eye is used to the light at once (`Light::eye_at_once`), and what is waited for has it (`over::waits`). An hour jumped to had its picture taken 0.6 s later, a night or an eclipse nearly black, where the eye takes some 5 s.

**Flown** (`flies.rs`): legs in a row (its engine, out of flight mode, up, its nose round, its throttle to the notch, brought in, down), each asked of the ship as it is, done with the keys, the stick and the throttle, wrong once it comes no nearer for a while. A place is picked first as the star map picks it (`Flown::goes`); far off, the game's own hand takes the ship once it is let alone ([the arrival](the-arrival.md)), and by the place the order hovers it to its height itself. Under 900 m it is hovered there.

**By goal** (`goals.rs`): `walk`, `use`, `sit`, `power`, `leave`, `dial`, `through`. Each frame it is asked anew, of the world as it is, what is lacking (in a seat: up first; the ramp up: that first), and that one step is done with the keys and the mouse, through `Drives::hears` as the rest; nothing in the world is set. A thing is what `here` calls it (`things.rs`); where one stands to use it is found, not written: the nearest place of the way from which `looked_within` has F act on it, and not in the way of what closes. The way (`way.rs`, pure): squares of 25 cm, 40 m wide, or half that where one stands in a ship's rooms, laid along the ship one is in, or goes to, whose doors are hardly wider than one (`meets.rs`, `lie`); shut where `Ground::fits` says he does not (`sim/src/foot/walls.rs`, the walk's own rule); the shortest over them, its corners cut straight. What he meets (`meets.rs`): what `walking.rs` gathers, 30 m round and all of the jumper. Held up 2 s, a new way once, then what is before him is said. A dial (`dial.rs`, pure): what to press next is told by how the gate's machine is, each symbol looked at and pressed through his own eyes; no address book. Put in a seat or before the gate at once, with no walk: `be` alone (`be.rs`), and its answer says so; its seat is the one a resumed run takes (`resume.rs`, `sat_in`).

**Out of its owner's way**: its window opens behind the others and never takes the focus; events from its owner's hands are not heard, but the window's own (its size, its end) and, in the editor, whose frame is ours, a hand on that frame: its window is moved, sized, put away or shut as the game's is by Windows' (`ascended/src/by_hand.rs`, `ui::chrome::under`; the owner, 2027-01-01: "I can't drag its window to move it"); the pointer never caught nor hidden, no pad read, no sound; settings, state and where the game was read, never written; ten frames a second while no order is in hand.

**Never left standing** (2026-12-25; the owner: "some session recently seems to just hang and nothing moves even tho the game is open fine"). Three times in one day a copy stood with no order in hand, or waiting five minutes for nothing, while others waited for its turn: a mistyped line had its whole list refused, the `close` at its end too; a `close` sent behind a long `wait` was heard once that was over; a script that was stopped closed nothing. So a list that ends in `close` closes the copy whatever went wrong before (`CLOSED`); `close` alone goes before what is in hand (`Files::closing`, looked for each quarter of a second); with no order for `LEFT` it closes by itself, later if told to `stay`; a wait in seconds has a most (`RESTS`). A page does none of the last two: whoever opened it shuts it. The title says what it is at; the editor's heading does not, as its words would be among those an order waits for.

**Its owner's ear** (`ear.rs`; the owner, 2026-12-25: "a toggle for window sounds too (only the one I focus manually tho, and muted if not focused)"): while "Sound" is lit on the overview's page Turns (`sound.json`, beside the turns, told by `STARGATE_SOUND`; a timing is told none), the copy whose window its owner has clicked plays its world as the game does, till another window is. A hearing of its own, beside what `sound` keeps, so the orders' answers are the same; its device let go of as the focus goes.

## What is modular

- **A thing to walk to and use**: its name, its place, from where F acts on it (`things.rs`).
- **An order**: its line in `help.rs`, its case in `orders::read`, its acts in `hand::plan`; one no hand does, a command of [the console](the-console.md), where a player may have it too; else in `Over::does`, or in a program's own `does`.
- **Another program driven**: its `Drives`. **A widget of ours that egui cannot name**: `widget_info` where it is drawn, as the bars have.

## What must hold

- Every order read as written, each with its line of help: `every_order_is_read_as_it_is_written`, `each_order_has_its_line_of_help`; one not understood refused with why, and none done: `what_is_not_understood_is_refused_with_why`.
- Never left standing: `a_list_that_ends_in_close_closes_whatever_goes_wrong_before_it`, `close_sent_alone_is_heard_while_a_list_is_in_hand`, `left_with_no_order_it_closes_by_itself_later_if_told_to_stay`.
- Keys held as long as asked and let go of, a tap seen by a beat: `keys_are_held_as_long_as_asked_and_let_go_of`. A turn exact: `the_view_turned_ends_where_it_was_asked`; from a seat, the ship's or one's head's: `from_a_seat_the_ship_is_turned_by_its_stick_or_the_head_once_it_is_free`; a thing of the world faced: `a_thing_of_the_world_is_faced_by_its_name`; a bar set by its figure: `a_bar_is_moved_till_its_figure_is_the_one_asked`.
- A control by its name; a wrong order leaves what hung on it and says so: `a_control_is_clicked_by_its_name_and_a_wrong_order_stops_the_rest`; what leans away from the pointer pressed where it comes to rest: `what_leans_away_from_the_pointer_is_pressed_where_it_comes_to_rest`.
- After a wrong order the list goes on where it begins anew, never on another world than was meant: `after_a_wrong_order_the_list_goes_on_where_it_begins_anew`, `on_another_world_than_was_meant_nothing_is_done_till_one_is_named`; the short answer: `a_short_answer_says_what_failed_what_was_asked_for_and_the_pictures`.
- Silent, the game and the editor (the owner's word), but at its owner's ear while they ask for it (`a_copy_does_as_the_owner_s_file_says_and_never_told_of_none`), and nothing resumed: `a_driven_copy_is_silent_and_resumes_nothing`.
- What an order changed told, one gone wrong with where one is and a picture: `an_order_tells_what_it_changed_and_one_gone_wrong_where_one_is_with_a_picture`, `only_what_an_order_changed_is_told_after_it`; each seat by a name of its own: `each_seat_has_a_name_of_its_own`; what the use key would do, near the ramp, too far, turned away: `what_the_use_key_would_do_is_told_as_it_is` (desk/tests/driven.rs).
- The view clicked by itself, never a menu: `the_view_is_clicked_by_itself_when_the_mouse_is_to_turn_it`; the compass's figures aside: `what_slides_by_is_told_only_where_all_is_asked`; the pictures in one sheet: `the_pictures_since_the_last_sheet_lie_side_by_side_each_with_its_name`.
- By goal: a way straight over open ground, round a wall and through a door, none, to the squares' edge, up a ramp and not under its floor: `over_open_ground_it_goes_straight`, `round_a_wall_and_through_a_door_one_wide`, `shut_in_it_says_how_near_one_comes`, `a_place_far_off_is_gone_toward_to_the_squares_edge`, `a_floor_is_come_onto_by_its_ramp_never_from_under_it`; a thing by its name: `a_thing_is_found_by_its_name_or_its_beginning_and_several_are_told`; the jumper boarded from its nose, powered, left, shut in it, out to the DHD: `the_jumper_is_boarded_from_its_nose_by_one_order`; the DHD used from flight, a world dialled, he put in the seat and before the gate, then into it: `a_world_is_dialled_and_the_gate_gone_into_by_one_order_each` (both desk/tests/driven.rs); what is pressed next, from a gate at rest, with another's symbols on it, open to elsewhere: `what_is_told_next_opens_the_gate_there`; a world by its name: `a_world_is_found_by_its_name_its_address_or_its_number`; every symbol pressed from before the dial, on a slope too: `every_symbol_is_pressed_from_level_ground_and_from_a_slope`; where one may be put: `a_place_to_be_put_is_a_seat_or_the_gate`.
- A place asked for as one says it, each cover by its name: `what_is_sought_is_read_as_it_is_said`, `every_cover_is_known_by_its_name`, `a_place_is_asked_for_by_what_it_is`; found and told: `a_place_found_is_told_and_so_is_what_one_looks_at`; the 32 covers, each on a world that has it: `every_cover_is_found_where_it_is`.
- What is expected told right or wrong, the list going on: `what_is_expected_is_told_right_or_wrong_and_the_list_goes_on`; a moment kept put back as it was, in the air and with the gate open: `a_world_is_dialled_and_the_gate_gone_into_by_one_order_each` (desk/tests/driven.rs).
- Flown by one order: up, down to a height, set down, off to a place near by, nothing struck: `a_world_is_dialled_and_the_gate_gone_into_by_one_order_each`. A ship put by a moon is at rest by it, its world taking over too: `a_ship_put_by_a_moon_is_at_rest_by_it`.
- A copy opened for a list begins at its first place, by the program's own options: `a_copy_opened_for_a_list_begins_at_its_first_place`, `its_options_are_the_program_s_own`. One program alone driven from a folder: `a_folder_drives_one_program_alone`.
- What an order hangs on told as it is: `what_an_order_hangs_on_and_leaves_is_told`; the eye used at once to the light where nobody watches, and waited for: `an_eye_nobody_watches_is_used_to_the_light_at_once`.
- A control named by its row, two alike told apart: `a_dropdown_and_a_bar_are_named_by_their_row`, `two_alike_are_told_apart_by_their_rows_or_their_number`; one out of sight told so, brought into view: `one_scrolled_out_of_sight_cannot_be_reached_till_it_is_brought_into_view`; figures read in metres: `a_figure_is_read_out_of_its_words_lengths_in_metres`.

And `tools/drive.test.mjs`: orders given whole, answered, told apart when none answers; another session's timing known, begun or waiting for the open copies; a list done in a copy opened for it ends with its close, once, and one that does not close is ended. `tools/before.test.mjs`: the old game's pictures kept, taken again only as their orders, its program, its options or its clock change.

## Why so

By files and not by a page a browser opens: one was built and taken out the same day (the owner, 2026-12-23: "If you can run them by order like this you might not need to make it a browser for claude then, as it already works as is"); it did nothing the orders do not. Whether a copy runs is asked of the `ready` file it holds, not of its process's number: Windows gives a shut one's number again. Each picture asked for was a start of the program, a world loaded for each page. A click by the screen's place, as by a tool that drives the desktop, would take the owner's mouse and the front of their screen. AccessKit's own way to set a value reaches egui's sliders alone, and ours are not.

## Cost

Nothing where no copy is driven: none of it is made. Driven, egui tells every control each frame and each picture is read back from the card: such a copy is not for timings.

## State

Works, for the game and the editor: all of `HELP`; tried for real on the editor's six Nature pages and in the game through a dial by the DHD, a trip, the jumper boarded and taken up (the plan's part 07). A timing of another session waits for the copies opened by `tools/drive.mjs` to be closed (docs/WORKFLOW.md, the turns). Not yet: a pad's sticks and buttons.

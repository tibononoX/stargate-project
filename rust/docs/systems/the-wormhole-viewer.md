# The Wormhole Viewer

## Job

A tool of the Ascended Editor (the owner, 2026-12-25: "add a wormhole viewer in the AE to speed up the process"; its plan [11](../../../docs/ascended-editor-plan/11-the-wormhole-viewer.md)): the whole way through the wormhole as the game draws it, on a bar: in through the gate's water, the tunnel, out through the water; played, held, slower, a piece of it over and over, or taken to any moment; between which worlds, how long the world there takes, seen from where, at what hour, by which numbers, each group of them saved for the game; heard as it plays; several of its moments on one sheet.
**Not its job**: how the tunnel is drawn or how a trip goes (the game's: [the tunnel](the-tunnel.md)), nor how one goes in and out ([through the water](through-the-water.md)); nor how it sounds, or how loud ([the ride heard](the-ride-heard.md), [the Audio Tuner](the-audio-tuner.md)).

## Owns

- `ascended/src/wormhole/mod.rs`
- `ascended/src/wormhole/clock.rs`
- `ascended/src/wormhole/numbers.rs`
- `ascended/src/wormhole/bar.rs`
- `ascended/src/wormhole/map.rs`
- `ascended/src/wormhole/water.rs`
- `desk/src/wading.rs`, `desk/src/wading_water.rs`
- `ascended/src/wormhole/asked.rs`
- `ascended/src/wormhole/sheet.rs`
- `desk/src/saved/way.rs`
- `ascended/src/tools/wormhole.rs`
- `ascended/tests/wormhole.rs`

**Door**: in the editor, Windows › Tools › Wormhole Viewer: its tab, and "Wormhole" over the View; by orders, `wormhole`, `wormholes` ([a copy driven](a-copy-driven.md)). In the crates: `Views::want_wormhole`, `Views::trip`, `Wormhole` (`ask`, `said`, `settled`, `trip_at`, `frame`, `begins`, `saves`), `Sheet`, `View::rides_as`, `View::ridden`, `View::hears_ride`; the game's `Tunnelled::trip`, `Tunnelled::goes_to`, `WormholeParams::values`; `Flown::wade` (`wading::Asked`: which way, how long since one set out, seen how, the place's look), `waded`, `wade_long`, `ashore`; `saved::way` (`Way`: what a trip goes by, `of`, `lay`, `with`), `way_on_disk`; `Heard::beat_by`, `Heard::taken_elsewhere`.

Door sum: `bb725999`

## In and out

In: two canon worlds with a place in the galaxy (`rules::canon`, `rules::galaxy`), how long the world there takes, less motion, the numbers tried; the World's view, at its gate where it has one; the mouse on its bar and, by the gate, on the View; the keys. Out: the way in the World's own picture, lent to the painter as ever; what it keeps in the editor's state (its worlds, its moment, its numbers by their names where they are not the game's); what its owner saves, in `rust/saved/wormhole/`; what is heard, by the game's own hearing.

## How it is built

**The trip is the game's** (`mod.rs`): the way the address draws through the galaxy, the two addresses' seed and the numbers make a `sim::trip::Trip`, the same each time, and `desk::tunnelled` draws it by the game's own passes. **A moment** (`clock.rs`) is reached by the trip made again and stepped there a sixtieth of a second at a time, nothing drawn on the way; played, it is gone on with, and made again only where it is taken back, or on by more than a fifth of a second, or where something asked is another.

**In the World's picture** (`Rides`): while the tunnel covers it that world waits, neither beaten nor heard, and only the view's picture is put on the screen; in the last white it is beaten again under it. Nothing of the game's own screens is drawn over it.

**In and out through the water** (`desk/src/wading.rs`), at the gate of the world the View shows, its water shown open and calm with nothing dialled. One is brought to the moment by the game's own walk: stood 4 m before the water (out: 1.3 m past it), then beat by beat (1/120 s) `Flown::afoot`, `crosses`, `Crossing::leads_on` and `told`, as a player goes, without a frame between; gone back, it is walked again from there. So where one is, what the eye sees and the outline closing are the game's at that moment, its ripple too. In a trip's stead in `Flown::beat`; nobody's hands move one meanwhile. No viewer asking any more (`ashore`), one is where one was before.

**On the bar** the seconds count from when the wormhole takes one: going in is before 0, coming out from the white on, as in the game. How long each takes is not written anywhere: each is walked once to its end when the world, or how one is seen, is another (`Long`). A world without a gate has the tunnel alone.

**What is drawn out into lines** is the place behind the water as one is taken, seen as one is seen now, drawn and kept before the tunnel is shown: played on into it, the last frame does; gone to, the clock holds till that view is whole. Past the lines' end none of it is seen, and none is waited for.

**Seen from** (`water.rs`): one's own eyes, the camera behind one, or an eye put anywhere, by its bars, the keys or an order; the mouse turns it.

**Its bar** (`bar.rs`), in the day bar's place: what comes when is marked as the trip's own rules tell it once gone through to its end (`Moments`). **The hour** is the World view's own, by a bar of the tab: that day's, whatever is asked, so that going from light to light never drifts through the year. **Its map** (`map.rs`): the galaxy from above, as near as the way needs.

**Saved** (`desk/src/saved/way.rs`): a group of the tab a file, `rust/saved/wormhole/<group>.json`, all of that group's numbers by name; built into the game over the code's `WORMHOLE`, `LINES` and `LOOK` (`saved::way`), which a trip is made by (`Tunnelled::new`) and the place drawn by (`Crossing::told`). The viewer reads the files as it is first shown: what they say is "the game's" there, and what it opens on. By its owner's hand alone: no order and no test writes there.

**Heard** (`View::hears_ride`): by the game's own hearing of that world, the viewer's trip told in place of the game's (`Heard::beat_by`), while the bar plays at the game's pace. Held or slower it is silent: no sound is slowed. Taken elsewhere, what was going on is let go of and begun again as it is there (`taken_elsewhere`): one is walked there again, and neither those steps nor the water gone through on the way are heard. A copy given orders has no sound.

**On one sheet** (`sheet.rs`, `wormholes in.png`): nine moments, or those named, each gone to as the bar goes there and taken once it is seen: those at the water at noon, in low sun (6° up) and at midnight, side by side, the tunnel's once. The low sun's hour comes from how high that gate's sun is at noon and at midnight, both looked at first. One light after the other, one at the water till the eye is used to it; then the viewer and the hour are as they were.

## What is modular

- **A number**: its line in `WormholeParams`, and its row in `GROUPS` (`numbers.rs`: its name, its ends, its step, its unit); each number has one: `each_number_has_its_row`. The lines': `INTO`; the place's: `PLACE`, `COLOURS`.
- **A pace**: its line in `PACES` (`clock.rs`). **A word of its order**: `told`, a moment's `When::of` (`asked.rs`). **A moment of its sheet**: its line in `MOMENTS` (`sheet.rs`).
- **A group saved**: its line in `EACH` (`way.rs`), by the tab's own name for it.

## What must hold

- It is the game's own trip, number for number, at its start and at any moment: `it_is_the_games_own_trip`; a moment gone to is the one played to: `a_moment_gone_to_is_the_one_played_to`.
- Its marks come in their order, whatever the world there takes: `its_moments_come_in_order`.
- It is seen, not only drawn, the View of another size since the world was last drawn (that world makes no picture anew while it waits); told to be there only once it is: `the_tunnel_is_seen_in_the_worlds_picture`.
- By the gate it shows the moment asked, the same however it was come to, and leaves the World's eye where it was: `the_tunnel_is_seen_in_the_worlds_picture`.
- An eye put anywhere goes the way it looks, and stays where one may be put: `an_eye_is_turned_and_flown`.
- What is saved of a group is that group's alone, and what is opened after starts from it: `a_group_is_saved_alone`; read as it was written, what is no number of it told and left out: `a_way_saved_is_read_again_the_same`; no saved number is past the ends of its bar: `what_is_saved_is_within_its_bars`.
- Heard as it plays, silent held or slower; taken elsewhere, nothing is left playing for ever, nor heard of the way there: `the_tunnel_is_seen_in_the_worlds_picture`.
- The low sun's hour is when it is low: `the_low_suns_hour_is_when_it_is_low`; a moment at the water is taken by each light, the tunnel's once: `a_moment_at_the_water_is_taken_by_each_light`.
- Its tab is no wider than its column, or the figures beside the bars are cut: `its_tab_is_no_wider_than_its_column`.

## Why so

A trip in the game takes a dialling and a walk each time, and what is looked at lasts a second. A second drawing of the tunnel would drift from the game's; a second walk through the water, too.

## Cost

Nothing in the game or in a player's build. In the editor: nothing until it is opened, then what the tunnel costs, in the world's stead.

## State

AW1 to AW3 done, 2026-12-25, tried in open copies on world 3000. The tunnel: eight moments from Earth to Chulak held one after the other, played, looped, taken by the mouse and the keys, a number tried, a world 20 s to come. The water: held before it, in it, past it, in the lines, in the white, coming out and stood outside, by one's own eyes, from behind and by an eye put aside of it and past it; a piece from the run in to the tunnel played over and over; the eye turned and flown; the place's numbers and a colour tried; the World again, one where one was. Not compared with a crossing made in the game itself: it is the same walk.

The eye gets used to the light as in the game: a moment gone to at once is a step or two of its colours off for a second. A trip that leaves Earth begins on the Sun's own ring, the game's too, since 2026-12-27 (ticket 161: near the galaxy's middle before).

The sheet: its nine moments by noon, low sun and midnight in 24 s of one start, four named ones in 18; the hour by its bar and by order, in the tunnel too; a number of two groups tried, each put back alone. Saving is tried by its test alone, in a folder of its own: "Save it for the game" is the owner's hand only. The sound is measured by a test (what is heard as it is played, nothing as it is held), heard by nobody yet: a driven copy is silent.

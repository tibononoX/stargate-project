# The jumper's HUD in space

## Job

What [the jumper's HUD](the-jumpers-hud.md) shows in space mode: its path ahead as Kepler has it, till it meets the ground or for a turn round, its
highest and lowest on it, where it meets the ground and how soon; and, in every mode, what it marks out of sight docked on the edge of what is seen
through the glass (where it goes; destinations, phase 5). As the second round's `edge-space` shows it ([its mockups](../../../docs/jumper-plan/14-hud.md),
`edge.html` `trajectory`); [part 12 of the plan](../../../docs/rust-plan/12-the-jumpers-hud.md), phase 4. **Not its job**: the flight in space it tells of
([play](play.md), `sim::aloft`, `sim::drive`); the edge, the figures and the HUD's frame ([the jumper's HUD](the-jumpers-hud.md)).

## Owns

- `desk/src/hud_orbit.rs`, `desk/src/hud_space.rs`, `desk/src/hud_dock.rs`

**Door**: `desk::hud_orbit`: `Path` (`points`; `fastest`: how fast at the lowest it comes), `Point`, `path`, `POINTS`. `desk::hud_space`: `From`, `space`, `going`, `time`. `desk::hud_dock`: `Glass`
(`through`, `docked`, `taken`: the docks laid this frame, kept 130 points apart, and what they keep off; `take`), `dock`, `TAKEN`.

Door sum: `664dc6c2`

## In and out

In: the jumper kept from its planet's middle (`sim::aloft::Aloft`: its place and speed in the land's frame, its turn), its drive's speed along its nose,
the planet's pull, radius and turning (`Piloting::gravity`, `spin`), the land's coarse height where it last met it (`Under::coarse`), the sea's top; the
frame's eye and the glass as it sees it. Out: marks on the window, each frame, through the HUD's painter.

## How it is built

**Its path** (`hud_orbit::path`): as the stars see it (the land's turning added to its speed, as `hud.rs`'s apoapsis adds it), its orbit's shape from
where it is and how it goes (its eccentricity vector, its plane, its width); 64 places along it by the angle round, from where it is till the ground or a
whole turn (a path that leaves, as far as 20 radii); each place's time by Kepler's equation (an ellipse's or a hyperbola's), whole turns kept apart; each
place told in the land's frame at its time, turned back by the planet's turn meanwhile, so the X lies on the land it will meet. The ground: a sphere as
high as the land was where it last met it (`Under::coarse`), or the sea. Its highest and lowest, where it comes there before the ground. None far out
(`Flying::far`) or where a moon carries it: their pulls rule there.

**Drawn** (`hud_space::space`): each place as the frame draws it (from the planet's middle, on the chart's axes at the eye: `hud_track::seen_from`'s
rule), none behind the planet nor within 200 m of the eye; a gold line in runs, each cut at the glass's edge (`part`), fading to half as it goes, a chevron
every eighth place pointing its way, none within 30 points of the last, of the mark of where it goes or of the X (seen end on, they would pile up);
its highest and lowest a diamond and "AP"/"PE" with the height; where it meets the ground an amber X, "meets the ground", how soon ("in 1 min 45 s"), and
"PE" under the ground; rings round the X within 3 min. Not seen through the glass, the X is docked.

**Docked** (`hud_dock`): a place of the window is seen through the glass where its way from the eye meets the frame's face inside the glass's outline
(`Glass::through`). What is not, or is less than 34 points in from the window's edge, is docked where its way from the view's middle leaves what is seen:
one rule for all that is marked (`Glass::marked`: seen, or docked; the glass goes on past the window's edge, and a target there was neither till
2026-12-23). An arrow pointing its way, turned off the sill's tabs, the words of what is seen and the display out (`Glass::keep`); its name and how far
beside it, moved in from the edge till they are clear of the rail (18 points) and of all that is kept.
Where it goes (gold, "going") is docked so in every mode.

## What is modular

Another path's look: `hud_space::space`; another thing docked: `hud_dock::dock` with its colour and words. How many places: `POINTS`.

## What must hold

- A round orbit keeps its height and takes its period, `a_round_orbit_keeps_its_height`; a path into the ground meets it where a fine step-by-step flight
  falls (within 2 km and 2 s), `a_path_into_the_ground_meets_it_where_it_falls`; where it meets is on the turning land,
  `where_it_meets_is_on_the_turning_land`; its highest then lowest in turn, `its_highest_and_lowest_come_in_turn`; one that leaves has no highest,
  `a_path_that_leaves_has_no_highest`; its line ends at the glass's edge, `a_line_ends_at_the_glass_s_edge`; a time said in its units, `a_time_is_said_in_its_units`.
- Whichever way a place lies it is marked, `a_place_is_marked_whichever_way_it_lies`; a dock's words are on no line of the rail, no tab, no display and no
  other's words, `a_dock_s_words_are_clear`.
- In space mode, climbing out of world 3000 on a path that falls back, where it meets the ground is marked while it is still high:
  `it_shows_from_the_pilot_s_seat_in_each_mode` (`desk/tests/hud.rs`).

## Why so

Kepler's, not a flight stepped ahead: 64 places a frame for nothing, exact however far. The planet's turn taken out of each place: the land it meets is
where the X is drawn, not where it lay as the path began.

## Cost

64 places and a few lines a frame; its line's points kept (`ByMode`). In `desk/tests/hud.rs`, space mode at 101 km: some 800 marks, the HUD laid in 0.37 ms
 in the middle of its frames.

## State

Written on 2026-12-22 (the owner: "Finish the HUD plan"). Seen in a picture by `desk/tests/hud.rs` (`out/hud-space.rgba`): at 101 km climbing out of world
3000, the path falling to the ground ahead, "in 1 min 45 s", its highest 111.7 km; not yet by the owner in the window. The warning on the rail and the orbit's display coming by itself are [the displays'](the-jumpers-hud-displays.md). Not yet: the drive's push while
held (the path is its present speed's).

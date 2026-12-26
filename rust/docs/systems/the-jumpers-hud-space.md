# The jumper's HUD in space

## Job

What [the jumper's HUD](the-jumpers-hud.md) knows of its path in space, as Kepler has it: its highest and lowest, where and how soon it meets the ground,
for the rail's warning and the orbit's display; and, in every mode, what it marks out of sight docked on the edge of what is seen through the glass (where
it goes, destinations). [Part 12 of the plan](../../../docs/rust-plan/12-the-jumpers-hud.md), phase 4. The path was a gold line on the glass too, with
chevrons and an X where it met the ground, till the owner had it taken off (2026-12-23: "You can get rid of the orbital path display as is"): it comes back
as a small picture of the world, called ([plan 16](../../../docs/rust-plan/16-flying-better/06-the-displays.md)). **Not its job**: the flight in space it tells of
([play](play.md), `sim::aloft`, `sim::drive`); the edge, the figures and the HUD's frame ([the jumper's HUD](the-jumpers-hud.md)).

## Owns

- `desk/src/hud_orbit.rs`, `desk/src/hud_space.rs`, `desk/src/hud_dock.rs`, `desk/src/hud_in_orbit.rs`, `desk/src/hud_round.rs`

**Door**: `desk::hud_orbit`: `Path` (`points`; `fastest`: how fast at the lowest it comes), `Point`, `path`, `POINTS`. `desk::hud_space`: `From`, `Soon` ([the arrival](the-arrival.md)'s), `beyond`, `going`, `time`. `desk::hud_dock`: `Glass`
(`through`, `docked`, `taken`: the docks laid this frame, kept 130 points apart, and what they keep off, `kept`; `take`, `by_taken`; `on_tabs`, `clear_at`, `marked_clear`, `raised`: what is marked, clear of the sill's figures), `dock`, `TAKEN`. `desk::hud_in_orbit`: `Orbit` (`of`, `now`, `holds`), `Holds`, `orbit`, `taken` (the box it takes, kept clear). `desk::hud_round`: `round`.

Door sum: `6077f48d`

## In and out

In: the jumper kept from its planet's middle (`sim::aloft::Aloft`: its place and speed in the land's frame, its turn), its drive's speed along its nose,
the planet's pull, radius and turning (`Piloting::gravity`, `spin`), the land's coarse height where it last met it (`Under::coarse`), the sea's top; the
frame's eye and the glass as it sees it. Out: marks on the window, each frame, through the HUD's painter.

## How it is built

**Its path** (`hud_orbit::path`): as the stars see it (the land's turning added to its speed, as `hud.rs`'s apoapsis adds it), its orbit's shape from
where it is and how it goes (its eccentricity vector, its plane, its width); 64 places along it by the angle round, from where it is till the ground or a
whole turn (a path that leaves, as far as 20 radii); each place's time by Kepler's equation (an ellipse's or a hyperbola's), whole turns kept apart; each
place told in the land's frame at its time, turned back by the planet's turn meanwhile, so where it meets the ground lies on the land it will meet. The ground: a sphere as
high as the land was where it last met it (`Under::coarse`), or the sea. Its highest and lowest, where it comes there before the ground. None far out
(`Flying::far`) or where a moon carries it: their pulls rule there.

**Docked** (`hud_dock`): a place of the window is seen through the glass where its way from the eye meets the frame's face inside the glass's outline
(`Glass::through`). What is not, or is less than 34 points in from the window's edge, is docked where its way from the view's middle leaves what is seen:
one rule for all that is marked (`Glass::marked`: seen, or docked; the glass goes on past the window's edge, and a target there was neither till
2026-12-23). An arrow pointing its way, turned off the sill's tabs, the words of what is seen and the display out (`Glass::keep`); its name and how far
beside it, moved in from the edge till they are clear of the rail (18 points) and of all that is kept. What is seen under the sill's figures is docked too
(`Glass::marked_clear`); the words of what is seen beside them ride over them (`Glass::raised`).
Where it goes (gold, "going") is docked so in every mode.

**In orbit mode** (`hud_in_orbit.rs`; the owner, 2026-12-26: "orbit mode needs it own HUD changes to show orbit status in easy to read and understand way"),
over the sill beside its middle, as its pods fold (the planet is seen ahead): the world small, the ring where its air ends, its orbit and the jumper on it a small dart, what is ahead
the brightest; its lowest point always on the left, its highest on the right, each how high and in how long; over it in a word STABLE ORBIT, COMING DOWN or LEAVING, and
under that how long once round, how soon it is in the air (round a world with none: down), and how many m/s faster stays up or slower does not leave, the way it
goes now, or that it is too steep for any (`asks`). An orbit that goes past where its body's pull holds (`reach`) leaves. Coming down, the rest of its orbit is
faint through the world. All to its true scale (heights
near the ground were drawn larger: "That orbit shape doesn't look right"). Round whatever holds it (`Orbit::now`): the moon that carries it, the body whose pull holds it far out, its
world. Not laid under the display that tells the same.

**Its orbit on the real planet** (`hud_round.rs`; the owner, 2026-12-26: "Have the orbit lines visualized directly on the real planet as well, projected by the
hud"), in orbit mode too: the orbit itself, out in space till the world hides it, and thinner its trace on the ground it will be over, which turns meanwhile;
marked on it with their words where it is highest, lowest and comes into the air. 360 places round, half of them near the jumper; brightest ahead. On the glass
alone, off all that is told there.

## What is modular

Another thing docked: `hud_dock::dock` with its colour and words. How many places: `POINTS`.

## What must hold

- A round orbit keeps its height and takes its period, `a_round_orbit_keeps_its_height`; a path into the ground meets it where a fine step-by-step flight
  falls (within 2 km and 2 s), `a_path_into_the_ground_meets_it_where_it_falls`; where it meets is on the turning land,
  `where_it_meets_is_on_the_turning_land`; its highest then lowest in turn, `its_highest_and_lowest_come_in_turn`; one that leaves has no highest,
  `a_path_that_leaves_has_no_highest`; a time said in its units, `a_time_is_said_in_its_units`.
- Its orbit is told as it is: a round one stays up, faster leaves, slower comes down as soon as a fall does, `it_says_whether_it_stays`; the m/s it asks for are so whichever way it goes, `what_it_asks_is_so`; drawn to its true scale, `it_is_drawn_to_scale`; on the planet it lies where the jumper is and goes, its trace on ground that has turned, `it_lies_as_it_goes`, `its_places_go_all_the_way`.
- Past the planet's edge a place is hidden, `what_is_past_the_planet_s_edge_is_hidden`; whichever way one lies it is marked, `a_place_is_marked_whichever_way_it_lies`; a dock's words are on no line of the rail, no tab, no display and no
  other's words, `a_dock_s_words_are_clear`; from either seat nothing is marked over the sill's figures, `nothing_is_marked_over_the_sill_s_figures`.
- In space mode, climbing out of world 3000 on a path that falls back, where it meets the ground is known while it is still high:
  `it_shows_from_the_pilot_s_seat_in_each_mode` (`desk/tests/hud.rs`).

## Why so

Kepler's, not a flight stepped ahead: 64 places a frame for nothing, exact however far. The planet's turn taken out of each place: the land it meets is
where it is told, not where it lay as the path began.

## Cost

64 places a frame. In `desk/tests/hud.rs`, space mode at 101 km: the HUD laid in 0.37 ms in the middle of its frames, its path still a line on the glass then.

## State

Written on 2026-12-22 (the owner: "Finish the HUD plan"). Checked by `desk/tests/hud.rs`: at 101 km climbing out of world
3000, it falls to the ground ahead in 1 min 45 s, its highest 111.7 km. The warning on the rail and the orbit's display coming by itself are [the displays'](the-jumpers-hud-displays.md). Not yet: the drive's push while
held (the path is its present speed's).

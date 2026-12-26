# The jumper's HUD: places and destinations

## Job

What [the jumper's HUD](the-jumpers-hud.md) marks of the world in every mode: the land's places from the planet's making, a bare mark far from where one
looks, its name and one fact near the view's middle; the destinations, gold, never folded, bracketed where they are or docked on the glass's edge ([in
space](the-jumpers-hud-space.md), `hud_dock`). As the second round's `place`, `brackets` and `dock` ([its mockups](../../../docs/jumper-plan/14-hud.md),
`edge.html`); [part 12 of the plan](../../../docs/rust-plan/12-the-jumpers-hud.md), phase 5. **Not its job**: the planet's making ([a planet's map](a-planets-map.md));
the sky's bodies ([play](play.md), `Piloting::bodies`); [the displays](the-jumpers-hud-displays.md)' rows.

## Owns

- `desk/src/hud_places.rs`
- `desk/src/hud_names.rs`

**Door**: `desk::hud_places`: `Places` (`of`, `lay`, `list`, `name_of`, `name`, `named`), `Place` (`soon`: how long it still is there), `Here` (`kept`: the body kept as the
target, marked even where not seen), `distance`, `destination` (the target kept, [displays](the-jumpers-hud-displays.md)).

Door sum: `9639d180`

## In and out

In: the world placed (its map, its plan: lakes, volcanoes, craters, rivers' flow, cells' heights and how rugged), the land's coarse height (`Under::coarse`),
the sea's top, the system's bodies and their names (`SkySystem::map`), the sky's bodies now (`Piloting::bodies`), the gate's way, the eye, the glass,
where it goes. Out: marks on the window each frame, through the HUD's painter.

## How it is built

**Its places, once a world** (`Places::of`; played on, found on a job's thread and shown softly once there: they took 11 ms of the frame another world's took the jumper in): its lakes from 100 km² ("Lake", "Salt lake", "Frozen lake", "Salt flat"; their area), its volcanoes from
2,000 m or burning (active, dormant or extinct, and their height), its calderas, craters and basins from 15 km wide (how wide), its mountains (a map cell higher than the eight round it on its
face, over 2,500 m and rugged; its height), its great rivers' mouths (where 5,000 m³/s or more reaches the sea; the flow). A volcano or a crater whose place is under the sea is none. Each with its way, its height
(a lake's level, else the land's), its size; no names: the world names none. The bodies' names as the star map gives them: a real one's, else "Planet 4",
a moon "Moon II", a planet's moon by its planet.

**Each frame** (`Places::lay`): those within 400 km, or nearer than 40 times their size (fewer as one climbs: lakes and mountains from orbit), not
behind the planet, seen through the glass; the 24 nearest the view's middle kept (a list kept); within 12° of it, three at most open (not over the
figures): a stalk, the name white, the fact cyan; the rest a bare diamond. The gate (3.3 m over its ground) in every mode, on the gate's own world alone (`has_gate`: a moon or another planet has none, ticket 118); in space its world's moons and
the giant always, the system's planets where seen: bracketed as wide as they are seen, the name gold, how far to its ground and, closing on it within an
hour, how soon; behind a display out its brackets are fainter, its words on its other side or left out, never over that one's; else docked, the same said. Docks are kept 130 points apart and off the display out,
turned about the middle till clear ([docked](the-jumpers-hud-space.md)).

**The names** (`hud_names.rs`): from 5 to 8 km up they come in, to 3,000 km; one of [the marks on the land](marks-on-the-land.md), the last to come where two others are laid. A river's along its water (`RIVER  2,140 km`: the longest way its water comes), a range's on its crest (`MOUNTAINS  4,810 m`: its highest), each letter turned as the course is, the whole turned to be read. The world's
lines are found once a world: rivers of 3,000 m³/s at their mouth, up to where an eighth of it flows; from each great peak both ways along the highest. A name is held at one point of its line and stays there while it can be read: long enough on the window for its word, bent no more than 16 % of its
width, seen no flatter than 6°. Three at the most, none within two letters' heights of another, nor on the displays, the figures, the places' words or a destination; at a third of its strength in the middle of the view.

**Its units** (the owner, 2026-12-22: "The units should be ly, ls, km, m"): m, km, then light-seconds and light-years (`hud_painter::light`); speeds in c
past 1,000 km/s.

## What is modular

A line of another kind to name (a coast, a rift): one more list in `world::tiles::courses`. Another kind of place: a `put` in `found`, its word and fact. Another destination: `Places::lay` with its place and name.

## What must hold

- On a moon the gate of the planet left is not told: `it_flies_to_a_moon_and_lands_on_it`.
- A number parted by thousands, a distance in its units, `a_number_is_parted_by_thousands`; mountains are the highest cell round,
  `mountains_are_the_highest_cell_round`; what is out of sight is docked on the glass's edge, toward it, `what_is_out_of_sight_is_docked_on_the_glass_s_edge`.
- World 3000's places found, the gate docked from the pilot's seat hovering by it: `it_shows_from_the_pilot_s_seat_in_each_mode` (`desk/tests/hud.rs`).

- A name is as long as its word along its line, `a_name_is_as_long_as_its_word_along_its_line`, bends with it, `a_name_bends_with_its_line`, is turned to be read and never flickers, `a_name_is_turned_to_be_read_and_never_flickers`; a range
  has one crest along it, `a_range_has_one_crest_along_it` (`world/src/tiles/courses.rs`).

## Why so

From the map once a world, not read each frame: a place is the planet's own (its lake, its volcano), not what the near land happens to hold. No names made
up: the world names none.

## Cost

Some 1,000 places a world (world 3000: 827, half of them calderas and volcanoes), found once, as its first frame at the controls; each frame first culled by their angle round the planet (one product each), the few left projected, 24 kept.

## State

The names on rivers and ranges: flown on 2026-12-25 over world 3000, from 370 to 400 km up, its rivers read, none crossing another.
Written on 2026-12-22 (the owner: "Finish the HUD plan"). Seen in pictures by `desk/tests/hud.rs`: hovering by world 3000's gate, "Stargate 11 m"
docked on the pillar; flying at 1,185 m, the gate docked under the sill; in space at 101 km, its moons docked at the top, a planet
bracketed. Not yet: peaks finer than the map's cells, places hidden by hills past 6.5 km.

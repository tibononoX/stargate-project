# The jumper's HUD: places and destinations

## Job

What [the jumper's HUD](the-jumpers-hud.md) marks of the world in every mode: the land's places from the planet's making, a bare mark far from where one
looks, its name and one fact near the view's middle; the destinations, the one picked bracketed where it is or pointed at ([in
space](the-jumpers-hud-space.md), `hud_dock`), what else is in view a small mark over it. As the second round's `place`, `brackets` and `dock` ([its mockups](../../../docs/jumper-plan/14-hud.md),
`edge.html`); [part 12 of the plan](../../../docs/rust-plan/12-the-jumpers-hud.md), phase 5. **Not its job**: the planet's making ([a planet's map](a-planets-map.md));
the sky's bodies ([play](play.md), `Piloting::bodies`); [the displays](the-jumpers-hud-displays.md)' rows.

## Owns

- `desk/src/hud_places.rs`
- `desk/src/hud_sights.rs`
- `desk/src/hud_names.rs`

**Door**: `desk::hud_places`: `Places` (`of`, `lay`, `list`, `told`: how many times the list has changed, `target`: what is picked in [the displays](the-jumpers-hud-displays.md) marked, `name_of`, `name`, `named`), `Here` (`picked`:
where what is picked is, which nothing else marks), `distance`; `desk::hud_sights`: `Place` (`there`: whether it is told of), `found`, `Truing`; `world::tiles::sights` ([the map's tiles](tiles-of-the-map.md)): `sights`, `Sight`, `Kind`.

Door sum: `b69ccc75`

## In and out

In: the world placed (its map, its plan: lakes, volcanoes, craters, rivers' flow, cells' heights and how rugged), the land's coarse height (`Under::coarse`),
the sea's top, the system's bodies and their names (`SkySystem::map`), the sky's bodies now (`Piloting::bodies`), the gate's way, the eye, the glass.
Out: marks on the window each frame, through the HUD's painter.

## How it is built

**Its places, once a world** (`Places::of`; played on, found on a job's thread and shown softly once there: they took 11 ms of the frame another world's took the jumper in): only what stands out (the owner, 2026-12-26), `world::tiles::sights`: of each kind the few greatest (3 to 8, `rule_of`), none within some 500 km of a greater one of it, nor much smaller than the greatest: volcanoes erupting now
(a lava lake in them), its highest ones, its widest calderas, craters and basins, its deepest canyons and fjords, its peaks, its glaciers, its deltas, its largest lakes, salt lakes, frozen lakes and salt flats, its hot springs. The
greatest is called so where it has others ("Deepest canyon", `hud_sights::called`), each with one fact of its own numbers. A canyon, a glacier, a delta lie where the finer squares draw their river, not at the middle of a cell of the map; a lake over
its deepest cell. One whose top is under the sea is none. No names: the world names none. Then each is read on its true ground, one by one, on a job's thread as the computer has time (`Truing`): a peak or a volcano is moved to its own summit (its crater's rim) and says its true
height over the sea, a glacier to its lowest ice, its end (none is told of till its ice is found), all else stands on the ground there. The bodies' names as the star map gives them: `rules::names`, by its star (docs/STAR_NAMES.md);
a gate's world whose own name is over 20 letters by its place.

**Its caves** (since 2027-01-01): a world has one in some square kilometres of its hollow ground, so a few are looked for (`world::caves::few`): round its gate, half way down its greatest shield volcanoes, in its rainy limestone, eight places at the most, some 500 km apart; the cave nearest each, within 3 to 6 km, is told of once it is found, by the same job, after all else. Those the land has made round one (`caved.rs`: within 2 km, under 3 km up) are added as they are found (`Places::caves_met`), 24 in all, then in place of the farthest: always at the list's end, so that a place keeps its number. None is told from farther than 20 km on the glass, and a list, the ship's or the map's, holds the three nearest.

**Each frame** (`Places::lay`): those within 400 km, or nearer than 40 times their size (fewer as one climbs: lakes and mountains from orbit), not
behind the planet, seen through the glass; the 24 nearest the view's middle kept (a list kept); within 12° of it, three at most open (not over the
figures): a stalk, the name white, the fact cyan; the rest a bare diamond. The gate (3.3 m over its ground) in every mode, on the gate's own world alone (`has_gate`: a moon or another planet has none, ticket 118); in space every body in view, its suns too: a small pale
chevron over it, alone; its name and how far only as one looks at it, or at any of a great one's face (`over_it`; the owner, 2026-12-26: "in-world marker above it, in a more discreet way"). Out of view they are not told of, nor behind the planet, a star or another body (`hidden`); their words are left out where they would lie on others'. **What is picked** (`Places::target`) comes first, and all else gives way to it: bracketed gold where it is seen, a small mark over it; else an arrow of its own on a round about the view's middle, always out from there on the side it points to, so that where it
stands says the same as where it points (`Glass::point`); its name and how far behind it. Over a world it is told against the horizon: what is behind is to the left or the right, never over one's head, and is held to its side as one goes past straight behind.

**The names** (`hud_names.rs`): from 5 to 8 km up they come in, to 3,000 km; one of [the marks on the land](marks-on-the-land.md), the last to come where two others are laid. A river's along its water (`RIVER  2,140 km`: the longest way its water comes), a range's on its crest (`MOUNTAINS  4,810 m`: its highest), each letter turned as the course is, pale, deep blue where what is behind it is bright (snow, pale sand: `brightBehind_`, `pass/hud_corners.wgsl`), the whole turned to be read. The world's
lines are found once a world: rivers of 3,000 m³/s at their mouth, up to where an eighth of it flows; from each great peak both ways along the highest. A name is held at one point of its line and stays there while it can be read: long enough on the window for its word, bent no more than 16 % of its
width, seen no flatter than 6°. Three at the most, none within two letters' heights of another, nor on the displays, the figures, the places' words or a destination; at a third of its strength in the middle of the view.

**Its units** (the owner, 2026-12-22: "The units should be ly, ls, km, m"): m, km, then light-seconds and light-years (`hud_painter::light`); speeds in c
past 1,000 km/s.

## What is modular

A line of another kind to name (a coast, a rift): one more list in `world::tiles::courses`. Another kind of place: a `Kind` in `world::tiles::sights` with its rule and where it is looked for, its words and fact in `hud_sights`.

## What must hold

- On a moon the gate of the planet left is not told: `it_flies_to_a_moon_and_lands_on_it`.
- A number parted by thousands, a distance in its units, `a_number_is_parted_by_thousands`; of a kind the few greatest, apart, `the_few_that_stand_out_are_kept`,
  the greatest called so, `the_greatest_of_a_kind_is_called_so`; what is picked is pointed at on the side to turn to, `the_arrow_to_what_is_picked_says_where_to_turn`.
- A few caves are found on a world that has any, its gate's first, `a_few_are_found_all_over_a_world` (`world/tests/caves.rs`); one come near is told of once, `a_cave_come_near_is_told_of_once`.
- The mark of what the nose is on grows from its own size, and begins again on another: `what_the_nose_is_on_grows`.
- World 3000's places found from the pilot's seat hovering by its gate: `it_shows_from_the_pilot_s_seat_in_each_mode` (`desk/tests/hud.rs`).

- A name is as long as its word along its line, `a_name_is_as_long_as_its_word_along_its_line`, bends with it, `a_name_bends_with_its_line`, is turned to be read and never flickers, `a_name_is_turned_to_be_read_and_never_flickers`; a range
  has one crest along it, `a_range_has_one_crest_along_it` (`world/src/tiles/courses.rs`).
- A place and a name stand where their land is drawn, not where its map is read, up to 30 km aside (`ways::laid`, since 2026-12-27): `what_a_map_tells_is_told_where_its_land_is` (`world/tests/place.rs`).

## Why so

From the map once a world, not read each frame: a place is the planet's own (its lake, its volcano), not what the near land happens to hold. No names made
up: the world names none.

## Cost

Some 50 places a world (54, 48, 51 and 53 for worlds 3000, 1, 2 and 114; 827 for world 3000 till 2026-12-26), found in 5 to 9 ms on a job's thread as its first frame at the controls, then read on their true ground in some 15 s, one at a time (each peak 1,340 heights), behind all else; each frame first culled by their angle round the planet (one product each), the few left projected, 24 kept.

## State

The names on rivers and ranges: flown on 2026-12-25 over world 3000, from 370 to 400 km up, its rivers read, none crossing another.
Written on 2026-12-22 (the owner: "Finish the HUD plan"). Seen in pictures by `desk/tests/hud.rs`: hovering by world 3000's gate, the gate marked; in space at 101 km, its moons and planets.
What is out of view was docked on the glass's edge till 2026-12-26: "Direction markers ... should be limited to your selected destination". Not yet: places hidden by hills past 6.5 km; waterfalls and arches, which the game has none of. What a world tells of is listed with no game by `desk/examples/sights.rs` ([benches](benches-and-pictures.md)).

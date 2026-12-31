# The maps, 1: what there is today

Part of [the maps made anew](../31-the-maps.md). Read in the code on 2026-12-29 (paths from `rust/`), and in our pages. Gone through in an open copy the same day (step MP0): [what was seen](#gone-through-in-an-open-copy-mp0). Marks: **[C]** read in the code; **[D]** in our pages; [M] my judgement.

## The four levels

M opens the map on the level that fits where one is: on the land (on foot, or in a ship that stands) the ground; flying, the planet; in space, the star system [C: `ui/src/map/mod.rs` `Level::fitting`; `desk/src/whereabouts.rs`]. Four tabs at the top go to any level; Esc goes back one step, then shuts [C: `State::back`].

| Level | What it is | Files |
|---|---|---|
| **Ground** | The game's own view raised over one: 150 m to 6 km up, tilted 72 degrees, a notch of the wheel 1.25 times; dragged up to 40 km away; a panel "Round you" (where one is, how high, the view's height); the gate's mark, kept at the view's edge when out of it; a click puts the gate on the compass one has on foot | `ui/src/map/ground.rs` (`GROUND_HIGH`, `shown`, `panel`, `corner`, `compass`) |
| **Planet** | The same map as the next, framed on one body: its real ground on its ball (the gate's world, and the system's other worlds as they are made), lit by its star; one's own dot and the gate on the ball | `ui/src/map/system.rs`, `bodies.rs`, `looks.rs`, `grounds.rs` |
| **Star system** | Every star, planet, moon and ring where it is now, readable or at true scale; orbits, the zone where water is liquid; a list of bodies; a body's card of figures; a clock one runs forward and back, 1 minute to 100 years a second | `system.rs` (`tools`, `listed`, `card`, `figures`, `clocked`), `laid.rs`, `clock.rs` (`SPEEDS`) |
| **Galaxy** | The address book's systems where their addresses put them, in a galaxy of 52,000 light years, each in its suns' own colour; arcs to the destination and to what is picked; a list with search and the book's filters; a system's card: its address, how far, its route, its star and planets, "Set destination", "Star system", "To the DHD" | `galaxy.rs` (`RADIUS`, `INTO`, `ways`, `listed`, `card`), `painted.rs`, `ui/src/book.rs` |

They are drawn on the card, over the whole view, with no frame [D: `docs/systems/screens.md`]: `draw/src/map/`, `draw/shaders/map/`, what each is told in `packet/src/map.rs`. All that draws them is made as the game opens, off the frame (`desk/src/maps_ahead.rs`): it took 95 and 200 ms of the frame that first showed a map before that [D].

## Every feature, to keep

From [the maps' first description](../../webgl-features/01-maps.md), which the Rust map follows level by level [D: `screens.md`, "as today's"], and from the code. **MP0 ticks each one in an open copy**; none may be lost.

1. M opens and shuts; Esc back a step; the level that fits, marked with a dot; a hint in the bottom right corner.
2. Ground: the wheel's height kept while the game runs; dragging; "back over you"; the gate's mark and its legend; the panel's three figures; marks shown or not.
3. The compass on foot: 120 degrees wide, the gate's bearing and how far [C: `ground::Compass`, `BAND`].
4. Planet and Star system: turn, slide, wheel (Ctrl faster); a click picks and flies there; wheeling in over a body picks it; wheeling out goes up to what it goes round, then to the galaxy.
5. Arrows to sister bodies, up and down the tree; Home; plus and minus; Space stops the clock, N back to now.
6. Names that never overlap; sister moons fading while they cover the body framed; one's own dot kept at the edge with an arrow; "in the pull of".
7. The tools: Bodies, Whole system, Habitable zone, True scale, Set destination [C: `system.rs` `tools`].
8. A body's card: for a star its class, surface, size, mass, light, age; for a world its year, day, size, mass, gravity, warmth, air, rings, moons, people, and where it is in the gate's sky, when it next hides the sun [C: `figures`].
9. Distances in km, then light-seconds, then light-years [C: `system::distance`].
10. The other worlds' grounds on their balls, asked for once drawn 6 px wide [C: `grounds.rs` `GROUND_SEEN`]; Earth as it is.
11. Galaxy: turn, slide, wheel under the pointer; under 700 light years of a system the wheel goes down into it [C: `INTO`]; double click; arrows to the next system that way; Enter.
12. The Systems list: search by name or by glyphs; One-way, Unreachable, Favourites only; a star bookmarks a system [C: `book.rs`].
13. Routes: two-way, one-way, unreachable, a gate gone [C: `book::Route`, `Entry::gone`]; a scale bar in light years.
14. Into a system and out in one movement, the point growing into its star [D].
15. A star's sector, 1 of 24, among its figures [C: `rules/src/galaxy/region.rs`].

## Gone through in an open copy (MP0)

2026-12-29, world 3000, by orders: on foot by the gate and 249 m from it, then on its second moon. A tick: seen to work. "Not tried" is so.

| | Seen | |
|---|---|---|
| 1 | M, Esc, the dot on the level that fits, the hint | Yes. Esc shuts the map from the body one opened on; elsewhere it goes up a step |
| 2 | The ground: wheel, drag, back over you, legend, figures, marks put out, the height kept when shut and opened | Yes; **oneself not drawn**, one's height goes up with the view (ticket 218). One does not walk on while it is open: the keys never reach him, whatever this page said |
| 3 | The compass | Yes; the gate on it by itself since MPG |
| 4 | Turn, slide, wheel, a click picks | Yes, on planets; **a moon neared vanished** (ticket 215). Wheeling out reaches the galaxy. Ctrl not tried |
| 5 | Arrows, up and down, Home, Space, N | Yes. Plus and minus not tried |
| 6 | Names, one's dot at the edge with its arrow, "in the pull of" | Names never lie over one another, nor over balls while a side of their own is free, and are pressed as the ball is (ticket 219, 2026-12-30). The fading of sister moons not tried |
| 7 | Bodies, Whole system, Habitable zone, True scale, Set destination | Yes |
| 8 | A body's card | Yes; "You are here" of the wrong world from a moon (ticket 216); a moon's name ran into its button (217). When it next hides the sun: not seen on those opened |
| 9 | Distances in km | Yes; light-seconds between bodies not looked at |
| 10 | The other worlds' grounds | The gate's world from its moon was drawn by a guess (216). The others not looked at close |
| 11 | The galaxy: wheel, Enter, Here, Whole galaxy | Yes. Double click and the arrows not tried |
| 12 | Search by name, Favourites only, a star | Yes; the star's button is a square (217). By glyphs, One-way, Unreachable: not tried |
| 13 | A two-way route, the scale bar | Yes. The other routes not tried |
| 14 | Into a system and out | Into one by its button, out by Esc: yes. The movement itself not looked at |
| 15 | A star's sector | Not looked at |

One picture a level is kept beside the repository, `stargate-build/ui/kept-maps-2026-12-29/`: MP6 is held against them.

**What each level costs a frame** (a timing, alone, 2026-12-29: world 3000 by the gate, 1600 x 900, RTX 4060 Ti; 60 frames a second held at every level, the longest frame of five seconds 17.2 ms; the map's own drawing on the card has no time of its own yet):

| | Card, all its passes told, ms | Processor, the whole frame, ms | Of which the screens, ms |
|---|---|---|---|
| Playing, on foot by the gate | 6.2 to 6.7 | 5.2 to 6.1 | - |
| Ground | 4.7 to 4.8 | 4.0 to 4.2 | under 0.5 |
| Planet | 4.7 to 4.9 | 4.8 to 4.9 | 0.9 to 1.0 |
| Star system | 4.7 to 4.8 | 4.6 to 5.0 | 0.8 to 0.9 |
| Galaxy, whole or by one's own system | 4.7 to 4.9 | 4.6 to 5.0 | 0.9 to 1.1 |

The card's memory goes up by 2 MB at most from play to any level. **The land is drawn whole under the three upper levels, where nothing of it is seen** (ticket 220): those 4.7 ms are the land's. To mend with MP5.

## What one keeps today: five stores that do not know each other

| What | Where it is kept | Made where | Seen where |
|---|---|---|---|
| **The destination's address** | `desk/src/dialled.rs` `lit`: one planet. **Not kept between two starts, and let go as a dialling ends or as one steps through the gate** [C: `Dialled::new` and the one made on arriving both begin with none; nothing writes it to a file] | The galaxy's card, the address book | The DHD: **the next symbol to press lit, key after key** [C: `forms/src/dhd/look.rs` `look_of`]; the galaxy's arc |
| **Bookmarked systems** | The settings' file (`book::Shown::stars`) | The book, the galaxy's card | The book, the galaxy's list and names |
| **One's own marks** | `rust/marks.txt`, by world: a number, a place from the planet's middle, one word of what is there; 32 a world, the oldest making room [C: `desk/src/displays/marks.rs`, `go.rs` `MARKS`] | In a ship, by its display "where to go" | In that display and on the ship's glass; **not in the map, not on foot** |
| **What the ship goes to** | `displays/go.rs` `State`, while the game runs | That display | The ship's glass |
| **The gate on the compass** | `ground::Ground`, while the game runs | The ground's level | The compass on foot |

**The owner's question, answered plainly: yes, the marks set in a ship are the player's own.** There is one file, whatever ship one flies: the jumper and the Tel'tak read the same list (`Displays`), and it is kept from one start of the game to the next. But: one sees them only from a ship's seat, only those of the world one is by, each a number and not a name; on foot and in the map (M) they do not exist [C: `ui/src/map/mod.rs` `Map` holds no mark]. A thirty-third mark on a world drops the oldest without a word.

## Its faults

1. **Five stores** (above): a destination set in the map does not become what the ship goes to; a mark made in a ship cannot be a destination on foot; an address set does not even put the gate on the compass, which takes a click of its own on the ground's level [C: `ui/src/lib.rs`, `ground.picked`].
2. **Three cameras behind four tabs.** The galaxy and the system pass into each other in one movement; between the planet and the ground the movement the owner asked for (2026-12-13) was "not found in the Rust game" [D: `backlog/04`].
3. **A gap in scales.** The ground's view stops at 6 km up and 40 km away; the planet's ball is thousands of km wide. Nothing shows a region of 50 to 2,000 km, on one's own world or another.
4. **The land's sights are not on the map**: its volcanoes, canyons, lakes, fifteen kinds, are found for the ships' glass alone [C: `world/src/tiles/sights.rs`, `desk/src/hud_sights.rs`]. The owner asked for "togglable markers showing the location of POIs" [D].
5. **No controller inside the map** [C: no pad read in `ui/src/map/`]; it only opens and shuts it.
6. **Each level lays its tools its own way**: Bodies, Whole system, Habitable zone, True scale here; Systems, Here, Whole galaxy, Close there; a panel on the ground. The owner: "just needs some menu readjustments".
7. **Nothing of what a planet's map computes is shown**: its plates, warmth, rain, rivers, covers are in the game [C: `world/src/map/mod.rs` `GlobeMap`], and only the owner's editor draws them.
8. **The galaxy shows the book's systems alone.** A ship that jumps through hyperspace will want stars the book does not have.

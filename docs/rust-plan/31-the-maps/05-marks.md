# The maps, 5: marks

Part of [the maps made anew](../31-the-maps.md). Marks on what is said: **[C]** our code; **[D]** our pages; [W] a page read; [S] a search's summary; [M] my judgement; [G] a guess.

## The answer

**One store for the player, of places nested as the map is.** A mark is made at any stop of the map, from a ship or by looking; it is seen at every stop, gathered into counts as one wheels out; it has a name and an icon; nothing limits it silently. The marks of today (`rust/marks.txt`) and the systems bookmarked in the address book both become marks of this store.

## A place, as it is written

The same form for a mark, for the destination, for the trail at the map's top, and for what is told to another player:

| Depth | Written as | From |
|---|---|---|
| Galaxy | Nothing: there is one | |
| Sector | Not written: worked out from the system's place, 1 of 24 | `rules/src/galaxy/region.rs` |
| **System** | Its gate's seed. **Or**, for a star with no gate: the star as the galaxy makes it again, by its kind (one of nine), its cube's three numbers and its number in that cube; with its place in light years beside, so that the nearest star is taken should the galaxy's rule change | The address book's number, as today; `rules/src/galaxy/stars.rs` `of_a_cube`, `Own::of`. Nothing uses the second way until ships jump: it is in the form from the first day |
| **Body** | The world's name as `--world` writes it: `3000`, `3000,2`, a moon | `desk/src/resume.rs` `named`, as `marks.txt` does today |
| **Spot** | Its latitude and longitude on the body's own map, **kept to a ten-millionth of a degree: 1 cm on a world the Earth's size** [sum]; and, for a mark made in the air, how high over the ground, m | Today a place in metres from the middle [C: `go.rs` `Mark`]: as fine |
| **In space** | Against the body whose pull holds it, a planet, a moon, or the star between worlds: the way from its middle against the stars, and how far. It keeps its place beside that body as the body goes round | The map names that body today: "in the pull of" [C: `Map::on`] |

A place may stop at any depth: a system bookmarked, a moon, a spot. **The height of the ground is never written**: it is read where the mark is put, so a mark always sits on the land as it is now.

**Said as finely as it is used.** To a friend, five decimals, which is a metre: `3000 12.34567N 5.67890E`. In the trail, two decimals at the World stop (a km), four at the Region and on the Ground (11 m). **An orbit is not a place**: a ship's own path is its HUD's; what one marks in space is a spot beside a body.

## A mark

| | |
|---|---|
| **Its place** | As above |
| **Its name** | The player's, 24 letters at the most; at first what is there and a number, "Lake 3" (today: a number and a word) |
| **Its icon** | One of twelve of ours: a plain pin, water, a height, a wood, a ruin, a danger, a ship, a camp, a view, a find, a question, a star (the book's) |
| **Shown in the view, on foot** | Yes or no; no at first. The destination always is ([part 4](04-one-destination.md)). **In a ship nothing changes**: its glass shows one's marks near it as today [C: `go.rs` `near`], whatever this switch says |
| **What was there** | One word of the land, as today [C: `Mark::fact`] |
| **Made** | The real day, and the version of the land's rules it was made under |

Told by its icon and its name, never by a colour alone.

## Made where

- **In the map**, at any stop: the mark key on what is picked or under the pointer. On a ball, the spot under the pointer; in the galaxy, the system.
- **In a ship**: as today, by its display; in space, where the ship is.
- **On foot**: looking at a place, by the one way of using things of [the person's plan](../30-the-person/04-seeing-and-using.md); through the binoculars of its kit, far off.
- **Taken off** where it is: in the map by its card, in a ship as today (the key held 0.7 s [C: `go.rs` `TAKES`]). Named and given its icon on its card.

## Seen at every stop

| Stop | A mark shows as |
|---|---|
| Galaxy | A small count on its system ("4"); a system bookmarked, its star |
| Star system | A count on its body |
| World | Its icon on the ball; marks nearer each other than 28 px [G] gathered into one with their count, opening as one nears |
| Region, Ground | Its icon at its place, its name near the pointer or when picked |
| On foot | Those switched to "shown in the view": on the compass, and at their place when in sight |
| In a ship | As today: those near on its glass, the nearest 24 in its list; and those of space beside the body it is by |

In the map's list, sorted by how far (as today), by name or by day; filtered by icon. **No folders**: marks are already nested by where they are, and the trail and the list show that nesting. Icons do what folders would.

## How many

Today: 32 a world, the oldest dropped without a word. **Now: no limit** (the owner, 2026-12-29: "Why 2000 limit? More if possible, but keep it light on computer"; the 2,000 was a guard of mine, nothing in the game asked for it). A ship's list goes on showing the nearest 24.

It stays light because **only what is in view is worked on**, however many there are:

- The marks are held by where they are nested: a system's, a body's. The galaxy reads counts already made; a world reads its own marks alone; at most some 40 icons are drawn, the rest gathered.
- 100,000 marks of some 80 bytes are 8 MB [sum], a hundredth of what the game holds at most [M]. MP1 is tried with that many, and its time told by a timing.
- A mark made or changed **adds one line at the file's end**, in place of writing the whole file again; the file is tidied as the game opens, beside the frame.
- In the browser the room is what the browser gives: if it is ever full, the game says so and drops nothing.

## When the land changes

Worlds' land may move while the game is in development, and every gate will be placed anew (the owner). So:

- **A mark holds a direction, not a height**: it follows the ground up or down.
- **It remembers the land's version.** Seen again under another, it is kept, set on the new ground, and wears a small sign, "the land has changed here", until one has looked at it. Under a new sea too: kept, and signed.
- **The gate is never a mark**: it is asked of the world each time, so a gate placed anew is simply found where it stands.
- **A body is written by its place in its system**, which a change of the rules of orbits could move. The mark also keeps the body's name as the map says it; if neither is found, the mark is kept under its system with a sign, never thrown away.
- **The file**: a first line with its version; a line a mark; a line that cannot be read is left as it is and written back, so that an older game does not destroy a newer game's marks. A change adds a line; tidied, it is written whole to a new file, then put in its place, as today [C: `marks.rs` `put`]. Two copies of the game open at once lose nothing of each other's.

## With other players, later

In [playing together](../23-playing-together.md): one's marks are **one's own** unless one says otherwise.

- **Show a mark to those with me**: sent once, some 40 bytes: the body, the spot as two numbers, the icon, the name.
- **A ping**: a mark that lasts 30 s [G], made by looking, seen by those near; other games have one [W: Star Citizen's notes].
- **A line of letters** for a place, to give to a friend: every seed is the same world for everybody, so `3000 12.34567N 5.67890E` is the same rock by the same lake for both, to a metre.
- The server keeps nothing of them unless marks kept for a group are wanted: then the site's /legal says so.

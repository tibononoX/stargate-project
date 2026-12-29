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
| **System** | Its gate's seed | The address book's number, as today |
| **Body** | The world's name as `--world` writes it: `3000`, `3000,2`, a moon | `desk/src/resume.rs` `named`, as `marks.txt` does today |
| **Spot** | The way out from the body's middle, as its latitude and longitude on its own map; and, for a mark made in the air or in orbit, how high over the ground | Today a place in metres from the middle [C: `go.rs` `Mark`] |

A place may stop at any depth: a system bookmarked, a moon, a spot. **The height of the ground is never written**: it is read where the mark is put, so a mark always sits on the land as it is now.

## A mark

| | |
|---|---|
| **Its place** | As above |
| **Its name** | The player's, 24 letters at the most; at first what is there and a number, "Lake 3" (today: a number and a word) |
| **Its icon** | One of twelve of ours: a plain pin, water, a height, a wood, a ruin, a danger, a ship, a camp, a view, a find, a question, a star (the book's) |
| **Shown in the view** | Yes or no; no at first. The destination always is ([part 4](04-one-destination.md)) |
| **What was there** | One word of the land, as today [C: `Mark::fact`] |
| **Made** | The real day, and the version of the land's rules it was made under |

Told by its icon and its name, never by a colour alone.

## Made where

- **In the map**, at any stop: the mark key on what is picked or under the pointer. On a ball, the spot under the pointer; in the galaxy, the system.
- **In a ship**: as today, by its display.
- **On foot**: looking at a place, by the one way of using things of [the person's plan](../30-the-person/04-seeing-and-using.md); through the binoculars of its kit, far off.
- **Taken off** where it is: in the map by its card, in a ship as today (the key held 0.7 s [C: `go.rs` `TAKES`]). Named and given its icon on its card.

## Seen at every stop

| Stop | A mark shows as |
|---|---|
| Galaxy | A small count on its system ("4"); a system bookmarked, its star |
| Star system | A count on its body |
| World | Its icon on the ball; marks nearer each other than 28 px [G] gathered into one with their count, opening as one nears |
| Region, Ground | Its icon at its place, its name near the pointer or when picked |
| On foot and in a ship | Those switched to "shown in the view": on the compass, and at their place when in sight. In a ship's list, the nearest 24 as today |

In the map's list, sorted by how far (as today), by name or by day; filtered by icon. **No folders**: marks are already nested by where they are, and the trail and the list show that nesting. Icons do what folders would.

## How many

Today: 32 a world, the oldest dropped without a word. **Proposed: 2,000 in all, none dropped.** At the limit the game says so and makes no new mark until one is taken off. A ship's list goes on showing the nearest 24.

## When the land changes

Worlds' land may move while the game is in development, and every gate will be placed anew (the owner). So:

- **A mark holds a direction, not a height**: it follows the ground up or down.
- **It remembers the land's version.** Seen again under another, it is kept, set on the new ground, and wears a small sign, "the land has changed here", until one has looked at it. Under a new sea too: kept, and signed.
- **The gate is never a mark**: it is asked of the world each time, so a gate placed anew is simply found where it stands.
- **A body is written by its place in its system**, which a change of the rules of orbits could move. The mark also keeps the body's name as the map says it; if neither is found, the mark is kept under its system with a sign, never thrown away.
- **The file**: a first line with its version; a line a mark; a line that cannot be read is left as it is and written back, so that an older game does not destroy a newer game's marks. Written whole to a new file, then put in its place, as today [C: `marks.rs` `put`].

## With other players, later

In [playing together](../23-playing-together.md): one's marks are **one's own** unless one says otherwise.

- **Show a mark to those with me**: sent once, some 40 bytes: the body, the spot as two numbers, the icon, the name.
- **A ping**: a mark that lasts 30 s [G], made by looking, seen by those near; other games have one [W: Star Citizen's notes].
- **A line of letters** for a place, to give to a friend: every seed is the same world for everybody, so `3000 12.34N 5.67E` is the same lake for both.
- The server keeps nothing of them unless marks kept for a group are wanted: then the site's /legal says so.

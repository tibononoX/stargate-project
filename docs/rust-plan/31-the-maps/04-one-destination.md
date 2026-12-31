# The maps, 4: one destination, followed everywhere

Part of [the maps made anew](../31-the-maps.md). Marks: **[C]** our code; **[D]** our pages; [M] my judgement; [G] a guess, to be tried.

## The answer

**One destination, the player's, at any depth**: a system, a body, or a spot on a body. It is set at any stop of the map, from a ship's "where to go", or by looking at a place. From it and from how one travels now, the game works out **the way**: a few legs. Each leg is shown in the form its place already has: the DHD's symbols, the compass, the ship's glass. Today's three things, the address lit, what the ship goes to and the gate on the compass, become its legs.

**Never a path, a ribbon or a line laid on the land** (the owner took one off, 2026-12-23). On the land a destination is a mark at its place and a bearing; lines stay in the maps of space, where they are today (the galaxy's arcs).

## The legs

| Leg | Shown by | Stands today |
|---|---|---|
| **Walk** to a place | The compass at the top of the view: its bearing, how far, an arrow if it is higher or lower than oneself. No mark in the view: "use the compass" (the owner, 2026-12-29) | The compass, for the gate only |
| **Dial** an address | On the DHD the next symbol to press lit, key after key, as today. **New**: where the DHD does not work, within some 150 m of the gate [G] the address's glyphs glowing softly on its ring, the next one brighter, never beside a DHD that works (the owner, 2026-12-31); in the corner the address as glyphs, those done ticked | The next key lit [C: `forms/src/dhd/look.rs` `look_of`, `desk/src/dialled.rs` `lit`] |
| **Through** the gate | Nothing: one sees it open | |
| **Fly** to a place, a body | The ship's glass: brackets where it is, pointed at when out of sight, how far and how soon | There [C: `displays/go.rs` `aim`, `hud_places.rs` `target`] |
| **Jump** to a system (a ship too big for the gate) | The map hands the ship the system, where it lies in the galaxy and how far; **the jump itself is not this plan's** | Not in the game |

## The whole table

Where one is and how one travels, against where the destination is. "Corner" is the one line the game's corner gives [D: `desk/src/hinted.rs`].

| One is | Destination | The way, and what tells each leg |
|---|---|---|
| On foot, by the gate | Another system, its address known | Dial (DHD and ring), through, then the next leg there |
| On foot, far from the gate | Another system | Walk to the gate (compass: the gate, its bearing, "2.4 km"), then as above. |
| On foot | A spot of this world | Walk. Past some 20 km [G] the corner also names one's ship if one stands on this world |
| On foot | Another body of this system | The corner: a ship's icon, and the way to one's own if it stands on this world; else nothing to follow, the card says "no way on foot" |
| In a jumper | Another system | Fly to the gate (brackets), dial at its own DHD by hand (the owner, 2026-12-23: no display dials) with the address lit there, through; **after the trip the next leg takes the glass by itself** |
| In a jumper | A spot, or another body here | Fly, as today |
| In a ship too big for the gate | Another system | Jump: the card says how far in light years; until the jump is built, the card says "too big for the gate" and offers the way by a jumper or on foot |
| In a ship too big for the gate | A body or spot here | Fly, as the jumper |
| Anywhere | A system with no gate, or whose address one does not have | No dialling leg: only the jump. The card shows no address and says so with one icon |
| Anywhere | A gate that is gone; an address with one's own point of origin in it; no route from here | Refused as today, the reason on the card [C: `book::Route`, `Entry::gone`] |
| Anywhere | A one-way route | Allowed, the leg marked "no way back" in amber, as the book's colour for it today |
| Arriving | | Within 60 to 300 m in a ship [C: `go.rs` `COME`], some 10 m on foot [G]: the destination lets go, a short tone. If it was one of one's marks the mark stays |

## A way of several legs

- **In the card** of the destination: its legs as a column of icons, the one in hand lit, each with one figure: "2.4 km", "7 symbols", "41 light years".
- **In the corner**, while playing: the leg in hand alone, its icon and its figure. One line, as every other hint.
- **In the maps of space**: the galaxy's arc as today; in the system, a faint arc from oneself to the body. On the world's ball and on the ground, the mark alone.
- **The way is worked out again** when one boards or leaves a ship, steps through a gate, or changes the destination; never while one is looking at it.

## What "arrived" hands on

A destination nested deep is reached leg by leg: one dials for a spot on another world, and as one comes out of the gate the spot is already on the compass. This is the quality the owner asked for ("many QoL stuff like this"), and it comes from one rule: **the destination is kept whole; only the leg in hand changes.**

## What the map hands to a ship that jumps

So that hyperspace can be built later with no change here: the system's seed, its place in the galaxy in light years [C: `rules/src/galaxy/place.rs` `place_of_seed`], the body to come out by (the destination's, else its star), and how far. If hyperspace is to reach stars the address book does not list, the galaxy needs a way to pick any star: named in [part 10](10-choices-and-sources.md) as not settled.

## What stands, and a look that is needed

- **The DHD already leads one through an address a key at a time**, and forgets it as the dialling ends, as one steps through, and at each start of the game [C: `dialled.rs`]. So today a destination dies at the gate: MP2 keeps it whole, beside the address.
- **The gate goes on the compass only by a click on its mark** [C: `ground.picked`]: MPG puts it there as soon as an address is set, in an hour or two, before all the rest.
- How far off the lit key reads, and how a glow on the ring looks beside a chevron locked: MP3 begins by looking in an open copy. I read the code only.

# 34. Gates to find: a seeded galaxy and an empty address book

Part of [RUST_PLAN](../RUST_PLAN.md). Asked by the owner on 2027-01-01, as the first piece of [the RPG](../STARGATE_RPG.md): "I'd really like to get some ways to get new addresses for now, you'd start on a planet, and have to explore nearby stuff to find out / Not
humans NPCs for now, but a way to discover new planets/addresses / That'd also mean some world won't have ships, and that ships can be found stranded somewhere, unlock exploration etc / ... we need to properly seed the galaxy, have an empty address book from the
start and go from here / ... Seeding the gates and making them dialable in game when its address is dialed". Written the same day. **A proposal: nothing is built.** Hours are guesses.

Marks: **[C]** read in the code; **[D]** in our pages; **[sum]** tried or worked out here; **[M]** my judgement or memory.

## What was settled, and what was not

| | |
|---|---|
| **How many** | **21,376 gates**, drawn by the owner between 20,000 and 25,000 (2026-12-06), the show's among them [D] |
| **How they answer** | Built in the web game: any of them opens to whoever has its address, one address in 93,000; the gate says nothing until the last symbol is in, so that none is found a symbol at a time [C: `server/src/db/hidden.ts`] |
| **Where they are** | **Liked by the owner, never in a game**: roads between 210 hubs along the spiral arms, branches off them, 12 % alone, 6 % moved by the Goa'uld, the next gate some 200 light years away ([GATE_SYSTEM, 2](../GATE_SYSTEM.md)). It lives in the galaxy explorer alone (`web/src/galaxy/net.ts`). The web game's own are drawn at random, evenly |
| **How they are found** | Never begun: "don't bother ... just now" (2026-12-06) |

**The Rust game today** [C]: the book lists the show's worlds from the start, and those alone can be dialled, with the gates to test on (`desk/src/dialling.rs`). Any other address fails, though each seed has its own (`rules::address::seeded_address`) and the place
it leads to is known (`rules::galaxy::place`). Every gate has a jumper and a Tel'tak beside it.

## The design

**1. The gates' list.** In this game a seed gives a world, its address, and so its place. That rule stays: nothing else has to change. So the net is drawn first, then seeds are tried until each of its places has one whose address falls near it. Tried on the net the
owner liked [sum]: one seed in 209 falls within 100 light years of a gate of it, one in 34 within 200; 7 to 45 million tries for all, a minute or so for a program in Rust, **done once**. What is kept is a list of 21,376 numbers, some 90 KB. The show's worlds keep
their addresses, and world 3000 is one of the list (the owner, 2026-12-27).

**2. Any gate of the list answers**, known or not, once its seventh symbol is in, and not before. A true address read on screen in the show works: that stays, as a gift to who remembers it.

**3. The book is empty.** A new journey starts on a world of the list, its gate near, no address known. What one finds is written in the book with where and when; so is each world one has been to, so that the way back is never lost. The galaxy's map shows the
same and nothing else. **Free travel, as today, stays**, chosen at the start: every world, every ship. (For the maps the owner had said "hide nothing for now, but do the groundwork", 2026-12-29: this is the time it was for, in a journey alone.)

**4. What one finds**, with nobody there and hardly a building:

| | What it is | What it gives |
|---|---|---|
| **The DHD's memory** | The last address dialled from here, if its crystal still holds it [M: the show does it with a Wraith's DHD, to be checked by the transcripts] | One address, at the gate itself. Not on every world |
| **Carved stones** | A standing stone, a slab, a rock face, near the gate or at a sight; worn by its climate as the gate is already | A whole address, or four or five symbols of it |
| **A wreck** | A ship that came down: a jumper, a Tel'tak | Its last course: an address; now and then the ship itself |
| **A camp left behind** | Crates, a lamp, a body of notes | An address, or where on this world to look |
| **Pairs** | Two symbols on a stone that is broken | A sheet across the galaxy, drawn on its map ([GATE_SYSTEM](../GATE_SYSTEM.md)): three of them cross at one gate. Later |

**5. Where they lie.** The game knows each world's sights already (`world/src/tiles/sights.rs`): a lake, a peak, a canyon, a cave. Finds are set there and near the gate: **the first within ten minutes' walk, always**, since there may be no ship; others 1 to 5 km
off; the best far away, for who can fly. What leads to them is seen or read, a stone on the skyline, a smoke, a mark on a first stone, never a line on the ground (the owner, 2026-12-23).

**6. Where they lead: along the roads.** A world names the next gates of its road; a hub names several; a gate that stands alone is named in one place only, and is the finer for it. So one travels somewhere, by neighbours, and the Goa'uld's stolen gates are a place
one comes upon. Checked for the whole list: **no world without a way on**.

**7. Ships.** In a journey no gate has a ship beside it. Some worlds, one in twelve to begin with, have one stranded: found, it is one's own. A jumper goes through the gates with you; a Tel'tak is too big for them and stays in its system until ships can jump.
That it needs a crystal or some repair first: later, when things can be carried.

## The steps

| | Step | Done when | Hours | Needs |
|---|---|---|---|---|
| FN1 | **The gates' list**: the net brought to Rust (from `net.ts`), the seeds fitted to it, the list read by the rules | 21,376 gates, each within 200 light years of its place in the net; the show's and 3000 among them; its picture beside the explorer's | 8 to 14 | |
| FN2 | **Any of them answers when dialled** | A gate of the list, never listed, opens by hand on the DHD; a wrong address fails only at its last symbol | 4 to 8 | FN1 |
| FN3 | **The journey**: an empty book, what is found written in it, the map showing that alone; free travel beside it | A new journey starts with no address, and the way back is always there | 10 to 16 | FN2 |
| FN4 | **The first finds**: the DHD's memory, a carved stone near the gate | **Playable**: start, find, dial, arrive, find again | 10 to 16 | FN3 |
| FN5 | **Finds at the sights**, whole and in part, along the roads | Ten worlds in a row, each with a way on, none found the same way twice running | 12 to 20 | FN4 |
| FN6 | **Worlds without ships, and ships found** | A jumper found far from a gate flies home through it | 8 to 14 | FN3 |
| FN7 | **Names**: P3X-421 in place of "World 51234" ([PLANET_NAMES](../PLANET_NAMES.md), its choices settled first) | Every gate of the list has its own | 5 to 8 | FN1 |
| FN8 | **An evening's journey**, played by the owner, and tuned: how far, how many, how hard | Their yes | 4 to 6 | FN5, FN6 |

**61 to 102 hours**; FN1 to FN4, the first that can be played, 32 to 54. Meets: [the maps](31-the-maps.md) (the book, the galaxy's map: Game - UI), [the person](30-the-person.md) (things carried), [playing together](23-playing-together.md) (the server then holds the list).

## What must hold

- The list is public once the game is: whoever digs in it finds addresses. Alone it harms nobody. **Online the server keeps its own**, as the owner's rule has been (never in the repository): the game's own list is made with a number kept out of it, and the sessions
  work on another.
- Land changes while the game is in development, so finds are placed by rule from the seed, never by a kept position; what one has found stays found, whatever moves.
- A list read, a find placed, cost nothing in a frame, and a world is made no slower.

## To choose, when its step comes

1. **The same galaxy for everybody, or a new one at each journey?** Ours: the same. Friends can give one another an address, and a world has one story for all. 21,376 are more than anyone will see.
2. **Where one starts**: ours, a world one could live on, on a road, a few gates from a hub, drawn for each player.
3. How many worlds have a ship; how often an address is whole.

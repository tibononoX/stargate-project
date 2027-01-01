# 35, part 2: the bare loop, FL1 to FL3

Part of [35. The first loop](../35-the-first-loop.md). 32 to 54 hours, a guess. At its end one starts with nothing and goes from world to world by what one finds. **[C]** read in the code; **[sum]** tried here; the rest proposed.

## FL1. The galaxy answers, 12 to 22 hours

1. **The net drawn in Rust** by the rules of `web/src/galaxy/net.ts` [C], copied and changed on our side: hubs (some 125 rather than 210, so that roads stay roads), roads between them along the arms, branches, 12 in 100 alone, 6 in 100 moved by the Goa'uld. 12,954 gates in all, the show's and world 3000 among them (the owner).
   Its picture looked at by the owner before the seeds are fitted: after that, moving it costs everybody's addresses.
2. **Seeds fitted to it.** A seed already gives its address and its place; millions are tried until each gate of the net has one within 200 light years [sum: 1 seed in 34 for the nearest gate; the last gates are the slow ones]. Once, by a program, in a minute or so.
   Refused: a seed whose address is another's, or the show's; a seed no gate can stand on.
3. **Who leads to whom**: each gate's neighbours on its roads and branches, two to four, kept with it. One that stands alone is known by one gate somewhere. **From any first world every other can be reached**, tested.
4. **What is kept**: seeds and neighbours, some 150 KB, read as the game opens. Addresses are worked out from the seeds, and looked up by address in one step.
5. **Any of them answers**: `Dialling` [C: `desk/src/dialling.rs`] gives the gate's rules a `find_hidden`, and a world found so joins its planets. A wrong address fails at the last symbol, and no sooner. Coming back by a gate nobody told one of: its world is one's own by then (FL2).
6. **The list is not public.** The program is, and a list for our work made with a number anybody may know. **The game's own is made with another, on the owner's computer, as a release is made**, and is out of git. (Who takes a release apart can read it: alone, it spoils their own game only. Online, the server has its own.)

**Tests**: as many gates as said; none twice; none farther than its bound; every one reached; a hidden one opens, a wrong one does not. **Looked at**: three worlds of no book dialled by hand, in an open copy.

## FL2. The journey, 10 to 16 hours

1. **A choice as one begins**: a new journey, or free travel (today's game, as it is, its own book). One journey at a time, to begin with.
2. **The first world**: drawn for each player among the list's, as today's is [C: `desk/src/away.rs`, "mild"]: one can breathe and live there, it is on a road, some gates from a hub.
3. **The journal**: a text file, a line a thing, only ever added to, as one's own places are [C: `sim/src/places/store.rs`]; what a later game wrote is kept as it is. Lines: begun here; arrived there, by which gate, when; learnt these symbols of that address, from that find.
4. **The book read from it**: worlds one has been to; worlds whose whole address one has; **addresses not whole yet**, their gaps shown. (One symbol missing: some thirty tries on the DHD. That is allowed, and is a small pleasure of its own.) Worlds are named by their number till they have names.
5. **No ship by the gates** in a journey (`fleet.rs` puts one by each). Ships found come later, so **every first address is within a walk**.
6. **The galaxy's map shows one's own gates alone**, and the way one came. In free travel, all as today. With Game - UI.

**Tests**: a journal read back gives the same book; cut short in the middle of a line, all but that line holds; free travel's book is what it was. **Looked at**: begun, two worlds crossed, closed, opened again.

## FL3. The first interactions, 10 to 16 hours

1. **The finds' list and the verbs' list** ([part 1](01-the-parts.md)), and their entry among the things to use: one key, the nearest thing looked at, a hint bottom right, nothing that takes the camera.
2. **Four verbs, and no more to begin with**

| Verb | How | What one sees |
|---|---|---|
| **Clean** | Held, 2 to 3 s | Sand, moss, snow or ash, by the world, goes from under one's hand; what is carved comes out |
| **Read** | Pressed | The symbols go in the book: one hears a pencil; a small sign, no window |
| **Press** | Pressed | A stone goes in, with its weight and its sound |
| **Turn** | Held, and the mouse | A ring or a stone goes round, notch by notch |

   His hand does it, as it does the DHD's. The verbs are tried on the first stone: cleaned, then read; pressed and turned on a second, that opens.
3. **The first find: the carved stone.** A standing stone of this world's own rock, its height a man's, by a path the land would have, 30 to 300 m from the gate, in sight of it or nearly. Six symbols cut in it, real ones, some covered, in the gate's own writing. Worn, leaning, overgrown by this world's climate. **Good looking from the first day**: it is made as our stones are,
   and lit as they are.
4. **The first recipe**: a stone, by each gate, that gives the next world of its road; a gate with several neighbours has several. A second recipe when the first holds: the address in two halves, on two stones.
5. **A world one has come back to remembers**: a stone cleaned stays clean.
6. **Sounds**: the hand on stone, sand falling, stone on stone, by where one is.

**Tests**: on a thousand worlds the stone stands on dry level ground one can walk to from the gate; its address is its neighbour's. **Looked at, one copy**: clean, read, dial, arrive, ten worlds running, among them snow, desert, jungle. **Then the owner plays it**: is it good to find one's way so? The answer decides what comes next.

## What the next page needs

FL4's, before it begins: what is in the hand and how it is raised (with Game - Person, PE7), names for every family of plants, [the catalogue](../31-the-maps/11-the-catalogue.md)'s lines, which plant is under the middle of the view.

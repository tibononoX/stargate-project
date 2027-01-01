# 34. Gates to find: a seeded galaxy and an empty address book

Part of [RUST_PLAN](../RUST_PLAN.md). Asked by the owner on 2027-01-01, as the first piece of [the RPG](../STARGATE_RPG.md): "I'd really like to get some ways to get new addresses for now, you'd start on a planet, and have to explore nearby stuff to find out / Not
humans NPCs for now, but a way to discover new planets/addresses / That'd also mean some world won't have ships, and that ships can be found stranded somewhere, unlock exploration etc / ... we need to properly seed the galaxy, have an empty address book from the
start and go from here / ... Seeding the gates and making them dialable in game when its address is dialed". Written the same day. **A proposal: nothing is built.** Hours are guesses.

**Gone over again with the owner the same day**: fewer gates, a scanning on foot, places to walk to and go through. In parts: [1. Scanning, with two tools](34-gates-to-find/01-the-device.md), [2. The places by the gate](34-gates-to-find/02-the-places.md), [3. Transport rings, and places that are each their own](34-gates-to-find/03-rings-and-unique-places.md).

Marks: **[C]** read in the code; **[D]** in our pages; **[sum]** tried or worked out here; **[M]** my judgement or memory.

## What was settled, and what was not

| | |
|---|---|
| **How many** | **12,954, exactly** (the owner, 2027-01-01, rather than a round figure; first "between 10 000 and 15 000, that'll be enough"). It was 21,376 (2026-12-06), and is still in the web game. The show's are among them |
| **How they answer** | Built in the web game: any of them opens to whoever has its address, one address in 153,000 for 12,954 gates; the gate says nothing until the last symbol is in, so that none is found a symbol at a time [C: `server/src/db/hidden.ts`] |
| **Where they are** | **Liked by the owner, never in a game**: roads between 210 hubs along the spiral arms, branches off them, 12 % alone, 6 % moved by the Goa'uld, the next gate some 200 light years away ([GATE_SYSTEM, 2](../GATE_SYSTEM.md)). It lives in the galaxy explorer alone (`web/src/galaxy/net.ts`). The web game's own are drawn at random, evenly |
| **How they are found** | Never begun: "don't bother ... just now" (2026-12-06) |

**The Rust game today** [C]: the book lists the show's worlds from the start, and those alone can be dialled, with the gates to test on (`desk/src/dialling.rs`). Any other address fails, though each seed has its own (`rules::address::seeded_address`) and the place
it leads to is known (`rules::galaxy::place`). Every gate has a jumper and a Tel'tak beside it.

## The design

**1. The gates' list.** In this game a seed gives a world, its address, and so its place. That rule stays: nothing else has to change. So the net is drawn first, then seeds are tried until each of its places has one whose address falls near it. Tried on the net the
owner liked [sum]: one seed in 209 falls within 100 light years of a gate of it, one in 34 within 200: millions of tries, a minute or so for a program in Rust, **done once**. With fewer gates the net is drawn again, with fewer hubs (some 125) so that roads stay roads: looked at in the explorer first. What is kept is a list of numbers, some 50 KB. The show's worlds keep
their addresses, and world 3000 is one of the list (the owner, 2026-12-27).

**2. Any gate of the list answers**, known or not, once its seventh symbol is in, and not before. A true address read on screen in the show works: that stays, as a gift to who remembers it.

**3. The book is empty.** A new journey starts on a world of the list, its gate near, no address known. What one finds is written in the book with where and when; so is each world one has been to, so that the way back is never lost. The galaxy's map shows the
same and nothing else. **Free travel, as today, stays**, chosen at the start: every world, every ship. (For the maps the owner had said "hide nothing for now, but do the groundwork", 2026-12-29: this is the time it was for, in a journey alone.)

**4. A world's round.** Each time the same six beats, and never the same way through them:

| | Beat | |
|---|---|---|
| 1 | **Arrive** | A sight, and something by the gate that says people were here |
| 2 | **Look** | The reader raised: what does not belong ([part 1](34-gates-to-find/01-the-device.md)) |
| 3 | **Walk** | 300 m to 3 km, things to see and read on the way |
| 4 | **Go through** | A ruin, a cave: its dark, its sounds, who they were ([part 2](34-gates-to-find/02-the-places.md)) |
| 5 | **Solve** | One thing, learnt at the door |
| 6 | **The address** | The end of that place's story; and back to the gate, or on |

**5. How it stays fresh: beats are left out, joined or turned round**, and some worlds are quick. To begin with:

| Share | | How one gets the address |
|---|---|---|
| 3 in 10 | **Quick**, some 10 minutes | The DHD's memory, which keeps its last fifty addresses or so in the show (SG-1 10.11, Atl 2.10, 3.07), in no order; **ours gives one or two**, the rest worn away [proposed], or one DHD would fill the whole book; a carved stone in sight of the gate; a traveller's camp |
| 5 in 10 | **The round**, 30 to 60 minutes | A ruin or a cave, and what it asks |
| 2 in 10 | **Long**, an evening | In two or three pieces over the world; a wreck's course; a place only a ship reaches |

Never two alike running; a quick one after a long one. **Always at least one address one can reach on foot.** What leads there is seen or read, never a line on the ground (the owner, 2026-12-23).

**6. Where they lead: along the roads.** A world names the next gates of its road; a hub names several; a gate that stands alone is named in one place only, and is the finer for it. So one travels somewhere, by neighbours, and the Goa'uld's stolen gates are a place
one comes upon. Checked for the whole list: **no world without a way on**.

**7. Ships.** In a journey no gate has a ship beside it. Some worlds, one in twelve to begin with, have one stranded: found, it is one's own. **A jumper also holds the Ancients' device** (the owner), the second and better of the two tools. It goes through the gates with you; a Tel'tak is too big for them and stays in its system until ships can jump; it is found dark, by [transport rings](34-gates-to-find/03-rings-and-unique-places.md).
That it needs a crystal or some repair first: later, when things can be carried.

## The steps

| | Step | Done when | Hours | Needs |
|---|---|---|---|---|
| FN1 | **The gates' list**: the net brought to Rust (from `net.ts`), drawn again for fewer gates, the seeds fitted to it | Each gate within 200 light years of its place in the net; the show's and 3000 among them; its picture beside the explorer's | 8 to 14 | |
| FN2 | **Any of them answers when dialled** | A gate of the list, never listed, opens by hand on the DHD; a wrong address fails only at its last symbol | 4 to 8 | FN1 |
| FN3 | **The journey**: an empty book, what is found written in it, the map showing that alone; free travel beside it; **a plain carved stone by each gate**, to play it at once | **Playable, bare**: start, find, dial, arrive, find again | 12 to 20 | FN2 |
| FN4 | **The reader**, the first tool: raised, its pulse, one thing read, its page kept; names for every family first | Ten minutes on a world, and one knows it a little | 24 to 40 | FN3; the catalogue (MP16), the kit (PE7) |
| FN5 | **Traces**: what does not belong, laid round a place, that leads there | Somebody who knows nothing finds the place, five worlds of six | 12 to 20 | FN4 |
| FN6 | **The places' maker, and its first family**: the stone temple, by rule in seven layers, outside and in, with its light and sound; its page in the editor; the judge | Twenty side by side in the editor, which the owner finds unlike; no slower to draw than a wood | 50 to 85 | FN3 |
| FN7 | **Something to solve, a story to read**: three riddles, forty pieces | **The round whole.** Every riddle solved by a program on thousands of worlds | 18 to 30 | FN5, FN6 |
| FN8 | **The other ways**: the DHD's memory, camps, pieces, caves lived in | Ten worlds in a row, none the same way as the one before | 14 to 24 | FN7; caves |
| FN9 | **Worlds without ships, and ships found; the Ancients' device in a jumper**: its farther reach, what lies under the ground | A jumper found far from a gate flies home through it, and the next world is read with new eyes | 16 to 28 | FN3, FN5 |
| FN12 | **Transport rings**, and a dark Tel'tak found by them | One stands on a round of stone in the grass, and is in a cold ship over the world; waking it makes it one's own | 12 to 20 | FN3; the Tel'tak |
| FN13 | **The second family**: the Goa'uld's rooms under the ground, a laboratory, a store, reached by rings | Twenty side by side, as FN6 | 25 to 45 | FN6, FN12 |
| FN10 | **Names**: P3X-421 in place of "World 51234" ([PLANET_NAMES](../PLANET_NAMES.md), its choices settled first) | Every gate of the list has its own | 5 to 8 | FN1 |
| FN11 | **An evening's journey**, played by the owner, and tuned | Their yes | 6 to 10 | FN8 |

**206 to 352 hours**, all guesses. More families after (caves, tombs, mines, the Ancients'), each a piece of its own. FN1 to FN3, 24 to 42, can be played bare: it tells early whether finding one's way from world to world holds, before the ruins, the longest piece, are made. Meets: [the maps](31-the-maps.md) (the book, the
catalogue: Game - UI), [the person](30-the-person.md) (what is in one's hand), [caves](27-caves.md), [playing together](23-playing-together.md) (the server then holds the list).

## What must hold

- The list is public once the game is: whoever digs in it finds addresses. Alone it harms nobody. **Online the server keeps its own**, as the owner's rule has been (never in the repository): the game's own list is made with a number kept out of it, and the sessions
  work on another.
- Land changes while the game is in development, so finds are placed by rule from the seed, never by a kept position; what one has found stays found, whatever moves.
- A list read, a find placed, cost nothing in a frame, and a world is made no slower.

## To choose, when its step comes

1. **The same galaxy for everybody, or a new one at each journey?** Ours: the same. Friends can give one another an address, and a world has one story for all. There are more than anyone will see.
2. **Where one starts**: ours, a world one could live on, on a road, a few gates from a hub, drawn for each player.
3. **Who one is at the start, and so the first tool**: ours, somebody who fled a Goa'uld's mine with a prospector's reader ([part 1](34-gates-to-find/01-the-device.md)). The second tool is settled: an Ancients' device, found in a jumper (the owner, 2027-01-01).
4. Whether things are gathered: not decided (the owner). Nothing here needs it.
5. How many worlds have a ship; how long a round lasts.

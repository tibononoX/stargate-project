# 35, part 6: places to go through, FL7

Part of [35. The first loop](../35-the-first-loop.md). 50 to 85 hours, a guess: the longest step. What a place is, and how each is its own: [34, part 2](../34-gates-to-find/02-the-places.md) and [part 3](../34-gates-to-find/03-rings-and-unique-places.md) (seven layers, one thing that is its alone, a rhythm, a judge).
Here, how it is made. **[C]** read in the code; **[S]** read on the web, below; **[sum]** worked out; **[owner]**; the rest proposed.

**In one line**: a maker that turns a seed into a place one walks through, and its first family, a stone temple of a people under a Goa'uld.

## What others learnt

- **Starfield sets finished places down on many worlds**, and players come upon the same rooms with the same things in them [S1]. So with us no finished place is ever set down twice: what is kept is rules and pieces.
- **"Ten thousand bowls of oatmeal"** (Kate Compton): each bowl differs, and nobody can tell [S2]. So what we count is what somebody would *tell a friend* of a place, not how many there can be.
- **Skyrim's caves were one kit of seven smaller ones, some up to fifty pieces** [S3], put together by hand. Ours has fewer pieces, each made by rule, so that no two walls are broken alike.
- **Unexplored draws its way as rings, not as a tree** [S4]: two ways to the end, a shut door on one and its key on the other. No dead ends to walk back from, and the place feels meant.
- **Egypt's temples are already the rhythm we want**: the great gate that hides all, an open court, a hall of columns lit from above, then rooms where the floor rises, the ceiling comes down and the light goes, to the last, the darkest [S5].

## From a seed to a place

| | | Decides |
|---|---|---|
| 1 | **The answers** | Who built it, what for, what happened, how long ago, what is left. They must hang together: no flood on a hilltop |
| 2 | **The way** | What one meets, in order, as a ring: the sight from outside, the room that tells, the thing that stops, the address; and **a short way out that opens at the end** |
| 3 | **The plan** | Rooms on a grid of 3 m, by the family's own rule |
| 4 | **The pieces** | Walls, columns, slabs, doors, each made for its spot, of this world's rock |
| 5 | **What happened** | Done *to* the finished place: a column goes, and what it bore falls where it would |
| 6 | **Time and life** | Sand drifts in by the wind's side; roots, moss, ferns where light comes in; worn steps |
| 7 | **The one thing** | Room made for it, and the light turned on it |
| 8 | **The judge** | Too like its neighbours, or a fault: the next seed |

**Four ways to begin with**: straight in, and out by the back; round a court, the door seen from the first step and opened last; the end seen early through a grille; up over the roofs, where the front has fallen.

## The stone temple

Some 25 m wide and 60 long at the most, 10 to 25 minutes, **three rooms that matter** and three to six small ones.

- **It stands on its own foot of stone**, which goes down as far as the slope asks: so the land has not to be changed. A cellar comes later, by the hole caves make in the land [C], or by rings.
- **Some twenty pieces**: wall, wall end, doorway, lintel, two columns, beam, roof slab, stair, great gate, statue, its foot, niche, grille, floor slab, altar, standing tablet, lamp, jar, sill, rubble.
- **Egyptian first** (the peoples of Ra). Another people is another dress: its columns, its doors' shape, its carvings, its proportions, on the same rules.
- **What happened, four to begin with**: left in order one night; roof down in a quake; drowned to the knee, or silted; sealed from outside.
- **The one thing, twelve to begin with**, among them: a tree through the roof; the great statue fallen across the hall, its face to the floor; the hall a mirror of still water; a wall carved over by a later hand; a boat in a room with no door wide enough; every face cut away but one.
- **Its riddle**: one of [FL6's](05-something-to-solve.md), its frame unchanged, on walls and doors in place of stones. Then a new one that needs walls: strike, listen, find the hollow one.
- No traps that kill, nothing that hunts: harm is a plan of its own (the owner, 2026-12-28).

## What the game has for it [C], and what it has not

| | |
|---|---|
| **Walking in it** | Solids are boxes with a top, a slope, an underside, an outline (`sim/src/foot.rs` `Solid`): enough for all of it |
| **How much sky reaches a corner** | Worked out once for the ships' rooms, kept in a grid (`forms/src/nooks.rs`): the same for a temple, or its rooms would be lit as the open. **The first thing to try**: how long it takes for a place this size, on the jobs' threads |
| **Sun through a hole** | The sun's pictures round the eye have what casts a shade; the beam in the dust exists for the air (`draw/src/shafts.rs`), to be tried inside |
| **Lamps** | 128 small ones, and the flashlight, which throws no shadow |
| **Echoes** | 64 rays from the ear find the walls: the temple answers them as caves do |
| **What is behind a wall is not drawn** | To be made: room by room, by the doors. An owner's rule |
| **Carvings** | The signs of the Tel'tak's walls have real depth; here cut, and worn |

## How it is made

| | Piece | Hours | The owner looks |
|---|---|---|---|
| a | **The frame**: a family is a folder; answers, way, plan, pieces, as above, all in plain grey boxes; **a page in the Ascended Editor**: a seed, each layer changed by hand, twenty side by side | 10 to 16 | |
| b | **The temple's ways and plans**, walked in grey in the game | 8 to 13 | **Is it good to walk through, with no look at all?** |
| c | **Its pieces in stone**: this world's rock, edges broken, each its own; four levels of detail | 12 to 20 | From close and afar |
| d | **Light and sound inside**: the sky's share, beams, dust, dark, drips, wind, steps, echo; only what is seen is drawn | 8 to 14 | By day, by night |
| e | **What happened, and time** | 6 to 10 | |
| f | **Twelve things that are one place's alone** | 4 to 8 | Each |
| g | **On the worlds**: where it stands, its traces, the judge, the checks | 2 to 4 | Three worlds, whole |

**Grey first is the point**: a dull place in grey is a dull place in gold, and costs ten times more to put right.

## Done when

- **A walker goes through a thousand**: in by the front, to every room, to the address, out; never stuck, never through a wall; the riddle solved; no step over what legs can climb.
- **The judge's figure**: of any twelve neighbours, no two with the same one thing, nor the same way and the same event together.
- **Twenty side by side, and the owner can say which is which by a word each.**
- In it, a frame costs no more than in a wood; coming near one holds no frame (timed, in turns of their own).

## Sources

[S1] [Destructoid on places met again](https://www.destructoid.com/?p=416516), [players](https://steamcommunity.com/app/1716740/discussions/0/3882722559224654714); told by players, not by its makers. [S2] [Rabii and Cook, 2023](https://arxiv.org/pdf/2305.02131v1.pdf), who quote her. [S3] [Burgess and Purkeypile, 2013](https://www.slideshare.net/JoelBurgess/gdc2013-kit-buildingfinal), the count as told by [PC Games](https://www.pcgames.de/Spiele-Entwicklung-Thema-35261/Specials/So-entstehen-Skyrim-Fallout-und-Co-Das-modulare-Level-Design-von-Bethesda-erklaert-Teil-1-1067225/).
[S4] [Unexplored's rings](https://www.gamedeveloper.com/design/unexplored-s-secret-cyclic-dungeon-generation-), [taken apart](https://www.boristhebrave.com/2021/04/10/dungeon-generation-in-unexplored/). [S5] [University of Memphis](https://www.memphis.edu/hypostyle/meaning_function/model-universe.php), [Digital Karnak](https://digitalkarnak.ucsc.edu/wp-content/uploads/2020/11/architecturalfeatures.pdf). Read as a search told them, 2027-01-01, not page by page.

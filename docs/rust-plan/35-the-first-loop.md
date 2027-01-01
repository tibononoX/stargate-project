# 35. The first loop: finding the next world

Part of [RUST_PLAN](../RUST_PLAN.md). The owner, 2027-01-01: "let's make a dedicated plan for the first interactions and the first gameplay loop (discovering new planets) / We need to start working on stuff, making it modular, what are the main steps so far? So we can make a proper plan for each steps".

**What the game is to be** stays in [34, Gates to find](34-gates-to-find.md); **this page is how its loop gets built, and the only list of these steps**. Built so far: the names of plants and rocks (a piece of FL4). Hours are guesses. Marks: **[C]** read in the code; **[owner]**; **[proposed]**.

Its parts: [1. What it is made of](35-the-first-loop/01-the-parts.md) (the parts and their doors), [2. The bare loop](35-the-first-loop/02-the-bare-loop.md) (steps FL1 to FL3 in full), [3. The reader](35-the-first-loop/03-the-reader.md) (FL4), [4. The traces](35-the-first-loop/04-the-traces.md) (FL5), [5. Something to solve](35-the-first-loop/05-something-to-solve.md) (FL6), [6. Places to go through](35-the-first-loop/06-places-to-go-through.md) (FL7), [7. No two rounds alike](35-the-first-loop/07-no-two-rounds-alike.md) (FL8, FL9), [8. The encyclopedia one fills by playing](35-the-first-loop/08-the-encyclopedia.md) (EN1 to EN3, after the loop holds), [9. Names for all that grows and lies](35-the-first-loop/09-names.md) (FL4, its piece 4).

## The loop

**Arrive, look, walk, work something out, get an address, dial it, arrive.** One begins with an empty book on a world one doesn't know.

## The steps

Three times there is something to play, each time the whole loop, a little richer. So what does not hold is known early, and cheaply.

| | Step | In plain words | Done when | Hours | Needs |
|---|---|---|---|---|---|
| | **A. The bare loop** | | | | |
| FL1 | **The galaxy answers** | The 12,954 gates are there, joined by roads, and any of them opens when its address is dialled | A world in no book opens by hand on the DHD; a wrong address fails at its last symbol alone; every world leads on to others | 12 to 22 | |
| FL2 | **The journey** | A new way to play: an empty book, no ship by the gates, what one finds written down and kept. Today's game stays beside it, as free travel | Begun, left, opened again: all is as it was; free travel has not changed | 10 to 16 | FL1 |
| FL3 | **The first interactions** | Things on the land one cleans, reads, presses, turns; a carved stone by the gate that gives an address | **Played bare**: from world to world, ten in a row, by nothing but what one finds | 10 to 16 | FL2 |
| | **B. The search** | | | | |
| FL4 | **The reader** | The first tool: raised, a pulse, one thing read on its own glass, its page kept | Ten minutes on a world, and one knows it a little | 24 to 40 | FL3; takes from PE7 the hand that holds a thing; the catalogue (MP16) after |
| FL5 | **The traces** | What does not belong on this world, laid round a place, that leads there | Somebody told nothing finds the place, five worlds of six | 12 to 20 | FL4 |
| FL6 | **Something to solve** | Standing stones in the open: three riddles (a broken carving, six numbers, a story's order), the first twelve stories | **Played whole**: look, search, solve, leave. Every riddle solved by a program on thousands of worlds | 18 to 30 | FL3; better after FL5 |
| | **C. The places** | | | | |
| FL7 | **Places to go through** | The maker of places and its first family, the stone temple, each [its own](34-gates-to-find/03-rings-and-unique-places.md) | Twenty side by side in the editor, which the owner finds unlike; no slower to draw than a wood | 50 to 85 | FL6 |
| FL8 | **No two rounds alike** | What decides what each world asks: quick, whole, long; the DHD's memory, pieces of an address, camps | Ten worlds in a row, none the same way as the one before | 14 to 24 | FL5, FL6, FL7 |
| FL9 | **An evening's journey** | Played by the owner, and tuned | Their yes | 6 to 10 | FL8 |

**156 to 263 hours**; the bare loop, 32 to 54.

**One change from plan 34** [proposed]: the riddles come before the buildings. Standing stones in the open need no walls, no rooms, no light inside, so the whole loop can be played some 50 to 85 hours earlier, and the temple is then made for riddles already known to be good.

**After this plan**, in [34](34-gates-to-find.md): ships found and the Ancients' device, [transport rings and the underground laboratory](34-gates-to-find/04-the-rings-and-the-laboratory.md), the worlds' names. Each comes in by the same doors.

## What is there already [C]

| | |
|---|---|
| **The gate's rules know of hidden worlds**: a whole address may be looked for outside the book (`find_hidden`, `rules/src/gate.rs`); the game gives it nothing (`desk/src/dialling.rs`) | FL1 is small on that side |
| **One way of using things**: a list, the nearest looked at is the one the key is for (`sim/src/used.rs`, gathered in `desk/src/using.rs`) | FL3 adds to it |
| **Each player's first world is drawn for them**, mild, the same at every start (`desk/src/away.rs`) | FL2 draws it from the list |
| **One's own places kept in a file** nothing is lost from (`sim/src/places/store.rs`); every ship its own number, kept where it was left (`desk/src/fleet.rs`) | FL2 does the same |
| **Things carried**, a list with the flashlight in it (`sim/src/kit.rs`) | FL4's reader is a line in it |
| **The ground knows what stands where**, level places and sights are found (`world::places`, `world/src/map/`) | FL3, FL5 |
| **Nothing anyone built**, no room but a ship's | FL7 is the long one |

## What must hold

- **Every step leaves the game playable**, and free travel as it was.
- **Nothing is kept by where it lies**: a find is told by its world and its number, so the land may change under it (the owner's rule on the land), and what was found stays found.
- **The same for everybody**: a world's finds come from its seed alone; only what one has done is one's own. So [playing together](23-playing-together.md) changes nothing here.
- **The real list of gates never goes in the repository**, which is public, nor what would give it ([FL1](35-the-first-loop/02-the-bare-loop.md)).
- **Nothing drawn on the land to follow** (the owner, 2026-12-23); no text over the view but the key's hint, bottom right; no line round a find (the owner, 2026-12-29: doors and seats alone).
- A frame pays nothing for what is not near; a world is made no slower.

## Who

One session for the whole, new, **Game - First loop** [proposed]; the book and the map in a journey, with Game - UI; what is held in the hand, with Game - Person; the maker's page in the editor, with Tool - Ascended Editor.

## To choose

1. **Riddles before buildings**: ours, yes.
2. Those of [34](34-gates-to-find.md#to-choose-when-its-step-comes) come with their steps: the same galaxy for everybody (FL1, ours: yes), where one starts (FL2), who one is (FL4).

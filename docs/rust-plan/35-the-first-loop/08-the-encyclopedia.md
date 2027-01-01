# 35, part 8. The encyclopedia one fills by playing

Part of [35, The first loop](../35-the-first-loop.md). **[owner]**, 2027-01-01: "We'll have an in-game encyclopedia too, probably with discoverable entries as the player explores and interact with the world/lore, so keep that in mind". Nothing is built; all below is **[proposed]**, for when the loop holds.

## What it is

A part of one's own book, empty at the start as the address book is. Its text is [the lore](../../LORE.md), not a second one: one source for the docs, the site's page and the game.

## How an entry grows

| State | One has | It shows |
|---|---|---|
| Not known | nothing | Nothing at all: no greyed line, no count of what is missing (the owner's rule: only what is there is shown) |
| Heard of | met its name: on a stone, in another entry | The name, and the first sentence |
| Known | learnt one fact or more | Those facts, in the order of the lore, each with where one learnt it |
| Whole | all that can be learnt where one plays | A small sign, no reward but that |

## What gives a fact

| One does | It tells of |
|---|---|
| Reads a carving, a wall, a tablet ([FL6](05-something-to-solve.md)) | Its makers, their lords, their tales |
| Points the reader at a thing ([FL4](03-the-reader.md)) | The device, the matter, the beast, the plant |
| Goes through a place ([FL7](06-places-to-go-through.md)) | Who built it, and what became of them |
| Comes to a world of the show | That world, and who held it |
| Uses a thing for the first time: rings, a DHD, a ship | The thing |
| Solves a riddle | The one fact it hid, a rare one |

- **Never by a window that stops one**: a small sign, as when an address is written; one reads it when one likes.
- **Nothing from after one's own time.** One starts in the System Lords' time: who killed Apophis in 2001 cannot be carved on a ruin. Each fact's episode gives its date, by [the timeline](../../LORE_TIMELINE.md); facts later than the game's year are left out, or are for a main story later.
- **Tales may be wrong**: a carving may say that Ra is a god. It is written as what the stone says, and a later find puts it right. What the show never tells ([volume 17](../../lore/17-what-is-not-sure.md)) stays a rumour.
- **Kept** as one line in the journal, like all else: the entry's name, which of its facts, where.

## What it asks of us

| Step | In plain words | Hours |
|---|---|---|
| EN1 | The lore's pages read into the game at build time, each fact with its entry, kind and date, as the site's page does already (`readLore`, `server/src/lore.ts`, and its tests in `lorePage.test.ts`) | 4 to 6 |
| EN2 | The facts given by stones, the reader and places; the lines in the journal | 6 to 10, after FL6 |
| EN3 | Its pages in the book, by kind, with links from one entry to the next | 8 to 12, with Game - UI |

To do by hand first: choose the hundred or so entries that one can meet on a world with no people in it (the gates' makers, the lords, their devices, matter, words), and say for each fact who could have left it.

# 35, part 8. The encyclopedia one fills by playing

Part of [35, The first loop](../35-the-first-loop.md). **[owner]**, 2027-01-01: "We'll have an in-game encyclopedia too, probably with discoverable entries as the player explores and interact with the world/lore, so keep that in mind".

**[owner]**, the same day, told to Tool - Merging, who passed it on: the site's page goes online "With 0.2.2", and "we'll also add a "Encyclopedia" button to the game too, with an adapted version in-game".
So the button and its pages no longer wait for the loop: they are the first part below. 0.2.2 does not wait for them. The owner said yes to starting that first part the same day; Game - UI built it at once (EN1, EN3, EN4). What fills by playing waits for the loop.

## First: the button, and the game's own version

- **The button**: in the pause menu, between Respawn and Options (`paused`, `rust/ui/src/menu.rs`). The game's own pages, drawn by it in the look of its menus ([UI_STYLE](../../UI_STYLE.md)), never the site's page shown in a window: it works with no network.
- **What is in it**: the same entries, links, search, timeline and net map as on the site, from the same lore.
- **What is adapted**:
  - Today's game, free travel, has all of it open from the start. A journey's own (FL2) is empty at the start and fills as told under "How an entry grows": the same pages, which show less.
  - Opened by the button, it is on the world one is on, where that world has an entry; else where one left it.
  - A world's entry leads to that world on the star map, where the address book has it. It never gives an address.
  - Read with a controller too, and with the mouse as the other menus are.
  - Words first: the drawn web beside an entry gives way to a plain list of what it is tied to, where the screen is small.
- **Light**: the whole lore is some 260 KB of text, 93 packed. Where each entry stands on the net map is worked out when the game is built (`lore/page/lay.js` gives the same each time), not as it opens.
- **What the owner asked of the site's page holds here too** (2027-01-01): the three films are in SG-1, never a group of their own; SG-1's ten seasons are one volume; what an entry is tied to is never cut to a number, all of it is there; the net map has room between its points and a colour for each people, the Jaffa in orange-brown, the same colours on the timeline; the timeline is drawn, not a list.

- **Nothing of it is in the code** (the owner, 2027-01-01: "Make sure the encyclopedia isn't hard coded but modular, if a new entry gets in it's automatically added"): entries, sections, volumes, worlds, events, peoples and colours all come from the docs, for the site and the game alike ([what comes in by itself](../../LORE.md#what-comes-in-by-itself)); the game's copy is made again with each merge that changes the lore.

### The steps

| Step | In plain words | Hours |
|---|---|---|
| EN1 | The lore in the game: a file written by the site's own reader (`readLore`, `server/src/lore.ts`), with the net map's places and the peoples' colours ([the lore's table](../../LORE.md#whose-each-entry-is)), held to the docs by a test; so there is one reader, not two | 4 to 6 |
| EN3 | The button; its pages: the volumes, a list, an entry with its links, search, back; a controller | 8 to 12 |
| EN4 | The timeline and the net map, drawn by the game | 6 to 10, after EN3 |

18 to 28 hours. All three built on 2027-01-01: [how](../../../rust/docs/systems/the-encyclopedia.md). What was decided in the building:

- Three columns as on the site: the volumes, the list, the entry; the timeline and the net map take the place of the last two. No door page: the volumes are always there.
- It is on the world one is on the first time it is opened there; opened again on the same world, it is where one left it.
- The tabs' own keys (and a controller's) go back to what was read before, and on again; Esc empties the search, then leaves.
- The drawn web beside an entry always has its room, the game's letters following the screen's size: no plain list was needed.
- The pages are drawn from a `Lore` whatever it holds (`Lore::read`): for EN2, one with less in it is given to `lore::State::with`, and nothing of the pages changes.

## Then: the one that fills by playing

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

## What that second part asks of us

| Step | In plain words | Hours |
|---|---|---|
| EN2 | The facts given by stones, the reader and places; the lines in the journal | 6 to 10, after FL6 |

To do by hand before EN2: choose the hundred or so entries that one can meet on a world with no people in it (the gates' makers, the lords, their devices, matter, words), and say for each fact who could have left it.

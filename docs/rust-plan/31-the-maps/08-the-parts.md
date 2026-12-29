# The maps, 8: the parts and their doors

Part of [the maps made anew](../31-the-maps.md). Paths from `rust/`. Marks: **[C]** our code; **[D]** our pages; [G] a guess; [sum] worked out.

## Ten parts

Each used by its door alone; each can be changed or grown without the others. `ui` may use only `base`, `packet`, `rules` and `sim` [D: `rust/docs/MAP.md`]: so what the map must know of a world's land comes to it as pictures and lists, never as `world` itself.

| Part | Where | In | Out |
|---|---|---|---|
| **A place** | `sim/src/places.rs` (new) | | `Place` (system, body, spot), written and read as text; the trail's words |
| **The store** | `sim/src/places/store.rs` (new); its file by `desk/src/placed.rs` | The file's text; today's `marks.txt` and the book's stars, once | `Marks`: made, named, taken off, listed by place; the destination |
| **The way** | `sim/src/way.rs` (new) | Where one is, how one travels, the destination, the book's routes | `Leg`s, the one in hand, how far and how soon |
| **What is known** | `sim/src/known.rs` (new) | A body, a kind of fact, a place | Known or not; today always known |
| **The ladder** | `ui/src/map/ladder.rs` (new), in place of the tabs of `mod.rs` | The wheel, the pointer, the keys, the pad | One camera eased through five stops; what it asks of the game's own view |
| **The layout** | `ui/src/map/` (`trail.rs`, `list.rs`, `card.rs`, `search.rs`, new; from `system.rs`, `galaxy.rs`, `ground.rs`) | What is in view, what is picked | The trail, one list, one card, the corner, at every stop |
| **Layers** | `world/src/map/layers.rs` (new, the rule); baked by `desk`; `draw/src/map/` and the ball's program | A world's map, a layer | Its picture on the card, its key, whether it is listed |
| **Region** | `desk/src/maps_near.rs` (new), as the editor's `near.rs` | The view on a ball | The land's finer picture, made ahead |
| **The catalogue** | `sim/src/finds.rs` (new), `ui/src/finds/` (new) | What was scanned, by what, when; a kind's own facts | Finds by world and by kind; a find's page ([part 11](11-the-catalogue.md)) |
| **In the world** | `ui/src/map/ground.rs` (`compass`), `desk/src/displays/go.rs`, `desk/src/dialled.rs`, `desk/src/hinted.rs` | The leg in hand, the marks shown in the view | The compass, the ship's glass, the DHD's and the ring's symbols, the corner's line |

## To add to it

| One wants | One writes |
|---|---|
| Another layer | Its line in `layers.rs`: its colour, its key, when it is listed |
| Another icon for marks | Its drawing, its name |
| Another way to travel (hyperspace, rings) | A kind of `Leg`, and what shows it |
| Another depth of place (a room in a ship, a floor of a base) | A depth under "spot" in `Place`; older files still read |
| Another way to learn a world | Something that sets bits in `known` |
| Another stop (a cave's map, a ship's decks) | A stop on the ladder, with its picture |

## What must hold

- **Real figures only**: nothing on a map that the rules do not give.
- **A map never shows a ground arriving**: made ahead, the coarser kept until the finer is whole.
- **One store, one destination**: nothing else keeps a place of the player's.
- **No mark lost without a word**; a file of a newer game is never spoiled by an older one.
- **Nothing laid on the land to follow.**
- **A layer is listed only where it shows something** on that world.
- **A screen open asks nothing of the frame it may not**: no file read, no wait [D: law 3]; pictures come from jobs beside it.
- **What is hidden is not drawn**: marks behind a ball, layers on its far side.
- **Icons, with their names on hover and a key**; no block of text; one-of-many by a dropdown; lists that fade; hints in the bottom right corner.

## Cost

Nothing was timed: **MP0 times the map as it is, level by level, in a timing turn** (a figure needed from the game). Goals, to be held against that:

| | Goal | Why it should hold |
|---|---|---|
| The map open, a frame | No more than today at each stop | The same programs; one more picture read on a ball |
| 200 marks in view | Under 0.1 ms [G] | Gathered into at most some 40 icons |
| A layer made | Beside the frame; shown within 0.3 s [G] | A picture of 1024 by 512 |
| On the card | 6 MB for three layers kept; Region's tiles as the editor keeps them (160) | [sum] |
| The store | No limit; tried with 100,000 marks of some 80 bytes: 8 MB; read beside the frame as the game opens; the map open, no more a frame than with ten | [sum]; its time by MP1 |
| The game's start | Nothing more: what draws the maps is already made as it opens [C: `maps_ahead.rs`] | |
| The way worked out | Only when something changes; a few sums | |

## What the site keeps: /legal

- **On the desktop**: the store is a file beside the settings. Nothing for /legal.
- **In the browser** ([the browser version](../../RUST_PLANS.md)): the same store is kept by the browser. /legal's list of what the browser keeps gains it, in the same change as MP1 (`web/src/pages/LegalPage.tsx`; `legal.test.ts` holds it).
- **With others** (MP14): a mark shown to others passes through the server and is not kept; if marks kept for a group are built, /legal says what and for how long.
- **Finds that carry a finder's name** (later, with scanning): the site then shows a player's name to others: /legal, and a filter on names.

## Who builds what

**Game - UI** (the owner, 2026-12-29), a session of its own: the map (`ui/src/map/`, which was no session's), the store, the way, the catalogue. It hands each neighbour its door; the neighbours change their own files to read it: the ships' displays and their marks are Game - Spaceships', the person on foot Game - Person's, the editor's Planet Viewer Tool - Ascended Editor's.

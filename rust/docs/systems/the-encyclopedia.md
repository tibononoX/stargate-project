# The encyclopedia

## Job

The lore of the show in the game, from the pause menu ([its plan](../../../docs/rust-plan/35-the-first-loop/08-the-encyclopedia.md); the owner, 2027-01-01): its volumes, a list of entries, an entry with its links, a search, the timeline and the net map, as the site's page `/lore` has them, in the look of the game's menus.
**Not its job**: the words (the docs' own, `docs/lore/`); which of them one has found by playing (to come with the first loop: a `Lore` with less in it); the star map it leads to ([the screens](screens.md)).

## Owns

- `ui/src/lore/mod.rs`
- `ui/src/lore/all.rs`
- `ui/src/lore/drawn.rs`
- `ui/src/lore/find.rs`
- `ui/src/lore/listed.rs`
- `ui/src/lore/entry.rs`
- `ui/src/lore/times.rs`
- `ui/src/lore/net.rs`
- `ui/tests/encyclopedia.rs`

**Door**: `lore::State` (kept by `Screens`; `opened`, `step`, `query`, `with`, `read`), `lore::shown` with its `Told`, `Went`; `Lore::ours`, `Lore::read`.

Door sum: `9d91f7f1`

## In and out

In: `docs/lore/in-the-game.json`, held in the program; the world one is on, by its name, and the address book (`Here`). Out: the page drawn; `Went::Back` (to the menu), `Went::Map` (a world of the address book on the star map's galaxy, picked: `map::State::opened`). It tells no gate address: its file has none.

## How it is built

One reader of the docs, the site's (`server/src/lore.ts`); [game.js](../../../lore/game.js) writes what it read as the game's file, with what a browser works out for itself done beforehand: where each entry stands on the net map ([tied.js](../../../lore/page/tied.js), [lay.js](../../../lore/page/lay.js)), whose it is ([the lore's table](../../../docs/LORE.md)), the drawings as lines of points ([icons.js](../../../lore/page/icons.js)). [loreInGame.test.mjs](../../../scripts/loreInGame.test.mjs) holds that file to the docs, and makes it again (`npx vitest run --project scripts scripts/loreInGame.test.mjs -u`).

`Lore::read` takes it in the first time the encyclopedia is opened: links by their entries' places, who speaks of whom, whom each is tied to and how closely (`all::tied`, the site's own rule). The pages are drawn from a `Lore` whatever it holds: what it has not is not listed, a link to what is not there is a plain word.

`lore::shown` lays three columns: the volumes, the list (`listed.rs`), the entry (`entry.rs`: what is told of it at the left; what it is tied to drawn round it, and the episodes it is told in, at the right); the timeline and the net map take the place of the last two. What is pressed gives a `Goes`; `State::goes` keeps the steps back and on (the tabs' own keys, a controller's too). Opened, it is on the world one is on, where that has an entry, the first time it is opened there; else where one left it.

## What is modular

- **A word, an entry, a volume, a world, an event, a people or its colour**: in the docs ([what comes in by itself](../../../docs/LORE.md)). The file is made again with the merge, or by `npx tsx scripts/loreInGame.mjs`. Nothing here.
- **A page of another kind**: a `Side`, its row in `listed::volumes`, its function in `lore::pages`.
- **A volume's drawing**: [icons.js](../../../lore/page/icons.js), for the site and the game alike; one without has a book.
- **"See also" under a name**: `drawn::others`, from an entry's `same`.

## What must hold

- The file is the docs', and read whole, no word leading nowhere: `our_file_is_read_whole`, and [loreInGame.test.mjs](../../../scripts/loreInGame.test.mjs).
- All an entry is tied to is there, never cut to a number, each in its own place: `what_it_is_tied_to_stands_apart`. The net map's points stand apart: `the_whole_map_is_held_and_none_stands_on_another`.
- It is gone about in by clicks, keys and a controller, and left by Esc: `it_opens_from_the_menu_and_esc_leads_back_there`, `one_goes_from_link_to_link_and_back_and_finds_by_a_name`, `the_timeline_and_the_net_map_lead_to_what_they_show`, `a_world_s_page_leads_to_the_star_map`.
- With less in it, it shows less: `a_lore_with_less_in_it_shows_less`.

## Why so

A file made beforehand, not the docs read by the game: one reader, and nothing to work out as it opens (the net map's places take a browser most of a second). JSON, an entry to a line: a change of the lore is read in the commit that makes it.

## Cost

Some 460 KB in the program. Nothing while it is shut. Not timed yet.

## State

Works: all of the plan's first part. What fills by playing waits for the first loop (the plan's EN2).

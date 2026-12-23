# Tables and the frame's arena

## Job

Two ways to hold things without asking the computer for memory each time: rows told by an id that knows when its thing is gone, and a frame's own lists, all let go at once.
**Not its job**: what is made by place and may be let go ([caches](caches.md)).

## Owns

- `base/src/table.rs`
- `base/src/arena.rs`

**Door**: `Table`, `Id`; `Arena` (`list`, `empty`; it may pass to another thread, no list of it lent: a world is made on one and played on another).

Door sum: `26ded769`

## In and out

`Table::add` gives an id, none where its rows are taken; `get` gives nothing for a thing since let go. `Arena::list` gives a list of so many, good until `empty`, at the frame's start. Each belongs to one thread at a time.

## How it is built

A row holds its thing and how many times it was let go: an id of before does not match. The arena is one block; a frame that needs more takes more then, and has one block as large from the next on.

## What is modular

Another kind of thing: another `Table`. A list that outlives the frame does not go in the arena: the compiler refuses it.

## What must hold

- An id knows when its thing is gone: `an_id_knows_when_its_thing_is_gone`.
- The arena grows once, then no more: `it_grows_once_and_no_more`.

## Why so

Ids in place of references between things: they can be kept, sent and saved, and an old one is harmless.

## Cost

A list in the arena: some ns. A look in a table: one read.

## State

Works. The arena holds the pieces moved as the eye goes; no table is used yet (phase 5).

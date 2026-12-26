# Caches

## Job

All that is made by place and kept a while: one way for tiles, pieces, trees, pictures, sounds. It answers at once with the best there is.
**Not its job**: making ([jobs](jobs.md)); what never goes ([tables](tables-and-arena.md)).

## Owns

- `base/src/cache.rs`
- `base/src/quick.rs`

**Door**: `Cache` (`beat`, `want`, `wanted` (whether it is this beat already), `settle`, `to_make`, `made`, `failed`, `get`, `old`, `told`; `growing`: so many slots at first, as many as `most` once one more is wanted; `grow`: all of them now), `Place`, `Found`; `there` (the slot and the thing in one look); `quick`: `QuickMap`, `QuickSet`, the standard ones without their guard against keys chosen by an enemy, for what a frame looks up by the thousand.

Door sum: `4cdce63d`

## In and out

Each beat: what is wanted, with its worth (`want`), in any order; all of it settled at once (`settle`); then what to begin (`to_make`, the worthiest first), what came (`made`). What was let go is given back for its room (`old`). `get`: the thing itself, or the larger one that holds its place (`Found::Above`), or nothing.

## How it is built

So many slots from the start; or fewer, grown to all of them at once the first time a new one finds none free (`growing`): free slots are taken from the first and never given back, so it takes the same slots in the same order as one that had them all, and lets none go that that one would not have. As a beat is settled, the worthiest of what is new takes a free one, else that of the least useful: not wanted this beat before wanted, the longest so first, then the least worth. What is being made is never taken. (Settled one want at a time, a square told first pushed out another told later in the same beat, and nothing was ever finished.)

## What is modular

The whole chain, cache to pool to card: [something kept by place](../recipes/something-kept-by-place.md). Another thing kept: a key that says which larger one stands for it (`Place::above`), a size, an owner. Never another policy.

## What must hold

- The best there is, at once: `the_best_there_is_at_once`.
- One that grows is one that had its room: the same slots, the same let go, `one_that_grows_is_one_that_had_its_room`.
- The least useful goes first, and nothing more useful for it: `the_least_useful_goes_first`.

## Why so

Today's game has some twenty caches, each with its own rule of what goes; two filled without end. One, tested once.

## Cost

A beat sorts its slots once, and none where nothing new is wanted. With 128 slots and two worlds it is lost in the beat.

## State

Works: the map's squares use it ([worlds](worlds.md)). The director that shares one budget among caches comes with the second of them.

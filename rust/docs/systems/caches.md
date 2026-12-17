# Caches

## Job

All that is made by place and kept a while: one way for tiles, pieces, trees, pictures, sounds. It answers at once with the best there is.
**Not its job**: making ([jobs](jobs.md)); what never goes ([tables](tables-and-arena.md)).

## Owns

- `base/src/cache.rs`

**Door**: `Cache` (`beat`, `want`, `to_make`, `made`, `failed`, `get`, `told`), `Place`, `Found`.

Door sum: `db66affa`

## In and out

Each beat: what is wanted, with its worth (`want`), then what to begin (`to_make`, the worthiest first), what came (`made`). `get`: the thing itself, or the larger one that holds its place (`Found::Above`), or nothing.

## How it is built

So many slots from the start. A new thing takes a free one, else that of the least useful: not wanted this beat before wanted, the longest so first, then the least worth. What is being made is never taken.

## What is modular

The whole chain, cache to pool to card: [something kept by place](../recipes/something-kept-by-place.md). Another thing kept: a key that says which larger one stands for it (`Place::above`), a size, an owner. Never another policy.

## What must hold

- The best there is, at once: `the_best_there_is_at_once`.
- The least useful goes first, and nothing more useful for it: `the_least_useful_goes_first`.

## Why so

Today's game has some twenty caches, each with its own rule of what goes; two filled without end. One, tested once.

## Cost

`want` with no free slot looks at all of them: to be timed with the first real one (phase 2, tiles), its slots in the thousands.

## State

Works, tested alone. Nothing uses it yet. The director that shares one budget among caches comes with phase 2.

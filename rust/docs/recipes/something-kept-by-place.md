# Something made by place and kept

Squares of the map are the first: read `world/src/worlds/squares.rs` beside this. Far pieces, pictures of trees, blocks of trees are done the same way.

1. **Its key**: a small `Copy` type, with `Place::above`: the larger one that can stand for it. The topmost are wanted every beat with the greatest worth, so that there is always one.
2. **Its `Cache`**, its room told once, held by what owns the thing.
3. **Its hands**: `Hand::new(room, work)`, as many as may be made at once; the room holds what the work reads (an `Arc` of its world, its key), what it needs meanwhile, and what it fills. `ask` takes no memory: law 3 holds in a frame.
4. **Each beat**, in this order:
   - of each hand, `take`: done, `cache.made(key, thing)`; failed, `cache.failed(key)`, which makes it wanted again. A thing no longer wanted (`has`) goes back among the spare rooms;
   - `cache.beat()`, `cache.want(key, worth)` for all that is in use or coming, in any order, then `cache.settle()`;
   - while a hand is free, `cache.to_make()`, told to it with a room let go before (`cache.old()`), or one of the spare.
5. **To draw**: `cache.get(key)`: its own; `Above`, the larger one, drawn over the same ground; nothing, only before the first topmost came: the place is not shown yet, its loading is.
6. **On the card**: a buffer or a picture with as many rows as the cache has slots, written as a thing comes: its row is its slot's (`cache.slot(key)`), its own until it is let go ([numbers that change](a-list-each-frame.md), step 4). What is being made has its slot already, so a row is never written for two.
7. **Held to it**: `a_beat_of_worlds_asks_for_no_memory` (desk/tests/memory.rs) goes through a thousand beats; another thing kept is added to it, or has its like. It counts the frame's thread alone: what a hand asks for in its own room is to be looked at by hand (a room filled again, never made anew).

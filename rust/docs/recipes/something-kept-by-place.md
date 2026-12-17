# Something made by place and kept

Tiles, far pieces, pictures of trees. **Nothing does it yet**: tiles will be the first (phase 2). The chain, by the parts as they stand:

1. Its key: a small `Copy` type, with `Place::above`: the larger one that can stand for it. The topmost are wanted every beat, with the greatest worth, so that there is always one.
2. Its `Cache`, its room told once, held by the system that owns the thing, beside a list of what is being made: `Vec<(Key, Asked<Thing>)>`, its room taken at the start.
3. Each beat, in this order:
   - `cache.beat()`;
   - `cache.want(key, worth)` for all that is in use or coming;
   - while the list has room, `cache.to_make()`, then `pool.ask(need, move |wanted| ...)`, the answer put in the list. Its pieces look at `wanted.still()`;
   - each of the list: `take`: done, `cache.made(key, thing)`; failed, `cache.failed(key)`, which makes it wanted again: three times at most (counted in the list), then said.
   - one wanted no more and not begun: drop its `Asked`, and `cache.failed(key)`: its slot is then as if never begun, and goes to another.
4. To draw: `cache.get(key)`: its own; `Above`, the larger one, drawn over the same ground; nothing, only before the first topmost came: the place is not shown yet, its loading is.
5. On the card: a buffer or a picture with as many rows as the cache has slots, written as a thing comes; `Cache` does not tell a slot's number yet, so the thing kept holds its row, taken from a `Table` as long as the cache ([numbers that change](a-list-each-frame.md), step 4).

To settle in phase 2, when the first is built: `ask` takes memory for its job and its answer, which law 3 refuses in a frame. Either jobs of a fixed room, or the asking done off the frame's thread. This page is then put right.

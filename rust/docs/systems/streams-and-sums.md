# Streams and exact sums

## Job

Numbers drawn by a seed, and sums in 64 bits that give the same bits on every machine: a world's facts, its map, its orbits.
**Not its job**: the sums inside a rule of land, 32 bits, for the card and for eight at once ([rules once](rules-once.md)); run by the processor, those give the same bits everywhere too.

## Owns

- `base/src/stream.rs`
- `base/src/sums.rs`
- `base/tests/today.rs`

**Door**: `Stream` (`new`, `share`, `between`, `pick`, `whole`), `cell`, `named`; `sums` (`sin`, `exp`, `pow` and the rest; `far`, how far apart two lie, by a plain root, for what is asked by the thousand in a frame).

Door sum: `a434c28e`

## In and out

A seed and a rule's own number (its salt) in, a run of numbers out. Any thread.

## How it is built

- `Stream` is today's `seededRandom`, to the bit; a rule's salt makes its run its own, so that a draw added to one rule moves no other.
- `sums` are libm's, in 64 bits: the same source the JavaScript engines' own come from.
- But two, beside libm's: `power`, the nearest number there is, as V8's is (one of 1,024 differs, 60 by `pow`; 0.39 µs against 0.05), for what is rounded at a half or goes round a million years; `length`, V8's `Math.hypot` to the bit.

## What is modular

A rule takes a salt of its own. No sum of the standard library (`f64::sin`) is used where a world or a touch is made: it is the machine's, and differs.

## What must hold

- The sums give the same bits everywhere, 20,000 of them summed: `the_same_bits_everywhere`.
- Numbers are rounded as JavaScript rounds them: `rounded_as_today`.
- A stream is its seed's and its rule's own: `a_stream_is_its_seeds_and_its_rules_own`.
- A stream is today's to the bit: `a_stream_is_today_s`.
- The sums are today's to two units in the last place: `the_sums_are_today_s_to_the_last_place`.

## Why so

libm (MIT) in place of our own: it is what today's answers come from. Held to one exact version, since another would move worlds. Tangent, exponential, arcs: the same bits as JavaScript on all of 1,024 numbers; the others differ in the last place or two on
up to 13 % (`hypot` on 42 %), so that a world held to today's has its own tolerance, written by its rule.

## Cost

Some 10 to 40 ns each, not timed apart.

## State

Works.

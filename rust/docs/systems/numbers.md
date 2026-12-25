# Numbers

## Job

The numbers rules are worked out in: one, or eight at once, by the same words; vectors of either, laid out as the card has them.
**Not its job**: positions (glam's 64-bit vectors, re-exported by `base`), sums with a name ([rules once](rules-once.md)).

## Owns

- `base/src/lib.rs`
- `base/src/num/*`
- `desk/examples/eights.rs`, `tools/eights.mjs`: the same held, and timed, in a page's engine

**Door**: `F8`, `I8`, `U8`, `M8`; `V2`, `V3`, `V4`, `M3`, `Pad`; the traits `Real`, `Whole`, `Mask`, `Pick`, `Wide`; `Part` and `told`: a block's numbers put in by name. (`lib.rs` names `base`'s modules, two of them for the page: [the page](the-page.md).)

Door sum: `484b0808`

## In and out

Made by `Wide::lanes` from eight of anything, read back by `array`. `Pick`: one or the other, by a mask. Any thread.

## How it is built

- `avx2.rs` on processors that have it (the build asks for it: the folder .cargo), `simd128.rs` in a page (a browser works out four at once: two fours for each eight), `plain.rs` elsewhere: the same words, held to the same bits.
- No product and sum joined in one step: the eight would differ from the one.
- A page's own are held by `tools/eights.mjs`, in the engine a browser runs them with, as no test of a computer reaches them: each word over numbers of any bits, then the relief and the craters at 100,000 places.

## What is modular

Another width: a file like `avx2.rs`, held by the same tests.

## What must hold

- Eight answer as one, to the bit: `eight_answer_as_one`.
- Whole numbers wrap alike: `whole_numbers_wrap_alike`.
- Each of the eight reads and writes its own place: `lanes_read_and_write_apart`.
- Vectors and matrices as the card's: `vectors_and_matrices`.

## Why so

Our own in place of a library: the rules' generator writes these few words alone, and the standard library's own is not in the stable compiler yet. glam (MIT or Apache) for what is told in 64 bits; bytemuck (the same) to hand plain numbers to the card.

## Cost

The relief, eight at once: 68 ns a point in place of 318 ([rules once](rules-once.md)).
In Chromium's engine (Node 24, 2026-12-23, one thread, other work beside), plain eights then `simd128.rs`: the relief 586 then 202 ns a point, with its mountains' ranges 1,024 then 437; a moon's craters 2,272 then 1,135.

## State

Works, on a computer and in a page.

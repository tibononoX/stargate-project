# Rules once

## Job

A rule of the world written once, in the card's language: the card runs it as it stands, the processor as Rust made from it when the crate is built, one point at a time or eight. The same land under the feet as on the screen.
**Not its job**: what each rule says ([relief](relief.md)); which programs the card is given ([programs and shaders](programs-and-shaders.md)).

## Owns

- `make/src/rules/*`
- `make/src/structs.rs`
- `make/src/wgsl.rs`
- `land_given/build.rs`
- `land_given/src/lib.rs`
- `land_ground/build.rs`
- `land_ground/src/lib.rs`
- `land_places/build.rs`
- `land_places/src/lib.rs`
- `land_rest/build.rs`
- `land_rest/src/lib.rs`
- `world/src/lib.rs`
- `world/rules/hash.wgsl`
- `world/rules/lattice.wgsl`
- `world/rules/sums.wgsl`
- `world/rules/sums_card.wgsl`
- `world/rules/world.wgsl`
- `world/rules/land.wgsl`
- `world/tests/common/mod.rs`
- `world/tests/rules.rs`
- `world/tests/card.rs`

**Door**: `rules::written` and `Entry` (the generator); `world::saved`, what the Ascended Editor saved ([a world's numbers](a-worlds-numbers.md)); `world::land`: `one::State`, `eight::State`; the same of each rule asked in `land_given/build.rs` (`ASKED`: the weather's `weatherOf` and the wind's `windOver`; the ground's `groundHere`, `groundCovers`, `heightAt`, `bedAt` among them); what they are given, once for all: `world::given` (each struct with its `PARTS`, so that text can fill it by name).

Door sum: `478ecf0d`

## In and out

In: the world's numbers (`World_`) and where its lattices begin near the eye (`Lattices`); points as steps from the eye, m. Out: heights, slopes, shares. A `State` a thread; `eight` takes a mask of which of the eight are asked.

## How it is built

- The Rust made is compiled in crates of its own (2026-12-28): `land_given` makes it all and holds what the rules are given; `land_places`, `land_ground` and `land_rest` each include some of it, side by side; `world` has them by its own names (`world::places`). `world` from nothing 30 s, from 48; after a line of its own, 3 s, from 6. What is asked for from outside is not `#[inline]`, or whoever asks would compile it again. As fast as before in what the game asks (a tile of plants 41 ms, a height 4 µs, all of the ground 20), but heights by eights, 1.09 µs a place from 1.05.
- naga reads the text; the generator writes Rust from what naga understood, twice. For the eight it first finds which values differ from one to another: the others are worked out once, and an `if` on them stays an `if`.
- Where the eight part ways, each side runs under a mask; a loop goes on while any is in it.
- The test holds the rules' answers on both sides to each other, whichever sums the card takes: that is what the land under the feet hangs on.
- A list is read held to its length, as the card does. A struct of a rule's own has a wide twin, each part eight.
- What is bound is the rule's `State::new`, in the order of its bindings.
- The card's own sums (`sin`, `exp`, `pow`) are refused in a rule: each card has its own, and the processor none of them. `sums.wgsl` writes them out (`sin_`, `cos_`, `exp_`, `log_`, `pow_`, `atan2_`, `acos_`, `asin_`).
- To draw, the card takes `sums_card.wgsl` in their place (`programs.txt`): quicker, and within the same bounds.

## What is modular

A rule: [a rule of land](../recipes/a-rule-of-land.md). A sum: in `sums.wgsl` and `sums_card.wgsl`. What WGSL has and the generator does not know stops the build and says what: it is added in `make/src/rules/text.rs`.

## What must hold

- Eight points answer as one, to the bit, over 100,000: `eight_points_answer_as_one_to_the_bit`.
- The card answers as the processor, over 100,000 points, by Vulkan and by Direct3D 12, on seed 3000's world and its airless moon: `the_card_answers_as_the_processor`.
- The card's own sums are refused in a rule: `a_cards_own_sums_are_refused`.
- What is the same for the eight is worked out once: `what_is_the_same_for_the_eight_is_worked_out_once`.

## Why so

- Ours, some 1,000 lines, in place of naga-rust: that one writes one point at a time, and not eight. naga (MIT or Apache) reads the text as wgpu itself does.
- With the sums written out, drawing a moon's craters cost 1.2 ms more: hence `sums_card.wgsl`.
- The card may join a product and a sum, and its roots are a hair looser: the same bits cannot be had. What a player touches is the processor's ([MAP](../MAP.md), law 5).

## Cost

Figures of 2026-12-17, RTX 4060 Ti, one thread, a point: relief 318 ns alone, 68 by eights; a moon's craters 2,433 and 807. Card against processor, over pixels of 2 m: heights 0.2 mm apart on average, 6.4 at most; slopes under 0.0008;
craters 0.04 mm, but for one point in 100,000 at the edge of a cell, 34 cm.

## State

Works for the relief and its craters. Speed told by `how_long_a_point_takes` (a timing: `--ignored --nocapture`). A picture a shader reads is a list for the processor ([where things stand](where-things-stand.md), `boundLists`).

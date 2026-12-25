# More shapes for stones, more bare rock in a jungle

A part of [the plant maker's plan](../PLANT_MAKER_PLAN.md). Agreed by the owner on 2026-12-25 ("you have my ok for the three items waiting for me"). Read in the code
that day; S1 to S3 built since. The rocks' paint is [part 23](23-rocks-painted-better.md)'s, how they lie [part 13](13-stones-lying-and-drawn.md)'s.

## What there is

- **A shape** is made by `form_of(kind, nth)` (`rust/forms/src/rocks/whole.rs`): its own random numbers, its own depth (the first the deepest), every third a heap where
  stones fell, flowed or were thrown. Its kind's numbers are the same for all its shapes.
- **How many**: 6, 4 on a shore (`Stone::of_in`, `kinds.rs`); 16 kinds and 80 shapes a world at the most (`MOST`, `ALL_FORMS`). Before S3 they were 4 in place and in a
  field, 2 on a shore, 3 elsewhere: two neighbours of one kind were the same shape one time in two to four. No rule keeps them apart.
- **One stored number tells the shape** (`Lying::chance`, `rust/world/src/strewn.rs`), read by one function (`Stones::form`, `rust/desk/src/stones.rs`): near, middle, shadow,
  who walks on it, the lip at its foot.
- **Far off every stone of a kind is its first shape**, the deepest in its ground (`rust/desk/src/quarry.rs`): one picture a kind (since S3 a middling one, no heap).
- **Moss in a jungle**: 0.9 of all that may be (`GROWS[8].x`, `rust/draw/shaders/made/strewn.wgsl`), near and far alike. What shows of a stone in its ground is mostly its top,
  so it is all green. The gate has a table of its own (`rust/world/src/moment/gate_foot.rs`).

## The steps

| Step | What | How it is judged |
|---|---|---|
| **S1. More bare rock** (built, 2026-12-25: 0.9 to 0.7, seen near on world 3000) | The jungle's number alone, brought down to some 0.7: its tops green, about half its sides bare. No other land's | A jungle's boulder near and far, before and after, by day (world 3000) |
| **S2. Each shape's mirror** (built, 2026-12-25) | Half the stones turned over left to right, by one bit of their own turn: twice the shapes for nothing. In both places that lay a stone (`stoneLaid_`, `rust/draw/shaders/stones/kinds.wgsl`; `laid`, `rust/sim/src/met.rs`), not the bedrock, which lies all one way | One stands on a mirrored stone where it is drawn (a test holds the two alike) |
| **S3. More shapes** (built, 2026-12-25) | 6 a kind in place of 3 or 4, 4 on a shore, 80 a world at the most; the far picture from a shape of middling depth that is no heap | Made in under half a second on a job's thread; some 2 MB more on the card; a field of them looked at |
| **S4. Never beside itself** | The shape dealt so that a stone and those next to it of its kind differ, if S2 and S3 still show twins | Counted: how often a stone's nearest of its kind is its twin |

## What to mind

- `FORMS` (`rust/draw/src/stones.rs`) and `FORMS_MOST` (`kinds.rs`) are two numbers for one thing: the first cuts silently what the second allows. Raised together, with a test.
- Shapes in threes where there are heaps, or their share changes.
- S3 deals every stone of every world anew: its shape, its depth. Worlds may change while the game is made.
- **Not done**: a stretch along one axis. How stones are lit, stood on and pictured far off all count on a stone being one size every way.

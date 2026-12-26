# No two neighbours alike

Phase 6 of [the trees' plan](../SEEDED_TREES_PLAN.md), the Rust game only. Agreed by the owner on 2026-12-25 ("you have my ok for the three items waiting for me"). Read in
the code that day; N0 to N2 built that night.

## What there is

- **One model an age.** A species has seven ages and one shape each, always its tree 0 (`rust/desk/src/pool.rs`). So two neighbours of one species and one age are always
  the same tree, but for their turn, their size, their light and their lean. How often that shows: counted below, N0.
- **All that draws a tree reads one `Standing`** (`rust/world/src/woods.rs`): near, middle, far pictures, dots, shadows, trunks one bumps into, birds' perches, fallen
  logs, the HUD. Its turn and its light come from its cell, on the processor, and are not stored. A rule put there holds for all.
- **One tree at most in each cell of 5.6 m.** So a tree's cell says who its neighbours may be, with no search.
- **No tree is mirrored or stretched** by its own number. A tree carries 68 bytes (`Stood`, `rust/draw/src/trees.rs`).
- **What a shape costs**: some 76 ms to grow on one thread, 1.6 MB of far pictures. By reading, some 35 layers of those pictures (55 MB) are made and never used where
  several kinds share a species: to be measured.

## The rule

Each cell has one of 16 looks by where it is, `(i & 3) + 4 * (j & 3)`: a look never comes back within the three cells beside it. It runs unbroken over tiles and blocks; at
the edge of a cube's face it breaks, where no near trees are listed across it yet. The looks share out what makes a tree another one: which way round it is, mirrored or not,
taller or broader, and which of its species' shapes it is.

## The steps

| Step | What | Done when |
|---|---|---|
| **N0. Count** (done, 2026-12-25) | How often a tree's nearest of its species and age looks the same: by sums, no picture (`world/tests/woods.rs`) | Of 7,417 trees round world 3000's gate that have one within 15 m: one in nine by chance; 7.8 % with N1; with N2, only among the dead |
| **N1. Turned apart** (built, 2026-12-25) | A tree's turn: its quarter by its look, free within it. `Standing::of` alone; no shader, no memory | A test: no two trees within two cells share a look, over the borders of tiles and blocks |
| **N2. Mirrored, taller or broader** (built, 2026-12-25) | No byte more a tree: its look is told in its turn, as so many whole turns more (`rust/draw/shaders/shaped.wgsl`). Its mirror, its height and its breadth, some 0.9 to 1.12, by eye. In every place at once: near, middle, their shadows, far pictures, dots, the HUD's, trunks, perches, logs, crests | Walking from a kilometre to its foot, no tree flips or jumps; its shadow is its own; one stops at its trunk where it is drawn |
| **N3. More shapes** | A second and a third tree of a species in its commonest ages, within the memory the unused layers give back | A wood looked at from its floor and from above, before and after; memory no more than before |

N3 waits for what N2 shows: if a wood no longer has twins, it is not worth its memory.

## What to mind

- **Any change to the rules' text makes every stored tile of trees again**, once (`RULES_SUM`). Nothing to do by hand.
- **`spin` stays as it is**: other plants use it. The mirror and the stretch come before it, in the tree's own frame; the light goes in by the same way back.
- **A tree's size stays its size**: the levels are chosen by it on the processor and on the card alike. The stretch is told beside it.
- **Climbers** are picked by a tree's turn and size (`climbDraw_`): new turns move them, near and shadow alike.
- **More shapes meet fixed numbers** (`kind * 7 + age` in 9 bits, 217 far pictures, trees under 448): N3 begins with those.
- **`draw/shaders/made/`** is written by a tool from the old game's text: a file changed here is taken over first (`TAKEN`, `rust/tools/today/`).
- Ticket 152, the dots between two levels, is another matter, but N2 is judged where they show.

# 22, part 5: what it costs, and what pays for it

Part of [how plants look](../22-how-plants-look.md). **Nothing was run for this plan.** What is known was timed by others and is cited; every figure of what this plan would cost or save is a guess, and
says so. The aim asked for: a whole that costs no more a frame than today.

## What the plants cost today

Timed on the owner's machine (a GeForce RTX 4060 Ti) at 2560 × 1440, on the card, ms a frame.

| Place | The plants' share | Of which | Timed |
|---|---|---|---|
| Bushes on a heath (world 3000) | 3.6 more than before the new bushes | 2.7 their depth, 1.6 their light, less 0.8 the old ones took | 2026-12-23, [the plants' costs](../../plant-maker-plan/22-what-it-costs.md) |
| A wet forest | 3.4 | 2.3 depth, 1.1 light; "what is left is the leaves themselves, 1.9 ms" | 2026-12-24, `rust/docs/systems/trees-drawn.md` |
| Savanna grass chest high (world 27) | 4.1 for the things' pass (3.3 when it was 0.4 m high) | | 2026-12-22, `rust/docs/systems/grass.md` |
| Short grass by a gate | 0.27 for the blades, 0.09 more for the cards | | The same page |
| A meadow's small plants | 1.1 more than before them | | 2026-12-23 |

The whole frame that day: a heath 17.3, a jungle 19.8, a wood 18.4, most of it the land's paint; the land has been made faster since, and no newer whole was found written down.

**Two things stand out.** The depth pass costs twice the light: the plants' price is in **finding which pixels are leaf**, not in lighting them. And that finding is worked out, not read: at each pixel of each
spray card a loop tries up to four pairs of leaves, each with a turn of its own (a sine, a cosine, two chances), in the depth pass, again in the lit pass, and in the sun's maps
(`draw/shaders/made/flora.wgsl`, `sprayOf`). Bark likewise works out a net of cells in three dimensions and some ten noises a pixel (`grownBark`).

## What the built pieces cost (timed)

On 2026-12-25, on the same card at 2560 × 1440, ms a frame, the same open copy with each piece taken out in turn, world 3000:

| View | The trees' light, before the painted bark | With it | With the leaves' folds taken out | The whole frame, before and with it |
|---|---|---|---|---|
| Inside the jungle | 3.21 | 2.60 | 2.61 | 10.14, 9.56 |
| Before a giant's trunk | 3.68 | 2.04 | 2.06 | 7.59, 5.94 |
| Under a big-leaved climber | 2.86 | 2.40 | 2.41 | 7.66, 7.09 |

**The painted bark gives back 0.5 to 1.6 ms; the leaves' folds, creases and wear cost nothing that can be told.** Left to win: the trees' depth pass, 1.0 to 2.1 ms in the same views (piece 6, PL7).

## What each piece would cost (guesses)

| Piece | In a frame | When a world is made | Memory on the card |
|---|---|---|---|
| 1. One scale of light | A little less: terms taken out | None | None |
| 2. Shade kept at the corners | None: a number rides where a corner already has spare room, or one more a corner [M: the corner's numbers were not counted] | A sum a corner as a plant is grown: some ms a kind | None, or a byte a corner |
| 2. The ground darker under plants | None where the ground is read from its kept rings. **In the rings' paint as one moves: not known**, the same open question as the ground's things | None | None |
| 3. A hue and a wear of its own | None | None | None |
| 4. Leaf sheets, read near | One read a lit leaf pixel while the leaf is over some ten points: **0.1 to 0.3 ms** where plants fill the view | 1 to 4 ms a layer to paint, as the ground's propositions took (one of them 20) | 5 layers, 7 MB |
| 4. Bark sheets | Likely **less** than today's noises; few pixels | The same | 5 layers, 7 MB |
| 5. Grass: the blade's crease, the cards' cover | Under 0.05 ms | The cards' pictures as today (9 ms a kind on one thread) | None |
| 6. The outline kept | **A saving, if any**: see below | A spray's picture a species: some ms | 2 layers, 3 MB |
| Gloss, later | A few sums a lit pixel near: under 0.1 ms [M] | | None |

**Without piece 6: some 0.2 to 0.5 ms more** in a wood or on a heath, nothing more in a meadow or a desert. **With it, if it pays: less than today.** 17 MB in all, beside the 80 MB of the sun's two maps.

## What can be made cheaper

| | What | What it might give | What it risks |
|---|---|---|---|
| a | **The outline read, not worked out** (the design's piece 6): the depth pass, the lit pass and the sun's maps each read one point in place of the loop | The loop is in the 2.3 and 2.7 ms depth passes. If it is half of them, over 1 ms; if the card's time goes in filling pixels whatever they work out, nearly nothing. **Not known** | Leaf tips a little rounder. One more picture to bind in the depth pass |
| b | **Card corners cut to their leaves**: a spray's card is a rectangle, its leaves fill a part of it | Fewer pixels tried at all, in every pass. Engines report a fifth to a third fewer [M: no page read] | More corners a card; the grower's meshes change, their tests with them |
| c | **Bark by sheets** | Small: trunks fill few pixels | None seen |
| d | **Fewer, larger sprays on the middle level of bushes**, which a heath draws most | The middle level has 300 to 980 triangles a bush today; a third fewer cards is a third fewer pixels tried | A look: thinner bushes at 20 m. Only with the owner's eye |
| e | **Tall grass: fewer blades from 11 m**, once the sward under them fills the ground | Part of the 4.1 ms of chest-high grass | The meadow thins if the sward is refused |

What was tried already and gave little, on 2026-12-24: fewer numbers a corner in the depth pass (nothing), a tree's bare twigs dropped (0.1 ms), trees drawn in three rings of distance (0.1 ms). The
ground under plants is already not worked out twice: plants are drawn before it.

## Where "no more than today" may not hold

- **If the outline read does not pay** (a), the detail is a plain addition: 0.2 to 0.5 ms where plants fill the view. The plan then keeps sheets to the nearest plants (some 6 m in place of 10), or to bushes
  and small plants alone.
- **The rings' paint as one moves** takes the plants' shade on the ground on top of the ground's own things. It is spread over frames, not in each, but a fast walk through a heath paints most. To be timed
  with the ground's M-steps, not apart.
- **The browser version** paints the same sheets by the same programs; how long its card's program takes to make them was not timed for the ground either (its T4). Its look is the same; its loading may
  grow by the sheets' paint.
- **Chest-high grass** is the dearest plant view known (4.1 ms) and gets only sums here: it is not made dearer, nor cheaper unless (e).

## What must be measured first

One step, PL1 ([part 6](06-steps-risks-choices.md)), in the way the ground's G1 was: one start of the game, parts taken out in turn (`desk --tries`), on a heath, in a wet forest and in tall grass.

1. The depth pass with the cut answered by a constant (every pixel in): what the loop costs.
2. The same with cards drawn at half their size: what filling pixels costs.
3. The lit pass with one more read of a 512-point layer: what a sheet's read costs.
4. Bark with its noises taken out.
5. The rings' paint with fifty more things laid a tile: what the shade on the ground would add as one walks.

PL1 also reads, in the Nature Viewer and with nothing timed, what each family's leaves give back of the light beside their ground: by the formulas that, and not the light rule, is the likely cause of plants much brighter than their ground ([part 1](01-the-causes.md)). It costs nothing a frame whichever way it falls.

**What plants give back of the light, measured on 2026-12-25** (world 3000, `desk --tries`, their own colours with no light, beside the ground at the same pixels; ferns, trees and grass at 7.4696, 46.7641, 1280x720). One place alone:
two others had snow on their ground, and three were not reached (ticket 172).

| | Gives back | Its ground | Shown, beside its ground |
|---|---|---|---|
| **Bushes, ferns and trees** | 0.05 to 0.10, a real leaf's tenth | not told: behind them were snow, sky and far land | |
| **Grass** | 0.20 | 0.12 (its sward, painted) | 1.5 times as light |

- **So leaves are not painted too light, and stay as they are**: the third of PL2's propositions falls. What stands out as "much brighter than the ground" is the grass, its dry tips first: 1.7 times its own sward.
- **The grass's is PL4's to mend**: its foot darker by its sward, its ground in the blades' own colour. Its straw against its green is its kind's.

**What the parts cost, timed on 2026-12-25** (the same machine, 2560 x 1440, 60 frames a version, one start; the whole frame's ms on the card, and what each part taken out or done twice moved). Before and after agreed within 0.02.

| | Heath 43.0001, -57.1645 | Tall grass 7.4696, 46.7641 | Jungle 0.1146, -33.4844 |
|---|---|---|---|
| The whole frame | 8.4 | 6.5 | 10.2 |
| Its plants (depth, light) | 0.5, 1.3 | 0.7, 0.7 | 2.2, 3.1 |
| A leaf's outline worked out twice | +0.25 | +0.4 | **+1.3** |
| Leaves as plain ovals | -0.2 | -0.1 | **-0.8** |
| One more picture read a lit leaf | +0.07 | +0.03 | +0.1 |
| **Bark with none of its noises** | **-0.4** | -0.1 | **-0.8** |
| The new shade on the ground taken out | -0.05 | 0 | 0 |

- **Bark by sheets pays for itself** (PL5): its noises take as much as the leaves' whole outline in a jungle; one or two reads would give back most of 0.8 ms.
- **The outline read from a picture may pay** (PL7): 0.8 ms at the very most in a jungle, less its read (0.1 in each pass), nothing to speak of elsewhere. After the bark.
- The rings' paint with things laid a tile (5) was not timed: the shade is laid each frame, not in the rings.

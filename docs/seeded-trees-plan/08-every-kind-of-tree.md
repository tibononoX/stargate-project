# 08. Every kind of tree: conifers, palms, ferns, bottles, roots

Part of [the seeded trees plan](../SEEDED_TREES_PLAN.md), phase 3. **Built in the Tree maker 2026-12-16**, for the owner to judge; nothing in the game has changed. The plan first had conifers and palms "by their
present makers": since the owner's word of the same day ("we don't want to base anything on our handmade trees anymore!") all are grown from numbers. What is measured of real ones: docs/flora/06, 08, 11, 16.

## The three ways a tree is built

| Build (`species.ts` Build) | What it is | Files |
|---|---|---|
| `crown` | Bud by bud, as in phase 1: every broad tree; pines and cypresses too, by genes of their own | `growth.ts` |
| `spire` | One straight stem in rings of boughs, side twigs on each: spruces, firs, larches | `spire.ts`, `conifers.ts` |
| `plume` | A tuft of leaves on a stem (palms, tree ferns), or on each of its forks (dragon trees, screw pines) | `plume.ts`, `fronds.ts`, `tufts.ts` |

Three more are numbers any broad tree may have (`growth.ts` Genes): `bottle` (a trunk swollen with water, as a baobab's), `stilts` (props in soft ground), `planks` (walls of root under the tall ones of a hot wet wood).

## Where each grows

Of 1,000 species of each climate of the Earth, how many are such, %. By its warmth, its winter, its water and how open it is, never by a list of lands.

| | Cold | Mild woods | Mild, open | Dry, warm | Wet, warm |
|---|---|---|---|---|---|
| Spires of short needles | 62 | 8 | 8 | | 1 |
| Pines | 19 | 10 | 16 | 1 | 1 |
| Larches (bare in winter) | 11 | 1 | 1 | | |
| Cypresses | | 1 | 1 | | |
| Palms, feathers and fans | | | | 8 | 14 |
| Tree ferns | | 0.2 | | | 7 |
| Forked, tufts of swords | | | | 13 | 1 |
| Swollen trunks | | | | 8 | |
| Props | | | | 4 | 1 |
| Plank roots | | | | | 34 |

A wood's main species are now drawn from its place's first few alone (`cast.ts`): looked for among all twelve, the unlikest came first, and every wood's second tree was an oddity.
Tree ferns and a close wood's palms stand under its roof more than in it (`Ways.roof`).

## Their leaves

- **Needles** (`foliage.ts` Needles; `needlesOf` in `glTrees.ts`): on sprays like any leaf's, cut by the shader: in two rows (a spruce's), in brushes at the twigs' ends (a pine's), in tufts on short shoots (a
  larch's), in cords of scales (a cypress's). From further each stands for two, then four: they neither shimmer nor thin out.
- **Fronds** (`fronds.ts`): real surfaces, each with its own curve, cut into leaflets by the shader (`offPlume`); feathers, a fern's lace, fans, swords; dead ones hang under them in some.

## Their seven ages

A palm has its whole tuft before it has a stem, then goes up without thickening; a forked one divides again at each age; a spire thins and loses its low boughs; a bottle swells. Dead, a palm is a bare pole.

## Crowns up close (the owner, the same day: "The overall shapes of impostors tends to look much better than the 3d model from close")

An impostor shows the crown as one mass; the model showed its twigs. Five causes, put right in every grown tree:

| It looked so because | Now |
|---|---|
| Leaves lay round their twigs, so half the wood stood in front of them | They lie out and up from their shoot: leaves in front, wood behind |
| Too few layers of leaves | A third more |
| End twigs drawn under evergreen leaves, and stood round them as hairs | Not drawn: their triangles go to the leaves (wood 34 % of a tree's, from 42) |
| Limbs a chain of straight lengths | Eased further along their line: one curve |
| Of several trunks one took all the strength, the others bare sticks at its foot | Each has its own roots, 70 % shared alike; one that comes to nothing goes; a lone one is grown again |

## What was measured

- **Fifty species of each of the five climates**, two trees of each (500): 498 passed their check. The two others: an ancient dead giant (a dead one is judged before it is broken) and a savanna umbrella with a hole in its crown.
- **No wood in the air**: 576 ancient and dead trees at both levels, 33,932 pieces. Three were found loose, each for another reason; what cannot be reached from the ground is now taken away (`settle`).
- **Triangles**: none over its limit (05). A grown palm 3,300 to 4,400, a third of a broad tree's.
- **Time**, one thread: 0.16 s a tree in the cold, 0.3 in the open, 0.4 in a mild wood, 0.5 in a jungle; 2.2 at worst.
- **How cold woods and jungles stand** (07): 1.28 and 1.32 in their roof, 0.83 and 0.87 under it; none stacked; beside their own kind 38 times in 100 (33 by chance) and 24 (22).

## Not done

- Not timed on the card; not seen in the game's own light and weather.
- Props are rare but anywhere hot and wet, not by the water alone as a mangrove's (the game knows where, phase 4).
- A palm's far pictures lose the thin ends of its fronds.
- No hanging roots (a banyan's), lianas or perched plants.
- A dead shape repeats: each species has one of each dead age a tree number (phase 6).

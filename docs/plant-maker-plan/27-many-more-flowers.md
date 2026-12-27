# 27. Many more flowers

A part of [the plant maker's plan](../PLANT_MAKER_PLAN.md). The owner, 2026-12-27: "Can we have much more flower variety?" Begun that day by World - Plant generator, in the Rust game.

## What there was

- **Seven heads**: a cup, a daisy, a ball, a thistle, a plate, a bell, a spike; nine forms of plant bear them ([part 17](17-small-plants-as-built.md)).
- **A world has four or five kinds that flower in a meadow, three or four in a wood, none in a jungle or a desert**: 22 kinds of small plants a world at the most, for all its places.
- **A kind is one flower**: one colour, one number of petals, over its whole world. So a meadow shows four or five flowers, whatever its size.

## What it is to be

1. **Eight more forms**, each with a flower of its own shape:

| Form | After | Its flower |
|---|---|---|
| lily | lilies, daylilies | a funnel of six petals curled back, turned aside |
| tulip | tulips, crocuses | a cup of petals closed upright |
| coneflower | coneflowers, rudbeckias | petals hung round a raised heart |
| marigold | marigolds, peonies | rows of petals over each other |
| orchid | orchids | faces with a lip, along an arching stem |
| wand | larkspurs, foxgloves, gladioli | faces all round a tall stem, smaller to its tip |
| froth | astilbes, meadowsweets, goldenrods | a cone of tiny flowers |
| torch | torch lilies, gingers | a great spike in two colours |

2. **Up to four sorts in one kind**: the same leaves and stems, but each sort its own colour, number of petals, shape of petal (round, pointed, notched, fringed, squared), rows of them, and markings in a second colour (a throat, an edge, a stripe, spots). Which sort a plant is comes from its own number, the first sort half of them.
3. **More colours**: some forty where there were fourteen, in the same shares as the Earth's floras.
4. **Flowers in jungles and deserts**, few: orchids, torches, lilies.

All by the world's seed. Outside the fields the number of flowers on the ground stays as it is.

## Flower fields

The owner, 2026-12-27: "I want some places to have flower fields".

- **Where**: on open ground with soil (meadows, steppes, savannas, tundra, high meadows; a desert's after its rains), in stretches some 100 to 500 m across with ragged edges, never on rock nor under trees.
- **How many, by seed**: from hardly any to a tenth and more of a world's open ground.
- **What in them**: one or two of the kinds that place already grows, in bands, each in its sorts; plants so close that they meet; the grass low among them.
- **From afar**: past the reach of the plants themselves, the grass and the ground take the colour of the flowers that stand there and are open that day, so that a field shows across a valley.
- **In their season alone**: before and after it is leaves, then seed heads.

## How

| What | Where |
|---|---|
| The sorts, their colours, the new heads' models | `rust/forms/src/flora/herbs/blooms.rs` |
| The new forms' ranges, where they grow | `table.rs`, `Home::needs` (`mod.rs`), the same folder |
| Told the card | Numbers of a kind that were free (`u_barkA` w, `u_barkB`, `u_barkC`, `u_leafB` w, `u_leafC` w): a sort is three numbers |
| Cut and painted near | `rust/draw/shaders/herbs.wgsl` |
| Far | A kind's far colour moved by its sort's (`SownKinds::sorts`, `sown/far.wgsl`), so that none changes colour as one walks to it |

No more kinds, models or draws a world than before: a sort costs its few numbers.

## The steps

| Step | What | Done when | State |
|---|---|---|---|
| B1 | The sorts and their colours | Looked at near and far | In hand |
| B2 | The eight forms | Each looked at alone | In hand |
| B3 | Flower fields | Walked into on three worlds, seen across a valley, in flower and out of it | In hand |
| B4 | In worlds | A meadow, a wood, a jungle, a steppe looked at; timed alone against the game before | |
| B5 | The owner's look | Pictures shown before it goes in | |

After it, if wanted: the bushes' flowers and the blossoming trees' made with the same petals.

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
- **How many, by seed**: 2 % of a world's open ground where there are fewest, 5 % on most, 14 % where there are most; fewer in deserts.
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
| Far | A plant's pictures hold its flowers' heads apart from its leaves (`Herb::headed`, `made/pass_sprigged`): coloured where they are seen by its own sort, as many as are open that day (`sownHeads_`, `made/pass_specks`), so that none changes colour or loses its flowers as one walks away. Before, a far picture was stalks without flowers under one tint. Not a reed's, a rush's, a plume grass's, a feather grass's nor a water lily's, whose flowers are painted otherwise |
| Where the fields are | `rust/world/rules/fields.wgsl`, how many by the seed `rust/world/src/numbers/fields.rs`; laid by `herbPlaces.wgsl` `fieldHere_`; closed by `strewn.rs` `about`, shared with the woods' floor: four more round each plant, up to eleven where they are small |
| Kept light | A plant of flowers on stems has a middle model (`Herb::stemmed`, `Own::stands`), its whole one from 75 pixels across, the middle one under 60 (`Own::nearer`): fewer leaves and straighter stems, every head kept. The plants that close a field are drawn no farther than 120 to 400 times their height, each at its own chance (`strewn.rs` `thinned`): past there the ground has the field's colour |
| Opened and closed | `rust/draw/shaders/sown/opens.wgsl`: a head's own number against the share open now (`u_blooms`, `u_fruits`) tells how far it is from its bud; the sun's height, whether it is shut. A tulip's and a lily's petals fold by their corners, told in their unread colour (`blooms.rs` `folded`); a flat head's draw in to its heart (`herbs.wgsl` `drawnIn_`). Three in four of the kinds that can close by night do (`Herb::closes`). No model, no draw and no list more |
| Grass in a field | No taller than 12 cm, whatever grass it is, or a savanna's hid the flowers (`draw/shaders/grass/tuft.wgsl` `lowIn_`) |
| Seen from afar | `rust/world/rules/fieldsSeen.wgsl`, in the ground's and the far grass's colour, by `u_fields` (`desk/src/sown.rs`) |
| Found, to look at | `rust/world/examples/fields.rs`: a world's fields and how open they are on a day. The plants' year is 0.12 of a year behind the sun's (`calendar::LAG`): a day picked by the sun's year alone shows bare stalks |

No more kinds, models or draws a world than before: a sort costs its few numbers.

## The steps

| Step | What | Done when | State |
|---|---|---|---|
| B1 | The sorts and their colours | Looked at near and far | Done 2026-12-27 |
| B2 | The eight forms | Each looked at alone | Done 2026-12-27 |
| B3 | Flower fields | Walked into on three worlds, seen across a valley, in flower and out of it | Done 2026-12-27: worlds 242 and 3000, in flower and out of it: leaves and seed heads, then nothing where it freezes (the owner, that day: "Those flower fields looks absolutely amazing") |
| B4 | In worlds | A meadow, a wood, a jungle, a steppe looked at; timed alone against the game before | Done 2026-12-27: fields in a savanna, two deserts and a tundra, a meadow and a wood looked at; no jungle. Timed as below |
| B6 | Buds that open, flowers that close by night (the owner, 2026-12-27: "If you can make that fast and without taking 3000000 slots then yes") | One build; a field looked at by day, at dusk and by night | Done 2026-12-28: daisies on world 3000 from day to night, folded lilies on world 66 by night; not timed. There a glowing field lit its ground as day: each of its plants gives a tenth now (`glowing.rs` `FIELDED`) |
| B5 | The owner's look | Pictures shown before it goes in | Shown 2026-12-27 (B3); the savanna's low grass came after |

What a field costs, stood in at 2560 x 1440 on world 3000 (Direct3D 12, alone, two runs within 0.12 ms), the land's drawing in ms and frames a second:

| Field | Without | As first built | Now |
|---|---|---|---|
| Savanna | 6.6, 139 | 8.2, 114 | 8.0, 116 |
| Desert | 6.5, 142 | 8.4, 113 | 7.9, 118 |
| Cold desert | 6.5, 143 | 7.6, 123 | 7.4, 126 |
| Tundra | 8.1, 114 | 11.1, 86 | 9.8, 96 |

After it, if wanted: the bushes' flowers and the blossoming trees' made with the same petals.

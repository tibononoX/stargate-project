# The ground, 12: fallen leaves, by the wood and the season

Part of [the ground](../20-the-ground.md). **Asked for and begun on 2026-12-24**, by Game - Rust conversion; it is the first of the "other things" of [part 10](10-in-layers.md#the-steps) (M3). The owner: "The
leaves on the ground will need to be there (enhanced visually) depending on biomes and seasons, for ex: autumn in a forest should have leaves on the ground". Marks: [C] read in the code; [M] from memory, a guess.

## What lies there today

Flat pointed flecks of one shape, strewn over **every** bare ground, deserts and bare rock too, at the same number all year [C: `made/ground.wgsl` `strewn`]: the world's stone's colour on open ground, a floor's brown
under trees. On a pale-stoned world they look like white leaves where no tree stands. They are left off the new grounds; real leaves come in their place, only where something sheds them.

The trees already change with the year, and **the game already knows every wood's leaf colour now**, its autumn between yellow and red by the world [C: `world/src/sky/seasons.rs`, `u_leaves`].

## How many, when, where

| Land | Summer | Autumn | Winter | Spring |
|---|---|---|---|---|
| **Broadleaf wood** | A few, old and brown, in hollows | **Thick: from scattered to the whole ground, the colours of the trees over it**, fresh ones on brown ones | Brown, flat, dark with wet; under the snow | Fewer, grey-brown, half rotted |
| **Mixed wood** | As above, by its share of broad leaves; needles under the rest | | | |
| **Taiga, temperate rain forest** | Needles, all the year; hardly a leaf | | | |
| **Evergreen wood** (gums, laurels, tree ferns: no fir) | A few leaves, all the year | | | |
| **Jungle** | A few large ones, brown, all the year: they rot in weeks | | | |
| **Savanna, dry woods** | They fall in the dry season, not in autumn (in the game in autumn, till its rains are told by the season) | | | |
| **Mediterranean** | Small and leathery under the shrubs, most after the dry summer | | | |
| **Swamp forest, mangrove** | Few, dark, stuck in the mud | More in a swamp forest | | |
| **Meadow, steppe, tundra, desert, beach, rock** | None, but some blown out past a wood's edge | More of those | | |

- **A world with no seasons** has them all the year round, few. **A world where nothing lives has none.** Where plants are of another colour, so are their leaves.
- **They gather**: in hollows, behind stones and at trunks' feet; thinner on rises, on paths, and past the wood's edge.

## How

- **A sheet of leaves**, sixteen for the large ones and sixteen for the small: ovals, lobed ones, pointed ones, narrow ones; a rib and its veins, edges that curl up, some folded, some torn. A second sheet: needles.
- **Laid one by one** by part 10's rule, over stones too, with a little shade under them; hardly any height.
- **Their colour from the wood's leaves now**, each leaf its own: some still as on the tree, most drier and browner, the old ones under them dark.
- **How many** from three things the ground already has: how much of a wood is over the place, how much of it is broad-leaved, the time of year there (the south's autumn is the north's spring).
- **When they lie thick**, the ground under them is the kind "litter", its painting made of the same leaves, so that nothing changes as one becomes the other.
- **Leaves blown about** wait for the weather, as the ground's plan has it (choice 6: water alone moves for now).

## The order

1. The sheet of leaves and a season to choose, in the Texture Viewer: pictures of one ground in four seasons. 2. Litter painted with the same leaves; needles. 3. In the game with M4 and M5: by wood and time of year.
**1 is done, 2026-12-24**, tested and seen in the Texture Viewer: broad leaves and needles over any ground, in four seasons, by how much of a wood is over them, in the colours the world's trees have then; far off
they come to the colour they have near. **Of 2, litter and needles are painted**, but not of the leaves' own sheets. They gather at random yet, not in hollows nor behind stones. **3 is written, 2026-12-24**, not built yet
([part 16](16-into-the-game.md), its fifth piece).

# 22, part 7: built on the new light and the ground

Part of [how plants look](../22-how-plants-look.md). **The owner, 2026-12-24, as they took all five choices: "make sure this plan build on top of the light plan and ground plan".** So this page settles, piece by piece,
what each of the two makes, what the plants take from it, and in what order. Where another page of this plan says otherwise, this one holds. Read that day: [the new light](../15-the-new-light.md) whole; [the ground](../20-the-ground.md)
with its parts 10 to 14, begun on the branch `claude/rust-game-15e4e2` and not merged then. Marks: **[C]** read in the code; [M] a guess.

## The rule

**What the light or the ground already makes, the plants take; what they lack, it is added there, once.** The plants make alone only what is a plant's: its leaves' inside, its bark, the shade within it, its variety, its grass blades.

## What comes from the new light

| The light makes | The plants take it so | So this plan does not |
|---|---|---|
| **`falls`** (L3a): the sun, its shadows, the sky and the lamps at a place, one text for all | Leaves, blades and bark are lit by it, as the land is | Write a light of its own, nor mend one of today's copies |
| **Each material's answer in one place** (L3a): the leaves' is one rule and six copies today | "One scale of light" (PL2) is **one change to that one text**, made after L3a, never in the seven places before | Touch the copies |
| **The switch** `--new-light` and today's look kept behind it | PL2's answer is on the switch's new side only: today's look stays today's, plants too, until the owner's yes at L5 | Move what the light is held against |
| **True amounts, and the curve at the end** (L2a) | Gloss (PL8) is bright light, which only then is kept; plants' colours are judged through that curve, which stays | Correct colours for a curve |
| **Its 16 views**, the woods at noon among them (7), the far trees at dusk (14) | The same views, by the same tool, are the plants' before and after | Make views of its own, but for a heath, a meadow and a jungle after rain |

## What comes from the ground

| The ground makes | The plants take it so | So this plan does not |
|---|---|---|
| **How a texture is painted, shown and chosen** (part 9, T1 to T3): the Texture Viewer, the tools for laying and noise, a scale of colours given by the world, the numbers that check a sheet | Leaf and bark sheets are painted with those tools, shown in that viewer, held to those numbers | Build a painter or a viewer |
| **One leaf's shape and inside** (part 12, `textures/leaf` [C]): six kinds of leaf; at a place, how far out from the rib, how far along, whether on a vein; its fold and curled edge | The live leaf's sheets are painted by **the same rule**: rib, veins, fold, curl | Draw veins a second way |
| **The sheets of fallen leaves and needles** (part 12; the first of its order done in the viewer) | **Not the same sheet as a live leaf's**, as part 3 had it: a fallen leaf is a whole shape with its own outline; a leaf on its twig has its species' outline, and needs only what is inside it, laid along and across | Take 14 MB as shared: the ten layers are the plants' own, the painter is what is shared |
| **The colour of what falls**: from the trees' leaves at that time of year (part 12) | Nothing to do: leaves painted less light on the tree are so on the ground | Set fallen leaves' colours |
| **The layers of the ground in the game** (T4, M4) | The plants' programs read their sheets as the ground reads its own: the same array, the same way of painting them while a world is made, one a beat | Bring another way to keep pictures |
| **One rule for every thing** (G14): a surface's card, a foot whose colour is read from the ground under it, in the ground's paint | **The shade under a plant was to be laid by G14**, from one number a plant; since 2026-12-25 it is laid each frame from the plant's own pictures seen from above (`shade_under.wgsl`). Leaves and barks each get that card: how rough, how they take wet and dust | Paint the ground |
| **"Grass's ground"** (T3's kind, in the game by T4 and M5) | It **is** the low sward under the blades (the owner's third choice, yes): chosen there, laid there where grass grows. The plants bring its colour, their blades' own | Paint a sward |
| **What lies where** (M5): litter under woods and bushes, bare ground under dense crowns | As it is | Lay litter |
| **Gloss and wet** (G6), **the weather's amounts** (G8, G16) | PL8 is G6's rule asked with a leaf's card; rain on leaves comes with G16, by the same card | Make a second gloss, or a wet of its own |

## The order

**PL1 waited for the new light** (the owner's word, 2026-12-24), and began on 2026-12-25 once it had their yes: what row 1 gives the plants moves after L5, with PL7, which goes by what PL1 finds, and so do the propositions of PL2 that lean on its figures.

| When | The light | The ground | The plants |
|---|---|---|---|
| **1. Now** | | Textures shown and chosen (T2, T3, M1 to M3) | **PL1**, the measure, with "Speed". **PL7**, if it says so, before the light's work opens the plants' programs (L2a, L3a) or after it, never during |
| **2. Once the first grounds are chosen** | L1 to L3a | Into the game (T4, M4), then G3 to G5, M5, G14 | **In the editor alone**: PL2's propositions, and the sheets and the first three bushes of PL3, shown on the chosen grounds; then PL4's to PL6's |
| **3. Once L3a is merged** | L3b to L4 | | **PL2 in the game**, on the switch's new side: the glow and the stronger colours as the owner chose |
| **4. L5, before and after** | The owner's yes on the light, plants lit by its rule | | What the owner chose in the editor waits here |
| **5. After L5's yes and G14** | | G6, gloss | **PL2's last part** (leaves painted less light, if chosen), then **PL3, PL4, PL5, PL6 in the game**, a family at a time |
| **6. After G6** | | G8, G9, G16 with the weather | **PL8**, gloss |

- **Why the families wait for L5**: the light is held against today's look within 1 of 255 at every step. Plants that change meanwhile would move what it is held against, and nobody could tell which of the two moved a picture.
- **What it costs in time**: nothing one sees of the plants' new look is in the game before the light's yes, but for PL2 behind the switch. The making does not wait: it is done and chosen in the editor meanwhile. If the light is put
  off, this order is asked of the owner again.
- **The ground's look comes before the light's first step or between two of its steps**, as the light's own page has to hold its pictures: whoever merges ground that changes a view of L1 takes that view again.
- **One writer at a time** in the plants' programs (`made/flora.wgsl`, `shrubs.wgsl`, `herbs.wgsl`, `grass/`) and in the rings' paint. The first are the light's from L2a to L3a; the second is the ground's always.

## What each of the two is asked for

- **The new light**: L3a gives the leaves' answer one place, with room for a leaf's own slope (its sheet's) and its own shade (a number a corner), both nought at first, so that it still changes no pixel. L5's page says that plants are
  in it with PL2's answer.
- **The ground**: G14 takes a plant's cover from above as a number, soft and ragged, never an oval; its card is one a leaf and a bark can have too; T4 leaves the array of layers able to grow by ten, or says what it would cost (14 MB);
  `textures/leaf` moves with T4 where the plants' sheets can use it. **Asked besides [M: to look at]**: fallen leaves are of three kinds by the world's seed; by the species of the wood over them, the leaf underfoot would be the tree's.

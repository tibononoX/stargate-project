# 22, part 3: the design

Part of [how plants look](../22-how-plants-look.md). Six pieces, in the order of what each gives for its price. Marks: **[C]** read in the code; [R], [S], [M] as in [part 2](02-real-plants.md).
Every cost here is a guess: [part 5](05-what-it-costs.md).

## 0. How far the plants go toward the ground's finish

The first choice, and the owner's ([part 6](06-steps-risks-choices.md#the-owners-choices)). Three places to stop:

| | What a plant is | Fits the rules | Price |
|---|---|---|---|
| **A. Flat, but of the same land** | Today's flat shapes; lit, coloured and shaded on the ground's scale (pieces 1 to 3 below) | "Flat, crisp"; the crowns as one mass | Nothing in a frame |
| **B. Quiet detail (recommended)** | A, and each leaf, blade and bark has a little inside it: a rib, a fold's shade, a worn edge, its own tone; lit as one mass still, its small relief seen only near | "Controlled layers of detail", "quiet places"; nothing photographic | One read a leaf's pixel near; a wash if piece 6 pays |
| **C. As fine as the ground** | Every leaf lit by its own veins and curl, with gloss | Breaks "crowns lit as one mass"; nears a photograph; sparkles at one sample a pixel | The most; no way seen to pay for it |

B is the ground's own recipe turned to plants: a few clear shapes over a calm body, the finest grain faint. The gap can also be closed from the other side: the ground's propositions are not chosen yet, and its
rule 7 already says "if it looks busy at 10 m, take away".

## 1. One scale of light and colour

**Nothing is added: what only plants have is taken away or made true.** [C: `world/rules/made/crowns.wgsl` and its copies]

| Today, on plants only | Proposed | Why |
|---|---|---|
| `richer`: every colour a tenth stronger at the end | Gone, or the ground has it too: shown both ways | The ground has none; it is the plainest cause of colours stronger than the land's. It changes no brightness |
| The yellow-green glow on every leaf the sun reaches, from the front too | Only where the sun is behind the leaf, with the light that comes through | A leaf lit from the front gives back its own colour ([part 2](02-real-plants.md), 2) |
| Light through a leaf: 0.45 of the sun's, when one looks toward the sun | Kept; no brighter than the lit side; none through a thick or waxy leaf, a pad, a needle | The same |
| A soft wrap of the sun's light round a leaf | Kept: it is what lights a crown as one mass | The owner's look |
| Blades in two flat steps of tone | The ground's own answer there: its bands, then the blade's own turn over them, as their pixel rule already half does | One meadow, ground and blades |
| A plant's own lightness, 0.82 to 1.16 | Kept, with a hue of its own (piece 3) | |
| What a leaf gives back at the most: as painted, 0.66 for a grey, 0.44 for a pure colour | **Measured first** beside its ground and a real leaf's tenth; then shown lowered by what the figure says, **a proposition of its own** beside the two above | The likely cause of "much brighter" at midday, by the formulas; not known until measured ([part 1](01-the-causes.md), "easy to get wrong") |

**What the first rows mend is how strong the colours are and their lean from blue; by the formulas they take 7 % off a sunlit leaf's brightness, no more.** Only the last row can answer "much brighter than its ground". Lowering what every leaf gives back is no tint by the ground: each plant keeps its own colour under its star, and the ground still takes its colour from its grass. But it moves colours the owner agreed to, and where the grass is lowered its ground follows [M]: so it is shown apart, by a measured figure.

## 2. Shade inside a plant, and where it stands

- **Inside, kept at each corner when the plant is grown.** The grower knows its skeleton: how much of the plant lies between a leaf and the open sky is worked out once, a number a corner, in place of the
  ball's 0.71 at the heart. Bushes, small plants, climbers; a tree's leaves by their place in its crown, where the ball is nearly right already. As dark as real ones: a quarter of the sky's light at the heart
  of a dense bush, by its leaves' number ([part 2](02-real-plants.md), 3).
- **In grass, by its height and thickness.** A blade's foot gets what its sward lets down: tall thick grass nearly none of the sky's light at its foot, a lawn most of it. A sum at each blade's corner, none
  a pixel.
- **On its ground, painted in the kept rings.** Where a bush, a tuft, a trunk or a fallen trunk stands, its ground gets less of the sky's light, by the plant's own cover seen from above: ragged, soft, darkest
  at the stems. **Never an oval**, the owner's rule. It is the sky's light alone: the sun's shadow stays the maps'. This is laid by the same list of things and the same paint as the ground's G14
  ([the ground, part 8](../20-the-ground/08-what-stands-and-what-crosses.md)): **one piece of work, done once**, there or here.
- **Grass's shadow**, which the sun's maps do not hold: the ground under grass is darkened in the same paint, by the sun's height and the sward's thickness. Under tall grass the ground is hardly seen anyway.

## 3. Each plant a little its own, by numbers

No picture is read. [C: a species has two tones, `forms/src/pigment.rs` `Colours::cols`; a plant its own lightness]

- **Sun leaves and shade leaves**: the outer and upper leaves take the lighter, yellower tone, the inner and lower the deeper one, by the same number as the shade inside.
- **A hue of its own** for each plant, a few degrees, by its chance: two bushes of a kind are no longer one colour at two lightnesses. Patches of ground some metres wide lean one way together, so a heath has
  greener and browner places.
- **Worn**: a share of a plant's leaves duller; a few yellowed, eaten or dead, by its age and its place's dryness; the old plant of each kind the most. Dead leaves that stay through winter on the kinds
  that keep them, which the species already say (`held`).
- **The lower side** of a leaf paler and duller where one sees it from under.

## 4. Sheets: what is inside a leaf, a blade, a bark

**The Texture Viewer's way holds for plants.** A sheet is a layer of 512 points a side, cut in sixteen pieces, four bytes a point (a tone, a height told from the outline, two slopes), painted on the card
when a world is made, **its colour given by the world, never by the sheet** ([the ground, part 10](../20-the-ground/10-in-layers.md)).

| Sheet | Its sixteen pieces | Serves |
|---|---|---|
| **Leaf, one rib** | A rib and side veins; fresh to worn: a fold along the rib, a curled edge, a spot, a hole, a dry tip | Most broad leaves of trees, bushes and small plants |
| **Leaf, ribs from the foot** | For lobed and round leaves | Maples and their like, lily pads, creepers |
| **Leaf, veins side by side** | Long strap leaves | Palms, bamboo, reeds, swords, the tall grasses' blades near |
| **Frond** | A pinna with its own small rib, some with spore dots | Ferns, feathers, bracken |
| **Needle and scale** | A ridge, a pale line, a blunt or sharp tip | Conifers, heather, tamarisk |
| **Bark, furrowed** | Long ridges that fork and die out, of many widths | Oaks, pines' lower trunks, thorn bushes |
| **Bark, plated** | Plates and scales that overlap | Pines, spruces, palms' boots |
| **Bark, smooth** | Short cross marks, a few scars | Birch, beech, cherry, young stems |
| **Bark, peeling** | Patches and strips lifting, the fresh bark under | Planes, eucalypts, paperbarks |
| **Bark, stringy** | Long fibres | Cedars, redwoods, dead wood torn open |

- **Ten layers, 14 MB** at 1.4 MB each with their smaller sizes. A world's own seed turns the pieces, so two worlds' oak leaves differ; a species picks its sheet by its leaf's build, which it has already.
- **The leaf sheets are the fallen leaves' sheets.** The ground's plan asks for "a sheet of leaves ... ovals, lobed ones, pointed ones, narrow ones; a rib and its veins, edges that curl up" and a sheet of
  needles (the ground's part 12, "fallen leaves", begun on 2026-12-24 on the branch `claude/rust-game-15e4e2` and not merged that day: no link yet). **Made once and read by both**, the leaf on the bush and the leaf under it are the same leaf:
  nothing ties plants to the ground more cheaply.
- **How a leaf reads it.** A spray's rule already finds, at each pixel, which leaf one is in and where along and across it (`sprayOf`, its `q`): the sheet is read there, once, in the pass that lights, not in
  the depth pass. Its tone goes through a short scale of the plant's own colours: the vein's shade, the body, the worn pale, **one odd leaf in ten or so** (yellowed, eaten), as the ground's scale has its odd
  stone. Its tone also says where the leaf is thin: no light through a rib ([render tricks 22.2](../../render-tricks/14-plants-lit-and-detailed.md)).
- **Its slopes only near.** They turn the light a little while a leaf is over some ten points wide, and fade out under that, as the bark's detail fades today. Far off a leaf is its plain colour: **the sheet's
  mean through its scale must be that colour**, or a ring of another tone shows round the eye. The first thing to test.
- **Bark** is read along and round the stem, which its rule already measures, in place of today's net of cells and its noises. Moss, lichen and the damp at the foot stay rules, on top.
- **Not as sheets**: grass blades near (a crease and a dry tip are sums: piece 5); cactus skins and mushroom caps, which are ribs, spines and spots by rule and looked right up close on 2026-12-23.
- **What it needs of the code** [M: not read]: the plants' programs must be given the ground's array of layers, or one of their own. To be looked at before the first sheet is made.

## 5. Grass near, and where it turns to cards

- **A blade**: a crease down its middle, one half lit and one in shade by how it is turned; its tip dry by its kind's straw; a chance of its own in hue, not in tone alone. All by numbers at its corners and
  one more number across it.
- **The low sward under the blades.** 512 tufts a patch can never be a meadow's thousands of blades a square metre. What fills a real one is the short growth and thatch under the tall blades. The ground's kind for
  it ("grass's ground", whose propositions show fibres and tufts in relief) is that sward, in its grass's own colour: with it, the blades stand in something. This meets the rule "what is still drawn
  is not painted as well", as moss under 2 cm did: **an owner's choice** ([part 6](06-steps-risks-choices.md#the-owners-choices)).
- **The cards**: their pictures are painted by the game from each kind's numbers, so they take the same crease, dry tips and heads as the blades; **their cover is kept through their smaller sizes**
  ([render tricks 22.5](../../render-tricks/14-plants-lit-and-detailed.md)), so thin blades no longer go and clumps no longer swell to blots.
- **The turn from blades to cards**: the last blades thin out as the first cards thicken, over some metres, each by a chance of its own, and both have one mean tone there, measured as the far grass's is today.

## 6. What may pay for it: the outline kept, not worked out

Today each pixel of each spray card runs a loop over its leaves to know if it is in one, in the depth pass, in the lit pass and in the sun's maps [C: `sprayOf`]. The same answer can be kept: a small picture of
each species' spray that holds the distance to the nearest edge, which leaf, and where in it. One read in place of the loop; sixteen sprays a layer, so two layers a world for trees and bushes.

- It changes nothing one sees, if it is right; a spray's sharp tips come out a little rounder ([render tricks 22.3](../../render-tricks/14-plants-lit-and-detailed.md)).
- **It is only worth doing if a measure says so**: what the loop costs today is not known. The first step measures it.
- With it, card corners may be cut closer to their leaves, so fewer empty pixels are tried at all [M].

## What the new light does of this, and what waits for it

- **By itself, nothing one sees.** Its step L3a moves each material's answer to one place and is held to change no pixel by more than 1 of 255 ([the new light](../15-the-new-light.md)).
- **It makes piece 1 one change in place of seven**: the leaves' answer is one rule and six copies of it today (`crowns.wgsl`; the copies in `made/flora.wgsl` twice, `afar`, `dots`, `specked`, `strewn`), written by a translator. Piece 1 can be
  shown now in the Nature Viewer and go in the game through that translator's own tool, or wait for L3a. Recommended: shown now; in the game with L3a if L3a is near, before it if not.
- **Gloss waits** for the new light and for the ground's own gloss (G6): a sheen is bright light, which the scene keeps only once it is in true amounts, and the two should be one rule.
- **The curve at the end** keeps a bright green strong. It stays, by the owner's choice of 2026-12-23; piece 1 takes away what was added before it.

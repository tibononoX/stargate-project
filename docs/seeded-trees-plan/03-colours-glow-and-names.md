# 03. Their colours, their lights, their names

Part of [the seeded trees plan](../SEEDED_TREES_PLAN.md). The owner, 2026-12-16: trees coloured as in the 2D game, by their planet's air and climate ("violet/red
trees"); some with glowing lights, as some of its alien biomes; a name for each species, for scanning later. Marks as in [part 02](02-what-a-world-does-to-its-trees.md).

## Colours

**The world's own, as now.** The owner's rule (2026-12-05, `plantColor`): violet under red dwarfs, red and wine under orange stars, green near the Sun's, olive-brown
under hotter ones; darker in dim light, paler and warmer in strong. Science doesn't settle it: models disagree on whether leaves take in the light there is
most of ([Lehmer 2021](https://www.frontiersin.org/articles/10.3389/fspas.2021.689441/full)) or shun it for a steady supply ([Arp 2020](https://arxiv.org/pdf/1912.12281)), and near-black is as
likely as violet under a red dwarf ([Kiang, to the press](https://www.nature.com/news/2007/070409/full/news070409-7.html)). Ours is one defensible answer: it stays. Play in 3D has it already,
the same for every tree of a world (`canopy.ts` `leavesNow`).

What models do agree on: round a red star the light to catch is red and beyond it, round a hot one blue; nobody's says what is left for the eye. Our green plants themselves take in most of the green
(Lehmer, read): leaf colours are what little is left over, so small changes of pigment show a lot. That is why species of one world may differ in shade, hardly in family.

**New: each species its own within it.** One family of hues a world, its species up to 12° of hue and 8 in 100 of lightness apart (J), and a few that stand out for a reason.
Drawn for six stars, eight species each (`colours.png` with the trial): violet, wine, brick red, olive, green, ochre worlds, each at one glance one world.

| What | Where | How it shifts | Of its species |
|---|---|---|---|
| Blue-grey wax | Dry, high, sunny; flares or no ozone | A grey-blue veil laid over its colour, nearly half of it (never its hue turned to the blue: that made pink trees under a hot star) | 3 in 10 there |
| Silver hairs | Hot desert, strong light alone | Near grey, much paler (a desert shrub's takes in 29 % of the light for 81) | 2 in 10 |
| By how wet it is | Each place | Dry: light or blue-grey, small, hairy leaves. Wet: mid to dark, large, glossy (22 traits at 92 places in China, [Wang 2022](https://doi.org/10.1111/1365-2745.13873), M; a plant's family counts for more than its climate) | All, a lean not a law |
| Dark shade leaves | Under a closed roof | Darker | Most |
| Pale leaves | Poor soil | To the yellow, paler (known, no figure found) | 2 in 10 |
| Young leaves of another colour | Warm and wet all year | Its shoots' ends, some weeks: red, else pale to white | Red: 1 in 3 in Panama and [Yunnan](https://www.frontiersin.org/articles/10.3389/fpls.2020.00083/full), half in a wood of Uganda; pale: 1 in 3 (M, *q*) |
| Red autumn, else yellow | Cold winters, bright autumns | The whole crown | 1 to 3 in 10 ([by continent](https://epub.ub.uni-muenchen.de/90389/), M) |
| Bronze in winter | Cold and sunny, conifers | To red-brown | 1 in 4 |
| Another colour all year (our purple beeches) | Anywhere | The whole crown, red or purple on a green world | 1 or 2 in 100: wild ones are rare, gardens chose ours; they catch less light (a purple plum makes perhaps a third less, *q*) |

- **The air**: no ozone or much flaring, more wax, hairs and red screens; methane's haze, as a star 500 to 1,000 K cooler (J). Carbon dioxide: no effect on colour found.
- **Bark** owes nothing to the star: pale against a winter sun, thick and dark where grass burns, peeling in the wet. **Flowers** must show against their leaves.
- **Autumn** is a leaf's pigment taken back, the yellow under it left: gold or red on a violet world as on a green one, a strong sight there.
- **The star's own light counts once**: Play in 3D already lights the land in its star's colour, so a leaf's colour is set as under white light, or a red dwarf's trees would be reddened twice. To check in phase 2.
- **Never**: a rainbow on one world; pure blue or cyan leaves; white crowns; neon; pale leaves under a dim star.
- **The same at every distance** (the owner's rule): a species' tint goes through its model, its pictures, its dot and the painted woods, as each kind's does now.

## Lights

What really glows: fungi on rotting wood (green, 520 to 530 nm), some mushrooms by their own clock at night, fireflies that flash together over a whole mangrove, glow-worms'
lures, and plants given a fungus's genes, seen without waiting for the eye to adapt ([petunias, 2024](https://pmc.ncbi.nlm.nih.gov/articles/PMC10927554/)). So a glowing tree is possible life.

- **Where**: flowers and fruit (they call at night, as scent does), hanging lures, the rotting foot and roots, wounds. Never all its bark nor every leaf.
- **When**: from dusk, strongest early in the night, flowers in their season, fungi in the wet; each at its own moment, never a flicker (`glowSteps`, as the 2D game).
- **How bright**: as moonlight on its own ground. A wood that gave a thousandth of what it makes would light its floor like a full moon; daylight would
  take fifty times all it makes. No lamps, no hard shadows over a valley.
- **Colour**: green, blue-green, yellow-green; red or violet only on an alien world, in its one hue (`alienPigment`'s world).
- **Where likely**: long nights, fog, closed roofs; the twilight belt of a world that doesn't turn. Dry, open, moonlit lands: hardly. Most worlds none, some one or two
  species (J); the alien families always, as their plan says ([flora/19](../flora/19-alien-life.md)).

To build: a tree's glowing parts marked in its model and kept in its far pictures, so that a lit grove shows from afar (which channel is free there: phase 5 finds out), their bloom by the
game's own (`glBloom`), their light on the ground near by the lamps' shared block. What the eye does with faint light (it loses colours) is the night sky's plan.

## Names

Each species gets two, both true of it, from the seed alone, nothing stored:
- **Scientific**: an invented genus, then what sets it most apart from the world's others, in Latin: *Avelora cuprea*, *Lormissa glauca*, *Kelvara argentea*. Kin of one
  world share a genus. The genus's ending tells its form: -ora broad, -issa a spire, -anda a giant, -ella small, -ara flat-topped, -ena of wet ground, -essa slender. All end
  in -a, so the second word never needs to agree otherwise (and Latin's trees are feminine anyway).
- **Plain**, for reading at a glance: Copper broadwood, Blue-grey spire, Silver umbrella, Weeping broadwood, Nightglow giant, Black stiltwood.
- **Never two alike on a world**: species named in a fixed order; a name taken, its next strongest trait, then its place, then its world's name. Never a number.
- **Words**: some ten each for form, bark, leaf, colour, place, glow, in English and Latin (first lists made). Every genus and pair written out once and checked
  against real plants (2 of 80 tried were real ones) and rude words in several languages, *before* players see any.
- **Frozen once players have scanned one**: another word list, or another rule of growth, would rename or change what they found. So a species carries the version it was made by.

What others do: No Man's Sky, near-Latin two-word names players may change; Starfield, labels of use ("Flocking Ankylosaurus Grazer"), blamed for like plants under unlike names;
Elite Dangerous, genus, species and a colour set by its star. Ours should read like the second and sound like the first.

The scanning itself is in the [backlog](../backlog/03-the-3d-game.md) ("Scanning what lives").

(Every other family, and the stones, since 2027-01-01: [the names](../rust-plan/35-the-first-loop/09-names.md).)

## As built (phase 2, 2026-12-16)

**Colours** (`trees/pigment.ts`): the world's pigment by `inPigment`, as the game's woods (`canopy.ts` `leavesNow`). On seven worlds the hue is the same; the game's is darker by a steady 0.80, 0.88 and 0.89 of
red, green and blue, for phase 4 to settle. Two things learned:
- A *pale* green carried over channel by channel comes out hot pink under a red dwarf. A pale leaf is pigment and straw: only its pigment changes. The purer a colour, the darker it is held.
- The wax, the silver hairs, the red beech's red, dead leaves held all winter, red or pale young leaves are in; poor soil, bronze conifers and the methane haze are not yet.

The tool lights its trees in white. Whether a star's own light reddens them twice is seen in Play in 3D alone: phase 4.

**Names** (`trees/names.ts`): 88 stems, 7 endings. Each stem with each ending was looked up in the index of real genera (GBIF): 11 of 770 were real (*Ambrella*, *Wendella*, *Weldena*...), their stems left out,
with a few plain English words. No rude word of some twelve languages was found in any, by a list of some hundred roots; no speaker of those languages has read them. The Latin is of well-known plants'
second names, not checked by a Latinist. **Kin share a genus**: one form and one make of leaf. A world's species are named in their order, twelve at a time in the tool; a whole world's at once in phase 4.

**Bark** (`trees/bark.ts`, painted by `glTrees.ts` BARK_GLSL): six kinds, how likely each is by the place: ridged (most mild woods), plated (dry), corky (where it burns: over half the species at 28 % oxygen), paper
(cold winters, white, dashes across), shedding (warm: round patches of cream, green or orange under it), smooth (warm and wet). Within a kind each species its own colour, depth, width, length of ridge. Painted in 3D
along the wood; where the wood turns fast, at a root's shoulder, the ridges fade, or they swirled round it (no marbling: the owner's). The odds are our judgement, led by parts 01 and 02.

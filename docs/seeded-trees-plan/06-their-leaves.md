# 06. Their leaves

Part of [the seeded trees plan](../SEEDED_TREES_PLAN.md). The owner, 2026-12-16: "work out how the leaves should be influenced by the same parameters as the trees, because right now the leaves looks
bad and all over the place, maybe leaves would get bigger if they need more oxygen or if it's humid". Researched that day by an agent, built the same day (`trees/foliage.ts`, its figures from
here). **M** measured, **P** worked out from physics, **J** our judgement; *q*: seen quoted only.

## What they follow

- **Not oxygen.** A leaf makes its own by day, and takes in hundreds of times what it uses at night (P). Weeds in thin oxygen had thicker leaves with more pores, small ones only at a tenth of ours
  ([Ramonell](https://agris.fao.org/search/es/records/65dfcc317c7033e84beef731), M *q*); over our 21 %, nothing found.
- **Wet, half right**: rain against what the air dries up, and only where it is warm. Cold wet lands have small leaves.

| | Its leaves | |
|---|---|---|
| **Rain over drying** | Length as its power 0.55; much scatter from species to species | M, [Peppe 2011](https://www.droyer.wescreates.wesleyan.edu/Peppe_et_al_2011.pdf); the power J |
| **Warmth** | Longer; smooth-edged: 41 % of species + 2.84 a degree over 13 °C, so cold lands' are toothed, hot ones' smooth | M, Peppe; [Wright 2017](https://ri.conicet.gov.ar/handle/11336/34061) *q* |
| **Night frost** | Kept leaves no wider than 5, 8, 14 cm at 0.63, 1, 1.7 times our air's density | P |
| **Dry heat** | Narrow: 8 °C over an air of 38 with 14 cm in a breeze, with 4 in still air | P, after [tealeaves](https://pmc.ncbi.nlm.nih.gov/articles/PMC6899345) |
| **Wind** | Smaller, shorter stalks, thicker | M *q*; how much J |
| **Light** | Thin and level in the dim, thick and steep in the bright: three times the weight from 1 to 50 mol/m² a day | M, [Poorter](https://www.cef-cfr.ca/uploads/Membres/Poorter10.pdf) |
| **CO₂** | Size and shape hardly change | M, [Royer](https://www.droyer.wescreates.wesleyan.edu/Royer_2012_PSP18_leaf-climate_review.pdf) |
| **Gravity** | A little smaller (power -0.2); their ends sink as much more as it is heavier | P; [stalks](https://pmc.ncbi.nlm.nih.gov/articles/PMC8632552/) M |
| **Poor soil** | Smaller, however wet | M, Royer; how much J |
| **The tree's height** | Longest 19 m over its height: 39 cm at 50 m; the tallest of all have 10 to 20 cm only | M, [Jensen](https://link.aps.org/accepted/10.1103/PhysRevLett.110.018104) |
| **Leaflets** | 28 % of the Amazon's trees; more in the warm | M, [Malhado](https://ForestPlots.net/upload/publication-store/2010/Malhado/Malhado_etal_compound_leaves_GEB2010.pdf) |
| **How many** | 2 to 8 m² over each of ground; fewest in the dry, the cold, the dim | M, [Panama](https://pmc.ncbi.nlm.nih.gov/articles/PMC4246798/) |
| **Place in the crown** | 18 to 30° off level low down, up to 55° in the sun at the top | M, [five species](https://www.mdpi.com/1999-4907/10/3/265) |

What the function gives (`leafWays`), the mean of a place; species differ from it by half to double (J):

| | Long | Width over length | Toothed, lobed, leaflets, % | Leaf over ground | Steep on top |
|---|---|---|---|---|---|
| Mild wood | 8 cm | 0.54 | 80, 13, 13 | 6 | 50° |
| Wet tropics | 14 | 0.41 | 22, 3, 28 | 6 | 50° |
| Savanna | 6 | 0.31 | 25, 3, 35 | 3.1 | 60° |
| Cold windy coast | 4 | 0.57 | 91, 17, 9 | 5.1 | 45° |
| 1.9 g, air 1.7 times ours | 8, their ends sinking twice as far | 0.52 | 74, 11, 14 | 6 | 50° |
| Red dwarf, a fifth of our light | 11.5 | 0.52 | 47, 3, 14 | 2.8, level, sparse | 30° |

## How they are drawn

**Why the first ones looked bad**: a card's nine leaves lay over each other and read as one giant leaf; a bigger card had bigger leaves, to half a metre; each card was turned at random.

- **A card is a spray**: a twig, its leaves in pairs and one at its end, each apart from the next. A bigger card bears more of them. Each is at most twice its length in life (real ones: a crown all
  gaps, or too dear).
- **A leaf's shape is numbers** (`LeafShape`, glTrees.ts GROWN_GLSL): its width, where widest, lobes, teeth, a drip tip, leaflets. No list of leaves: any species its own. A program apart, so Play in 3D's is
  untouched till they enter it.
- **Laid as on a tree**: on the last shoots and their short side twigs; in flat sprays, level low down and inside, steeper on top; one in three hung outwards, so a crown is full seen level and from beneath.
- **Lit by masses**: every bough bearing a sixteenth of its leaves is one heap, round, its own tone, dark under; a crown then has 12 to 30 of them, not a thousand leaves of noise.
- **A twig covers as much of a pixel as it does**, near and far (`twigCover`, alpha to coverage). All or nothing, it hopped at the least move of the eye, and widened to be seen, hundreds of them made a
  solid brown patch of the far pictures in winter (the owner saw both, the same day). The far pictures are drawn four times finer each way, then averaged, so that thin boughs are whole lines.
- **Nothing is left out of a simpler level, or it floats.** Each bough starts on the wood *as it is drawn* there, not where it grew; one too thin for a tube is one flat card, as thick as it is, its twigs
  leaving from that (`layWood`; the owner saw floating boughs, then spikes where twigs had been stretched to reach them). A test holds it at every level.

Cost, roughly (another game was open on the same card): nine grown oaks from right beneath, 4.8 ms against our nine's 4.0; from 45 m the same. To be measured alone. One tree's far pictures take some 40 ms of the card, once.

**Left for phase 3**: rosettes at a shoot's end, for big leaves; sickles hanging in dry woods (the numbers allow them, no rule asks for them yet); shine on thick ones.
**Not settled**: how many species are lobed, what wind does to size, leaves under a sun that never moves: no figure found.

# 01. Trees from a seed: the rules, the figures, the sources

Part of [the seeded trees plan](../SEEDED_TREES_PLAN.md). Gathered 2026-12-16 by three research agents and a trial. **Read**: the page or paper was opened;
*quoted*: seen only through a search or another paper. No mark: our own reckoning. What makes a plant's form in general is in
[flora/03](../flora/03-why-plants-look-so.md).

## Growing a tree, season by season

After Palubicki and others, [Self-organizing tree models for image synthesis](https://wp.faculty.wmi.amu.edu.pl/Self-organizing_tree_models_for_image_synthesis.pdf)
(2009, read). A tree is a list of short lengths of wood (some 1/34 of its height), each with its buds.

1. **Room.** Points strewn through its outline. Each bud sees those within some 4 lengths, in a cone about its own way; each point belongs to the nearest bud
   that sees it; those within 2 lengths of wood are used up. A bud that sees none rests.
2. **Vigour.** Every bud that can grow counts 1; summed down to the foot, times 1.6 to 2.4, then shared back up: at a fork the leader gets
   `v·λ·Qm / (λ·Qm + (1 − λ)·Ql)`, the side the rest. **λ is the gene of form**: 0.46 spreads, 0.54 keeps one trunk; a small change goes far.
3. **Shoots.** A bud with vigour v grows that many lengths (whole ones, at most 5), each turned to its free room, up or down by its species, and a little at random.
4. **Shade.** Each shoot's end shades a widening pyramid of cells under it (0.2, then 1.7 times less each cell down, 5 deep).
5. **Shedding.** A side bough over two seasons old whose ends have on average less light than its species bears (0.1 to 0.34) dies, whole.
6. **Wood.** From the ends down, each length's radius to the power n is the sum of those it carries, n 2.3 (measured: 1.8 to 2.3, [Eloy](https://arxiv.org/pdf/1105.2591),
   read); then all scaled so that the foot is as thick as its height asks.

**What the trial taught.** Shedding by free room alone killed every column tree: a bough that has filled its place sees none and is not starved; shade is
the right judge. One-trunked trees need their own leader left out of the shade, and their side buds sure of one length a season. A flat crown over a narrow neck
starves unless λ is low (0.46 to 0.48) and vigour high (2.4). Whorled conifers never came right.

Buds: one at a time, 137.5° round from the last; or in pairs, a quarter turn each; or 3 to 7 in a ring at each year's end. Side buds leave at 30 to 90°.
To add: boughs sinking under their weight (turn as weight times reach over radius to the fourth, part of it kept for good); limbs that broke and grew a small
crown again, what gives old trees their faces ([Tomlinson](https://harvardforest1.fas.harvard.edu/publications/pdfs/Tomlinson_AmScientist_1983.pdf), read).

### The other ways, and why not

| Way | For | Against |
|---|---|---|
| Recipes by level ([Weber and Penn 1995](https://courses.cs.duke.edu/cps124/fall01/resources/p119-weber.pdf), read); what our makers are | Quick, obeys, reaches conifers and palms | The seed only jitters the recipe: today's weakness. Kept for conifers and palms |
| Room alone ([Runions 2007](https://algorithmicbotany.org/papers/colonization.egwnp2007.pdf), *quoted*) | Fills any outline | No buds, no order in its branching; our step 1 borrows its points |
| L-systems, fixed forks | Small | Every fork alike |
| Ready-made branches put together ([Makowski 2019](https://history.siggraph.org/?p=100192), *quoted*; [Garifullin 2021](https://ceur-ws.org/Vol-3027/paper9.pdf), read: a new tree in 3 to 5 ms) | Quickest, least memory | Repeats show; joints to hide. The thing to try if every near tree is to be unique |
| Learned ([2025](https://arxiv.org/html/2502.04762v1), read) | | 79 million numbers: no browser |
| On the graphics card ([Kuth 2025](https://gpuopen.com/download/Real-Time_GPU_Tree_Generation.pdf), *quoted*: a scene in 3.1 ms) | Every tree unique | Needs what WebGL2 hasn't |

Licences: the method is published and was written here from its description. One free tool's code (a Blender add-on's) is GPL: never to be copied.

## What goes with what

D the trunk's thickness at chest height, cm; H height, m. The marks: **M** measured, **T** a strong tendency, **W** weak.

| Given | Then | |
|---|---|---|
| D, broadleaf | H ≈ 17.8·(D/30)^0.56, crown's width ≈ 6.4·(D/30)^0.65 m | M, [Jucker 2025](https://pmc.ncbi.nlm.nih.gov/articles/PMC12106748/), [exponents](https://www.frontiersin.org/articles/10.3389/ffgc.2022.1084480/full), read |
| D, conifer | H ≈ 17.3·(D/30)^0.66, width ≈ 5.3·(D/30)^0.71 m | The same |
| How open its land is | At D 30: H 11.5 m where trees cover under a fifth, 21.4 where over four fifths; width over height 0.77, then 0.36 | M, Jucker 2025 |
| Dry months | 6 % lower for each | M, the tropics, [Feldpausch 2011](https://eprints.whiterose.ac.uk/43561/2/Feldpausch_2011_Height%20diameter%20allometry%20tropical%20forest%20trees.pdf), read |
| Gravity g | At one height, D goes as √g; the tallest as 1/∛g (the `tall` of `forms.ts`) | Reckoned |
| Leaf's area | Ten times the leaf, 2.1 times the twig's thickness; long leaves, few twigs far apart | M, [59 species](https://pmc.ncbi.nlm.nih.gov/articles/PMC2803375), [55](https://pmc.ncbi.nlm.nih.gov/articles/PMC6153482), read |
| Warmth | 2.8 more species in a hundred with smooth-edged leaves for each °C | M for whole floras, [Peppe 2011](https://www.droyer.wescreates.wesleyan.edu/Peppe_et_al_2011.pdf), read |
| Leaves shed or kept | Toothed: 57 in a hundred of those that shed, 22 of those that keep; kept leaves thicker | M, [Royer 2012](https://www.droyer.wescreates.wesleyan.edu/Royer_2012_PSP18_leaf-climate_review.pdf), read |
| Bears shade | Crown deep (redcedar 74 % of its height, hemlock 64), else high and short (cherry 28) | T, [one stand](https://bio.libretexts.org/Bookshelves/Botany/Forest_Measurements_-_An_Applied_Approach_(DeYoung)/05%3A_Stand_Characteristics/05.3%3A_Live_Crown_Ratio), read |
| Grass fires each year | Bark mm ≈ 1.3·D^0.73, up to twice that in Brazil; a rainforest's 0.4 mm a cm of trunk | M, [Dantas 2013](https://www.uv.es/jgpausas/papers/Dantas-Pausas-2013-JEcol_lanky-corky-savannas.pdf), [Pausas 2015](https://www.uv.es/jgpausas/papers/Pausas-2015-FunctEcol_Bark-thickness.pdf), read |
| Bark | Smooth in closed woods, cracked in open ones and with age | T, [review](https://real.mtak.hu/235596/1/Zolt-n_et_al-2026-The_Botanical_Review.pdf), read |
| Thorns | Dry, rich, browsed land; hardly any in evergreen forest | M, [southern Africa](https://pmc.ncbi.nlm.nih.gov/articles/PMC5035896), read |
| Plank roots | Tall tropical trees on poor, acid soil; never where it freezes | T, [847 species](https://meetingorganizer.copernicus.org/EGU25/EGU25-4326.html), an abstract |
| Wind | Narrower crowns, shorter and thicker trunks | M, Jucker 2025; how much, not found |

**One species' own trees**: height for a trunk ±23 % (Feldpausch); a crown's middle off its trunk by some 0.4 of its radius
([one study](https://annforsci.biomedcentral.com/articles/10.1007/s13595-018-0783-x/tables/2), *quoted*). Proposed: 16 to 20 % in height, 20 to 25 % in width, the
taller the narrower. Wider and it is another species.

**Never together**: big leaves on fine dense twigs; a trunk too thin for its height at its world's pull; trees over 30 m where it dries more than it rains,
but by a river; big leaves where it freezes or bakes; thin bark where grass burns; an umbrella crown in a closed wood, but for the giants over it; plank
roots in the cold; a wide level crown on the windiest ridge; a tree of deep shade with a tuft on top, but for palms.

**Not true, or not shown**: that a low sun makes trees pointed; that browsers made the flat thorn tree; that bark's colour follows climate (white bark does
spare trunks the winter sun, [aspens](https://journalhosting.ucalgary.ca/index.php/arctic/article/view/63671), read).

Not found: a table of branch angles by species; how many of a world's trees shed by its climate, as one number. To fit our own curves, the tree measurements
of [Tallo](https://zenodo.org/records/6637599) are free to fetch: not fetched, the owner's to allow.

## How others vary their trees

- **No Man's Sky** picks one part from each list of parts, the same choice for a whole planet ([modders' guide](https://stepmodifications.org/wiki/NMS:Reference_Guides/DESCRIPTOR_Files),
  read): planets differ, a planet's trees don't. Blamed for worlds that differ without seeming to ([Vice](https://www.vice.com/en/article/no-mans-sky-review/), read).
  They judged theirs in sheets of many at once ([Kill Screen](https://killscreen.com/how-no-mans-sky-paints-18-quintillion-worlds-algorithmic-brush), read): the tool's twelve.
- **SpeedTree**'s manual: small changes of length and angle are enough; large ones are no longer the species ([manual](https://docs.unity.com/en-us/speedtree-modeler/10/randomization), read).
- **Firewatch** stood a whole forest on 23 trees, placed by hand ([interview](https://gamedeveloper.com/design/environmental-artist-jane-ng-only-made-23-unique-trees-for-i-firewatch-i-), read).
- **Ghost of Tsushima** kept few plants a place, so that places stay in mind ([Sucker Punch](https://blog.playstation.com/2020/07/09/crafting-the-world-of-tsushima/), read).
- **What people notice**: size, height and leaves; hardly how branches curve ([a study](https://stars.library.ucf.edu/scopus2000/395), its abstract). One odd tree
  repeated gives a wood away first. No study says how many different trees are enough.
- **Far pictures**: a tree turned, mirrored, stretched or leant can use its model's pictures, the eye's way turned the same; one bent, or with boughs hidden, can't.

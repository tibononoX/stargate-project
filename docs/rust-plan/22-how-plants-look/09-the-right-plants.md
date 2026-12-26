# 09. The right plants in each biome

Part of [How plants look](../22-how-plants-look.md). The owner, 2026-12-26: "make sure appropriate kind of plants a set in respective biomes, have Doc - Research and plans do a quick check for you if needed", then, once it was
there: "Yeah fix all issues the check found". The check was read in the code by Doc - Research and plans the same day; what it found is below, each with what was done. **[R]** held in our docs already, **[S]** a search's
summary, its page not opened, **[M]** from memory. "Winter" is the coldest season's mean, "summer" the warmest's, as the rules have them. A limit written as "from 6 to 2 °C" fades between the two.

A kind is grown by the Rust rules (`rust/world/src/numbers/`) and stood by the card's (`rust/world/rules/`): both say the same.

| | Where | What was wrong | The real fact | Now |
|---|---|---|---|---|
| 1 | Taiga, woods | Pines as good as missing: they wanted less rain than a wood has | Pine is 47 % of Finland's forest, on dry and poor soils [S1]; some 1 in 10 of our taigas asked [R: docs/biomes-plan/08] | On the drier side of a wood, the more on its ridges (`kinds.rs` `conifer`, `coniferOf`) |
| 2 | Woods with hard winters | Ivy carpets under winters of −15 | None found under a winter of −2 °C [S2], [R: F220] | Gone from 0 to −2 °C, on the ground and at the gate; what sheds its leaves bears any winter (`creeping.rs` `least`) |
| 3 | Jungle | A closed floor of a mild wood's ivy | Herbs cover some 4 % of such a floor [S3] | In its gaps alone, a sixth of the ground at the most, and a big leaf's or a twiner's, never the ivy (`creepPlaces.wgsl`) |
| 4 | Steppe | A mild wood's holly, rhododendron or elder | Hawthorn, pea shrub, spiraea in the hollows [S4] | Bushes of its own: hedge, briar, broom, grey shrub (`shrubs/homes.rs`) |
| 5 | Tundra | Bushes to 4.5 m where the summer is under 8 °C | By July's mean: nothing woody under 3 °C, 15 cm at 5 to 7, 40 cm at 7 to 9, two metres to 12 [S5], [R: S142] | No bush higher than its summer lets it, anywhere (`bushTop_`) |
| 6 | Beaches and bogs past the tree line | A fifth of their trees left | Trees end where the growing season is under some 6.4 °C [R: S115] | None |
| 7 | Cold desert | Creosote bush and ocotillo | They bear some −16 and −12 °C at their coldest hour [S6], [S7]; cold deserts have sagebrush, saltbush, saxaul [R: F84] | Bushes of its own; neither of the two under a winter of −3 and 1 °C |
| 8 | Oases, warm beaches | Palms under winters of −1 | They need over some 2 °C, 5 by an older reading [S8] | From 6 to 2 °C of winter; then poplar or pine |
| 9 | Hot desert | Columns under winters of −5 | A saguaro dies of a day at −6 to −8 °C [R: F172], its coldest hours some 13 under the season's mean | From 6 to 4 °C of winter; woolly ones to 1 and −1 (`columnKept_`) |
| 10 | Mediterranean | Olives under winters of −3 | January over 2 °C [S9]; hurt at −6 [S10] | From 4 to 2 °C; then the holm oak |
| 11 | Savanna | Baobabs whatever the winter | "Never in wet forest or frost" [R: docs/flora/08] | From 14 to 10 °C [M]; and seen at last: the world's sums never came upon one, so none was made and its places stood empty |
| 12 | Everywhere | One load of climbers for all the trees of a kind, those in the cold too | As 2 | Each tree carries less where its own winter is too cold for its own kind's climbers (`Climber::bears`, `treeCold_`, `Standing::cold`); none is green all year where its kind's place has a hard winter |
| 13 | Cool cloud forest | Neither rosettes nor hanging moss under 14 °C of mean | Perched plants go up to 4,000 m in Bolivia [S11] | By the winter: over 6 °C rosettes and moss, over 9 aerial roots too |
| 14 | Mild rainforest | Aerial roots under winters of 4 °C | Strangling figs end where it hardly freezes [S12] | The same line |
| 15 | Rainforest with no winter | Firs and spruces 9 in 10 | Kauri and podocarps do it, firs do not [M] | Half of it laurels and tree ferns over 9 to 12 °C of winter |
| 16 | Lands with no seasons | All flowers for two months, then none | | Some three in ten always open where neither warmth nor rain hardly changes (`TreePlace::steady`) |
| 17 | Swamp forest | A swamp cypress without its knees | [R: F114] | Knees on its wet ground, but in the hottest swamps |
| 18 | A desert's green ribbons | A cool wet land's willow and dogwood | Tamarisk [R: biomes-plan/08] | Tamarisk over 14 °C of mean, willow and dogwood under |
| 19 | Savanna | Hart's tongue fern | A fern of damp shaded banks [S13] | None |
| 20 | Tussock moor | Dwarf pine and krummholz, with no wood near | | Tree heath, broom, willow; heather, hebe and mats under them |
| 21 | Tree line, taiga's edge | The dwarf pine a tall pine at a third of its height: a flat roof on a bare stem a finger thick, its crown floating from afar | The thicket at the tree line, [R: docs/flora/06] | Three or four stout stems from one foot, leafy from the ground, broader than high (`species.rs` `pine`) |

**Snow on what grows** (the owner, 2026-12-26, before a picture of a taiga: "Vegetation is missing a snowy vibe on them here, does vegetation ignores its environment's snow?"). It did: the ground, the stones and the dead wood alone had it. Now every tree, bush and small plant wears
the season's snow on what of it faces the sky, in clumps, its underside left dark, by one rule near, in its pictures and as a far dot (`draw/shaders/snowed.wgsl`). It comes and goes with the snow of the ground under it: the small plants knew theirs, each tree is told from which season on
it lies where it stands (`snowTold_`, `Standing::snow`), and a wood whitens tree by tree. And grass that turned in autumn stays straw through the winter: it was greener under the snow than before it (`sky/seasons.rs` `grown`). Cushions, mosses and
lichens go under the snow, an uprooted tree's mound and its pit wear the ground's own white. Looked at in an open copy: the taiga of world 3000 walked in winter and in summer, winter woods, the overgrown gate. Not done: a blade of grass that stands
out of the snow has none on it; its cost, timed the same day: 0.4 ms in a taiga under snow, 0.2 in a wood, nothing in a jungle.

**Read, and right as they were**: the low cacti, tree ferns, lianas, bamboo, papyrus, mangroves, giant rosettes, mosses, lichens, the plants of wet ground.

**What the card stands is what is made**: a kind that goes by its winter is asked for as warm and as cool as a cell's valleys and heights too (`trees.rs` `ask`), or its places there would stand empty.

**Counted** over 158 living worlds: of a cold land's conifers some one in four a pine (13 to 50 in a hundred); 32 worlds whose creeping plant is an ivy, 4 of them one that turns crimson and falls, 95 a big-leaved one.

**Known, not mended**: a meadow's and a steppe's straw goes by the time of year, not by how cold the place gets: where the winter is warm they still go to straw, as today's marshes always have (`sky/seasons.rs` `straw_of`; the ground's shader knows a place's swing, the table does not).

**Eight kinds of bush are still the most a world has.** Steppes, cold deserts, green ribbons and moors take one the world has already where they bear it, before one of their own (`Home::kin`).

## Sources

F and S with a number over 100: docs/flora/21-sources.md and docs/terrain/sources.md. The rest, from searches' summaries on 2026-12-26: S1 <https://pmc.ncbi.nlm.nih.gov/articles/PMC2606784/table/tbl6>,
<https://www.fao.org/4/y1997E/y1997e0w.htm>; S2 <https://geusjournals.org/index.php/raekke4/article/download/7000/12870/41733>, <https://research.fs.usda.gov/feis/species-reviews/hedhel>; S3
<https://link.springer.com/article/10.1007/s00442-005-0079-3> or <https://research.fs.usda.gov/treesearch/19014>; S4 <https://eunis.eea.europa.eu/habitats/22616>; S5
<https://catalog.epscor.alaska.edu/dataset/circumpolar-arctic-bioclimate-subzones>; S6 <https://www.fs.usda.gov/wildflowers/plant-of-the-week/fouquieria_splendens.shtml>; S7
<https://eco.confex.com/eco/2007/techprogram/P6459.HTM>; S8 <https://doi.org/10.1038/s41598-018-23147-2>; S9 <https://ideas.repec.org/a/eee/ecomod/v218y2008i1p95-109.html>; S10
<https://dx.doi.org/10.3390/plants11101367>; S11 <https://www.uv.mx/personal/tkromer/files/2011/05/Kromer-et-al.-2005_J-Biogeogr.pdf>; S12 <https://www.wikipedia.org/wiki/Moreton_Bay_Fig>; S13
<https://www.wildlifetrusts.org/node/316>.

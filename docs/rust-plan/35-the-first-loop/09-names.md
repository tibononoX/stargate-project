# 35, part 9: names for all that grows and lies

Part of [35. The first loop](../35-the-first-loop.md): piece 4 of [the reader](03-the-reader.md) (FL4), which needs a name for whatever is under the middle of the view, and [the catalogue](../31-the-maps/11-the-catalogue.md) after it. Asked of World - Plant generator by the owner on 2027-01-01:
"In our newest scanning plans, it requires rocks and vegetation to have a proper generated name, do your research and work on that". **Built the same day.** Marks: **[C]** read in the code; **[1st]** read at its source; [M] my judgement.

## What was there

Trees alone had names, since the web's tree maker ([seeded trees, 03](../../seeded-trees-plan/03-colours-glow-and-names.md#names)): an invented genus and its strongest trait in Latin, the same plainly. The namer was laid out for other families, none of which was in it [C: `forms/src/names/`]. And a tree's name hung on its place in its world's list: a kind put before it could have taken it.

## What real names do

| | The rule | So ours |
|---|---|---|
| **A plant's genus** | A made-up one has the gender its author gives it; one made of several words has its last word's ([the botanical Code, Art. 62](https://www.iapt-taxon.org/nomen/pages/main/art_62.html) [1st]). *-achne*, *-daphne*, *-osma*, *-carpa*, *Orchis*, *Stachys* are feminine there | Every genus is feminine, as the trees' were: an invented stem, then an ending that tells its sort as a botanist's does (*-opteris*, a fern; *-ochloa*, a grass; *-acantha*, thorned). The second word never has to agree otherwise |
| **Its species** | Most often what one notices, where it lives, or whose it is | What sets it most apart, from the numbers it is grown by |
| **A rock** | No Latin. What rock it is, with its colour and its grain before it if need be ([the British survey's scheme](https://www.bgs.ac.uk/bgsrcs/details.html)); a body of it, by a place and its rock in the simplest word, "granite", "gneiss" ([the Stratigraphic Guide](https://stratigraphy.org/guide/litho) [1st]): Shap Granite, Navajo Sandstone | "Torven Granite": an invented place, its rock |
| **Ice** | A mineral, the same wherever it is: the ice of snow and glaciers is ice Ih | "Ice Ih" |

## The names

**Two each**: the learned one, and the plain one, read at a glance.

| Family | Kin, one genus | Learned | Plain |
|---|---|---|---|
| Grasses, sedges, rushes | What it is, warm or cool land's, its heads | *Haskochloa plumosa* | Plumed bunchgrass |
| Bushes, 40 forms | Its form | *Velkacantha erythrocarpa* | Red-berried hedgethorn |
| Small plants, 42 | Its form | *Maernanemone maculata* | Spotted cupflower |
| Mushrooms, 7 | Its form | *Tarnoboleta fusca* | Brown bolete |
| Low cacti, 4 | Its form; a cholla's way of growing | *Gorvocylindra cervicornis* | Staghorn joint cactus |
| Climbers, 8, and what creeps | Its form, one kind on every tree of its world | *Selvohedera cordata* | Heartleaf ivy |
| Stones | Its rock: one body of it a world, however its stones came | Torven Granite | Pink granite river stone |

- **What has no name of its own bears its tree's**: breathing roots, aerial roots, a stump, driftwood, an uprooted foot. "Breathing roots", and under it the mangrove's Latin: true, and a thing to understand.
- **Termites' mounds have none**: what built them is an animal, and the game has no animals yet.
- **The traits are those one sees**: a flower's colour and its markings, berries, spines, a leaf's cut, a blade's width, a giant or a dwarf among its form. Said only past a mark that shows [M]. A colour is one of 21 words, by how strong it is, how bright, and its place round the wheel. A rock's are geologists' (grey, buff, rust-red: no flower's word), its world's own rock by the colour its ground is painted in. What a form always has (a droop, a strap of a leaf) is said last: it tells none from another.
- **Two of a kind of stone alike in colour, rock and how they came have one name**: they are one find.

## What must hold

- **A name read stays.** None hangs on a place in a list: who takes a name first goes by its own seed (`a_name_stays_whatever_is_put_before_it`). No family can touch another's: each has its own endings and its own nouns (`no_family_takes_anothers_names`). Two trees that share a genus and a trait: the one of the lower seed keeps it, the other takes its next trait. So a tree put in whose seed is the lower can take a name from its like: trees share plain nouns, the other families' forms do not.
- What can still change one: its maker (another colour, another leaf) or a word of these lists. While the game is in development, that is free; **from the first reader in players' hands, a word is only ever added**, and the catalogue keeps what was read, as read.
- No genus is a real one: 71 endings with 88 stems, 6,248 of them, each asked of the index of the world's genera (GBIF's backbone, 2027-01-01). Five were: *Ulvella*, *Cormacantha*, *Ulvopteris*, *Silvorchis*, and "Umbrella" [1st]. Never drawn (`names::REAL`). **A new ending is asked of it too.**
- The stems were read for rude words in some twelve languages (2026-12-16). The Latin is by rule and by well-known plants' second names: no Latinist has read it.

## Where it is

`forms/src/names/`: the namer (`mod.rs`), a colour's words (`hues.rs`), a file a family. A world's, all of them by what they are: `Mapped::names()` (`world/src/numbers/names.rs`), some milliseconds, on a job, kept by whoever asks. The reader asks it by what it looks at (`Called`): a tree by its kind, a thing by its number, a grass by its place among its world's, a climber by its seed.
Seen in the Ascended Editor's Nature Viewer, on each family's page; an open copy finds a plant or a stone by it ("find spotted cupflower").

**To add a family**: its own `Family` and its streams, a file with its endings, its nouns and its traits, its line in `numbers/names.rs` and in the two tests' lists; its endings asked of GBIF.

## Left

- **Grounds** (sand, scree, bog, the soils): the reader's step names them too; not asked for yet. Soils have real names by their climate (podzol, chernozem, gley), which the land's own covers would give [M].
- What a plant or a rock is made of, in figures ([the catalogue](../31-the-maps/11-the-catalogue.md), "What the scanning's plan must settle", 4).

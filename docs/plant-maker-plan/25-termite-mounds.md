# Termite mounds made anew

The owner, 2026-12-25: "you can redo the termite mounds fully actually, needs a lot of improvement to them". It takes the place of what part 19 says of
them. Studied that day by a helper (papers, field guides; figures marked ~ are ours, chosen to look like the photographs); drawn first outside the game.

## Why the first ones were poor

Straight sides to a sharp tip (58 % of the foot's width left at half height, a real one some 42 %), ribs that ended at the top as a pyramid's edges,
spires hidden in their hall, one builder a world, a paint that changed no light, no old ones broken, none small in the grass.

## What real ones do

- **A few giants among many knee-high ones**: in Burkina Faso 698 a hectare, mostly small domes and mushrooms, yet the big builders cover 96 % of the
  ground mounds take ([Tiogo](https://link.springer.com/article/10.1007/s00040-008-0998-1), its abstract). Big ones stand 0.5 to 5 a hectare, some 50 m
  apart; two in five are dead ([Grohmann](https://opus.bibliothek.uni-wuerzburg.de/files/4621/Dissertation_CGrohmann.pdf)).
- **Their skin**: ribs, turrets and gullies at 1 m; at 10 cm lobes of mud, each a night's work; at 1 cm packed grains
  ([King](https://arxiv.org/pdf/1703.08067)). Fresh mud is dark and wet, and lies in patches. Round the foot, a skirt of what the rain washed off.
- **Their colour**: the big ones build of subsoil, the small of dark topsoil; no rule of redder or paler was found.
  In the game a mound is its place's bare earth, not its ground as seen: under grass that is half green, and mounds stood olive on orange earth (`earthAt_`,
  `rust/draw/shaders/stones/seated.wgsl`).
- **Another world**: weight hardly limits them (mud is 46 times and more as strong as it need be:
  [Zachariah](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC7403385/)); rain rounds them and widens their skirts; none where it freezes.

## The builders

| Builder | After | Its shape | Height, m |
|---|---|---|---|
| Spire | *Macrotermes michaelseni*, leaning some 19° to the noon sun ([review](https://pmc.ncbi.nlm.nih.gov/articles/PMC7029940)) | A wide hollow cone, a blunt spire out of it; now and then a second | 2 to 3.2 |
| Cathedral | *Macrotermes bellicosus*, 4 to 8 m ([source](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC10331903/)) | Five to eight thin walls out from a core, each its own height and ending in a blunt turret, gullies between | 2.6 to 4.2 |
| Columns | *Nasutitermes triodiae*, to 6 m ([Kakadu](https://kakadu.gov.au/discover/nature/animals/termites/)) | Five to ten blunt columns grown together, bulb on bulb | 2.2 to 3.6 |
| Blade | *Amitermes meridionalis* ([Jacklyn](https://archive.org/stream/biostor-254214/biostor-254214_djvu.txt)) | One thin wall, long north and south, its crest in teeth | 1.8 to 3 |
| Shafts | *Macrotermes subhyalinus* ([Tsavo](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC6339472/)) | A wide low swell, four to seven open shafts with raised rims, one of them a chimney | 1 to 1.8 |
| Dome | *Trinervitermes*, *Cornitermes* ([Brazil](https://www.scielo.br/j/rbcs/a/jKjSG9VXswGWW4fcqpKMTpP/?lang=en)) | Low, lumpy, a few swellings grown into one another | 0.4 to 0.9 |
| Mushroom | *Cubitermes* ([Central Africa](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC6409928/)) | A stout post, one cap over another, two or three together | 0.35 to 0.6 |

A world has one big builder (the first five) and one small (the last two), by its savanna's rain. Of each, four: two grown, a young one, an old one
broken and worn round.

## The steps

| Step | What | State |
|---|---|---|
| M1 | The seven shapes (`forms/src/flora/remains/mounds.rs`), their skins' lobes, gullies and fresh patches in the light (`draw/shaders/remains.wgsl`) | built, 2026-12-25 |
| M2 | The small ones in the savanna's grass, a kind of their own (number 58), some 100 a hectare in groups ~ | next: written, to be put in and counted |
| M3 | An old hill with trees on it: the land's own relief, not a thing | only if the owner asks |

## What M2 needs (read in the code, 2026-12-25)

- **Where they come from**: the small cells' draw of kind 18 keeps nothing in a savanna (`shrubsOf_`, `BUSHES_LOW_[7]`): 58 takes it, and nothing else moves.
  `world/rules/treePlaces.wgsl`: `ofCoverOwn_` gives 58 for 18 in cover 7, behind the world's own block (the tests of today's placing use none); `keptAt` answers
  for 58 **before** its line on `CACTUS_AT_`, which takes every kind from 43 up for a cactus. Groups by a field some 13 m wide; how many, by counting
  (`world/tests/thick.rs` does): some 1,750 draws a hectare, so one in 17.
- **What must know 58**, the last number free (59 and up are the Ascended Editor's): `numbers/remains.rs` `kind_of`; `numbers/sown.rs` `sized_of` (else its size is 0 and
  nothing shows, with no error); `desk/src/quarry.rs` `LAYERS` 59 (one picture more, 0.7 MB); `sown/kinds.wgsl` `sownLeft`, `sown/near.wgsl` where 23 and 32 are;
  `desk/src/sown.rs` `small`; a form of its own **last** in `remains` `FORMS` (seeds go by its place).
- **Walked through**, as a bush is: a post would be a wall 99 m tall.
- Tests that list kinds: `desk/src/sown.rs`, `forms/tests/remains.rs`, `world/tests/strewn.rs`.

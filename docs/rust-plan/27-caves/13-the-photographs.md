# 13. The photographs, looked at large

Part of [the second research](01-the-second-research.md). Marks as there. Why there is one: the owner looked at C12's walls beside the old ones on 2026-12-31 and said: **"No, too low quality, find cave walls references online and go for a more realistic approach, this is too simple, too "painterly""**. Parts 2 to 7 had looked at photographs as small pictures only. These were looked at large, on Wikimedia Commons, not downloaded.

## What was looked at

| Photograph (James St. John, CC BY 2.0, unless said) | What it shows |
|---|---|
| [Scallops, Pass of El Ghor](https://commons.wikimedia.org/w/index.php?search=Scallops+Ste.+Genevieve+Limestone+Pass+of+El+Ghor&title=Special:MediaSearch&type=image), Mammoth Cave | A wet dark wall, all of it cups a hand to a forearm long, no two alike; **the ridges between them sharp, thin and pale**; each cup holds one glint of the lamp; ochre crust in patches |
| The same place, a second one | Cups the size of an egg in rows, whole square metres of them, going from grey-blue by ochre to rust within two metres; a bed under it cut smooth, another in fine upright ribs |
| [Scallops, Edwards Avenue](https://commons.wikimedia.org/w/index.php?search=Scallops+on+limestone+wall+Edwards+Avenue+Great+Onyx&title=Special:MediaSearch&type=image), Great Onyx Cave | **One wall, three beds, three surfaces**: broken blocks with fresh flat faces and crisp edges, a smooth clay-stained bed, a cupped one; hair cracks filled with white; brown clay film in every hollow, bare pale stone where it broke |
| [Canyon passage, Boone Avenue](https://commons.wikimedia.org/w/index.php?search=Canyon+passage+Boone+Avenue+Mammoth+Cave&title=Special:MediaSearch&type=image) | Leaning walls, their beds etched in lines a finger to a hand apart, crusts, every edge irregular, none ruled |
| [Main Cave](https://commons.wikimedia.org/w/index.php?search=Giant+canyon+passage+Main+Cave+Mammoth&title=Special:MediaSearch&type=image) | A roof that is one flat bed, pitted and stained; ledges crumbled along their edge; **the wall's foot is broken slabs**, none of it meets a clean floor |
| [Lava River Cave, Arizona](https://commons.wikimedia.org/wiki/File:Lava_River_Cave_Arizona-interior_view.jpg) | A lining striped along the tube in rust, cream and grey, its skin cracked in plates and peeled; heaps of its slabs along both walls |
| [Son Doong](https://commons.wikimedia.org/w/index.php?search=Hang+Son+Doong+passage&title=Special:MediaSearch&type=image) | Great walls of pale streaked rock; scale told by detail that never stops, down to the smallest thing seen |

## What ours lacks, the eye's order

1. **Relief between a thumb and a forearm.** C12 made the half metre and more; its paint has only soft swells under that. A real wall has no smooth square metre. This is what reads as painted.
2. **Edges that are not ruled.** Ours run dead straight for metres and meet square. Real ones crumble and wander.
3. **A surface to each bed**: cupped, broken, smooth, ribbed. Ours are all one.
4. **Colour that follows the relief**: film and clay in the hollows, pale ridges, bare stone on fresh breaks, stains metres wide. Ours is one tone with soft streaks.
5. **Wet and dry**: a glint in each cup. Ours has none.
6. **Shade**: a lamp from the chest leaves hollows dark. Ours is lit flat.
7. **A foot of broken stone** where wall meets floor.

## The way

The look rule that a ground is "controlled layers of detail", never photographic, was the ground's; **for caves the owner now asks for more realistic**. All of it stays made by rule, each cave its own; no scan, nobody's texture.

- **The bones stay**: C12's beds, cracks and fallen blocks, their mesh, its cost.
- **Their edges wander**: every corner is moved by one smooth field in space, a decimetre or two at the most, nothing on the floor one walks and at the mouth's edge. What was sharp stays sharp, nothing opens, no tooth can come of it.
- **The skin**: pictures of cave rock of our own beside the stones' (`draw/shaders/stones/looks/`): cups, broken faces, thin beds, a tube's lining; each with its height. Which one a place wears goes by its block of rock, so that one ends where the next begins, at a joint.
- **Seen in depth**: within some metres the look into the wall is followed through that height, so that ridges hide what is behind them, as the ground near does; its hollows are dark, and the lamp's light is stopped by what stands before it.
- **Colour by height and by place**, never a smooth noise's level alone; wet where the cave drips: darker, and a glint.
- **Then** the wall's foot: more of its own blocks, smaller ones with them.

First on one limestone hall, beside these photographs; the owner sees it before every cave gets it.

## What was learnt trying it apart

On a page in the browser that draws a real cave's mesh with the game's own shader files (2027-01-01, throwaway).

- **Flat sides that meet with no step read as crumpled paper**, however finely laid (`stones/crystals.wgsl` `facets_`, used as a height). The same surface **cut at a level** gives flakes: straight edges, sharp corners, a step. A few layers of them, each from its own surface, one behind the other, read as broken rock (`stones/courses.wgsl` `flakes_`); never one surface cut at several levels, which draws contour lines.
- **What crumbles an edge is moving the place by flat sides too** (`crumbs_`), not by a soft swell, which makes it wave like cloth.
- **The face between is rough at every size alike**, each half as wide some 0.6 as high (`rough_`).
- A step in one of the picture's points stands in stitches once it is seen in depth: each point is painted as nine round it, their mean, and its climb across them (`pass/look_deep.wgsl`).
- **A mesh with a corner each quarter of a metre cannot wander by less**: its sides are halved to 17 cm where it wanders (`forms/src/caves/finer.rs`), and only near.
- A ledge its whole passage long is a shelf: a soft bed goes back along some 60 % of its length, a hard one along under a tenth (`build.rs` `went`).
- An edge is worn by leaning its way out to that of all that meets there, in ragged patches; all along it, it looks airbrushed.

## What the first look in the game showed

World 1's limestone, 2027-01-01, with the flashlight.

- From some metres off it reads as rock. **With one's nose on it, it read as folded paper**: the broken rock's picture laid again a fifth as wide brought its edges as thin creases. What is seen last is **grain and pits, with no line in it**: a picture of its own (`looks/cave/e.wgsl`).
- What is fine must be laid where the place really is, as deep as the look went, and by how it leans there; laid on the wall's own face, it ran in streaks down every steep side.
- Two pictures meet by one share going from the one to the other. Each taken as the chief one in its half, they met in a ragged step.
- A way out worn towards its neighbours' may look away from the eye that sees its face: niches stood black in the lamp. It is turned back so far that its face is seen (`skinFaced_`).
- A stalagmite's tip a hair past its end was the root of a number under nought: that cave's job fell, and it was never made.
- Second look, the same night: between an arm's length and a hand's breadth a face was still plaster; the grain is laid once more, 1.6 m wide, and the broadest picture's soft folds fade out there (gloss on them read as melted plastic).
- **What dripped does not wander with the walls**: a bent stalactite is none. Its root spreads into the rock instead, so that it meets the roof wherever that is.
- A chip a few centimetres wide along a ledge takes its light and its way from the face it is on (`finer.rs` `Meets`, `caved.rs` `CHIP`): lit for itself, a row of them was a row of white teeth.
- **A stone too pale burns out a metre from the flashlight**, and its steep lines alone are left: folds and swirls again, whatever its grain. Cave walls are darker than a quarry's limestone (`caved.rs` `BARE`), and their pits hold dirt, so that grain shows with the lamp beside the eye.
- A stalactite is rooted in the walls as they are made, looked up at from under it as wide as its root (`forms/src/caves/drips.rs` `rooted`): by how the rock is said to be, some stopped short of the roof. Near the rock it grew on it takes that rock's colour and its shade (`by_its_rock`): cut off at one line, it seemed to hang in the air. One by a ledge's edge is left out. It flares over the last hand or two under the roof and is as light there as the roof (`FLARES`): a straight cone ended in a flat cut. No corner is brighter than 1.7 times what lies round it (`BRIGHTER`).
- **Flakes one behind the other, cut where a surface dips under a level, are a map's contour lines by their making**, and read so from near with the lamp beside the eye. The broken and the bedded picture (`looks/cave/b.wgsl`, `c.wgsl`) are drawn in flats that lean and meet in worn edges, rough at every size; steps are left to the beds, the cracks and a great flake here and there.
- **Shown to the owner on 2027-01-01**, the limestone hall, old beside new, the same four places. Their word: **"That's already much much better! Can you improve them even more? Do that and then yes, put them in, being the new reference for cave quality"**.

## The reference for every cave

Limestone's walls as they go in on 2027-01-01 are what every other kind is held to: lava tubes next, then sea and ice. A lava tube has no rock of its own drawn yet, so it has gone back to its smooth walls of before C12 (`walled.rs` `cut`), its mouth's mends kept: nothing of the look that was turned down is left.

What was made better for that word:

- **A foot of broken stone** along both walls (`halls.rs` `footed`): heaps and gaps, large and small together, slabs and blocks (`Block::flat`), none in the way through.
- **Beds and cracks unevenly apart** (`build.rs` `Planes::new`): many thin, a few thick. All alike, they were courses of bricks.
- **Straws round a large stalactite**, up to six, for water that finds one way through finds others beside it (`dripped`).
- **What seeps out of a joint** runs straight down the bed under it, white or black (`cave_skin.wgsl` `skinStained_`): a noise drawn out along its fall, which cannot wave.
- **The day comes from where it comes in** (`cave.wgsl` `caveFrom_`): with the flashlight off the relief was gone.
- A cave that ends at its last hall ends in that hall's own wall, not in a niche like a door (`SHUT`).

## Put right last, before it went in

- Thin ribbons of rock hung by a hole in the roof: no block is gone beside one now (`field.rs` `CLEAR`).
- Pillars were smooth poles: the large ones are fluted and swollen by what ran down them (`drips.rs` `FOLDS`, `SWELLS`).
- Hardly any stone lay at the walls' foot: there were hundreds, but the large ones were laid by their form's own ground, most of them under the floor. Each stands by its lowest point now (`walled.rs` `laid`), and stops whoever walks only as high as it looks (`met.rs` `HIGH`).
- A pale net on far cupped walls: their shade is less deep from afar. A slab's edge by an opening shone: the day's share by how a face looks goes up to 1.35 times, no longer 2.
- **Left**: a lava tube is smooth under its old paint until its own rock is made ([part 14](14-lava-photographs.md)); the slab's edge was not looked at again in the game.

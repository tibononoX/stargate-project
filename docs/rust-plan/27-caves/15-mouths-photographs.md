# 15. Entrances: photographs, and what ours need

Part of [the second research](01-the-second-research.md). **The owner, 2027-01-01: "Also the caves entrances needs to be much improve"**. This is C13 ([the steps](11-the-steps.md#c13-a-mouth-that-belongs)), begun that day, after limestone's walls are handed over and before a lava tube's own rock. Looked at on Wikimedia Commons, 960 points wide, not downloaded.

## What was looked at

| Photograph | What it shows |
|---|---|
| Dixon Cave, Mammoth Cave National Park (James St. John, CC BY 2.0; two views, [all of them](https://commons.wikimedia.org/w/index.php?search=Dixon+Cave+Mammoth+Cave+National+Park&title=Special:MediaSearch&type=image)) | In a wooded slope: **an arch of thin beds, grey, half a metre to two thick, overhanging the dark; earth and dead leaves slide in under it, one slope from the wood to the cave's floor, with no edge**. A fallen trunk, young plants to the very lip |
| [Mammoth Cave's historic entrance](https://commons.wikimedia.org/wiki/File:Mammoth_Cave_Historic_Entrance.jpg) | Ledges stepping back on both sides, each bed's edge rounded; moss on their tops, plants hanging from the brow; water falling from its lip |
| [Sima Alto del Silo](https://commons.wikimedia.org/wiki/File:Okina_-_Sima_Alto_del_Silo_01.jpg) | A shaft in a meadow: grass to the lip on the low side, **a wall of beds across from it, higher than the ground before it**; trees leaning over |
| [Grotta dell'Artiglieria](https://commons.wikimedia.org/wiki/File:Grotta_dell%27Artiglieria_1.jpg) | A black hole between **pale knobs of rock, mossed, half sunk in the ground, and more of them for ten metres round** |
| [Grotte du Hohlenstein](https://commons.wikimedia.org/wiki/File:Entr%C3%A9e_de_la_grotte_du_Hohlenstein.jpg) | A lintel of solid rock, white and grey with moss in its cracks, a trodden earth path into it |
| [Kuna Caves](https://commons.wikimedia.org/wiki/File:KunaCavesEntrance.jpg) | A lava tube's roof fallen in: a broken plate half a metre thick, rough blocks round it, bare trodden ground |

## What ours lacks, the eye's order

Ours, world 1, 10.474227S 147.855198E, from 6 m in and from the land: a hole cut out of a lawn.

1. **Its edge is a knife's**: the land, no thicker than paper, ends on smooth rock in one clean curve.
2. **No rock stands out of the ground** at it or near it: nothing says from afar that rock, and a cave, are there.
3. **Its way in is grey stone from the first step**: the wood's floor, its leaves and its earth, stop at a line.
4. **The rock there is a cave's**, clean and pale; in the open it is weathered: darker, greyer, mossed on top where the land is green.
5. From 30 m it is not seen at all.

## A lava tube's (the owner, 2027-01-01, of world 3000's: "This specific cave entry looks very bad and unatural")

It was a trench with two straight walls, its sides one smooth sheet. Looked at, on Commons again:

| Photograph | What it shows |
|---|---|
| [Skull Cave, Lava Beds](https://commons.wikimedia.org/wiki/File:Skull_Cave_Entrance.JPG) | A pit in the plain, its back a wall of broken blocks as high as wide, brown grey; a wide low dark under it; earth and brush slope in from the other side |
| [Vulture Cave, Horse Lava Tube System](https://commons.wikimedia.org/wiki/File:Vulture_Cave_of_the_Horse_Lava_Tube_System.jpg) | Two or three thick layers over a low slit as wide as the pit; sand to its foot |
| Redmond Caves ([two](https://commons.wikimedia.org/wiki/File:Redmond_Caves_(28187684272).jpg) [of them](https://commons.wikimedia.org/wiki/File:Redmond_Caves_(28257515356).jpg)) | Blocks a metre and two wide in rows, others fallen at their foot, grass between |

So: wide and shallow, no straight side, a wall of blocks two to four metres high round its back alone.

## The steps

**Changed on 2027-01-01, after the second look**: a rim of rock on a ditch stayed a ditch. First its shape, a bowl (`forms/src/caves/mouths.rs`): the land's earth slid in on three sides at 30 to 39 degrees, up to 13 m out, rock here and there; a face of rock across its inner end, which the cave goes in under, blocks at its foot. The brow stands on that face alone.

**Changed again that day, after the bowl's first pictures**: it looked like a dam with a tunnel at its foot. Three faults, and what was done:

- **Too much rock over the opening**, 2 to 7 m of it over an arch 3 m high, where the photographs have 1 to 4: a cave lies less deep now (`world/src/caves.rs`, `deep`), and its roof thins towards its edge, to 1.3 m (`mouths.rs`, `ROCK`, `roofed`).
- **An opening as narrow as its passage**: it is wider there by 1.6 to 3.5 m each side, as high as before, so a low wide dark (`flares`).
- **Sides as straight as a roof's**: round at their foot and at their lip, steepest between, steeper and gentler along them, humps of a hand to half a metre (`widened`).

A hillside's mouth is the same shape now (M7): a hollow that goes in level and widens, its face of rock where the hill has risen over the roof, 5 to 20 m in (`Mouth::Hillside { face }`); from 18 degrees of slope, 15 before.

**And after the next ones** (the same day): its face was flat, with a top as straight as a bridge's. It hangs over in beds now, each broken into blocks of its own, back by half a metre or so from the one over it, its edge ragged along the way (`mouths.rs`, `Face`, `hangs`). Limestone's looked right at once; lava's did not, its walls being still the old smooth rings in the old smeared paint. So a tube's walls are built as limestone's are (`build.rs`, `LAVA`: a flow's blocks, in beds that fall as the tube does) and wear the same skin, in black rock that broke (`cave_skin.wgsl`, `skinMelted_`). That is the ground of the next step, [lava's own rock](14-lava-photographs.md), whose melted lining is still to come.

**Its sides know how the land leans** (`Mouth`, `aside`, `leans`): made for level land, they stood over the grass on the low side.

**And the last, the same day** (looked at on worlds 3000, 1 and 3, four mouths):

- **A bay, not a wall across**: the edge comes nearer by half a metre for each metre aside in lava, an eighth in limestone (`Face::bay`), and a lava pit's sides are mostly rock, so steeper and the pit narrower.
- **A thin roof over a wide dark**: over the way in its beds hang out three times as far as elsewhere (`THIN`), where it was a tall wall with a hole in its foot.
- **Its face has the light a pit's side has** (`walled.rs` `PIT`, `BEFORE`), and the ramp's lip the sun (`pass/cave.wgsl`): half of the one and a strip before the other were black.
- **No bog's pool painted on its ramp** (`cave_mouth.wgsl`).
- **M6 done, ticket 298**: the land that stands behind an opening is drawn there (`cavePack`, [as built](../../../rust/docs/systems/caves-made.md)).

**Checked**: in an open copy, four mouths from over, before, on the lip and within; the shapes', the worlds' and the drawing's tests, a landing, the globe, the ball. **Its timing** (before a mouth, in its bowl, inside) waits in line: told here once it has run.

**Put off**: M5, plants down to the lip and on the bowl's earth: its ground is painted as the land's and nothing stands on it.


- **M1. A brow of rock** (`world/src/caves/brows.rs`, new, made with the lid from its line, `lids::Ended::rim`, in place of a bare cut): along the rim but at its floor, beds of rock that stand 0.1 to 0.9 m out of the land, overhang the hole by up to half a metre, and go under the turf 0.5 to 2.5 m out, ragged by their cracks, higher across from the way in; none where one walks in.
- **M2. Boulders round it**: half sunk, 0.3 to 2 m, thick by the brow and thinning out to some 12 m; the grass keeps off them as off any stone.
- **M3. The land goes in**: by its mouth its floor is the land's own ground (its colour, its leaves), thinning out over the last of the daylight; what fell lies in it.
- **M4. Weathered**: the same skin, greyer and darker in the open, moss on what looks up where the land is green.
- **M5. Plants to the lip**: what stands near keeps off the hole, no longer off the ground a metre round it.
- **M6. Ticket 298** (sky over the far end of a fallen roof): the land within the lid's line is not drawn.
- **M7. A rock face over a hillside mouth**, its slope 22 degrees and more; a funnel round a hole in a roof.
- **Checked by**: one still walks in and out of every cave of a thousand seeds; nothing floats or stands in the way in; from 30 m, from its lip, from in it, each kind of mouth, and the ride of the frames by one.

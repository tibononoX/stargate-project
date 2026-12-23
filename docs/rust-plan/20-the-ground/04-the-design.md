# 20, part 4: the design

Part of [the ground](../20-the-ground.md). One description of a ground, one set of states, the same near and far, at no cost where the ground is dry. Every
figure here is a first guess, to be set in pictures and timed; what is the owner's to choose is in [part 7](07-risks-measures-choices.md).

## In one paragraph

The ground keeps its eleven kinds and gains two. Each kind gets **a card of numbers** saying how it answers water, cold and drought. Each kind's **second
layer becomes its second face**, chosen by the place, where today it is chosen by size. Which kind lies where follows **the land's own shape** in place of
round patches. The weather hands over **five amounts** and never a look; the ground turns them into darker, shinier, puddled, frozen or cracked, **the same
rule near and far**. What changes within a day is laid on as the ground is read; what changes over weeks is painted in. And first of all, two things worked out
again in every frame though they do not hang on the eye are kept instead: that is what pays for the rest.

## 1. A kind's card

One table in the rules (`rust/rules`, made into the card's text as the other numbers are; every world's the same, so none is a world's own number in a
shader). What reads it: the ground's paint, the weather's memory of the ground, the steps' sound, and later the prints and the wind's dust.

| Kind | Darkest wet (of its colour) | Drinks (mm an hour) | Skin dries (hours) | Turns to mud | Cracks | Heaves | Second face | Chosen by |
|---|---|---|---|---|---|---|---|---|
| Grass's ground | 0.6 | 25 | 6 | A little | No | Some | Other clumps | Chance |
| Earth | 0.5 | 12 | 5 | Yes | Some | Yes | Dry, cracked | Baked |
| Litter | 0.6 | 40 | 10 | No | No | No | Needles | The wood's kind |
| Rock | 0.85 | 0 | 1 | No | No | No | Other faces | Chance |
| Scree | 0.8 | 100 | 1 | No | No | No | Smaller stones | High on its slope |
| Snow | 0.9 | | | | | | Wind-packed | Open to the wind |
| Sand | 0.5 | 40 | 2 | No | No | No | Smooth | Sheltered, or damp |
| Humus | 0.45 | 20 | 18 | Some | No | Yes | Mossy, rooty | Damp and shaded |
| Gravel | 0.75 | 80 | 2 | No | No | No | Coarser | On rises |
| Crust | 0.6 | 3 | 3 | When soaked | It is | A little | Smaller plates, pebbles | Chance |
| Mud | 0.6 | 2 | 30 | It is | Yes | Yes | Dried, cracked | Baked |
| **Ice** (new) | 0.9 | 0 | 1 | No | No | No | White, air caught in it | Fed by snow |
| **Clinker** (new) | 0.8 | 100 | 1 | No | No | No | Slabs | Chance, more on the flat |

The drinking rates follow FAO's classes [R]; the darkest wet is between Lagarde's 0.2 for all pores and 1 for none [R], held nearer 1 for a painted look
(today every kind is 0.76); the rest are guesses [M]. The card also names each kind's sound dry, wet and frozen ([GROUNDS](../../GROUNDS.md)'s list), how deep
it takes a print, and the wind that lifts it: written with the card, used by later work.

## 2. Two faces, chosen by the place

Today a kind's second layer is read at the middle of its three sizes, everywhere: it adds no difference between two places. **Each hexagon of the laying reads
one face, chosen by where it lies**: the place's own answer to the column "chosen by", plus a chance so that the change comes hexagon by hexagon across a
band, never along a line. No read is added: a hexagon read one layer before and reads one layer now. (Since 2026-12-23 the faces are made in
[part 9](09-making-the-textures.md), the broad size with a picture of its own.) Both faces must then hold at the sizes that read them, which sand's
and snow's second do not today (they were made for the middle one): their rules are retuned in this step.

This is what makes **22 looks of 11 kinds**, and most of the answer to "more kinds?" ([part 5](05-biome-by-biome.md)).

## 3. Where each kind lies

In place of round patches 6.5 to 9.5 m wide: the land's own shape, at two sizes (some 5 m and some 50 m: hollow, even or rise; and how steep), with the place's
water and prevailing wind, by [part 2](02-real-ground.md)'s six rules:

- **Fine kinds in hollows, stony ones on rises**: earth, mud and humus gather low; gravel and bare rock show on the rises and the breaks of slope.
- **Sand in the lee** of rises and rocks where the climate's wind is steady; its rippled face where the wind reaches, its smooth one where it does not.
- **Scree sorted**: its coarse face at the foot of its slope, its finer one above.
- **The soil's colour bent by drainage** inside one cover: paler and warmer on a drained rise, darker in a hollow, greyer within a few metres of standing
  water, whiter where the place is salt. A few hundredths of tone, by the same measure of hollow and rise; the cover's own colour stays its mean.
- **Frost's sorting** in the cold covers: gravel in rings and, on gentle slopes, in stripes down the slope, round finer earth: straight or round and closed,
  never wandering lines (the owner's no to marbled patterns).

It is worked out where the ground's kinds are chosen: near, when a ring's tile is painted, so nothing of it is paid in a frame; far, a few sums a pixel.
**The same measure near and far**: taken from the land's heights at set sizes, not from the mesh that happens to be drawn, or a patch would move as one walks up.

## 4. The line between the weather and the ground

| The weather's (its [part 05](../../rust-weather-plan/05-the-map-and-the-ground.md)) | The ground's (this plan) |
|---|---|
| When and how hard it rains, snows, freezes; the wind | |
| **What lies**, as amounts, a place: water on the skin (mm), water in the body (mm), snow lying (mm of water, and how fresh), the white of a night (frost, rime, hail), the ground's own warmth (°C, and since when) | **How a kind answers each amount**: its card |
| Its memory: fixed points, near and far, stepped by one rule, carried or worked anew | The numbers that rule reads to drink and dry a point: the mean of the cards of the kinds there |
| Rain's drops, splashes, the dry ground under cover (its depth picture) | The look: darker, gloss, mud, puddles and where they stand, rings on them, frost on the tops, ice, cracks, salt |
| Wet and snow on what stands (trees, the gate, the jumper) | The ground alone |
| Rivers' rise, lakes' ice: kept in its memory for the water's work | A flood's bed and what it leaves (section 7) |

Two rules keep them apart. **The memory keeps water, not looks**: no "wetness from 0 to 1" that a shader darkens by. **A kind's own pace is a power of the
memory's**: the memory dries a point at its mean pace; a kind that dries three times faster reads that amount, as a share of what a skin holds, raised to the third power, which for one
shower is exactly its own drying, and for several is near enough. So rock is dry an hour after a shower and moss the next day, from one number a point. In the
same way a kind that drinks more slowly than its place's mean takes the larger share of the water standing there: puddles on the clay patch, none on the sand
beside it, the place's total kept.

## 5. Drawn the same near and far, at two speeds

- **What changes within a day is laid on as the ground is read**: damp, soaked, standing water, the night's white, fresh snow. The rings keep the ground dry and
  are not painted again for these. Where a ring is read: one more read (the weather's window, shared with what else reads it) and a few sums; where the ground
  is dry, a test and nothing more.
- **What changes over weeks is painted in**: the face chosen by drought, frost-set mud, the season. A ring's tiles are painted again as they are today for the
  season, a few a frame, and only those out of view or just coming into reach, so that no hexagon changes its face while it is looked at.
- **What the rings must hold for this**: where they hold "how wet" today, **which two kinds lie there and in what shares**, so that every card's number can be
  had at read time from one read. Whether that fits their three pictures as they are, or asks for one byte more a point, is to be read in the code at the step.
- **Far**: the same amounts from the weather's map and each kind's mean colour and card: the land darker behind a front, paler in a drought, a marsh shining
  at a low sun. A puddle too small for its pixel keeps its share of it and its gloss (the weather's part 05 says so already).
- **One test for all of it**: a ring is the mean of the finer one, wet as well as dry.

## 6. Gloss, on the new light

Dry ground gets a roughness by kind (matte but for rock's and gravel's faces, ice, wet snow); wet ground gets shinier by its card; standing water is water:
flat, the sky's light mirrored by direction, the star's glint, the sea's smallest waves by the wind, rings in rain within some 30 m. It is built **after the new
light's step that gives every material one light** ([15, the steps](../15-the-new-light/03-the-steps.md), p7-03a), not before: built on today's light it would
be built twice. Two guards against shimmer, both from [section 19.5](../../render-tricks/11-the-grounds-textures.md): a table of what each layer's bumps lose
at each half size, made when the layers are painted, and the glint widened by how fast the surface turns from one pixel to the next.

## 7. A flood, as far as the seam

A flood is the water's work: a surface with a height, over a district, that rises and falls. The ground gives it three things and asks one. It gives its bed
(what it is drawn as under any shore today), the body's water (full for days after, from the weather's memory), and the measure of hollows of section 3, which
says where water would lie first. It asks, the day floods are built, for **one more amount a point: the silt left**, which fades over weeks and is drawn as a
pale smooth skin that cracks as it dries (mud's two faces, tinted). Nothing else of the ground changes: this is why the amounts are kept as amounts.

## 8. What stands on it

The same card and the same five amounts mark what stands on the ground and what crosses it: its ground read under its foot, splash, dust, damp, moss on the
damp side, what the wind heaps, and the same from where a walker or a ship stands now. One rule for every thing, which says only what it is made of.
[Part 8](08-what-stands-and-what-crosses.md).

## 9. What pays for it

Read in the shaders, not timed ([section 19.2](../../render-tricks/11-the-grounds-textures.md)): near the eye, every pixel of ground follows the sun through
the bumps in up to 6 steps and reads the height nine times to know how much sky a crevice sees, in every frame; neither answer depends on where the eye is.
**Kept in the rings** (the crevice's share when a tile is painted; the shade when the sun has turned some 2°, a few tiles a frame), they are one read. (The parallax's own steps are counted by need already: nothing to win there.) This is the plan's first work, and everything after it is dry-ground-free or paid from what it returns.
**If it returns nothing** (the first step says, by timing each part), the plan keeps what costs no time (sections 1 to 4) and drops, in this order: the finer
fourth size, rain's rings, gloss on damp ground beyond the nearest rings, standing water beyond them.

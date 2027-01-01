# The leaves painted: as fine as the bark, the ground and the moss

The owner, 2027-01-01: "Now can you improve the leaves textures to make them more inline with trunks, grounds, moss etc, in terms of details and visuals?" It goes further than the first of the
choices of 2026-12-24 ("quiet detail, never as fine as the ground"): a leaf seen from a pace or two is now to hold as much as the bark beside it. **PL11**, begun the same day.

## What was lacking

Bark, moss, stone and ground are each laid from pictures of 512 points, painted as their world is made, which say at each point a tone, a height and two slopes. A leaf had none (PL3 and PL6 chose a formula
instead, to save 7 MB): one tone a leaf, one fold along its rib, and a faint ripple or a few thin lines for its veins. So from near a wood stood in detail on leaves cut out of paper.

## The five pictures

One for each way real leaves are built, by the same painter's tools as the ground's (`draw/shaders/ground/painting.wgsl`), in `draw/shaders/stones/looks/leaf/`, what they share in `stones/veined.wgsl`:

| | Its build | Who wears it |
|---|---|---|
| a | A few side veins that bend to the tip, a ladder of thin ones between, a net within, the blade standing up a little between its veins | Most broad leaves, heart-shaped big ones, small plants' uncut leaves, what creeps |
| b | Pleated: many straight side veins, a fold between each two, finely wrinkled across | The beeches' like, bananas and big leaves, ferns' pinnae |
| c | Leathery: a pale strong rib, faint veins that meet before the edge, pores, uneven in tone, a mark of its years here and there | What is waxed: evergreens, ivies and lianas |
| d | Ribbed: veins side by side from foot to tip, short ones across | Palms, swords |
| e | Crinkled: cushions between a net of sunken veins | Some of the toothed leaves |

- **No piece of a sheet to a leaf, as part 3 had it, but the whole width of the picture.** The rib runs along its middle, the two edges are its two sides, and it meets itself along its length: a leaf takes a run
  of it from wherever its own number says. So a leaf of 5 cm has a point each tenth of a millimetre, no two are alike, and nothing bleeds from one piece into the next in the smaller sizes.
- **Its colour is the plant's own, as before**, its year's and its wear's over it: a picture gives only how much lighter, a little yellower on a vein, deeper between. About its own mean, read from its
  smallest size, so that a leaf is on the whole as light as it was, and no ring of another tone shows round the eye.
- **Its slopes turn the light**, on the fold that is there already; they go out with the picture where a leaf is some ten points wide.
- **Which one** a species wears comes from its leaf's own numbers and its wax: nothing more to keep for each.

## What it costs

Five layers of `u_looks`, 7 MB with their smaller sizes; one read more of a leaf near (and one of the smallest size, for its mean), none past where a leaf is seven points wide. To be timed when timings are allowed again.

## The steps

1. The five painted, sketched on the processor first to settle their shapes. **Done**, 2027-01-01.
2. Laid on sprays (trees and bushes), on big leaves, fronds and palms, on climbers and what creeps (`draw/shaders/inside_leaf.wgsl`). **Done**, 2027-01-01.
3. Looked at close, today's beside it: a tree in the Nature Viewer; a trunk, a bramble, big leaves, a fern, a palm in the world, each found by its name. **Done**, 2027-01-01: on trees the soft mottling first hid
   the veins (a leaf there is some 80 points wide), so veins are wider and mottling quieter than in the sketches; on a banana's leaf, many points to one of the picture's, veins are closer and fainter.
4. Timed. Waits for the owner's word on timings.

Left as they are: grass (its blades are a pixel or two wide), needles (the same), cactus skins and caps (looked right from near on 2026-12-25); a tree's pictures from afar, whose mean is the same.

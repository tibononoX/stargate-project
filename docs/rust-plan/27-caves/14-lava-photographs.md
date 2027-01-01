# 14. A lava tube's photographs, looked at large

Part of [the second research](01-the-second-research.md), after [limestone's](13-the-photographs.md), whose walls are the reference (the owner, 2027-01-01: "the new reference for cave quality"). Looked at on Wikimedia Commons that day, 960 points wide, not downloaded. Nobody's texture is used: ours is made by rule.

## What was looked at

| Photograph | What it shows |
|---|---|
| [Lava River Cave, Arizona](https://commons.wikimedia.org/wiki/File:Lava_River_Cave_Arizona-interior_view.jpg) | The lining striped **across** the tube, from the roof down both walls: rust, cream, grey, each stripe a hand to a metre wide, its edges broken. Slabs of it, flat and angular, heaped at one wall's foot |
| [Thurston Lava Tube](https://commons.wikimedia.org/wiki/File:Thurston_lava_tube.jpg) | Nearly round. Dark brown rock with a pale crust in streaks that run down from the roof, thick and thin, each made of specks; a smooth floor, dark |
| [Ape Cave](https://commons.wikimedia.org/wiki/File:Ape_Cave_at_Mount_St._Helens_National_Volcanic_Monument.jpg) (the name cut short in the list; found by "Ape Cave") | Two walls in one: above, fine runs straight down, glittering; from the waist down, rough ledges one over another along the tube, where the lava stood |
| Cueva del Viento, Tenerife, [029](https://commons.wikimedia.org/wiki/File:At_Cueva_del_Viento_2023_029.jpg), [032](https://commons.wikimedia.org/wiki/File:At_Cueva_del_Viento_2023_032.jpg), [051](https://commons.wikimedia.org/wiki/File:At_Cueva_del_Viento_2023_051.jpg) | A kerb at each wall's foot, rounded, hip high, a gutter between; **lining peeled in plates a few centimetres thick, its broken edge dark, rough rock behind**; knobs and short teeth under every edge; grey, ochre and a white crust |
| Manjanggul, Korea, [32](https://commons.wikimedia.org/wiki/File:Manjanggul_caves_32.jpg), [36](https://commons.wikimedia.org/wiki/File:Manjanggul_caves_36.jpg) | A plate fallen from a smooth grey wall: a clean ragged edge, grainy rock inside; **level lines ruled along the tube, metres long**, one a shelf; fine runs down over them, wet and black |
| [Raufarhólshellir, Iceland](https://commons.wikimedia.org/wiki/File:Raufarh%C3%B3lshellir_interior_2018c.jpg) | The lining combed along the tube in lines a finger apart, each broken and torn; black with a blue sheen, rust red where its skin is off, in patches that run down |
| [Lava River Cave, its floor](https://commons.wikimedia.org/wiki/File:Lava_River_Cave_-_20740139386.jpg) | Nothing but slabs, lying over one another, ochre on top, grey where they broke |
| [Valentine Cave, Lava Beds](https://commons.wikimedia.org/wiki/File:Lavacicles_in_Valentine_Cave_in_Lava_Beds_NM-750px.jpg) | A roof from near: **runs that melted and froze, each a finger to a hand long, rounded, ending in a bead or a tooth**, glazed, their tips rubbed cream |

## What makes it a tube and not a cave of limestone

1. **Everything runs one of two ways**: along the tube (where the lava stood and flowed) on the lower walls, or straight down (what melted and ran) on the roof and the upper walls. No beds, no upright cracks through it all, no cups.
2. **It is melted**: rounded, beaded, glazed. Sharp only where a plate broke off.
3. **A lining, and what is behind it**: smooth skin in great plates; where one fell, a step a few centimetres deep with a ragged edge, and rough, holed rock inside.
4. **Dark, with colour in stripes down**: near black to brown-grey; rust, ochre and cream in stripes round the arch, ragged, never in waves along it.
5. **A kerb** at the walls' foot, and broken slabs of lining heaped on it.
6. **A sheen**: the glaze gives the lamp back in small broken glints, more than any limestone.

## The way

The skin of limestone (`cave_skin.wgsl`) as it is: pictures with their height, seen in depth, worn edges, stains by height. New for a tube:

- **Three pictures** (`draw/shaders/stones/looks/cave/`): the runs (beads drawn downwards), the combed lining (torn lines along the tube), the rough rock behind a lining. The grain is the same one; the floor's stones too, as slabs.
- **Laid by the tube, not by the world's three ways**: along its middle line, and round it from the floor up, so that the lines follow its bends and the runs go down.
- **Which shows by how high**: combed to where the lava stood last, runs above and on the roof; the rough rock where a plate fell, its edge a step.
- **The plates in its mesh** (C12's `build.rs` lining) come back only if the skin's own step is not enough: that was the part turned down.
- **Colour**: [part 5](05-light-life-sound-worlds.md)'s, in stripes down; white crust where it is wet.

One tube first, whole, beside these photographs.

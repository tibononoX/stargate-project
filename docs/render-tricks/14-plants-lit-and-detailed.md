# 22. Plants lit and detailed: what games do at a low cost, and what suits us

Part of [RENDER_TRICKS](../RENDER_TRICKS.md), for [how plants look](../rust-plan/22-how-plants-look.md) (the owner, 2026-12-24: the vegetation "more inline with" the new ground's details, "all
while staying cheap enough to be playable"). The Rust game's constraints: wgpu, **one sample a pixel** with smoothing over frames, cut-outs drawn **depth first, then lit once**, everything made
from a seed, colours given by the world. How plants are made, placed, culled and moved is section [14](06-plants-and-stones-made.md); this one is how they are lit, shaded and given detail. Marks: [R] a
page read on 2026-12-24; [S] a search's summary or a second-hand summary of a talk; [M] from memory, a guess. **No page read gave a cost in milliseconds.**

## 22.1 What was looked for and not found

- **Horizon Zero Dawn's vegetation** (Sanders, GDC 2018): only a machine-made summary of the video was reached [S]. It says nothing of shading. It gives: near shadows from shadow maps, far ones from a field
  of heights; billboards from the fourth level of detail on.
- **Ghost of Tsushima's grass**: what section 14.6 holds; one more second-hand line, that it outputs a light-through and a shade value by the blade's thickness [S].
- **The Witness**: nothing by its makers on leaves or trees was found, as section 16 already says of its light. Muratori's two pages on its grass are on where the tufts stand, not on how they look [R].
- **Screen-space shadows** (Bend Studio's page [R]): it says the technique adds small shadows to those of the maps and was first used in Days Gone; **no count of samples, no cost**. Its talk was not read.
- **Alpha test smoothed by coverage** (Golus's page): refused.

## 22.2 Lighting a leaf

| Who | What they do | For us |
|---|---|---|
| **Crysis** (Sousa, GPU Gems 3, ch. 16 [R]) | Leaves lit a pixel at a time, **grass at its corners** "due to grass's heavy fill-rate requirements". The back of a leaf: `lerp(pow4(saturate(dot(eye, -light))), saturate(dot(-normal, light) * 0.6 + 0.4), viewDependence)`, times a back colour and a small picture (128 × 128) of where the leaf is thin. The sky's light: half from below to whole from above. Shade inside a plant: worked out beforehand, kept at each corner, multiplied in last. Leaves cut by alpha test; their edges softened afterwards over the depth picture | Ours has each of these but two: the picture of where a leaf is thin, and a shade kept at each corner in place of a ball's |
| **Unreal**, "Two Sided Foliage" [R, its manual] | Light let through the leaf; its "Subsurface Color" says how much and "is used for creating masks" for stems and veins. Lit as any other surface, a leaf's underside is "almost black" | A vein shows by letting no light through: one tone of a sheet can say both |
| **SpeedTree** [R, its manual] | "Modifies vertex normals to change how light hits leaves and fronds": the cheap way lights the whole model by its build, not leaf by leaf. A leaf's maps: colour, opacity, normal, gloss, light through (a colour and an amount from .1 to .9), shade. **The shade at a corner and the shade's map are multiplied** | Ours lights a bush "out of a dome over its foot" (`shrubs/dress.rs`): the same |
| **Airborn** (Schreibt's page [R]) | The leaves' normals are taken from a bubble inside the crown, for "a very nice and soft shadow gradient" and no leaf too dark or bright in the wrong place | The crowns as one mass: ours |
| **GPU Gems 1, ch. 7** (Pelzer [R]) | Grass as three crossed cards; the picture holds "different shades of green and yellow" so that blades differ; normals set along the cards' upright edges so a slope is lit rightly | Blades that differ in the picture: ours do by a chance, in tone alone |
| **Unity's land** [R, its manual] | Each grass thing between a "healthy" and a "dry" colour, by a soft noise over the ground and by its size | Dry and green in patches: ours has straw by kind, not by patch |
| **SpeedTree in Unity** [R] | A tree's hue moved by a chance drawn from where it stands, laid over its colour lightly | One number a plant: none in a frame |

**What all of them share**: the plant is lit as a mass, and each leaf adds only what is its own: where it is thin, its colour's small differences, a shade worked out once. None lights leaves by their own small
slopes far off: Ghost of Tsushima turns the shine's normal to the clump's with distance so that a field does not sparkle (14.6).

## 22.3 Detail inside a leaf

- Every engine read gives a leaf **pictures**: colour, cover, slopes, gloss, where it is thin [R: SpeedTree, Unreal]. They are photographs or paintings of single leaves or sprays, kept per species.
- **Ours cannot be kept per species** (twenty kinds of trees a world, eight of bushes, every world its own) and need not be: the ground's way is a sheet of tones and slopes shared by many kinds, **its colour
  given by the world** ([the ground, part 10](../rust-plan/20-the-ground/10-in-layers.md)). A leaf's veins are of a few builds, whatever its outline.
- **An outline kept as distances**: a small picture that holds, at each point, how far the edge is stays sharp when drawn far larger than it was made, where a picture of in and out goes soft or blocky
  [M: Green's paper for Valve, 2007; not opened]. The ground's sheets of things already keep their outline so (part 10, "What a sheet holds"). Its limit: sharp points come out a little rounded [M].

## 22.4 Shade at the foot and inside

| Way | Cost | For us |
|---|---|---|
| Shade worked out when the plant is made, kept at each corner (Crysis, SpeedTree) | None in a frame; one number a corner | **Yes**: a plant is grown from a skeleton that knows what is over each leaf |
| The ground painted darker where plants stand (a collective set of slides on grass [R]: "Paint the ground so the grass blends naturally") | None in a frame where the ground is kept | **Yes**: the near ground is kept in rings; the ground's own plan lays things into them (part 8, G14) |
| Shadows from a march through the depth picture | Unknown: no figure found | **No**, until measured elsewhere: one more pass over the whole view, and none of it is still under moving leaves |
| A shade from all sides worked out on the screen (ambient occlusion) | A pass, commonly 1 ms and more [M] | **No**: the same, and the game has none |

## 22.5 Cut-outs: edges, and thin things far off

- **Never mixed by transparency.** Crysis mixes its grass and sorts it [R]; with depth first and one light a pixel, a mixed edge would be lit twice and need sorting. Ours stays cut.
- **Thin things vanish in the smaller sizes of a picture**: half-covered points become "disappearing" ones [R: Yuksel's page on alpha distribution]. Three cures: the cut as a fixed noise that the smoothing
  over frames averages, 0.1 to 0.3 ms at 1920 × 1080 (hashed alpha, 14.11); each smaller size's cover scaled to keep as much (Castaño, 14.11); or **the cover spread again when the picture is made, with "no
  modification to fragment shader code"** (Yuksel [R]; its limits are in the paper, not read). We paint our own pictures and halve them with our own program: the last two cost nothing in a frame.
- **Edges near the eye** in steps of a pixel: the smoothing over frames takes them where nothing moves. Where leaves sway they stay, unless what sways says how it moved (14.12). An outline kept as distances
  lets the cut be a band one point wide, which the same smoothing then softens [M].

## 22.6 What fails

- **Leaves lit by their own slopes far off**: they sparkle. Slopes fade out as a leaf comes under some ten points, as our bark's detail already does.
- **Gloss on small leaves at one sample**: a point of light that jumps from leaf to leaf each frame. Gloss as one mass, by the plant's own normal, and only near [M].
- **Too many cards over one another**: each pixel of each card runs the cut, in the depth pass too. Ours runs a loop of up to four leaves there at every pixel ([part 5](../rust-plan/22-how-plants-look/05-what-it-costs.md)).
- **Shade painted as an oval under a plant**: the owner's rule, "no flat ovals on the ground". A plant's shade on its ground is ragged, by its own cover, and soft.
- **Tinting grass with the ground's colour**, CryEngine's way by forum posts [S]: the owner's rule is the reverse, and built: the ground takes its colour from its grass.
- **A detail that changes the mean**: a leaf with veins that is darker on the whole than its plain twin far off makes a ring of another tone round the eye.

## 22.7 What we take, in order

1. One scale of light for plants and ground: nothing added, terms taken away; the leaves painted less light if a measure says they are too light beside their ground.
2. Shade kept at each corner when a plant is grown, and its ground painted darker in the kept rings.
3. A second tone and a hue of its own for each plant, by numbers.
4. Sheets of the ground's own kind for what is inside a leaf and for bark, read once a pixel, fading with size.
5. Cover kept through the smaller sizes of every cut-out picture we paint.
6. An outline kept as distances, **only if a measure shows that it pays**.

Left out: shadows and shade worked out on the screen, mixed edges, pictures per species.

## Sources

Read 2026-12-24: Sousa, "Vegetation Procedural Animation and Shading in Crysis" (GPU Gems 3, ch. 16, developer.nvidia.com), its shading half; Pelzer, "Rendering Countless Blades of Waving Grass" (GPU Gems,
ch. 7); Schreibt, "Airborn: Trees" (simonschreibt.de); Epic's "Shading Models" (dev.epicgames.com); SpeedTree Modeler's "Lighting leaves and fronds" and "Materials and maps", Unity's "SpeedTree 8 Sub
Graph Assets" and its page on grass on a terrain (docs.unity.com, docs.unity3d.com); Yuksel, "Alpha Distribution" (cemyuksel.com, the page, not the paper); Bend Studio, "Inside Bend: Screen Space
Shadows"; Muratori, "The Nebraska Problem" and "Assorted grass system features" (caseymuratori.com); Elahee and others, "Game development: the example of the grass" (slides). Barré-Brisebois's page on cheap
light through things holds slides only, not read. Refused or behind a wall: Golus on alpha to coverage, Overgrowth's page on matching colours, the two papers on leaves' light.

# 22, part 1: why the plants and the new ground look like two games

Part of [how plants look](../22-how-plants-look.md). Marks: **[P]** seen in the pictures; **[C]** read in the code on 2026-12-24 (paths from `rust/`); [M] a guess. Nothing was run.

## What the pictures show

Thirteen pictures, the owner's working ones, kept out of the repository: six sheets of the new ground's propositions from the Texture Viewer, seven views of the plants in the game and in the Nature Viewer.

**The new ground** [P]: each kind at a boot, lower and far. Browns, tans and greys of low strength; a grain finer than a finger; stones, sticks, leaves and cracks of many sizes that lie on one
another; each casts a small sharp shade from the sun, so the relief is read at once; no two spots alike; the far column goes calm, to one tone with soft patches. The grown kinds are a green of
middle strength with fibres and a few sticks in relief; the fallen leaves are the one strong colour, orange on brown.

**The plants** [P]:

- **Grass in a wood**: the ground is a strong green painted in soft blots. On it stand few, wide blades, each one flat tone or two; the seed heads are plain tan triangles. Thirty metres off the
  cards begin as pale cream blots: the change from blades to cards is seen as a line across the meadow.
- **A trunk**: brown with a net of dark drawn lines; another, pale with flat patches, each with a drawn outline. Stones white and smooth; moss as olive blots.
- **A fern in a jungle**: one green, a second where it turns from the sun; a clean toothed outline in steps of a pixel; no rib, no vein. The litter under it has more to look at than the plant.
- **A bush in a savanna**: pale grey-green leaves, each one tone, a darker one behind; no light through them, no shade inside the bush.
- **Bushes in the Nature Viewer and on a slope**: lime green and dark red on a brown and a grey-green ground. The bushes are the brightest and the strongest colours in the view; at midday a dark
  blot lies under each, on the slope nothing: they look set down on the land, not grown from it.
- **Far crowns**: lumps of large flat leaf shapes, lit as one mass. They hold up best.

So the session that asked saw rightly, with two things to add: **the bark is drawn with lines** where the ground has none, and **the far crowns are not the trouble**.

## The causes, ranked by what the eye gains

| | Cause | Where it is [C] | What it gives the eye |
|---|---|---|---|
| 1 | **Nothing inside an outline.** A blade's colour is one tone from its foot (0.74) to its tip (1.22), times a chance of its own (0.94 to 1.06); nothing across it. A tree's or a bush's leaf is its plant's colour times its own chance (0.84 to 1.08), a tenth lighter toward its tip and a pale line along its rib three hundredths of its length wide. A fern's frond is one colour. **No leaf has a relief**: all of a plant is lit from the way its whole mass faces | `draw/shaders/grass/blade_corners.wgsl` (l. 71); `draw/shaders/shrubs.wgsl` `sprayTone_`; `draw/shaders/made/flora.wgsl` `paintedFlora`; `draw/shaders/herbs.wgsl`; `forms/src/flora/shrubs/dress.rs` (l. 142) | Flat cut paper over a ground that has grain and shade at every pixel. **The cause that makes it two games** |
| 2 | **Plants are lit by another rule than the ground, and come out stronger in colour; hardly brighter.** The ground: broad bands by the land's lie, then its fine relief's own facing, times 1.10. Leaves: a soft wrap (lit from 0.25 behind the edge of the light), a yellow-green glow on what the sun reaches (red 1.12, green 1.14, blue 0.70, at four tenths), light through them, and **every colour made a tenth stronger at the end** (`richer`). Blades: two flat steps of tone. The ground has neither the glow nor `richer`. A plant's own lightness is drawn between 0.82 and 1.16 | `world/rules/made/crowns.wgsl` `litFacing`, `litLight`, `richer`; its copies `litLight_trees`, `litLight_plant` in `made/flora.wgsl`, and in `made/afar.wgsl`, `made/dots.wgsl`, `made/specked.wgsl`, `made/strewn.wgsl`; `grass/blade_pixels.wgsl`; the ground: `made/pass_near.wgsl` (l. 123); `sown/near.wgsl` | Colours stronger and less blue than anything on the ground: by the formulas a mid green's strength goes from 0.70 to 0.82, its blue down by a fifth to a third, its brightness up by 7 % only. **Not the cause of "much brighter"**: see under the table. Costs nothing to mend |
| 3 | **No shade where a plant stands, little inside it.** The ground is made darker where it meets the gate's legs, the DHD's feet and the stones, and at one plant's scale under nothing else. Broad shade under a wood is there: the sky's light on its floor is dimmed by up to 0.28 over the whole wood, and the floor shaded where the sun's maps do not reach (`made/pass_near.wgsl` l. 144; `shadeOnFloor`). A bush has the sun's shadow and that is all: in the shade, under cloud, or at a low sun on a slope, nothing ties it to its ground. Inside a tree or a bush the light falls with the distance from its crown's middle, and by little: the sky's to 0.71 at the heart, the sun's to 0.86. A ball, not its own branches. In grass, the sky's light goes from 0.9 at the foot to 1.1 at the tip: nearly nothing. **Grass throws no shadow at all** | `made/pass_near.wgsl` (l. 383) `contactAt`; `made/flora.wgsl` `crownShade`; `grass/blade_pixels.wgsl` (`sky`); `rust/docs/systems/grass.md`, "State" | Things set down on the land. A meadow with no depth: one sees no dark between the blades |
| 4 | **The grass changes kind at 32 m.** Near: 512 tufts a patch (how many a square metre was not read), few wide blades over paint. Past 32 m: cards of painted tufts, their smaller sizes the mean of their cover cut at 0.45, so thin blades go and thick clumps become blots; their colour then leans to the kind's far straw | `rust/docs/systems/grass.md`; `grass/card_pixels.wgsl`; [render tricks 14.11](../../render-tricks/06-plants-and-stones-made.md) | A line across the meadow, pale blots past it |
| 5 | **One plant is one colour, and two of a kind differ only in lightness.** No leaf of a bush is older, yellowed, eaten or dead (its dead stems are there, grey and bare); the leaves in the sun are those in its shade. A species has **two tones** made for it, and the second is hardly seen | `forms/src/pigment.rs` `Colours` (`cols`), `Shade`; `sown/near.wgsl` (`a_how.y`) | A hedge of copies; the ground beside it never repeats |
| 6 | **Bark is drawn, not grown.** Its ridges are the cells of a net with a dark line between; its shed patches have a drawn outline; its tone drifts in broad blots. It does have relief and moss, the one part of a plant that has | `made/flora.wgsl` `grownBark` | A cartoon's trunk on a painter's ground. Seen at the boot only |
| 7 | **Edges cut clean by a formula, one sample a pixel.** A spray's leaves are found by a loop over its pairs at every pixel, in or out, with nothing between; the smoothing over frames softens what is still | `made/flora.wgsl` `sprayOf`, `inBlade`, `cutFlora` | Steps along a frond near the eye. Small |
| 8 | **No gloss.** No leaf gives back the sky's light as a sheen; a jungle's large leaves are as dull as a meadow's | `litLight` has no such term | Missed in wet woods. Waits for the new light |
| 9 | **Plants do not mark their ground.** No litter under a bush, no bare ring, no grass thinning at a trunk | [The ground, part 8](../20-the-ground/08-what-stands-and-what-crosses.md), its first table | Planned already (G14, G15, the fallen leaves): not planned twice here |

**What is right and stays**: the silhouettes (forty forms of bushes grown as real ones, each small plant looked at up close on 2026-12-23), the crowns lit as one mass, each plant's colour its own under its
star, the ground taking its colour from its grass, the same plant at every distance, cut-outs drawn depth first and lit once. None of the causes above asks to undo any of them.

## Three things that are easy to get wrong

- **"Much brighter" is likely the plants' own colours, not their light.** Worked out from the formulas (`litLight`, `richer`, the ground's bands) before the curve at the end, with a guessed noon light
  (sun 1, 0.95, 0.85; sky 0.30, 0.34, 0.42) and three greens, by Doc - Research and plans and again here; **not measured**:
  - The glow and `richer` together make a sunlit leaf **1.07 times as bright**, its blue 0.63 to 0.81 of what it was, its red no higher against its green: stronger and less blue, not yellower. A mid
    green's strength goes from 0.70 to 0.82, a dull one's from 0.40 to 0.56. `richer` alone changes no brightness.
  - A leaf that faces the sun, against level ground of the same colour: 1.05 times as bright with the sun 60° or 90° up (0.98 without the two terms), 1.33 at 30° (1.24), 1.8 at 15° (1.68). Under a low
    sun it is how the leaf faces it, which is true to life.
  - So where a bush is much brighter than its ground at midday, the cause is its own colours against the ground's (a species' greens may reach 0.66 for a grey and 0.44 for a pure colour as the screen
    shows them: `forms/src/pigment.rs` `MOST`), or a ground made darker by its textures and its wet. **Not known until PL1.**
  - Painting every leaf less light is no tint by the ground, so the owner's rule holds. But it moves colours the owner agreed to: PL2 shows it as a proposition of its own.
  - The curve at the end keeps a bright colour's strength longer than any published one ([the new light](../15-the-new-light.md), 2): it adds to the strength, after all of the above.
- **The ground also moved.** Today's ground under grass is a strong green paint; the new grown kinds are quieter. Part of what the pictures show is new ground beside plants tuned for the old. The
  plants can only be set against the ground **once its propositions are chosen**.
- **Whether real leaves are darker than our plants was not measured.** A real leaf gives back about a tenth of the light one sees ([part 2](02-real-plants.md)); what ours give back is a number the Nature
  Viewer can show and nobody has read. It is the first step.

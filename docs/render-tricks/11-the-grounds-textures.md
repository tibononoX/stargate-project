# Render tricks, section 19: the ground's textures, every trick and its cost

A part of [RENDER_TRICKS.md](../RENDER_TRICKS.md), its index. For the Rust game (wgpu, compute, one sample a pixel, a GeForce RTX 4060 Ti at 2560 x 1440 as the
measure), researched 2026-12-23 for [the ground's plan](../rust-plan/20-the-ground.md) (the owner: "parallax, mip-maps, every trick used etc"). What the ground does
when it is wet, frozen or moving is [section 20](12-the-ground-wet-and-moving.md); relief by parallax against a moved mesh is [section 11](03-the-ground-in-relief.md).

**How each was read**: [R] the page read through the web-fetch agent (its first 40,000 characters word for word, the rest as its summary); [A] its abstract alone;
[F] the page failed and was not tried elsewhere; [M] from memory, unchecked. **"Ours"** is what the game does today, read in its code that day
([what there is](../rust-plan/20-the-ground/01-what-there-is.md)). Costs of ours are guesses unless a figure of the game is given.

## 19.1 What a game's ground is made of

Nearly every game lays a few tiling materials over the land by weights (texture splatting: a weight a material a place, the colours mixed by them
[R, Wikipedia]), each material a set of pictures: its colour, the way its surface tilts, how rough it is, often its height. The tricks below all mend one of four
faults of that: it is flat (19.2), its borders are smears (19.3), it repeats (19.4), it shimmers or goes dull as it shrinks (19.5). Two more are about time: not
working it out again every frame (19.6), and keeping detail at every distance (19.7).

**Ours**: eleven materials of two layers each, 512 points a side, painted by the card from the world's seed when the world is made: no picture comes with the
game. A layer holds four numbers a point: its brightness (one tone, coloured by the world's soil, stone, litter or snow), its height, and its two slopes.

## 19.2 Relief without moving the mesh

| Trick | What it does | What it costs | Suits us? |
|---|---|---|---|
| **A tilted light** (normal mapping) | The light falls as if the surface had bumps; nothing hides anything | One read | Ours, at three sizes |
| **Plain parallax** | The picture is read a little aside, by the height there and the view | One more read; breaks at low angles and steep heights [R, learnopengl] | No: superseded |
| **Steep parallax** | The view is followed down through layers of depth till it is under the height | A read a layer: 8 looking straight down to 32 at a grazing view is the usual rule; too few show as steps [R, learnopengl] | Ours is this family |
| **Parallax occlusion** (Brawley and Tatarchuk, 2005 [R, Wikipedia]) | The same, the hit found between the last two layers; the light followed back up for its own shadow | As above, and as many again towards the light | **Ours**: 6 steps looking straight down to 14 at a low angle, then up to 6 towards the sun, never more than the pixels the shift spans, within a setting's reach (`made/near_kept.wgsl`) |
| **Relief mapping** (Policarpo, Oliveira and Comba, 2005 [R, Wikipedia]) | A coarse search, then a halving search | Some 10 + 5 reads | Same cost as ours; nothing to gain |
| **Cone maps** (Dummer; relaxed: Policarpo and Oliveira, 2007 [R, GPU Gems 3, ch. 18]) | Each point keeps how wide a cone of empty space stands over it: the view leaps by cones | 15 leaps and 6 halvings in the chapter, so no fewer reads than ours; **making the cones compares every point with every other** (no time given; its figures are 256 a side); a cone map cannot be shrunk by plain mip-maps | **No**: ours is read from the rings, painted as one walks, and a cone map of them would be made again at each tile |
| **Silhouettes** (prism parallax, 2007 [R, Wikipedia]) | The ground's edge bumped too | Extruded geometry | No: the ground's edge is seldom seen against the sky from 2 m up |
| **The mesh moved** | True shapes, true shadows | Points: the dearest of all [R, Wikipedia] | The owner's no (section 11) |

**What is left to win is in the reads, not the method.** The steps are counted by need already (as many as the pixels the shift spans). Two things are
left, each a guess to time:

1. **The shade of the bumps does not hang on the eye.** Its steps towards the sun, up to 6, run again in every frame for every pixel, yet their answer changes
   only as the sun moves, some 15° an hour at real time. Kept in the rings with the rest (19.6) and made again a tile at a time as the sun turns, it is one read.
   Max's horizon maps (1988) and Sloan and Cohen's (2000) keep a bump's horizon in eight ways for any light [M]; for one sun, one number is enough.
2. **How much sky a crevice sees does not hang on the eye either** (ours: nine reads a pixel a frame, `ringOpen`). Worked out when a tile is painted, it is one read.

## 19.3 Where two materials meet

By their weights alone the border is a blur of both, stones "evenly soiled" by the sand beside them. **By their heights**: each material's height is added to its
weight, and only what stands within a band of the higher one is kept (Mishkinis's rule: the higher of the two less 0.2, each one's share what it stands over that)
[R, gamedeveloper.com]. Sand then lies between the stones and the stones' tops stay clean. It needs a height a material and costs a few sums.
**Ours since 2026-12-13**, with the colours mixed the same way. Nothing to add.

## 19.4 Repetition

| Trick | What it does | Cost | Suits us? |
|---|---|---|---|
| **Several sizes of one picture** | The same material laid small and large, turned: no one size's repeat shows | A read a size | **Ours**: 1.7, 7.3 and 31 m, each turned |
| **Tiling by hexagons** (Mikkelsen, 2022 [R, the same day, later]) | Each hexagon reads the picture from its own random place; three are mixed near their borders. **Each may be turned too**: else a shape one knows is met again always pointing the same way (its figure 6); the slopes are turned back before they are mixed | Up to three reads; the turn a few sums | **Ours**, the weights sharpened so that most of a hexagon is one read, the higher of two shapes over the lower; **not turned yet**: [the ground, part 9](../rust-plan/20-the-ground/09-making-the-textures.md) |
| **Copies strewn** (Quilez [R]) | Each point mixes nine copies of the picture, each moved and turned | Nine reads | No |
| **What stands out laid by the place** | The picture itself holds nothing one could know again; the larger stone or the run of cracks is drawn from the world's seed at its place | None where the ground is kept (the rings) | Our small stones are; the rest to come (part 9). Whole kinds of things laid so, on any base, from sheets of painted pieces: proposed, [part 10](../rust-plan/20-the-ground/10-in-layers.md) |
| **Mixing that keeps the contrast** (Heitz and Neyret, 2018 [A]; Deliot and Heitz, 2019 [A]; Burley, 2019 [F]) | Plain mixing of random tiles dulls the contrast, softens edges, ghosts and makes colours that were not there. The picture's values are made bell-shaped by a table, mixed so as to keep their spread, then turned back; a table a mip for the colours | Two tables a picture, made once | **No**: ours mixes over a narrow rim and by height, which keeps whole shapes. Worth a look only if rims are seen dull |
| **Variation painted over it** | Broad, soft changes of tone and warmth, damper and drier patches | A few noises | **Ours**: 2.6, 11 and 29 m, 16 % of tone |
| **More than one picture a material** | Two variants, chosen by place | The reads stay; memory doubles | Ours has the two, but **chosen by size, not by place** (the middle size reads the second): they do not make two places differ. See the plan |

What breaks repetition best is not in the picture at all: **what decides which material lies where** (the land's own hollows and rises, what water and wind
sorted: [the science](../rust-plan/20-the-ground/02-real-ground.md)). A game's ground reads as wallpaper when its patches are noise.

## 19.5 Mip-maps, and what they lose

A picture shrunk by halves keeps the mean of its colour, which is right, and the mean of its slopes, which is wrong for anything shiny: bumps that glinted each
their own way become one smooth face with one sharp glint, which pops as the eye moves; or the glints are lost and the ground goes dull [R, Hill 2011].

| Mend | What is kept | Cost | Suits us? |
|---|---|---|---|
| **Toksvig** (2005) | How much shorter the averaged normal is than 1: the rougher, the shorter. One number a point, or none if read from the normal itself | A few sums; even in every direction, so some glints come out too wide [R, Hill] | **Yes, in a cheaper form** (below) |
| **LEAN** (Olano and Baker, 2010) | The slopes and their squares: glints stretched the right way | Two pictures in place of one, some 8 times the room; shipped on Civilization V's water [R, Hill]. Its page was not read [F]; whether a patent covers it is unchecked | No: too much room for the ground |
| **CLEAN** | LEAN without the stretch | Half of LEAN's room [R, Hill] | No |
| **From the screen** (Kaplanyan and others, 2016; Tokuyoshi and Kaplanyan, 2019 [M]) | Nothing: how fast the normal changes from one pixel to the next widens the glint | A few sums a pixel | **Yes**: it needs no picture, and works on normals made by rules |

**Ours**: no gloss on dry ground at all, so nothing shimmers yet. With the new light and wet ground it will. **Our layers make this cheap**: each is painted even
all over (no shape one could pick out, by its rule), so what a mip loses of its slopes is nearly one number for the whole layer at that mip. **A table of 22
layers by 10 mips, worked out when the layers are halved** (their means are read back there already), is Toksvig's mend with no room taken and no read added. The
screen's own mend covers what the land's shape adds. Both are steps of the plan.

**Other losses**: a size whose shapes go under a pixel is left unread and its mean taken (ours: no reads wasted on noise); bumps are faded where a point of the
picture spreads over 4 to 16 pixels, so that no blur is lit as a shape (ours).

## 19.6 Not working it out again: kept pictures

A clipmap keeps a pyramid of pictures only round the viewer, each level twice as wide and half as fine, and fills in the edge that comes into reach as one moves
(Tanner, Migdal and Jones, 1998 [R, Wikipedia]). id's MegaTexture stored a whole world so, up to 128,000 points a side, on disk [R, Wikipedia]. Unreal's
runtime virtual texture draws the land's material into such pictures as they are needed and reads them back: "effectively a shading cache", not made again every
frame, eight pieces a frame by default; it keeps colour, normal, roughness and height, **and nothing that hangs on the eye** [R, Unreal's documentation].

**Ours is this already**: six rings round the walker, 2,048 points a side, from 3.9 mm a point to 12.5 cm at 128 m, painted from straight above four tiles a
frame; farther, six levels of pages baked for afar. Which of the tricks above needs a kept picture, and what keeping gives:

| | Needs a kept picture? | What keeping ours gives |
|---|---|---|
| The materials' layers | Kept already: making them again by their rules in each pixel would be some 20 noises a read | Nothing more |
| The ground's colour, slopes and height near | Kept already (the rings) | Where a ring is read, covers and materials are not worked out at all |
| A crevice's share of the sky; the bumps' shade by the sun | **Could be, and are not** (19.2) | Some 9 reads and up to 6 steps a pixel a frame [counted in the shaders; their time is not measured] |
| The band from 130 m to 1 km | Could be: two or three rings more, if what stands there (crowns) is kept apart from what lies, as the pages for afar do | Speed alone, for some 40 MB a ring; to be decided on the speed pass's figures |
| Cone maps | Yes, and dear to make | Nothing (19.2) |
| The roughness lost by mips | A table of numbers, not a picture (19.5) | No shimmer when the ground shines |
| What changes with the weather | **Must not be kept in the colour**: a ground painted wet is painted again when it dries | Kept apart from the colour, it costs one read and a few sums ([section 20](12-the-ground-wet-and-moving.md)) |

## 19.7 Detail at every distance

Games fade a "detail" picture in near the eye and a "macro" one far [M]; ours reads each of its three sizes only while its shapes are wider than a pixel, and
each ring is the mean of the finer one, measured within 0.3 %. A fourth, finer size (grains under a boot) was planned and never timed
([land 16](../land-up-close-plan/16-the-ground-in-relief.md)): **it is the first thing dropped** if the ground must pay for itself, since from 2.2 m up a point of
the finest ring is already 3.9 mm.

## Sources

- Lagarde's and Hill's pages, the chapter of GPU Gems 3, learnopengl's page, Mishkinis's article, Unreal's documentation and Wikipedia's pages, each named where
  it is used: read on 2026-12-23. Mikkelsen's paper was read later that day (jcgt.org/published/0011/03/05); the page of Burley's came back empty; Olano's page did not answer; no copy was looked for.
- GPU Gems 3, chapter 18: developer.nvidia.com/gpugems/gpugems3/part-iii-rendering/chapter-18-relaxed-cone-stepping-relief-mapping
- Hill, "Specular showdown in the wild west" (2011): blog.selfshadow.com/2011/07/22/specular-showdown/
- Mishkinis, "Advanced terrain texture splatting": gamedeveloper.com/programming/advanced-terrain-texture-splatting
- Heitz and Neyret (2018), Deliot and Heitz (2019): eheitzresearch.wordpress.com, their abstracts.
- Unreal Engine's documentation, "Runtime virtual texturing"; learnopengl.com, "Parallax mapping".

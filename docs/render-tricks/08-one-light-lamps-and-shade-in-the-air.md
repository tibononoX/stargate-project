# Render tricks, section 16: one light for every material, lamps by squares, shade in the air

A part of [RENDER_TRICKS.md](../RENDER_TRICKS.md), its index. Written with section 15 for the Rust game's new light (2026-12-23;
[rust-plan 15](../rust-plan/15-the-new-light.md)), under the same constraints and with the same marks: **read** (the text itself), **told** (a page-reading
helper's report), **not read**. What it costs is at the end, with what has to be measured in our own game.

## 16.1 One light, and a painter's answer to it

The question: everything lit by the same light, and still land in bands, crowns as one mass, stone, skin and metal each with its own look.

- **Gooch, Gooch, Shirley and Cohen, 1998** (read, its sections 4.1 and 4.2): technical illustrators show a form by a shift of *hue* as much as of
  brightness, and keep black and white for edges and highlights. Their sum: by (1 + n·l) / 2, a mix from a cool tone (a blue of 0.4, plus 0.2 of the
  thing's own colour) to a warm one (a yellow of 0.4, plus 0.6 of it). Why it reads as true: a sunlit scene **is** lit so, warm from the sun and cool
  from the sky; cool colours seem to go back, warm ones to come forward.
- **Team Fortress 2** (Mitchell, Francke and Eng, 2007, read, its sections 4 and 5): one sum for every character and model. What does not depend on the
  view: the colour × (the light from all round, by the normal + for each lamp, its colour × a *ramp* read at 0.5 n·l + 0.5). The ramp is a strip an
  artist painted: grey on the lit side, **cool in the shade, a thin reddish line where light turns to shade**, and tightened there so that the form
  keeps its gradient but the turn is crisp. What depends on the view (highlights, a rim of light) is added after. Their textures are painted with loose
  strokes, which hold when seen close better than photographs do.
- **What both say for us**: the style lives in **the material's answer**, never in the light. The light that comes in is the same for all and physical: the
  sun's, cut by the shadows; the sky's from above, already cool; the ground's from below; the lamps'. The answer is each kind's own small function of it:
  the land's bands, a leaf's glow and what comes through it, stone's clamps and edge, skin's four tones and rim, a hull's paint. Ours are written so already
  (`litLight`, `crownLight`, `stone`, `person`, `paint_ship`); what is missing is that each reads the incoming light by itself, in copies
  ([the plan's part 01](../rust-plan/15-the-new-light/01-what-there-is.md)).
- **A warm light and a cool shade need no rule of their own**: they come from a sun through air and a blue sky, as the game already works them out. A
  painter's ramp would be a rule of its own for the shade; ours stays the sky's true colour, deepened by each material where its look asks.
- The Witness's own way of lighting was not found written by its makers, and is not described here.

## 16.2 Lamps by squares of the screen and depth

- **Why**: a pixel that asks every lamp whether it is lit costs lamps × pixels. Today's game holds the count down by fixed lists: a torch, twelve points
  of the gate's disc, the kawoosh, nine chevrons, the ten nearest fires, eight lava lamps (`made/lamps.wgsl`), read by every lit pixel.
- **Olsson, Billeter and Assarsson, 2012** (read: the opening, sections 3 and 5 searched): the view cut in **squares of the screen (32 × 32 pixels in
  theirs) times slices of depth that grow with distance**, each as deep as it is wide: near_k = near × (1 + 2 tan θ / S_y)^k. Each such box gets the
  list of the lamps that reach it; a pixel reads its box's list alone. With some 2,400 lamps, a frame of 17 ms (2.3 for the boxes, 1.5 for giving out the
  lamps, 5.6 for the lighting) against 26 ms with squares of the screen alone, on a GeForce GTX 480; squares alone do as well where lamps are few
  and the depth in a square is even; boxes hold up better in the worst views. Up to a million lamps shown.
- **Bevy, on wgpu** (its release notes 0.6 and 0.7, told): the same, for forward drawing. 256 lamps while lists went in a uniform block (WebGL2's
  limit), any number in storage buffers; the count of squares set by the lamps in view; lamps given to boxes by Just Cause 3's way of fitting a sphere
  to a box step by step, some 10 % quicker in some of its tests. Given out on the processor, as far as its pages show.
- **Not read**: Persson's "Practical clustered shading" (Just Cause 2, 2013; its site asks a check) and id Software's talk on Doom (2016; too large).
- **For us**: tens of lamps, a few hundred at most (a camp's fires, a field of lava, a ship's lamps, the gate's). Given out on the processor each frame;
  two lists in the block every shader reads (a box's first lamp and count; the lamps' numbers); the slices from half a metre to where a lamp no longer
  shows, beyond which a pixel reads nothing. Most of an open land's pixels then pay one comparison where today each pays the whole fixed list. The
  fixed limits end; the eye's metering is told of the lamps near from the same list (section 15.1). The `sort` pass already writes lists on the card
  (`Tiles`, `Drawn`, `Burning`: by tile, going by their names; not read here): whether the lamps' can go the same way is the builder's to look at first.

## 16.3 Shade in the air between peaks

Light scattered by the air toward the eye, missing where a mountain stands between the sun and that air: rays between peaks at a low sun, a valley's air
dark while its ridges burn. Five ways, with what each asks.

| Way | What it is | Its look and limit | Cost, published | |
|---|---|---|---|---|
| **A blur toward the light on the screen** | The bright part of the finished picture smeared toward the sun's place (Mitchell 2007, section 12): what the game has, 32 steps at a quarter of the size | Only with the sun in view, only from what is on the screen; no dark valley, no ray from a peak out of view | least | built |
| **Steps along the eye's ray through the sun's shadow picture** | At each pixel, at half size, 16 to 32 steps from the eye to the land, each asking the shadow picture whether its air is lit; noise in the steps' start, smoothed over frames | True rays from any direction; noise or steps where too few; costs with the pixels | none found for a land's scale | |
| **Boxes of air on the view** (Wronski, Assassin's Creed 4, 2014, read; Unreal) | The view cut in 160 × 90 × 64 boxes, their depth growing with distance; each lit once, the sun's shadow read from a blurred, small copy of its pictures (1024 × 256, exponential shadow maps), then summed along each row; in Unreal, and in Wronski's own later trial, kept from frame to frame with an offset that moves | Fog, lamps and shade in one; soft; **50 to 128 m deep in that game**, the far air done otherwise; trails behind a light that moves fast | some 1.1 ms in all (1.6 at twice the boxes; the talk is of that year's consoles, the line itself names no machine); Unreal: 1 ms on a PlayStation 4, 3 ms on a GTX 970 with eight times the boxes | read; Unreal told |
| **Lines from the sun on the screen, with a tree of least and most** (Engelhardt and Dachsbacher 2010; Chen and others 2011; Yusov, Intel 2013) | Rays of light from the sun's place cross the screen as straight lines; few samples along each, more only where a shadow's edge cuts it; along a line the shadow picture is a row of heights, and a tree of its least and most skips what is all lit or all dark | Made for a land's shadow over a whole view, crisp rays; much to build; Intel's says it runs on its built-in graphics, with no figure | none read | Intel's page told; the papers **not read** |
| **A map of the horizon round each place** (Max 1988; Fritsch and others, DLR, 2025: [part 13](../rust-plan/13-one-flow-from-space.md)) | For each place of the land, how high the land stands in 8 or more directions; whether a point of air is lit is one reading and a comparison, at any distance | Soft shade at the scale of ranges; made once with the world; no thin ray | 0.55 ms on an RTX 4090, 2.9 ms on an RTX 2050 at 1920 × 1080, for the land's own shade | in our docs |

**What the game already has to feed them**: the land's own shadow picture (2048², 40 km each way by the ground: a point every 39 m; up to 2,600 km from
high up; drawn again seldom, some 0.3 ms: `the-lands-shadow.md`), which is exactly the picture the second and fourth ways step through; the sun's two near
pictures for trees, rocks and the gate (too near and too fine for peaks: theirs is the weather's fog among the trees); and the far air's picture, 96 ways
round × 64 distances × 20 heights, summed again only when the eye moves, where each step already knows where it is and can ask whether it is lit.

**What we take** ([rust-plan 11](../rust-plan/11-planets-from-space.md), B3, said it first): two halves, the sure one first.
1. **The far air's own steps ask the land's shadow**, and beyond its reach the horizon's map: valleys' air dark under lit ridges, a range's shade lying
   in the haze, the world's own shadow at dusk (in the sum already). No new pass; part 11 reckons some 0.1 ms. 96 ways round is 3.75° each: 1.3 km wide
   at 20 km, so broad shade, never a thin ray.
2. **Rays at a pixel**, where a low sun makes them: the second way, at half size, through the same shadow picture, only the sun's own share of the
   air's light cut (what the sky and the many bounces give is not), smoothed over frames. Part 11 reckons 0.5 to 1 ms at 2560 × 1440: to be measured,
   and to run only when the sun is low enough for a peak's shade to cross the view. The fourth way is what to turn to if that is too dear.
The boxes are the weather's, for fog near that a lamp or a gap in the crowns lights ([the weather, part 09](../rust-weather-plan/09-fog-storms-heat-and-the-gate.md)).

## 16.4 What it costs: published figures, and what must be measured

Published, each with its own card and size; none is ours.

| What | Figure | Where from |
|---|---|---|
| A pass over the whole picture, ours | smoothing 0.17 ms, the copy kept 0.07 ms, at 2560 × 1440 on the RTX 4060 Ti, Direct3D 12 | `smooth-edges.md` |
| Bloom, 7 or 8 sizes | 0.72 to 0.79 ms at 1920 × 1080, Radeon RX 5600 XT | Froyok (told in summary) |
| Boxes of air, 160 × 90 × 64 | 1.1 ms (2014, no machine named); 1 ms PlayStation 4, 3 ms GTX 970 with eight times the boxes | Wronski (read); Unreal (told) |
| A horizon map's shade | 0.55 ms RTX 4090, 2.9 ms RTX 2050, 1920 × 1080 | part 13 |
| Lamps in boxes, 2,400 of them | 2.3 + 1.5 + 5.6 ms, GTX 480 (2012) | Olsson (read) |
| DLSS alone, to 2560 × 1440 from a quarter | 0.68 to 4.01 ms on an RTX 3070 by its model | NVIDIA (read; section 15.4) |

**The game's own room** (rust-weather-plan 11): 10 ms on the card; standing at world 3000's gate some 9 (the land 4.05, trees 3.6, things and grass
0.8, the sky 0.4); about 1 ms left as of 2026-12-22, none since the ground's work of the 23rd (a wood 18.4 ms: plant-maker-plan 22), and the weather asks for some too. So nothing here is taken on a published figure. **To be measured in our game**, at
2560 × 1440 on the owner's card, alone (`--timing`), in the plan's own views:

1. The scene's picture in 16-bit floats in place of 8 bits: every pass that draws into it or blends over it (twice the bytes written).
2. The curve taken out of every program: an exponential and four roots less for each pixel drawn, drawn-over ones too. A gain; how much.
3. The pass that tones, alone; and the same with the bloom and the rays added in it.
4. The smoothing in light: with the weight, and through today's own numbers (nine samples each through the curve).
5. The bloom: from half the size, and from a quarter.
6. The lamps: today's fixed lists against the boxes, by the gate at night with the kawoosh, in a field of lava, in open land with none.
7. The shade in the air: the far air's steps asking the shadow (when the eye moves); the rays at half size, by their steps (8, 16, 32).
8. The memory: 15 MB more for the scene (4 bytes a pixel more at 3.7 million), the bloom's pictures, the lamps' lists.

## Sources

- Gooch, Gooch, Shirley, Cohen, [A non-photorealistic lighting model for automatic technical illustration](https://users.cs.northwestern.edu/~bgooch/PDFs/gooch98.pdf) (SIGGRAPH 1998)
- Mitchell, Francke, Eng, [Illustrative rendering in Team Fortress 2](https://steamcdn-a.akamaihd.net/apps/valve/2007/NPAR07_IllustrativeRenderingInTeamFortress2.pdf) (NPAR 2007)
- Olsson, Billeter, Assarsson, [Clustered deferred and forward shading](https://www.cse.chalmers.se/~uffe/clustered_shading_preprint.pdf) (HPG 2012)
- Bevy, [0.6](https://bevy.org/news/bevy-0-6/) and [0.7](https://bevy.org/news/bevy-0-7/), on its lamps in boxes
- Wronski, [Volumetric fog](https://bartwronski.com/wp-content/uploads/2014/08/bwronski_volumetric_fog_siggraph2014.pdf) (SIGGRAPH 2014, with its notes)
- Unreal's manual, [Volumetric fog](https://dev.epicgames.com/documentation/en-us/unreal-engine/volumetric-fog-in-unreal-engine) and
  [Sky atmosphere](https://dev.epicgames.com/documentation/en-us/unreal-engine/sky-atmosphere-component-in-unreal-engine)
- Intel, [Outdoor light scattering](https://github.com/GameTechDev/OutdoorLightScattering) (Yusov; archived since 2021, its licence told two ways: to check before any use)
- Not read: Hillaire, "A scalable and production ready sky and atmosphere rendering technique" (2020; too large, its other copies shut), on which
  [the real sky's plan](../REAL_SKY_PLAN.md) already rests; Hillaire's "Physically based and unified volumetric rendering in Frostbite" (2015; its page is gone)

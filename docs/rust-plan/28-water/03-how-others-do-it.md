# The water, 3: how others do it, and what fits us

Part of [the water made anew](../28-water.md). Looked up on 2026-12-27: pages read by a helper that opens pages, its reports read by me; searches' answers where said. **[R]** the page read whole; **[R-]** in part; **[S]** a search's answer only; **[M]** from memory. Few give a cost: where none is given, none is made up.

## The ways there are

| Way | Who, and what they say | Fits us? |
|---|---|---|
| **Slopes alone on a level sheet**, the waves wider than a pixel leaning it, the narrower ones in its roughness | Bruneton, Neyret and Holzschuch 2010; **ours today** (`sea.wgsl`), without their moved mesh | It stays: it is why the sea is the same from orbit to a boot with no switch. It lacks only what a height gives |
| **A mesh moved by a sum of waves** (Gerstner: each point moved up and towards the crest, which sharpens crests) | GPU Gems 1, chapter 1 [R-]: four waves on the mesh, some fifteen in a picture of slopes; a wave is moved in full where it is four mesh edges long, not at all at two; the sum of the waves' steepness kept under 1, or crests loop. Catlike Coding [R]: the same, three waves | **Yes, for the sea near the eye**: our waves are that sum already, so the mesh and the light read one rule. The owner's choice (part 6) |
| **A mesh moved by pictures of heights**, made each frame by an FFT, in levels of 256 by 256 points, each twice as wide, the widest 4 km | Crest [R: its notes, two versions; its two talks' abstracts]; Sea of Thieves [R: abstract; S]: an FFT sea after Tessendorf 2001, made their own by foam and colour; a Godot sea [R]: an FFT in levels, one level made again a frame | **Yes since 2026-12-30** ([part 7](07-real-waves-and-simulated-water.md)). It was a no: a picture of waves repeats where it ends (several, of widths that share no whole number, do not in sight), and the browser was thought to lack its passes, which the game runs there already |
| **Rings of mesh round the eye**, finer near, scaled as the eye climbs, a skirt to the horizon | Crest's first talk [R: abstract]; World of Warships [R: abstract]: "stable geometry at distance" | **Yes**, for the sea's mesh; past it our level sheet is the skirt |
| **Foam where the surface folds**: where the waves' sideways moves close up (a number under nought), white comes, grows, and fades | The Godot sea [R]: grows steadily, fades as a decay; Sea of Thieves [S]: a picture that feeds on itself and spreads, more foam in a storm, none in a calm but round things | **Yes, without the picture**: the fold is our own sum of cosines, at hand in `wavesAt`; what lingers is told from the same sum a moment earlier |
| **Looking through**: the picture behind, shifted by the slopes, thicker with depth | Catlike Coding [R]: the shift by the slopes times a strength, less where shallow, taken again unshifted where it lands on something before the water; fog by `exp2(-density × depth)`. GPU Gems 2, chapter 19 [R]: the same with a mask of what stands before | **Yes**: needs the bed drawn and the water drawn after it. Our colours lost by depth are better than their one fog |
| **Light on the bed** | GPU Gems 1, chapter 2 [R]: the waves' own slope at the place over the bed, the ray bent down to the bed, bright where it meets the sun; five sizes of waves | **Yes**, from our own sum |
| **Waves that break on a shore** | Horizon Forbidden West [R: abstract; S]: breaking waves from simulations made beforehand, laid as local shapes along wave fronts, with tools for artists; "years" of work. Call of Duty WWII [R]: the same from a film tool | **No**: authored for one coast, and we have a galaxy of them. Ours are by rule, from the depth |
| **Shallow water worked out as it runs** | Photon [R]: a grid of 512 by 512, 1 m a point, five kept pictures: **0.5 ms** on a PlayStation 5; its water some **2 ms** with water over most of the screen, half of it mirrors | **Yes since 2026-12-30**, on the owner's wish ([part 7](07-real-waves-and-simulated-water.md)) |
| **Things that touch it as travelling packets** | Wave particles, Yuksel 2007 [R]: packets turned into heights on the card; three boats at 170 frames a second on a card of 2007 | The idea fits (a few movers, their wakes); as a rule a pixel reads, not as packets |
| **Mirrors** | Far Cry 5 [S]: flat mirrors dropped once water could slope; the walk over the screen kept. [Reflections](../../render-tricks/15-reflections.md): drawing the world twice, no; a walk over the screen's depth 0.2 to 0.5 ms guessed | The walk, for calm water alone |
| **Light through a crest** | Atlas [R: a blog's account]: four made-up shares by how the crest faces the sun and the eye | A touch of it: painterly, from the wave's height and the star's way |

## What nobody does that we must

- **From orbit to a boot.** Every sea above ends at 4 km or at its mesh. Ours has no end: so the moved mesh and all that is near must fade into the sheet, each wave as it grows narrower than what holds it.
- **Any world.** Their sea is one sea: one gravity, one air, one water. Ours is told by its world.
- **No artist.** Their shores are placed by hand.

## Sources

Catlike Coding, "Waves" and "Looking Through Water": https://catlikecoding.com/unity/tutorials/flow/waves/, https://catlikecoding.com/unity/tutorials/flow/looking-through-water/ [R].
GPU Gems 1, chapters 1 (M. Finch) and 2 (J. Guardado, D. Sánchez-Crespo), GPU Gems 2, chapter 19 (T. Sousa): https://developer.nvidia.com/gpugems/ [R-, R, R].
Crest: https://crest.readthedocs.io/en/4.23.0/user/system-notes.html, https://crest.readthedocs.io/en/4.9/user/technical-information.html, https://crest.readthedocs.io/en/stable/user/performance-guide.html [R]; H. Bowles, SIGGRAPH 2017 and 2019, abstracts at https://advances.realtimerendering.com/s2017/index.html and /s2019/index.htm [R].
"Rendering Rapids in Uncharted 4", C. Gonzalez-Ochoa, 2016; "Rendering Water in Horizon Forbidden West", H. Malan, 2022: abstracts at https://advances.realtimerendering.com/ [R]. Neither talk was read.
"The Technical Art of Sea of Thieves", Ang, Catling, Cifariello Ciardi, Kozin, 2018: https://history.siggraph.org/?p=84316 [R: abstract]. "Sea Surface Visualization in World of Warships", Y. Kryachko, 2016: https://history.siggraph.org/?p=87572 [R: abstract].
GodotOceanWaves: https://github.com/sebbasim/GodotOceanWaves [R]. Photon Water System: https://80.lv/articles/developing-a-next-gen-water-rendering-solution-for-games/ [R]. Wave particles: http://www.cemyuksel.com/research/waveparticles/ [R]. K. Kozacisce's notes: https://konstantinkz.github.io/blog/water [R].
Not read: Tessendorf's notes of 2004 (a file the helper could not read); "Water Rendering in Far Cry 5" (its slides not found); Bruneton's paper again (ours follows it: [the sea as it is seen](../../../rust/docs/systems/the-sea-seen.md)).

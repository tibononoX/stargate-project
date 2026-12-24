# A ground's texture proposed

What a kind of ground looks like is one rule, `painted` (`world/rules/made/inputs.wgsl`): at each point of a square that repeats, its tone (how light it is against its colour) and its height, both 0 to 1. A proposition is another `painted` for one kind, in a file the Ascended Editor alone reads ([the Texture Viewer](../systems/the-texture-viewer.md)); the game has none of it.

1. **Its file**: `ascended/textures/<kind>/<letter>.wgsl` (`grass`, `earth`, `litter`, `rock`, `scree`, `snow`, `sand`, `humus`, `gravel`, `crust`, `mud`; `a`, `b`, `c`).
   ```wgsl
   // What it is after, in a line: "wind ripples 8 cm apart, sharper on their lee side".
   fn painted(uv: vec2f) -> vec2f {
     return paintedToday(uv);
   }
   ```
   `uv` goes from 0 to 1 over the square, and what is painted must meet itself at its edges. `fr.u_paint_variant` is which of the kind's two faces, 0 or 1; `fr.u_paint_seed` its world's. `paintedToday` is the game's own (earth's, sand's and rock's looks: `groundFace_(n, uv)`, with `//! uses: ground/faces`); the game's noises that repeat (`fbm`, `cells`, `dome`, `stick`: `world/rules/made/groundPaint.wgsl`) may be used without saying so. More to paint with, by `//! uses: ground/painting` at the file's top: `swells_`, `plates_`, `splits_`, `things_` (stones, clods, crumbs, by size), `ripples_`, `slabs_`, `bent_`, `joints_`, `beds_`, `pits_` (`draw/shaders/ground/painting.wgsl`). A line `// Its colours by the scale.` has its light and dark read as colours, hollows of a stronger hue and tops greyer, with patches of both (`draw/shaders/ground/scale.wgsl`); an ice's file says `// Its colours by the scale, seen into.`, `, dusty.` or `, in plates.` for one of its three others.
   No loose thing in it that could lie on another ground too: stones are a sheet of their own (`ascended/textures/on/stones.wgsl`), laid on any kind.
   How large a thing is: the first face is laid each 1.7 m, so a stone of 5 cm is 0.03 of its square, and again each 31 m; the second each 7.3 m (snow and sand: the second each 7.3 and 31 m). A height of 1 stands 1.2 % of the square's side over a height of 0 where it is lit: 2 cm at 1.7 m.
2. **Seen**: the editor open on the Texture Viewer, that kind: it is there beside today's, painted again each time it is saved. A wrong line is said in its tab, by its number.
3. **Its pictures**, by orders ([driving](driving-an-open-copy.md)): `ground "Sand" "Low sun" "10 m"` shows it so, `ground "Earth" "Woods"` in the colours of another land; `ground "Snow" "Stones 30 60 1.5"` with stones laid on it, so many of the small and of the large in a hundred, 1.5 cm deeper in it; `grounds "Sand" sand.png` writes its sheet, each light, distance and shape, today's beside its propositions; `grounds "Sand" sand.png today's b`: beside B alone.
4. **Chosen by the owner**: its rule goes in the game's `painted` in the place of that kind's, its file is taken away, and what reads the kind's tones and bumps (`G_TONE`, `G_BUMP`) is looked at again in the game.

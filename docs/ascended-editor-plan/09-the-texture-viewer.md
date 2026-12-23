# 09. The Texture Viewer

**Asked**, the owner, 2026-12-23: "Texture viewer will be needed in the AE too, so I can check each types properly under decent lighting condition, before even thinking of
implementing it in game". It is step T1 of [the ground's textures](../rust-plan/20-the-ground/09-making-the-textures.md), which says what will be judged in it. **Its start was agreed the same day** ("Yes, start it"): Tool - Ascended
Editor has it. **Begun 2026-12-23: its design below, nothing to be seen yet.**

## What it is

- **Its view**: one more choice over the View, "Textures", as the Model Viewer's is ([06](06-the-model-viewer.md)): a piece of ground alone on a plain backdrop, laid, seen in depth and lit by the
  game's own rules, never by a second copy of them.
- **Its tab**, in Tools: the kind, the proposition, the light, the distance, what is shown.

| | What it offers |
|---|---|
| **The kind** | A dropdown: the eleven, then ice and clinker once painted; its first or second face |
| **The proposition** | Today's, A, B, C. A proposition is a file of its own that the editor alone reads, painted again when it is saved, so none is in the game before it is chosen |
| **Side by side** | Two to four at once, turned and lit together: today's beside A, B, C |
| **The light** | A good one to begin with: the sun at 35° from the side, an open sky, a set exposure. Then noon, a low sun (10°), overcast, shade; the sun turned by hand; or a real world's own |
| **The distance** | At a boot, standing, 10 m, 60 m from above, 300 m; or turned and drawn near by hand |
| **The ground's shape** | Flat, a slope of 30°, a hollow and a rise, two kinds meeting |
| **The size** | The man standing on it, or a metre's mark, on request |
| **The colours** | Those of the world opened, by a cover; or a plain grey, to judge the relief alone |
| **What is under it** | One of its three sizes alone; its tone, its height, its colours; the hexagons' edges; its relief in depth on or off |
| **Its numbers** | Even, repeat, grid, sizes ([what each is](../rust-plan/20-the-ground/09-making-the-textures.md#checked-by-numbers-then-by-eye)) |
| **Pictures** | The same views of every proposition of a kind on one sheet, by one order (`drive.mjs`): how the owner is sent pictures |

Wet, frozen and dusty come in it with the ground's steps that make them (G6, G8, G9).

## How it is made (2026-12-23, from the code, before building)

- **A view of its own that is no world**, as the Planet's: a piece of ground drawn by the editor over a plain backdrop. No second copy of a world is made, so it opens at once, and it can be flat, on a
  slope, hollow, or two kinds meeting, which a world's land would not give when asked. What it needs of a world (its colours, its seed) it takes from the one the editor runs.
- **The game's own pass, cut, never copied.** What the near ground looks like is in one text of the game's, `rust/draw/shaders/made/near_packed.wgsl`: its kinds, their colours, their relief in depth
  with its shadow, their laying, their light, the eye's curve. The viewer reads that text as it is on the disk and changes it in some eight places, each found by its own words: where the ground's place
  comes from, which cover and kinds are there, which light falls, and its end (no air between, no planet afar). A place not found, or found twice, is an error said in the view, and a test holds each:
  a change of the game's ground is in the viewer the same day, or the test says where it is to be cut again. A second copy would drift.
- **A proposition** is a file of the editor's, `rust/ascended/textures/<kind>/<letter>.wgsl`: the rule `painted` of that kind, put in the place of the game's when its two layers are painted, by the
  game's own painter (`made/pass_paint.wgsl`). Every other layer stays the game's. The folder is looked at as the shaders are: saved, it is painted again; wrong, its line is said.
- **Side by side**: the same ground drawn in as many parts of the view, each with its own painted layers, by one eye and one light.
- **What it costs a player**: nothing. None of it is in `draw` or `desk`, but a way to ask a world for the numbers it is drawn with.

## Its phase

| Phase | What | Done when | Hours |
|---|---|---|---|
| AT1 | The view, the tab, today's eleven kinds; propositions from files; side by side; the lights; the sheet of pictures | A kind in it is the game's own ground to a step of 255, same light and place (a test); a proposition's file saved is seen within a second or two; the owner has looked at the eleven | 7 to 11, a guess |

What it needs of the game: the rules that paint a layer and lay it are pieces already (`world/rules/made/inputs.wgsl`, `groundPaint.wgsl`; `draw/src/paint.rs` paints a layer at a time). A door
to paint another rule in a layer's place is new, and is the editor's alone. A player's game gains nothing and pays nothing.

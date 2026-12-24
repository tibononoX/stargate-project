# The Texture Viewer

## Job

A tool of the Ascended Editor (the owner, 2026-12-23: "so I can check each types properly under decent lighting condition, before even thinking of implementing it in game"; its plan [09](../../../docs/ascended-editor-plan/09-the-texture-viewer.md)): a piece of ground alone in the View, one of the eleven kinds the game paints at a time (or two that meet), today's beside propositions of the editor's, with stones laid on it or not, by a light chosen, from any distance.
**Not its job**: how a kind is painted, laid, seen in depth or lit (the game's: [the ground](ground.md), [the land's colours](the-lands-colours.md)); saving or changing anything of the game; putting a proposition in the game (done by hand, once the owner chose it: [the recipe](../recipes/a-ground-texture-proposed.md)).

## Owns

- `ascended/src/textures/mod.rs`
- `ascended/src/textures/kinds.rs`
- `ascended/src/textures/look.rs`
- `ascended/src/textures/cut.rs`
- `ascended/src/textures/faced.rs`
- `ascended/src/textures/mossed.rs`
- `ascended/src/textures/laid.rs`
- `ascended/src/textures/fallen.rs`
- `ascended/src/textures/proposed.rs`
- `ascended/src/textures/asked.rs`
- `ascended/src/textures/figures.rs`
- `ascended/src/tools/textures.rs`
- `ascended/src/host/grounds.rs`
- `ascended/shaders/told.wgsl`
- `ascended/shaders/viewed.wgsl`
- `ascended/shaders/written.wgsl`
- `ascended/shaders/no_rings.wgsl`
- `ascended/shaders/no_shade.wgsl`
- `ascended/shaders/no_lamps.wgsl`
- `ascended/shaders/scale.wgsl`
- `ascended/shaders/laid_by.wgsl`
- `ascended/shaders/fallen.wgsl`
- `ascended/shaders/plates.wgsl`
- `ascended/textures/earth/*`
- `ascended/textures/rock/*`
- `ascended/textures/sand/*`
- `ascended/textures/snow/*`
- `ascended/textures/grass/*`
- `ascended/textures/litter/*`
- `ascended/textures/scree/*`
- `ascended/textures/humus/*`
- `ascended/textures/gravel/*`
- `ascended/textures/crust/*`
- `ascended/textures/mud/*`
- `ascended/textures/ice/*`
- `ascended/textures/on/*`
- `ascended/shaders/crystals.wgsl`
- `ascended/shaders/faced.wgsl`
- `ascended/textures/stones/*`
- `ascended/shaders/moss.wgsl`
- `ascended/tests/textures.rs`
- `draw/src/alone.rs`

**Door**: in the editor, Windows › Tools › Texture Viewer: its tab, and "Textures" over the View; by orders, `ground` and `grounds` ([a copy driven](a-copy-driven.md)). In the crates: `Views::want_textures`, `Views::ground`, `Views::grounds`; `ascended::textures::Textures`, `textures::look::Look`, `textures::kinds::KINDS`; `draw::alone` (`Alone`, `Painter`, `layout`, `bind`, `SHARED`) and `Scene::lent`, a way to draw by a scene's own numbers with a program no frame has.

Door sum: `b01bad87`

## In and out

In: the numbers of the frame of the world's view as it last was, its ground's painted layers and their means; the game's shaders and the propositions' files, as they are on the disk; the mouse over the View. Out: its picture, lent to the painter; what it keeps in the editor's state (its kind, its light, its eye...).

## How it is built

**The game's own pass, cut** (`cut.rs`): what the near ground looks like is one text, `draw/shaders/made/near_kept.wgsl` and the rules it uses. It is read from the disk and cut at some twenty places, each found by its own words, once, or nothing is drawn and which it was is said: where the ground is, which covers and kinds are there, which light falls on it, one of its sizes alone. Each goes on to a rule of `ascended/shaders/told.wgsl`. Whole modules are put in the place of others, as the game's own tiles have them (`draw/shaders/programs.txt`): no fire, nothing far, no air between, no ring, no shade, no lamp. A ground's rule changed is so in the viewer the same moment.

**What it is told** (`look.rs`): `Told_`, a block of its own (the eye, the part of the picture, the kinds, their covers, the light), and a copy of the world's `Frame` with the piece's own in place: its sun, its near ground's rules at every distance, no weather, no sea. Level ground is made as light for the eye by each light, so that two lights are judged by what they show, not by how strong they are; the world's own light keeps its world's eye.

**A kind alone** is what its cover would lay, all of it: the covers' shares are set, then the bare ground's kinds (humus, gravel, crust, mud), the turf's (grass, litter), the steep's (rock, scree). Two that meet mix by their heights, as in the game. A kind is painted in light and dark alone: its colours are the land's it lies in (`Look::land`, any of the game's covers; to begin with the kind's own, `Kind::cover`), of the world opened.

**A proposition** (`proposed.rs`): a file `ascended/textures/<kind>/<letter>.wgsl` with its own `painted`, put in the place of the game's for that kind's two layers. The game's layers are copied, those two painted over, halved by the game's own program, their means read back. Its file is looked at five times a second. What they are painted with, `draw/shaders/ground/painting.wgsl`: swells, cracked plates, stones laid by size, the wind's ripples, slabs, each of which meets itself at the square's edges. By a line of its own ("Its colours by the scale.") its light and dark are read as colours by `draw/shaders/ground/scale.wgsl`: hollows darker and of a stronger hue, tops paler and greyer; and the ground is of a stronger hue, greyer or damp in patches a stride or two wide, no hue but its own; else as the game has them. The grass's is read as three (`draw/shaders/ground/sward.wgsl`, painted; `ground/sward_tones.wgsl`, read): soil, grass or straw by the band its tone is in, its light by where in the band; all three its world's own, as its standing grass has them (`strawHere_`). Its first face is laid 1.7 m wide alone, where its stones and its cracks are, and seen in depth by it; its second, broad, 7.3 and 31 m wide (as the game lays all of its looks, whose paints are the game's own since 2026-12-24): two sizes of one row of columns crossed each other.

**The stone** (`draw/shaders/ground/stone.wgsl`; [by its stone](../../../docs/rust-plan/20-the-ground/11-by-its-stone.md)): a painting is told which of the six its world is made of (`Frame::u_paint_rock`, the game's own since 2026-12-24) and whether things grow there (`u_paint_life`: no lichen on a lifeless world), and rock, scree, gravel and laid stones take from it how they break, how sharp, how flat, their crystals, bubbles, beds. The tab's "Its stone" is the world's own or any; another painted again. **Ice** ([its design](../../../docs/rust-plan/20-the-ground/15-ice.md)): three of the game's own since 2026-12-24 (A, B and C, `draw/shaders/ground/ice_faces.wgsl`; D, a lake's, is still but proposed), all shown here as propositions, today's being its snow: painted in the snow's two layers (`Kind::paints`), and `Told_.fell.w` says that what is laid as snow is ice, by which of four scales it is coloured (`scale.wgsl` `frozen_`; a file asks by its line, `proposed.rs` `SCALES`): weathered, clear, dusty, a frozen lake's. The second and the last are seen into (`clear.wgsl`, `plates.wgsl`): the walls of their cracks and seams, and what lies under, by the way one looks, each frame; it shines as wet ground does (`shineTold`). Its cracks and holes: `frozen.wgsl`.

**What is laid on a kind** (the game's own rule, `draw/shaders/ground/laid.wgsl`, its sheets the viewer's: `laid_by.wgsl`; the design: [the ground in layers](../../../docs/rust-plan/20-the-ground/10-in-layers.md)): a sheet of sixteen pieces, painted as a proposition is (`ascended/textures/on/`), each laid whole at a place, a turn, a size and a depth of its own, on three grids. Its middle is anywhere in its cell and it may cross the edge, so a place reads the four cells nearest it: pieces kept inside their cells stand in rows, and the grid is seen. The fallen leaves are laid the same way. It shows where it stands higher than the ground there, so ground lying deeper over them hides the small ones first. How it sits is the ground's, by kind: its colour washed over the piece's foot, its rise against it, the wind's tail on sand, a ring of thaw on snow. It takes the place of the small stones the game lays there.

**Fallen leaves** (`fallen.rs`, `fallen.wgsl`, their shapes `draw/shaders/ground/leaf.wgsl`; [the design](../../../docs/rust-plan/20-the-ground/12-fallen-leaves.md)): a second sheet, laid over the ground and over the stones, how many and how fresh by the season and by how much of a wood is over them; their colour the wood's leaves' of that season, going to the floor's brown. Litter is painted with the same leaves.

**A rock's propositions** (`faced.rs`), on the Nature Viewer's stones ("Its paints" under "shown"): the same stone by the game's paint, then by each of `ascended/textures/stones/<rock>/a|b|c.wgsl`, two pictures each (freshly broken, worn), painted after the ground's layers in a copy of them (`Scene::ground_lent`). The stones' own program is asked for again with `ascended/shaders/faced.wgsl` in it, which lays them: a broken stone's face by face, chips off its edges, a worn one's from three sides; a layered rock's beds it draws itself, straight planes through the stone; then what grows on it, lichens, then moss, each from two more pictures (`lichen/a.wgsl`; `moss/a.wgsl`, laid shoot by shoot with `ascended/shaders/moss.wgsl`): their height says what comes first, so little or much grows from the same picture. Files looked at four times a second; none asked for, the view has its own program and layers again.

**Drawn** (`laid.rs`) once for each part of the view, only when something of it is another: at rest it costs nothing. **Its figures** (`figures.rs`), while their part of the tab is open: a kind's two faces and 60 m of it from above read back once, turned into waves on the pool: how even, along one way or not, how many sizes of shapes, how like itself once moved.

## What is modular

- **A kind**: its line in `KINDS` (its cover, for its colours; its folder).
- **A proposition**: its file, its folder's line above if it is new; that each is a program: `every_proposition_is_a_program`.
- **A thing to lay on a kind**: its line in `THINGS` (`kinds.rs`), its sheet in `ascended/textures/on/`; how each kind of ground takes it: `onLies_` of `draw/shaders/ground/laid.wgsl`.
- **A stone**: its line in `STONES` (`kinds.rs`) and its case in `itsStone_` (`stone.wgsl`). **What falls**: its line in `FALLEN` and its year in `LIE` (`fallen.rs`).
- **A rock's paints**: its folder under `ascended/textures/stones/`, its line in `ROCKS` (faced.rs), and which stones wear it: `Stones::faced` (families/stones.rs).
- **A light, a distance, a shape**: its line in `kinds.rs` (a shape: its rule in `told.wgsl` too).
- **A sheet's view**: its line in `asked.rs` `SHEET`.

## What must hold

- It is the game's own ground, the same place by the same light, to a step of 255; each kind is to be seen, no two the same; today's rule as a proposition is today's; both sides without the air between, which the viewer leaves out (a slight blue over the farthest ground in the game); a wrong one says its line and what was painted stays: `it_is_the_games_own_ground`.
- Stones laid on a ground: none asked for, it is the game's; laid, they are seen on any kind, fewer as it lies deeper over them; leaves, none under no wood, many in autumn: `it_is_the_games_own_ground` (`laid_on`, `fallen_on`), `they_follow_the_year`.
- Each place it is cut at is there, once, and each rule the near pass asks of the rings, the shade and the lamps has its stand-in (`no_rings.wgsl` and the like): `the_games_ground_is_cut_where_it_is`, a second long, for whoever changes the near ground's pass. A proposition takes its kind's place alone: `a_proposition_paints_in_its_kinds_place`.
- Its figures tell what they say: `ripples_lie_along_one_way_and_grains_along_none`, `a_square_lighter_than_the_rest_is_not_even`, `what_repeats_is_found_and_how_far_apart`.

## Why so

A second copy of the ground's rules would drift from the game's, and what was chosen in it would not be what the game shows. A world's own land gives no flat, no even slope and no one kind alone on request, and would have to be made.

## Cost

Nothing in the game or in a player's build. In the editor: nothing until it is opened, then some 80 MB of the card's memory a proposition shown (each has a copy of all the game's layers), and as much for what is laid on it, and a draw only when something of it is another; its program takes 28 s to make the first time on a card, then is kept. What each proposition would cost the game to paint is told by `what_a_layer_costs_to_paint`, and what stones laid on a ground take of a frame by `what_stones_on_a_ground_cost`: timings run by hand ([the figures](../../../docs/rust-plan/20-the-ground/09-making-the-textures.md#what-a-layer-costs-to-paint)).

## State

AT1 is all there (2026-12-23): what is left of it is the owner's look at the eleven. Propositions of all eleven kinds since 2026-12-24 ([the ground's textures](../../../docs/rust-plan/20-the-ground/09-making-the-textures.md)): earth, sand and rock have three each, to be kept, the others two; stones to lay on any kind and fallen leaves, for the owner to see; wet, frozen and dusty ground, ice and clinker come with the ground's steps that make them.

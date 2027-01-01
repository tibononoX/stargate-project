# 08. Better land and details: how, and when

Part of [RUST_PLAN](../RUST_PLAN.md). Asked by the owner, 2026-12-17: how each improvement to the land fits the new architecture, and whether it comes **during** the conversion or **after** it ("instead of writing old code might just be better to
upgrade straight away?"). **Agreed by the owner the same day** ("Yes, add it"), 6 included. Hours are guesses; the table below says what was meant then.

**Where it stands** (2026-12-26). 9, 12 and 13 are World - Better land's since that day, on the owner's word ("have a session handle Better land, erosion with tracks and caves"):

| | |
|---|---|
| 1, 3, 4, 7 | Built during the conversion |
| 2 | Measured, and not worth building then: the kept ground (3) had taken what was to be gained |
| 5 | The new light's (lamps by squares: [15](15-the-new-light.md), L3); till then the ten nearest fires |
| 6 | The look it was for is met another way, by a finer mesh ([13](13-one-flow-from-space.md), step 4). The mesh split by its error is not made: it would give speed only, and is offered to "Speed" |
| 8 | Built: [13](13-one-flow-from-space.md), step 6, on all land with air |
| 9 | **Done on 2026-12-29**, [shown on four worlds](25-erosion/04-shown.md): the land comes down to its great rivers since 2026-12-27 ([ER1](25-erosion/03-the-steps.md#er1-the-land-graded-to-its-great-rivers)); a range's foot (ER2) measured and not needed; deltas and fans by their river's load since 2026-12-28 (ER3); glaciers' valleys only where the ice came, as wide as what fed it, their side valleys hanging, since 2026-12-29 (ER4). The valleys inside mountains are done by [18](18-where-mountains-stand.md), steps 5 to 7 |
| 10 | In part: moss, small stones, litter and wet hollows |
| 12 | **Done on 2026-12-27** but T5: boots and the jumper leave their marks, painted, fading, kept in a file and heard ([the steps](26-tracks.md#the-steps)). The boot in soft ground (T5) waits for the snow's own plan |
| 13 | Begun on 2026-12-29, [its own plan](27-caves.md): lava tubes one walks into, with their dark, their snow and their echo (C1 to C8), and limestone's halls with their dripstones (C9, begun on the 30th), arches and hollow walls of rock (C10, the same day); walls of real rock are next (C12), then sea and ice caves and gates in caves |

**Research first** (the owner, 2026-12-26, in the evening: "Have Doc - Research and plans do a detailed, step by step research on your plans first, so you know what you have to do"): 9, 12 and 13 are researched by Doc - Research and plans before anything more is built. What was written of 12 before that word, not built nor tried, waits on World - Better land's branch.

## The answer

**Build the new way during; turn it up after.**

- **Never write old code that the new design throws away.** Where today's way is a limit (32 covers, ten fires, lists read back from the card), the new one is written at once.
- **But first set it to today's numbers.** Today's picture is the only test that says a wrong pixel is wrong. New machinery at today's settings can be compared; new machinery with a new look cannot, and two causes in one pixel cannot be told apart.
- **The land's own shape waits.** Its rules are already moved (phase 2) and drawn (phase 3): there is no old code left to spare there. Changed now, it would move every tree, gate and view that phases 4 to 6 are held to.

| | What | When | Where | More time now | Changes the look |
|---|---|---|---|---|---|
| 1 | The card picks trees, grass, stones | **During**, already planned | phase 4 | none | no, at today's amounts |
| 2 | Each ground costs only where it is | **During** | phase 4, first | 1 to 2 h | no |
| 3 | Standing on the ground made drastically quicker: the near ground kept | **During** | phase 4, with 2 | 2 to 3 h | no |
| 4 | Shadows kept till something moves | **During**, already planned | phase 4 | none | no |
| 5 | As many lights as wanted | **During**, already planned | phases 4 to 6, with the first lamp | none | only past today's ten fires and eight lava lamps |
| 6 | Detail chosen by its error on the screen | **During**, the old choice kept for comparing | phase 5b, with [part 11](11-planets-from-space.md) | in it | yes, a little: agreed |
| 7 | The ground asked by place and height | **During** (a door for caves) | phase 5, walking | under 1 h | no |
| 8 | Finer shapes: gullies, ledges, stream beds | **After** | after phase 9 | 3 to 5 h, then | yes |
| 9 | Richer erosion. **Done**, 2026-12-29 | **After** | after phase 9, before 8 | 34 to 55 h ([its steps](25-erosion/03-the-steps.md#the-steps)), then | yes |
| 10 | New kinds of ground | **After**, one at a time | after phase 9 | under 1 h each, then | yes |
| 12 | Things that last: tracks, landing marks. **Done**, 2026-12-27 | **After** | after phase 9 | 29 to 45 h ([its steps](26-tracks.md#the-steps)), then | yes |
| 13 | Caves and overhangs. **Moved**, 2026-12-29, to its own steps, C1 to C11, counted there | **After**, a plan of its own | after all the others | 53 to 88 h ([its steps](27-caves.md#the-steps)), then | yes |

In all some 2 to 4 h more during the conversion. 8 to 12 can come sooner, after phase 6, if phase 9's views of the land are compared with today's first: phases 7 and 8 (sound, screens) do not look at the land.

## During

### 1. The card picks what is drawn

Already in [part 03](03-the-drawing.md), passes 1 and 2. Places near come from the processor, which must know what one bumps into; far ones from the card by the same rule. The card leaves out what is out of view or hidden and draws by its own count: nothing is read back.
How many there are is a number by kind and distance, today's at first.

### 2. Each ground costs only where it is

Today a place's covers are bits of one 32-bit number, and one shader holds them all: that is the limit, and a third of what that shader costs to compile. Instead:

- `sort` already tells each square of 8 pixels what it holds. It also says **which covers**, as a short list.
- A pass of their own writes each cover's colour, slope and wetness into what `colour` reads. A cover is a module (`draw/shaders/`) and a row in a table.
- A cover nobody sees costs nothing; a new one slows only the squares it lies on.

It is what phase 3 left over (part 03, "Programs"), and should bring a shader's change nearer to one second. Held by the ten whole views: the same pixels.

### 3. Standing on the ground

10.8 ms where today takes 11.2. The owner, 2026-12-17: "Can we drastically improve that?" It is where one sees detail most, and where grass, trees and people come on top.

**Why so little was gained**, read in the passes, not timed yet: what made the rest quick does not reach the ground near one. `classify` marks all that is nearer than `u_nearTo` like an edge, and `edges` draws it again by its own triangles (`near`), with every cover's textures, parallax and all, in
one big program, at every frame. The quick way (sorted squares, a small program a kind, what is kept) is for the far land alone.

In this order, timed pass by pass before and after each:

1. **The near ground takes the quick way too**: coloured once a pixel, in its sorted squares. It comes with the four samples' end ([part 09](09-edges-and-crash-reports.md)), which leaves `edges` nothing to do.
2. **Only the covers that are there** (2, above): a meadow no longer pays for snow, lava and sand.
3. **The ground kept, as the relief is.** This is the drastic one. What a spot of ground looks like (colour, slope, height, wet) hangs on the place and the season, not on the frame. So it is painted once into squares laid round the player, each ring twice as wide and half as fine (2 mm at one's feet,
   a few cm at 100 m), and painted on only at the rim one walks towards. A pixel then reads two or three pictures in place of some dozens. The same step took the moon from 17.2 to 4.7 ms. About 100 to 250 MB; less on Low.
4. **What grass and trees hide is not coloured**: their depth first, the ground after (with the woods, phase 4).
5. **Parallax where it shows**: near, looked at aslant; its steps by the distance, one where it is flat.

**Aim: under 5 ms standing**, where 8 was said before; a guess until 1 is timed. **Timed, 2026-12-20**: 1 is done (11.0 to 8.7 ms; the squares drawn apart for their edges are gone with it, 1 km up 7.3 to 5.1); 3 is built too: standing 5.0 to 5.6 ms. Part 06, "Where it stands", has both. Painted at the pace of one's feet: in fast flight low down the rings cannot follow, and the far land's way takes over, as it looks the same from there.
**Risks**: a seam between rings (blended over a third of each; the flight that tells pops looks for it); wet ground and snow that change (painted again a square at a time, spread over frames). Held by today's pictures standing: the same ground.

### 4 and 5. Shadows and lights

Both are written for the first time in phases 4 to 6, so straight the new way ([part 03](03-the-drawing.md), "One light").

- **Shadows**: one array; the far ones kept until the sun has turned enough or something moved, moving things drawn over them.
- **Lights**: the screen cut in squares and depths, each with the list of the lights that reach it. Lamps, torches, lava, gates, engines: one kind of light.

### 6. Detail chosen by its error

Today, and in phase 3's `Choice`, a piece is cut in four nearer than `k` times its side: flat plains get as many triangles as peaks, and ridges drop in sight ([DETAIL_PLAN](../DETAIL_PLAN.md), "The land's grid is even").

- As a piece is made, the card also says **how far it lies from the finer land under it**, in metres: one number a piece, from its points and its parent's.
- `Choice` cuts a piece when that error is over some pixels on the screen. A border with the sky counts for more: that is where the eye sees a change.
- `start` and `range` are then told from the error, so a piece still turns into its parent without a step.
- Ponds and narrow water count as error by their width, or they go before their time ([BUGS](../BUGS.md): ponds gone between 25 and 80 km up).
- **The old choice stays behind a switch**, for the comparisons until phase 9.

In phase 5b ([part 11](11-planets-from-space.md), C1), for it can only be judged in flight. The triangles saved on plains pay for the ridges.

### 7. The ground asked by place and height

A door, not caves. What walks, lands or stands asks "what is under me from this height", and gets a height, a slope and **which surface** (land, rock, floor, deck). Today's land always gives one. With it, a cave's floor or a bridge is one more surface later, and walking, the jumper and footsteps
need no second writing.

## After

### 8. Finer shapes

- **Where**: the rule of a tile (`rust/world/rules/tile.wgsl`) and the relief, written once, so the processor and the card agree and one walks on what one sees.
- **How**: one more level of streams (`TRIBUTARIES`) that cut gullies; ledges where rock layers are hard, from the world's geology; banks and bars in stream beds; screes at the foot of cliffs.
- **Cost**: a tile is 3.7 ms on one core. Aim: under 8, never in the frame's way. Finer tiles near the player alone, if the squares are too coarse for it.
- **Rules kept**: life and water only where they could be ([TERRAIN_RULES](../TERRAIN_RULES.md)); no wavy contour patterns; relief by real shape or parallax, no mesh displaced pixel by pixel.

### 9. Richer erosion

A map takes 160 ms where it took 2,200: room for passes over the whole planet. Water that carries soil down and lays it in valleys, fans and deltas; slopes that slide past their angle; ice that widens valleys. **Aim: a map under 500 ms.**
Before 8, for the gullies follow its valleys. It moves every world: free while the game is in development.

**Researched on 2026-12-26, step by step: [25](25-erosion.md)**, which goes before the lines above where they differ: most of what they name is in the game since; what is lacking is the land graded to its great rivers. Six steps (ER0 to ER5), what each touches, the figures with their sources; agreed by the owner on 2026-12-27, on the map as fine as it is.

### 10. New kinds of ground

After 2, a module and a row each: cracked mud, salt crust, moss, scree, black sand, ash, needles under conifers. One family finished at a time, each with its rule of where it may be, its textures, its footsteps' sound, its look from afar (one ground at every distance). **Answered on 2026-12-23 by [the ground's plan](20-the-ground/05-biome-by-biome.md)**: two new kinds (ice, clinker); the others of this list are second faces, tints or states of the kinds there are.

### 12. Things that last

- A grid of small squares round each player and each landing: how pressed, how wet, how burnt, how deep in snow. (What a print takes of each kind of ground and its state, and why it cannot be worked out from the place: [the ground's plan, part 8](20-the-ground/08-what-stands-and-what-crosses.md), 2026-12-23.) Read by the ground's colour and slope, and by the footsteps' sound.
- Kept by place (`rust/docs/recipes/something-kept-by-place.md`), the oldest let go; what is large (a crash, a landing) saved with the world.
- It belongs to the game, not to the drawing: the fixed beat writes it, so that players may share it later.

**How it is built** (2026-12-26). Another way than the grid above, for one reason: a grid costs a reading at each pixel of each frame and holds only what lies round it, while a mark is a place, a way and a moment.

1. Each print is kept by its place on the planet (`rust/sim/src/tracks.rs`), a list a world, the oldest let go. The player's boots and the jumper's belly write it.
2. It is painted into the near ground's own kept pictures (the rings, `rust/draw/src/rings.rs`) with the ground itself, by what the ground is there: how deep, how sharp, how soon it heals, wet or not (`rust/draw/shaders/ground/tracked.wgsl`). A frame pays nothing for it; a new print paints again the few points it covers.
3. Its relief, its shade and its wet are the ground's own, seen as stones and ripples are.
4. Kept with the world: there again on coming back.

It is step G11 of [the ground's plan](20-the-ground/06-the-steps.md).

**Researched on 2026-12-26, step by step: [26](26-tracks.md)**, which goes before the four lines above where they differ: nine steps, what each touches, the figures with their sources; its choices answered on 2026-12-27.

### 13. Caves and overhangs

The land is one height a place; a cave is not. The door of 7 is all that is made before. Then, in a plan of its own: a hole marked in the land's pieces, the cave's own mesh made from its seed, its solids, its dark, its echoes (the sound already asks for walls). Research first: which caves, in which rock
([TERRAIN_PLAN](../TERRAIN_PLAN.md), karst and lava tubes). **That plan is [27](27-caves.md)**, researched on 2026-12-26: a cave as two heights a place, eleven steps; the owner answered its five choices the same day.

## Decided by the owner, 2026-12-17

1. **The split above**: during, at today's numbers; after, turned up.
2. **6 during**: the land's shape on the screen then differs a little from today's while in flight.
3. 8 to 13 after phase 9, each shown to the owner, started with their OK. Order proposed: 9, 8, 10, 12, then 13.

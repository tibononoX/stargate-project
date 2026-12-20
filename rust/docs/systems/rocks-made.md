# Rocks made

## Job

A world's rocks and stones, as today's game makes them: ten forms in the world's own bedrock, by its seed, four worn round by weather, four as they broke (the last its bedrock showing), two of stones; each whole, and (but the stones) in as few faces as its outline takes, for the sun's far shadows.
**Not its job**: which bedrock a world has ([what a seed is](a-seeds-world.md): `rules::environment::rock_of`); where rocks lie ([where things stand](where-things-stand.md)); drawing them and their paint by bedrock ([things drawn](things-drawn.md)); what whoever walks meets of them (to come: phase 5).

## Owns

- `forms/src/rocks/mod.rs`
- `forms/src/rocks/solid.rs`
- `forms/src/rocks/shape.rs`
- `forms/src/rocks/skin.rs`
- `forms/src/rocks/breaks.rs`
- `forms/src/rocks/whole.rs`
- `forms/src/rocks/grain.rs`
- `forms/tests/rocks.rs`

**Door**: `rocks::whole`: `rocks_of` (a world's: `Quarried`, its `full` and `rough` meshes), `rock_mesh`, `rough_mesh`, `Mesh` (its `shape` for whoever walks: `rocks::shape::Shape`, `shape_of`, `SIDE`: each piece's outline from above and its peak, its top over a grid; [play](play.md) meets it), `CORNER`, `BED`; `rocks`: `Form`, `FORMS`, `STONES`, `BALLS`, `Style`, `style_of`; `rocks::grain`: `grain_blocks` (the two blocks every rock is painted with), `smaller`, `SIDE`.

Door sum: `e6103f11`

## In and out

In: the bedrock (`Rock`), the world's seed, the number its corners are told by (`tint`). Out: for each form a `Mesh`: its corners, nine 32-bit numbers each (its place, its way out; its tint with, in its fraction, where the corner lies across its rock's beds; how light it is there; how much of an edge it is), and which makes each corner of each triangle (16 bits). Its foot at y 0, a metre big; over its ground it fills its form's ball (`BALLS`), the same in every world, as the shaders that draw it need.

## How it is built

As rocks are made (today's `rocks/make.ts`, moved line for line):

1. **How it breaks** (`breaks.rs`): cracks cut a block out of its bedrock: three pairs of flat sides nearly square to one another, then some of its corners and edges broken off (`block`). Each bedrock its own way (`style_of`): granite in chunky blocks that end as boulders, basalt in columns (`column`), sandstone and limestone in beds piled on one another (`bedded`), slate in plates, quartz in splinters (`splinter`). A form is one or a few such pieces (`pieces_of`): a boulder, one on its end, one lying low, a great one and a small one; a block as it broke, a slab at a slant, a few tumbled together, the bedrock itself (`bedrock`); stones, four of them.
2. **Its faces** (`solid.rs`): what is inside all of a piece's sides, cut out of a great cube side by side; corners closer than a splinter joined.
3. **Its skin** (`skin.rs`): each face flat but for a narrow rim along its edges, where it turns softly into the next; no triangle's edge too long (`split`). Worn (`weather`): each corner drawn to the middle of those round it, a corner of the block fastest, then made uneven by a soft noise; or left as it broke, its edges drawn in a little.
4. **The whole** (`whole.rs`): its pieces fitted to its form's ball; the light left at each corner worked out (forty ways over half a sphere: what its ground and its other pieces hide), finer where the light goes quickly; what lies deeper than its ground left out.

Every sum is in today's order, and what today's code leaves to how its lists are kept is kept the same way (the corners round a corner in the order they are first met, a sort that leaves level ones as they came): one last place moves a corner.

5. **Their grain** (`grain.rs`, today's `rocks/grain.ts`): two blocks of 64 numbers a side, four bytes a place, the same for every rock of every world: a soft noise and how it climbs along each axis; round spots strewn in space, a fleck's own number, two more soft noises. Each goes on past its sides. The card reads them in place of some forty sums a pixel, their smaller ones farther off (`smaller`: each place the mean of the eight over it).

## What is modular

A bedrock: an arm of `style_of` and, where it breaks its own way, of `pieces_of` and `bedrock`. A form: one more of `Form`, its ball and its arm.

## What must hold

- The grain's two blocks are today's to the byte: `the_rocks_grain_is_today_s`.
- Five seeds' rocks in each of the six bedrocks, 540 meshes whole and in few faces, are today's to the bit, and their shapes for whoever walks with them (their tops' grids to the bit; 20 outlines of 762 a point off on a straight side, where the last bit of a sum decides): `a_world_s_rocks_are_today_s`, where today's answers are at hand (`npx tsx --conditions=development rust/tools/today/answers/main.ts rocks rust/answers`, from the repository's top).

## Why so

To the bit, as the trees: a rock is the same rock in both games, and a likeness could not be checked.

## Cost

33 ms for a world's ten rocks and eight rough ones, on one thread (measured over the test's 30 worlds); the grain 30 ms, once.

## State

Written on 2026-12-20; made on a job's thread and drawn by the game since (`desk/src/quarry.rs`). Their shapes as whoever walks meets them are made (`solid.rs`) but asked by nobody yet.

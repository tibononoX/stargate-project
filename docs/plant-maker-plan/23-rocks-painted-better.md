# The plant maker, 23: the rocks' textures, made better

Part of [the plant maker's plan](../PLANT_MAKER_PLAN.md). **Asked for on 2026-12-24, planned the same day; nothing built.** The owner: "The rock's textures will need to be improved as well, like the ground was".
Read here as: the rocks and stones that stand and lie as things, in the ground's own way of working ([its part 9](../rust-plan/20-the-ground/09-making-the-textures.md)): pictures of propositions first, the owner
chooses, and only then the game. Marks: [C] read in the code, [P] seen in pictures of the game that day (worlds 3000 and 374, on foot, afternoon), ~ a guess.

## What is wrong today

| | What one sees [P] | Why |
|---|---|---|
| 1 | Faces smooth as plastic or clay, though broken rock is chipped, stepped and cracked | The relief is one soft noise at three sizes: nothing in it has a shape [C: `draw/shaders/stones/paint.wgsl`, `forms/src/rocks/grain.rs`] |
| 2 | Edges as straight as if sawn | A piece is what is left inside flat sides; its edges get a narrow soft rim, never a chip [C: `solid.rs`, `skin.rs`] |
| 3 | Every rock of one stuff, told apart by its colour | One rule for all nine rocks; what changes is how much of each mark [C: `stonePaint_`] |
| 4 | Lichens like stickers: flat round spots of one colour with a clean edge | A spot cut off at one height, one colour in it, its grain hardly touched [C] |
| 5 | A stone and the ground it broke from do not look alike | Two paints that share nothing but the colour |
| 6 | Dots all over a stone some 105 to 130 pixels wide, and they stay as long as one stands there | There its full model gives way to the middle one, dot by dot [C: `kinds.wgsl` `stoneLess_`]; the same where the middle one gives way to the picture |
| 7 | Stones set on the ground, not in it | No soil raised at their foot ([part 13](13-stones-lying-and-drawn.md), "Not done"): the ground's to do, named here because no texture mends it |

## What is proposed

**The rocks wear the pictures bare rock is painted with.** Game - Rust conversion has painted the ground's rock by its stone ([part 11 of the ground](../rust-plan/20-the-ground/11-by-its-stone.md)): granite, basalt,
sandstone, limestone, slate and quartz, each broken, worn and in its own way. A fallen block takes the broken one, a river's, a shore's or an old one the worn one. So a rock and the ground it came from are one stuff, the
work is done once, and mends 1, 3 and 5 come together.

- **Laid on a stone**: a flat face takes the picture straight on, turned its own way; where two faces meet, the picture breaks, as the rock does. A round stone takes it from three sides, blended. Which way does each
  kind best is the first thing to try.
- **Edges** (2): in the paint, nicks along them, paler and of every size; on the big ones, a few chips out of the model itself, within the triangles they have.
- **What lies on them** (4): lichens as crusts, ragged at the rim, paler there, worn through in the middle, in companies of several sizes; moss from the cracks out; streaks and a desert's dark skin kept as they are.
- **The dots** (6): the change from one model to the next made short, so that one never stands in it for long; or none, if the two are alike enough once painted better.
- **Three of our nine rocks have no picture there**: scoria (a volcano's), gneiss and conglomerate (a world's second rock). One each, after the six; quartzite takes quartz's.
- **Kept**: straight marks, never marbled; painterly, a few clear shapes over a calm body; nothing living on a lifeless world.

**What it costs ~**: a picture is 2.8 MB, and a world's own rock is there already for its ground: at the most two rocks more, two pictures each, 11 MB. In a frame, one to three places read of a picture in place of today's eight or so reads
of two blocks: about the same, to be timed.

## The steps

| Step | What | Done when |
|---|---|---|
| T1 | **Granite**: today's beside two or three propositions, a block and a round stone, at one pace, at 5 m and at 30 m, by a high sun and a low one, in the Ascended Editor | the owner has chosen one, or asked again |
| T2 | The other five, then the three with no picture | each chosen |
| T3 | Edges and what lies on them | chosen in pictures |
| T4 | In the game: pictures from far, the dots, timed | before and after shown, the frame no slower than 0.1 ms ~ |

**Hangs on**: the ground's rock pictures, chosen by the owner and in the game (its step T4). T1 to T3 do not wait for that: the pictures are in the Texture Viewer already.

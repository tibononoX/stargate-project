# The plant maker, 23: the rocks' textures, made better

Part of [the plant maker's plan](../PLANT_MAKER_PLAN.md). **Asked for on 2026-12-24, planned the same day; T1 to T3 done that day: all nine rocks painted, every look, their edges, their lichens and their moss kept by the owner. T4 to T6, in the game: the owner, on the pictures: "Put them in once the checks pass".** The owner: "The rock's textures will need to be improved as well, like the ground was".
Read here as: the rocks and stones that stand and lie as things, in the ground's own way of working ([its part 9](../rust-plan/20-the-ground/09-making-the-textures.md)): pictures of propositions first, the owner
chooses, and only then the game. Marks: [C] read in the code, [P] seen in pictures of the game that day (worlds 3000 and 374, on foot, afternoon), ~ a guess.

## What is wrong today

| | What one sees [P] | Why |
|---|---|---|
| 1 | Faces smooth as plastic or clay, though broken rock is chipped, stepped and cracked | The relief is one soft noise at three sizes: nothing in it has a shape [C: `draw/shaders/stones/paint.wgsl`, `forms/src/rocks/grain.rs`] |
| 2 | Edges as straight as if sawn | A piece is what is left inside flat sides; its edges get a narrow soft rim, never a chip [C: `solid.rs`, `skin.rs`] |
| 3 | Every rock of one stuff, told apart by its colour | One rule for all nine rocks; what changes is how much of each mark [C: `stonePaint_`, out since] |
| 4 | Lichens like stickers: flat round spots of one colour with a clean edge | A spot cut off at one height, one colour in it, its grain hardly touched [C] |
| 5 | A stone and the ground it broke from do not look alike | Two paints that share nothing but the colour |
| 6 | Dots all over a stone some 105 to 130 pixels wide, and they stay as long as one stands there | There its full model gives way to the middle one, dot by dot [C: `kinds.wgsl` `stoneLess_`]; the same where the middle one gives way to the picture |
| 7 | Stones set on the ground, not in it | No soil raised at their foot ([part 13](13-stones-lying-and-drawn.md), "Not done"): the ground's to do, named here because no texture mends it |

## What is proposed

**The rocks are painted with the same tools and the same stone as bare rock.** Game - Rust conversion has painted the ground's rock by its stone, granite, basalt, sandstone, limestone, slate and quartz
([part 11 of the ground](../rust-plan/20-the-ground/11-by-its-stone.md), in the Texture Viewer). A rock and the ground it came from are then one stuff, and mends 1, 3 and 5 come together. Two pictures a stone:

- **Worn** (a river's, a shore's, an old one): the ground's own worn rock (`rock/b`): its crystals, its few long cracks, a limestone's flutes, a sandstone's hollows, a slate's straight edges. Its lichens left out of the
  picture: on a stone they are laid apart, by its place, and none where nothing lives.
- **Freshly broken** (fallen, frost's, a crater's): **one to be painted**. The ground's broken rock (`rock/a`) is a field of blocks with dark gaps between: on a boulder it would read as a heap stuck on it (Game - Rust
  conversion's remark, 2026-12-24, true in its picture and its code [C]). In its place flat facets that lean each its own way and hairlines, by the tools the ground's are painted with (`faces_`, `splits_`, `grained_`).

- **Laid on a stone**: a flat face takes the picture straight on, turned its own way; where two faces meet, the picture breaks, as the rock does. A round stone takes it from three sides, blended. Which way does each
  kind best is the first thing to try. Maybe smaller than on the ground, where it is 1.7 m wide with a point each 3.3 mm: a stone is looked at from closer.
- **Edges** (2): in the paint, nicks along them, paler and of every size; on the big ones, a few chips out of the model itself, within the triangles they have.
- **What lies on them** (4): lichens as crusts, ragged at the rim, paler there, worn through in the middle, in companies of several sizes; moss from the cracks out; streaks and a desert's dark skin kept as they are.
- **The dots** (6): the change from one model to the next made short, so that one never stands in it for long; or none, if the two are alike enough once painted better.
- **Three of our nine rocks have no picture there**: scoria (a volcano's), gneiss and conglomerate (a world's second rock). One each, after the six; quartzite takes quartz's.
- **Kept**: straight marks, never marbled; painterly, a few clear shapes over a calm body; nothing living on a lifeless world.

**What it costs ~**: pictures of their own, apart from the ground's, which hold one stone a world: 1.4 MB each, two a rock, three rocks a world at the most: 8.4 MB. Each painted once, some 2 to 3 ms (the ground's as first painted).
In a frame, one to three reads of a picture in place of today's eight or so of two blocks: about the same, to be timed.

## The steps

| Step | What | Done when |
|---|---|---|
| T1, **done 2026-12-24** | **Granite**: today's beside two or three propositions, a block and a round stone, at one pace, at 5 m and at 30 m, by a high sun and a low one, in the Ascended Editor | the owner has chosen one, or asked again |
| T2, **done 2026-12-24** (the owner: "Start with basalt") | The other five, basalt first (all three of its looks kept), then sandstone, limestone, slate and quartz (both looks of each kept). **Scoria, gneiss, conglomerate painted the same day** (the owner: "Paint the last three"; then "Keep all seven") | each chosen |
| T3, **done 2026-12-24** (the owner: "Edges and lichens"; then, of its pictures, "Keep them") | Edges and what lies on them, its moss begun again; with them the small flaws, mended but for a trace of fine lines where a lichen or a chip lies right on an edge (sandstone, limestone): before T4 | chosen in pictures |
| T4, **done 2026-12-24** (the owner: "Put them in"; then, of T4 to T6 on their pictures, "Put them in once the checks pass") | In the game: pictures from far, the dots, timed | before and after shown, the frame no slower than 0.1 ms ~ |
| T5, **done 2026-12-24** with T4 (the owner, on a picture of T4 in the game: "You'll need to find a way to make those stones fit better on their ground visually, right now they look out of place"; then "way more rocks needs to be a bit burried, right now they look like they're floating, not fully part of the ground or like it's not been there for a long time") | The stones seated in their ground, near and far; the last of the dots | with T4's pictures, one yes for both; timed too |
| T6, **done 2026-12-24** with T4 (the owner, on T5's pictures: "improve how the texture applied on rocks/objects takes the ground etc") | The ground on a stone's own skin, and on all else that stands: [G14 of the ground's plan](../rust-plan/20-the-ground/06-the-steps.md), one rule for a stone, a trunk, dead wood, the gate and its DHD (`rust/draw/shaders/foot.wgsl`): its ground fills the low places of its own texture first, thinning up it by its grain | with T4 and T5 for the stones; the gate, a trunk and dead wood before and after; under 0.05 ms ~ |
| T7, **done 2026-12-26** (the owner: "some seem to be floating a little bit over the ground") | Every stone down in its ground | [Stones that seemed to float](24-more-shapes-for-stones.md) |

**T1 as built** (2026-12-24, in the editor alone: Nature Viewer, Stones, Granite, "Shown", "Its paints"): three propositions, each a broken and a worn picture (`rust/draw/shaders/stones/looks/granite/` since T4): **A** flat faces
that meet at every angle, **B** its grains first, few faces, **C** sheets come off, what they lay on darker and rougher. Seen [P]:

- **How it is laid**: a broken block face by face, but its soft rims from three sides, or a strip of another piece ran along every edge; a worn one from three sides. 1.1 m wide, against the ground's 1.7.
- **Broken faces meet with no step**: made of plates one over the other they looked like shattered glass by a low sun.
- **From some 25 m** a stone of 0.7 m is 15 points wide and drawn by its far picture, today's still: no choice shows there before T4. The pictures are from near and from some 5 m.
- **Left for T3**: the edges, still a straight soft band, plain on C; the lichens and the moss, as today's.

**All three are kept** (the owner, 2026-12-24, on the pictures: "Can't we keep them all, for variety?"). Shared out by how a stone came to lie there, so that each look has its reason (the sharing is ours ~, in the game with T4):

| What it wears | Which stones | Why |
|---|---|---|
| A, broken: flat faces at every angle | fallen, thrown by a crater | a fresh break runs any way |
| B, broken: calm faces | split by frost | it opens the cracks that were there |
| C: sheets come off | out of the soil, the bedrock itself where it shows | granite peels in shells as it weathers |
| Worn: speckled and smooth | a river's, a shore's, ice's, the wind's, an old crater's | rubbed smooth |

- **The grain is its world's**: from A's fine and quiet to B's wide and clear, by the world's seed, the same on all its granite: one body of rock has one grain. So two granite worlds differ, and a world's stones go together.
- **It costs** ~ four pictures in place of two for granite, 5.6 MB for 2.8, each painted only if one of the world's stones wears it; the same reads in a frame. If every rock got as many, 16.8 MB for a world of three rocks.
- **For T2**: each rock gets as many breaks as it really has, not three for the sake of it.
- B's worn pits looked scratched on near its foot by a high sun: made shallower, to be looked at with T2.

**Basalt, the three kept too** (the owner, 2026-12-24: "Keep all three for basalt too"): **A** hackly, sharp chips on an even dark stone; **B** bubbled, holes in companies; **C** in its rind, a brown skin crazed and
flaked off its dark core (`rust/ascended/textures/stones/basalt/`). Shared out ~: A on what is freshly broken (fallen, frost's, a crater's); B on what a lava broke off or its vent threw; C on what lay long in the soil or
stands in place; what is worn, smooth or bubbled, by the world's seed, as its flow was. A column's own marks, small steps across its sides as it cooled, are not painted: they would have to follow its length.

**Sandstone, limestone, slate, quartz, as built** (2026-12-24, in the editor alone, two looks each, broken and worn; **all eight kept**, the owner, the same day: "All of them"): sandstone **A** laid bare, **B** honeycombed by salt and wind; limestone **A** shelly,
**B** eaten by rain; slate **A** split clean, **B** veined with quartz; quartz (quartzite too) **A** glassy, in scoops, **B** splintered. Learned with them:

- **Beds are not in the pictures**: `layers_` (`rust/ascended/shaders/faced.wgsl`) lays them as straight planes through the stone, from how deep in its beds each point is, so that they run on round its corners.
- **A hard line ran along a block's rims**: the paint was turned by each triangle's lean; it is turned by the way out there, which passes softly from one side to the next.
- Seen [P] near, by a morning sun (world 3000, hour 10): worn, a rock's two looks differ less than broken. Left: a vein on worn slate is beaded where it runs over the edge; a trace of the strip on limestone B. By a low
  sun and from some 5 m (hour 8.2) all eight hold; one small face of sandstone A stands out as a dark square.
- Hollows that wind or rain made have no corners (`hollows_`), scoops struck out differ in size (`scoops_`): even cells side by side looked like a football or the moon.
- **Shared out ~** (with T4): sandstone B and limestone B on what stood long in the open (in place, the wind's; a shore's too for sandstone, by its salt), A on the rest; slate's veins on some stones, by each one's own number;
  quartz A on what fell or a crater threw, B on what frost split.
- The dark square on sandstone A, the strip's trace on limestone B and the beaded vein on worn slate: mended with T3.

**Scoria, gneiss, conglomerate, as built** (2026-12-24, in the editor alone; **all seven kept**, the owner, the same day: "Keep all seven"): scoria **A** cinder, more holes than rock, **B** tuff, ash with bits of up to 6 cm, **C** a bomb's crust, split as a loaf's
[F241]; gneiss **A** banded, **B** thin bands with pale eyes of 2 to 6 cm along them [F242]; conglomerate **A** round pebbles in sand, **B** sharp bits, a breccia [F243]. Learned with them:

- **A stone that breaks in lumps has no flat face**: laid by its way out, which turns all along it, the picture folded in on itself (a pebble like a flower). Both are laid from three sides, broken too (`lumps` in `PAINTED`, `rust/forms/src/rocks/looks.rs`).
- **Where two sides meet the one that stands higher shows** (`rock.lumps`, `stones/faced.wgsl`): blended, two pebbles showed through each other.
- **Gneiss's bands and eyes** are laid through the stone, as beds are (`layers_`, `eyes_`); its broken faces nearly flat, or they looked like shattered glass across the bands.
- How thick the bands are and how wide a bomb's cracks is ours ~: no source found.
- Seen [P] near (world 3000, hour 10) and from some 5 m by a low sun (hour 8.2): all seven hold. `wait settled` now waits for a rock's paints: a picture had been taken with the last rock's still on.
- **Shared out ~** (with T4): scoria C on its spindle bombs, B on what stands in place or came out of the soil, A on the rest; gneiss by its world's seed, one body of rock; conglomerate B near where it broke (fallen, frost's), A on the rest.

**T3, edges and what lies on them, as built** (2026-12-24, in the editor alone, on every rock's paints; `rust/draw/shaders/stones/faced.wgsl` since T4):

- **Edges**: a side is laid and lit as its own flat face up to the very edge (`rimOf_` finds that face from how fast the way out turns along the rim), where the light used to turn evenly across a rim of one width.
  Chips bite in from the edge as a shell's, two sizes, none where the two sides are nearly one (`chipsOf_`); between them the edge is rubbed pale here and there. What makes blocks sharp and scarred: [F247].
  Where the edge lies is told by how fast its corners' numbers change on the screen, read at the middle of each four points (`rimOf_`, `facedMiddle_`): read at each point's own place, what lay on the rim came out as a comb of fine lines.
- **That mended two flaws at once**: the strip along every edge (limestone's trace) was a piece of another picture laid there. Sandstone's dark square was one tilted break of its own picture: less tilted.
- **Lichens** [F244 to F246]: one more picture for all rocks (`stones/looks/lichen/a.wgsl`, `thalli_`): how far within its crust each point is, so that few or many come from the same picture, small at a company's rim. The common one
  cracked in tiles, a dark line round it where it is the map lichen's yellow-green; the rarer in rosettes, some bare in their middle ~. Fewer on fresh chips; as today's by the land, by how a stone came, none on a lifeless world [C].
- **Moss, begun again** (the owner, 2026-12-24, before T3's first pictures: "Moss can be improved, more detail, better res, more inline with the new ground"): it was a noise in blots. Now two pictures of its own, 0.55 m a square, some 1 mm a
  point (`stones/looks/moss/a.wgsl`, `stones/moss.wgsl`), laid shoot by shoot as the new grass is, eight layers, each in the shade of those over it: a **mat** of feathery shoots creeping one way [F248], and **tufts**, their
  shoots spreading down their sides. Both on a stone, in patches; their height says which shoot comes first, so that at the rim they stand alone; laid from above, so that moss runs on over a stone's edges (`facedMoss_`).
  Tried and dropped: shoots of 5 cm (seen as grass); round cushions of star-shaped tips (seen as spotted mould).
- **Its colour by the seed** (the owner, the same day: "Can the moss adapt its color to the seed too?", then "would moss change color like trees leaves and grass would in real life?"): it borrowed the grass's [C], which is its world's,
  but turns with the season, and is the stone's own where no grass grows. In life ~: under another star, yes, it has the same pigments as leaves; in autumn, no [F249]; with the light, yes: green in shade, yellow to red in full sun [F249].
  So each world gets two mosses of its own, its mat's and its tufts', by its seed and its star's pigment (`forms::pigment::mosses`), the same all year, more golden where a stone's top is in the sun. With T4: the same for the
  far stones' tint (`draw/shaders/stones/far.wgsl`), and the two colours in the free numbers of a kind's rows 7 and 8 (`desk/src/stones.rs` `Kinds`), never in a shader's text.
- **The lines left on the edges, gone** (2026-12-24, the first piece of T4; seen on sandstone, limestone, gneiss, granite and basalt, two worlds, beside the pictures of before): each point of the screen reckoned its side's own way out from how fast
  its corners' numbers change, which on a rim a few points wide came out as a comb. Now the stone tells it: every triangle's first corner is one of its side alone, and that side's own way out goes with how much of an edge it is, in the number that
  was there already (`forms/src/rocks/whole.rs` `edged`; `stoneSide_` in `draw/shaders/stones/kinds.wgsl` reads it). Nothing added to a corner. A worn stone, and scoria and conglomerate, which break in lumps, have no sides: none told.
- **The green foot of a stone** is still the old soft band, not repainted to match the moss: said to the owner with the pictures, not asked for.
- **A line thinner than a picture's points comes out in beads**: drawn no thinner, only fainter (`splitsFrom_`): slate's vein.
- **Not done**: a block's outline is as straight as before. Chips out of the model itself would change the stones the game has: with T4, on the owner's word. What it all costs in a frame is not timed yet: T4 too.

**Their shapes** (the owner asked, 2026-12-24, if they are generated or always the same) [C]: generated, by the world's seed: 2 to 4 a kind (`Stone::forms`), sixteen kinds and forty shapes a world at the most (`ALL_FORMS`),
each stone laid down with its own size, turn, lean and shade. So a shape comes back within a world, never by the same number in another. All the pictures above show one block and one round stone on purpose, to compare paints.

**Hangs on** the ground's rock being agreed by the owner, for its worn picture alone. T1 begins with what does not: how a flat picture is laid on a stone, and the freshly broken one.

**T4, how it is made** (2026-12-24, its design; its first step done, nothing to be seen of it in the game yet):

1. **The lines on the edges first**: done, as told above.
2. **Which look a stone wears** is its kind's (`forms/src/rocks`, a page of its own): by its rock, how it came there and its world's seed, as shared out above; where a kind may wear two (slate's veins), by each stone's own number.
   Its test: all twenty-one looks are worn somewhere, each where the table says.
3. **What the card is told**: one more row a kind in the stones' block (`ROWS`, 9 to 10; `draw/shaders/stones/kinds.wgsl`): its picture, the other one it may wear and how often, and in one number whether it is worn, in lumps, in a rind, how it is
   bedded; its world's two mosses in the free numbers of rows 7 and 8. The `FACED_` constants go: a world's own number is never in a shader's text.
4. **The pictures**: an array of their own beside the ground's, 512 points a side, some 1.4 MB each with their half sizes, only those the world's kinds wear, and the lichens' and the mosses' where there is life; painted as the ground's are, one a
   beat (`draw/src/paint.rs`). A look's program is made only for a world that wears it.
5. **The rules** go from `rust/ascended/shaders/faced.wgsl` and `moss.wgsl` and `ascended/textures/stones/` into `rust/draw/shaders/stones/`; the editor then shows the game's own, with no text of its own to keep in step.
6. **From far** (`stonePainter`, `stones/far.wgsl`): their pictures painted by the same rules; the tint of their moss their world's.
7. **Timed** before and after, alone, on a field of stones; then before and after pictures for the owner. Today's paint is taken out once they have said yes to what they see.

**T4 as built** (2026-12-24):

- **Which look a stone wears** (`rust/forms/src/rocks/looks.rs` `worn_by`): the table of T1 and the "Shared out" lines above, as they stand; where they say nothing (granite, basalt and gneiss that a river, a shore or ice rounded; quartz worn), by its
  world's seed, one body of rock alike. Slate has veins on 35 in a hundred of its stones ~. Every look is worn somewhere: tested.
- **What a world paints** (`rust/desk/src/dress.rs`, `rust/draw/src/looks.rs`): only what its kinds wear, and where anything lives two pictures of lichens and two of moss: an array of its own (`u_looks`), 1.4 MB a picture. All painted before the
  world is shown; were some still to come, a layer a beat, the stone plain, in its own colour, till then. The far pictures are painted after them, by the same rules, their moss's colour the world's own.
- **How it is laid** (`rust/draw/shaders/stones/dressed.wgsl`, `faced.wgsl`, `grown.wgsl`; the looks in `stones/looks/`): moved from the Ascended Editor, which has no copy left: its Nature Viewer shows the game's stones ("Its rock's looks" under "shown").
- **The dots** (6): the change from one model to the next goes over 8 pixels of a stone's width in place of 25, some half a metre of walking for a stone a metre wide (`LEVELS`, `rust/desk/src/stones.rs`); to its far picture over 2 in place of 6 (`stoneGone_`).
- **No rust without oxygen**: basalt's brown rind is worn only where the air has some; elsewhere what stood long in the open wears A or B, by its world's seed. No lichen, no moss where nothing lives [P: world 33].
- **After a lost card** (F9, or a driver that fell) no stone, no plant nor their pictures had ever come back in the game: made again now (`rust/desk/src/lying.rs` `regrow`).
- **The paint before is out** (2026-12-24, after the owner's yes): its program, and the grain, beds and bands of a kind that it alone read (eight rows a kind, not ten), with their eight bars in the Ascended Editor's stones, which moved nothing any more; a kind's other numbers are drawn from its seed as before, so that no stone changed.
- **Timed** (2026-12-24, alone, 2560 x 1440, twice each by turns): 0.09 ms more a frame on a field of limestone (world 28), 0.07 on granite in a jungle (3000): what was allowed.

**T5, seated in their ground** (2026-12-24, its design):

What is wrong, seen [P] on world 28's desert, enlarged:

1. **The foot has the wrong colour**: the band at a stone's foot is its cover's soil as the world tells it, orange; the sand beside it is brown, once the ground has painted it. It draws a line round every stone where it was to hide one. On a tall side the sand's ripples stand up in it like bars.
2. **They lie on the sand**: rounded, they turn in under themselves at their foot, and nothing covers that.
3. **The ground does not know them**: its ripples run on to their very edge, and it is no darker where they touch. The lip of soil round each (`rust/desk/src/lips.rs`) hardly shows.
4. **Their colours owe it nothing**: no dust on them.
5. **Far ones have a fringe of dots**, like legs: the soft edge of their pictures laid point by point. Those were most of "the dots": T4 had made the change of model shorter, which could not mend it.
6. **They lie too high** (the owner, the same day): a fallen one has 6 to 20 % of its height in the ground, one of the soil 14 to 42, all of a kind alike.

How each is mended:

1. The foot's colour read from the ground's own kept picture under the stone (its rings, `rust/draw/shaders/rings.wgsl`), from a coarse one, where ripples are their mean ([render tricks 21](../render-tricks/13-where-things-meet-the-ground.md), its first choice), and lit as the ground is.
2. In place of a band that fades, a bank: the ground wholly over the stone's foot up to a ragged line, higher here, lower there, by how loose the ground is (sand the most, bare rock none), a thin dust over it.
3. Round each stone near, the ground darker against it, its ripples dying out, in the ground's own colour (the 96 nearest are told to it already).
4. A little of the ground's dust on what faces up, the more the looser and drier the ground.
5. The far pictures' edges drawn as sharp as a pixel is.
6. Many sunk far deeper, each form of a kind to its own depth: most as if they had lain there for ages, some hardly showing, a few loose where stones still fall or roll.

**T5 as built** (2026-12-24):

- **What does most is the depth** (`Stone::of`'s table, `rust/forms/src/rocks/kinds.rs`; `laid_out`, `one` and `heap`, `ways.rs`). Share of its height in the ground, before and now: soil 14 to 42 %, 26 to 70; fallen 6 to 20, 20 to 55; wind 8 to 22,
  20 to 60; ice 12 to 30, 24 to 66; shore 12 to 32, 24 to 62; river 32 to 46, 32 to 62; an old crater's 12 to 40, 35 to 72. The first form of a kind lies the deepest, the last the shallowest, so that every world has some of each. A thin plate lies
  flatter, half of it out and 7 cm of a metre showing at the least (`SHOWN`); a block that leans, alone or in a heap, goes as deep as its raised end needs. Bedrock in ledges and knolls lies deeper too: it sat on its grass like a stack of cushions.
- **The ground at its foot** (`rust/draw/shaders/stones/seated.wgsl` `banked_`): a thin ragged line of it, here and there only. A third of the way up a stone, tried first, it looked dipped in cream; as even all round, it was an outline; by which way
  each side leans, it broke off at every edge. Its colour is the ground's own, read from the coarsest kept ring; past that ring, over ten metres, its cover's soil.
- **The ground round it** (`stonesBy`, `stonesNear`, `rust/draw/shaders/made/bulges.wgsl`; read in `made/near_kept.wgsl`): a little darker against it, sand's ripples dying down; gone by 13.5 m, sooner where there are more stones than the list holds.
  The shade is round and a stone is not: it starts under the stone, or it stood out as a crescent. The lip is no higher for a stone deeper than 35 % (`DEEP`, `rust/desk/src/lips.rs`). The list's cells are 1 m wide in place of 2, in the same room
  (a lip's number in eight bits), and a full one keeps the four that show most there, not the four highest: a lip was cut along a straight line.
- **Far ones** (`made/pass_specks.wgsl`, `stones/far.wgsl`): the same line at their foot, seen from the side alone (a flat picture does not know its near side from its foot), the same dust, and an edge a pixel wide: no more fringe of dots.
- Tested: `stones_lie_well_down_in_their_ground_each_its_own_way` and `no_end_of_a_broken_stone_stands_clear_of_its_ground` (`rust/forms/tests/rocks.rs`), `a_full_cell_keeps_the_lips_that_show_there` (`lips.rs`).
**T6 as built, the ground on whatever stands in it** (2026-12-24; [G14 of the ground's plan](../rust-plan/20-the-ground/06-the-steps.md)):

- **One rule** (`rust/draw/shaders/foot.wgsl`, `footed_`) for a stone near and far, a trunk, dead wood, an earth mound, a stem, the gate and its DHD, in place of three. The ground fills the low places of the thing's own skin first (a stone's by
  its picture's height, a bark's by its dark, the gate's by how shut in it is) and thins out up it by that skin's grain. What stands out takes a wash of its hue; the rain throws a few specks higher; its dust lies on what faces up.
- **Its colour is the patch it stands in** (`groundKept_`, the coarsest kept ring), snow with it; the gate's and the DHD's read half a metre before them: right under them that picture holds their own shade, and their foot came out black.
- **How high**: a stone 3 to 30 cm, a trunk 6 to 35, what grows 2 to 35 by its height, the gate 45, the DHD 25. The gate's years on it (its grime, moss and lichens) are the rule it had, moved as it was (`yearsOn_`).
- **Lit as the ground** on trunks and plants: as a wall in the shade, a trunk looked dipped in dark paint. Never much darker than what it lies on: a dark wood's soil was black blots on the pale gate.
- **Tried and left**: patches by broad lobes and thick dust in the hollows (a stone looked camouflaged); a mound's height told by its round (soil to its top: twice its middle's height now).
- **The ground's cost, found by timing T5**: 2.1 ms more a frame in a stony desert, 90 frames a second for 114, nothing lost in a jungle. All the ground near a stone was painted afresh in place of read from its kept picture. Now that is done only
  where a lip stands over 1.5 mm or the ripples die down (`lipMet`, `rust/draw/shaders/rings.wgsl`; `lipReach_`, `made/bulges.wgsl`; `reach` and `shown`, `rust/desk/src/lips.rs`, one test holding the two alike), and the list's cells are 0.75 m wide, 10 m round the eye, fading out before that (by T5's 13.5 m and 1 m above). With the ground's relief set to none, no lip and no shade at a stone's foot.
- **Timed** (alone, each twice, 2560 x 1440 or as `go72` has it, the game before all of T4 to T6 and after): a stony desert 116 frames a second, 178 after; a jungle 88, 101 after. Trunks' ground costs 0.12 ms of the jungle's.
- **Far wood and mounds too**, the same evening: a stump, driftwood and a mound keep it where they turn to flat pictures (`sownLeft`, `rust/draw/shaders/sown/kinds.wgsl`; `sown/far.wgsl`, `made/pass_specks.wgsl`), seen from the side alone, as a stone's.
- **In snow** (world 27's woods in their winter): a trunk's foot is banked in it and a stone wears it; a mound lay bare and dark on it, and now wears it too, with stumps and driftwood (`v_lain`, `sown/near.wgsl`; `v_snowed`, `made/pass_plant.wgsl`). What grows still wears none.
- **A mound's earth is the ground it came out of** (`earthOf_`, `foot.wgsl`): half way to its colour, near and far, its snow's left out. Its world's rust red alone, it was a dark red heap on a brown slope (world 53).
- **The pale rim** under a big stone, seen on world 28 once the ground had its new paint: the bank was lighter than the ground is where it meets a stone. As dark now, as the far pictures had it (`stones/lit.wgsl`).
- **Not done**: a trunk that lies has soil at its root's end alone.
- **A small stone's ripples were cut along a straight line** beside a great one: a full cell kept the four highest lips, and the ripples went with them. It now counts both.

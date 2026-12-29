# 27. Caves and overhangs

Part of [RUST_PLAN](../RUST_PLAN.md); it is item 13 of [better land](08-better-land.md), which asked for a plan of its own first: this one. Asked by the owner on 2026-12-26 ("a detailed, step by step research on your plans
first"). Researched the same day by Doc - Research and plans, for World - Better land. **Agreed by the owner on 2026-12-26: the item, and [the five choices at the end](#the-owners-choices-answered). Begun on 2026-12-29: C1 and C2 built.** Nothing else is built, tried or timed.

Marks: **[C]** read in the code that day (paths from `rust/`); **[R]** a page read, Wikipedia's of that name; **[S]** told by a search's answer, the page not opened; **[sum]** worked out here; **[M]** from memory or a guess.

## In short

- **A cave is two heights a place**: its floor and its roof. The land is one; a cave under it is two more. What walks, sees, hears and draws asks those two, and no other shape has to be told to anybody.
- **Its mouth makes itself**: where the land's surface lies between floor and roof, there is a hole. The land leaves out those points, the cave leaves out what stands over the land, and the two meet exactly.
- **The land is not changed.** No river, gate or erosion hangs on a cave, so this can be built beside 9 and 12.
- **First a lava tube, whole**: the simplest shape, everything working in it. Then limestone caves, sea caves, ice. Arches and rock shelters are big rocks, not caves: they need none of it and can come at any time.
- **One world in 500 should have its gate in a cave, and none has**: the game puts those gates out in the open.
- Eleven steps, 53 to 88 hours; the first cave one can walk through after eight, 35 to 57.

## What there is

| | |
|---|---|
| **The land** | One height a place, on the processor and on the card alike. Drawn first (`pack`), its depth with it; its colour last. What stands is drawn between, and takes the land's mark wherever it is nearer (`rust/docs/systems/frame-list.md`): so what lies under the land is hidden today |
| **Standing on something else than the land** | The jumper's floors, a rock's top: `sim/src/foot.rs` `Ground` (`earth`, `solids`, `blocks`), `foot/steps.rs` `surface_at`. Aboard, the land is not asked over a floor (`desk/src/walking.rs`, `earth` in `step`): a cave goes the same way |
| **Put back on the land** | Whoever is a metre under it is stood on it again (`walking.rs` `UNDER_LAND`): it must know of caves, or it throws one out |
| **Under a roof** | A solid has an underside (`Solid::low`); the camera has a room to stay in (`boarding.rs` `room`, for the ship) |
| **The land's shade** | One picture, 40 m a point: a cave is far too small for it ([the land's shadow](../../rust/docs/systems/the-lands-shadow.md)) |
| **Light at a corner** | Rocks keep how much sky each corner sees, forty ways (`forms/src/rocks/whole.rs`) |
| **A lamp in the dark** | The flashlight (T), the jumper's headlight, up to 128 small lamps; the eye opens to them |
| **Echoes** | 64 rays from the ear find walls and give the first echoes and the tail (`sound/src/place.rs` `room`, asked through `desk/src/round.rs`): a cave needs only to answer the rays |
| **Which rock** | One bedrock a world (`rules::environment::rock_of`), lava round its volcanoes; not yet a rock for each province |
| **Gates in caves** | One seed in 500 is `Cavern` or `Icecave` (`rules/src/environment/seeded.rs`), but `placed_environment` (`world/src/map/place.rs:343`) gives every gate the biome of its place on the open land. [The look rules](../LOOK_RULES.md#rare-gates-and-caves) for them stand, met by nothing |

## Real caves

| | Shape | Size | Where, how many |
|---|---|---|---|
| **Lava tube** | A flat arch over a level floor; ledges along the walls at old lava levels, short drips of lava on the roof, fallen blocks on the floor [R] | Up to 15 m wide, 1 to 15 m under the ground [R]; a third as high as wide, falling 0.5 to 1° [S] | In runny lava. Kazumura: 65.5 km, 101 ways in along 32 km [R]: one every 320 m [sum], mostly where the roof fell |
| **On a lighter world** | The same | The roof bears a span that grows as 1/√g: 1.6 times on Mars, 2.5 on the Moon [sum]; perhaps a kilometre there [S, from its pull] | |
| **Limestone cave** | A round or oval tube where water filled it; a narrow trench where a stream cut down; both, a keyhole [S]. Chambers where they meet; drips of stone, white to red-brown by iron, black by manganese [R] | From a crawl to chambers of 100 m | Wet land with life in its soil ([terrain 3.5](../terrain/3-surface.md)). Two a km² in Slovenia's karst, 40 in places [S]; the ground's page has one mouth each 1 to 2 km ([38](20-the-ground/38-limestone-country.md)) |
| **Sea cave** | A wedge along a crack in a cliff, wide at the sea, lower inside | 5 to 50 m long, seldom over 300 [R]; one 40 m high at its mouth [R] | Cliffs under surf; basalt and sandstone above all [R] |
| **Ice cave** | Smooth scoops, blue | Metres to tens of metres [M] | Under a glacier's tongue, over warm ground |
| **Rock shelter** | A hollow under a hard bed, wider than deep [R] | 3 to 15 m deep [M] | Cliffs of hard over soft beds |
| **Arch** | A fin of rock worn through [R] | To 122 m; two known ones 69 and 71 [R] | Sandstone, limestone, sea cliffs |

**Light** [sum]: from a mouth of radius a, a wall at a distance d gets about a²/d² of the sky's light: a quarter at two radii, 4 % at five, 1 % at ten. Past a bend, next to nothing. So a tube 6 m high is dim at 15 m and black at 30, but for a lamp.
**Warmth**: the year's mean outside, all year [M]: cool in a summer, mild in a winter, and no snow or frost past the mouth where that mean is over freezing.

## The way

**Two sheets.** `floor(x, z)` and `roof(x, z)` over a piece of the chart, 60 to 200 m wide; no cave where the roof is not above the floor. Both are sums from a line down its middle: how wide, how high, how its floor lies, blocks, ledges, a noise.

- **It holds**: tubes, chambers, wedges, keyholes with leaning walls, pillars (a place with no room in the middle), a hole in the roof with the sky in it.
- **It cannot**: one passage over another, a wall that bulges out over its own foot by much, a shaft down to a second level. None is needed for the caves above; if one ever is, a cave of two pieces.

**The mouth.** The tube runs a little out of the hillside. A point of the land is left out where `floor < land < roof`; a point of the cave is left out where it is higher than the land. A roof fallen in is the same rule: there the roof's sheet stands above the land.

## The steps

| | What | Touches | Hours |
|---|---|---|---|
| **C1** | **Built on 2026-12-29** ([as built](#c1-its-two-sheets)). A cave's two sheets, from its seed | `forms/src/caves/` (new: `sheets.rs`, `tube.rs`) | 5 to 8 |
| **C2** | **Built on 2026-12-29** ([as built](#c2-where-they-are)). Where they are | `world/src/caves.rs` (new) | 4 to 7 |
| **C3** | Its walls: a mesh and their paint | `forms/src/caves/mesh.rs`, `draw/src/caves.rs`, `draw/shaders/pass/cave.wgsl` (new) | 6 to 10 |
| **C4** | The hole in the land | `draw/shaders/pass/pack.wgsl` (a second program of it), `draw/src/ground.rs` | 5 to 8 |
| **C5** | Its light, and its dark | `cave.wgsl`, `world/src/moment/light.rs` | 5 to 8 |
| **C6** | Walking in it; the camera | `sim/src/foot.rs`, `desk/src/walking.rs` | 5 to 8 |
| **C7** | What lies at its mouth, and what no longer grows there | `world/src/patch/stand.rs`, the grass's and stones' placing | 3 to 5 |
| **C8** | How it sounds | `desk/src/round.rs`, `lay.rs` | 2 to 3 |
| **C9** | The other kinds, one whole at a time: limestone, sea, ice | `forms/src/caves/` | 8 to 14 |
| **C10** | Arches and rock shelters, as rocks | `forms/src/rocks/ways.rs`, `sim/src/met.rs` | 4 to 7 |
| **C11** | Gates in caves | `world/src/map/place.rs`, C1's chamber | 6 to 10 |

C1 to C3 show nothing to the player; **C4 to C7 go to the game together**, for a hole one falls through is worse than none. C10 waits for nobody.

### C1. Its two sheets

**Built on 2026-12-29**, [a system of its own](../../rust/docs/systems/caves-made.md): `forms/src/caves/sheets.rs` (what every cave is told by), `tube.rs` (the lava tube). As planned below, but for:

- **Never lower than 2.9 m**: a third of a small tube's width is too low to walk in.
- **One tube in five has a low place**, 1.3 to 1.6 m of room for under 6 m of its way: one stoops, and walks on.
- **The way through its blocks is left open**, 0.8 m each side of its middle, and "no floor over 25°" is held there; its ledges' sides are steeper.
- **Where the roof fell in, a ramp of what fell** goes from the open land down to its floor, some 18° at its steepest as told: it is a way in and out on foot.
- **To look at one**: `cargo run --profile live -p forms --example cave_plan -- <into.ppm> <pull> <how deep it fell in, 0 a hillside> <seed>...`: its plan, its side, five cuts.

**What C2 needs**: `Tube::new(seed, pull, mouth)`, its place 0 at its mouth and its way along +z at first; `Tube::line` (`place`: where so many m along it lies); `Tube::at`, told in m over its floor at the mouth; `Mouth::ramp` long, the land over it is left out.

- A tube: 4 to 15 m wide (more by 1/√g on a lighter world, 40 at the most), a third as high, falling 0.5 to 1°, 60 to 200 m long with two or three soft bends; ledges at one or two heights; blocks under one place in four, heaped where the roof fell in.
- **Checked**: tests over a thousand seeds: 2.2 m of room along the whole middle line, or 1.2 in one short place at the most; no floor over 25°; the same to the bit twice, by `base::sums`, since every player's must be one. Its plan and its side drawn to a picture to look at.

### C2. Where they are

**Built on 2026-12-29**: `world/src/caves.rs` `cave_of` (a square's cave, if it has one), `cells_round` (the squares near a place). As planned below, but for:

- **On the flanks of shield volcanoes**, not on the cover "lava plain": the map gives that cover by its climate. Lava over ten million years old holds none where water runs.
- **All of a cave lies in its own square**, so no two ever meet; 80 m from any river.
- **Not kept by place yet**: C3's jobs make a cave's place and its mesh together, so its keeper is made with them.

**Counted** on dry land, up to 60 squares of lava a world, sixteen worlds: 63 caves in 297 squares, one in five, on eleven of the sixteen; 11 of them from a hillside, the others by a fallen roof. Of the land, only 0.005 to 0.5 % is such lava: caves are rare on a world and close together on a volcano. World 3000's shields: 27 in 60. `caves <threads> <squares> <seed>...` (`world/examples/caves.rs`) counts them and tells where the first three of each are.

**What C3 needs**: `Site`: its `chart` (its x to the right, its z in from the mouth), `high` (its mouth's floor over the gate's ground), `tube`, `open()`: how far in the land may lie open over it. The land over a corner: `Ground::hold_own`, then `beds`.

- **A cell of the planet of 1 km, by its number and the world's seed, holds at most one cave.** On a lava plain within a volcano's reach: a tube in half of them. Tries for its mouth, eight at the most: a slope of 15° and more, or a flat plain with the roof fallen in.
- **Kept only if it fits**: over its whole length but its mouths, land at least 2 m over its roof; its floor over the sea and over every river and lake near; 60 m clear of a gate. The land's own finest answers are asked, as the gate's place does (`map/place.rs` `Finest`).
- Made aside and kept by place (`rust/docs/recipes/something-kept-by-place.md`), four at once.
- **Checked**: on six worlds, how many a km², none under water, none near a gate; the time a cell takes, never in a frame.
- **Risk**: erosion (9) and rivers (24) move the land: caves are then worked out again by themselves, for nothing of them is stored.

### C3. Its walls

- A mesh of the two sheets joined at the walls, a point each 40 cm, 20 near the mouth: some 50,000 triangles for 120 m of a tube 12 m wide [sum]. Each corner keeps the height of the land over it, for the mouth, and how much sky it sees.
- Painted as the world's own rock is (the rocks' program and grain), its floor as the ground's kind there: no new texture. A tube's walls dark, smooth, glazed a little; ledges lighter with dust.
- **Drawn** between the land's depth and its colour, as stones are; only when its box is in view, its mouth in sight or the eye inside, and nearer than 300 m.
- **Checked**: opened by itself in the Ascended Editor's model viewer, from inside and out.

### C4. The hole in the land

**Written on 2026-12-29, simpler than below**: the land's program is untouched. The sheet of land over the opening (`world/src/caves/walled.rs` `lid`) is drawn over it a little nearer and marks where it is
the nearest (`caveLid`); there the land's depth and mark are wiped (`caveHole`), first in the pass "early"; the walls are drawn behind (`draw/src/caves.rs`). From 1.5 km, no dark patch farther yet.

- `pack` gets a second program that leaves out the points between the sheets, read from a small picture a cave (two heights, 25 cm a point). **Only the quarters that touch a cave are drawn by it**: leaving points out costs the card its early sorting by depth, so the
  other two thousand keep today's.
- The rings are painted by `pack` too: they keep the old one; nobody reads the ground where the hole is.
- Past 300 m there is no hole: the mouth is a dark patch in the land's colour, and the hole opens out of that darkness as one comes near: nothing pops.
- **Checked**: pictures of one mouth at 5, 20, 100, 300 and 400 m, and from above: no crack of sky along its edge, no line of land inside. A timing before and after with a cave in view, and with none: the second the same as today.
- **Risk**: far off, the land's mesh is coarser than the cave's and its edge strays by decimetres. The blocks of C7 lie over that edge.

### C5. Its light

- **The sky's**: worked out once for each corner as the mesh is made: how much sky it sees through its mouths, and one bounce of it off floor and walls.
- **The sun's**: a point is in the sun if the line from it to the sun goes out through a mouth. Each mouth is kept as an oval (four at the most): one small sum each, sharp near its edge and softer farther in. No shadow picture.
- A shaft of light in the air under a hole in the roof: the look rules have it already (it follows the sun, fades as it sinks). Last, and only there.
- **The eye** is told how much light there is where it stands, or it would stay closed as outdoors: `light.rs` takes the sky's share at the eye.
- No least light: pitch black is black ([the look rules](../LOOK_RULES.md)). The flashlight is there for it.
- **Checked**: the light along a tube against the sum above; pictures at the mouth looking in, inside looking out, and at 40 m with the flashlight, at noon and by night.

### C6. Walking in it

**How, by the code as it is** (read on 2026-12-29): `desk/src/walking.rs` `Walking::step`. Its closure `land` answers `Site`'s floor (`desk/src/caved.rs` `Caved::near`, `Cave::laid`, `Tube::at`)
where the land is open over it, or his feet are under its roof; `UNDER_LAND` and `earth` read `land`, so they follow. Its walls and its roof are given as what he bumps into already
(`sim::foot::Solid` in `self.joined`): squares of 0.25 m within some 2 m of him, whole where there is under 0.9 m of room, else hanging (`low`) at the roof: he slides and stoops as under
the jumper. The outside camera: its closure `room` (how far it may go from him), by the two sheets at steps of its way. The free camera and the pictures' (`spot ... fly`) keep over the land:
let them down into a cave too.

- `earth` in `walking.rs` answers the floor for whoever is within the sheets (his feet under the roof), else the land, as it does aboard the jumper. `UNDER_LAND` asks the same.
- The walls: he goes nowhere that has less room over the floor than he is tall, 0.9 m crouched; he slides along. Under 1.9 m he crouches by himself.
- The outside camera keeps inside the sheets: the same two sums at a few steps of its arm, and it comes nearer. On foot one mostly sees through his eyes there.
- The jumper meets the land as today: it stays out.
- **Checked**: a driven copy walks in at one mouth and out at the other; a test of a thousand random walks: never through a wall, never under the floor, never thrown out on top.

### C7. Its mouth

- Blocks from the world's own stones heaped under and beside it; no tree, bush or grass whose foot stands over the hole; ferns and moss in the first metres where it is wet (the plants there are, none new).
- **Checked**: by eye, on four mouths; a count: nothing stands in the air.

### C8. How it sounds

- `round.rs` answers the ear's rays with the two sheets: the echoes and the tail come by themselves. The wind falls off past the mouth, the birds and the rain with it; drops of water in a wet cave, from the recordings there are.
- **Checked**: the ear in a driven copy: the tail's length at the mouth and at 40 m.

### C9. The other kinds, one whole at a time

1. **Limestone**: a low tube to a chamber 15 to 40 m wide, a hole in its roof in one of three; drips of stone from roof and floor in pairs, on wet warm worlds alone; a stream's trench. In wet land with life, on a limestone world.
2. **Sea** (cliffs are Game - Rust conversion's, page 41 of the ground, not in here yet: a mouth in one is talked over with it when it is there): a wedge into a cliff, its floor under the water at its mouth. The sea is level, so it runs in by itself; its waves inside are the risk.
3. **Ice**: blue by what the light goes through; under glaciers' tongues. After the ice's own look is settled.

### C10. Arches and rock shelters

- One more way for a rock to be made: a fin with a hole through it, 4 to 30 m, on sandstone and limestone, one in 10 km ([38](20-the-ground/38-limestone-country.md)); a ledge with a hollow under it, at the foot of a cliff.
- Walked under by `Solid::low`: its span is one solid with an underside, its legs two others. Shade, sun and echoes are a rock's already.
- **Checked**: one walks under it and lands beside it; its shade on the ground.

### C11. Gates in caves

- The seed says `Cavern`: its place is drawn where its rock holds caves, and the gate stands in a chamber 30 to 60 m wide, its floor level for 12 m round, with a hole in the roof in some. `placed_environment` then keeps the cave's biome.
- **Always a way out on foot**, "a short one or a long one, or anything in between" (the owner): its length is the seed's, from a few steps, the daylight seen from the gate, to some 500 m in the dark [M], as often short as long. Over 200 m it is several pieces of C1 end to end, each with its own
  two sheets, made one ahead of whoever walks.
- **Checked**: over a thousand seeds, whoever walks gets from the gate to the open land, his room and his slopes those of C1; the lengths told, short, middling and long all among them.
- **Moves some gates' places**, one in 500: free while the game is in development, and all gates are to be reseeded anyway.

## Looked at and left

- **The whole land in blocks of space** (voxels): any shape, but the land would be made, drawn and walked anew. Far too much for what caves bring.
- **A door into another place** (an entrance with the cave drawn elsewhere): no hole needed, but the light, the sound and the way out must all be faked, and the owner wants no cover between places.
- **Cave systems by the way water finds** (Paris and others, 2021 [S]): true networks of many levels. For later, if caves are loved; its outlines of passages are what C9 takes.

## The owner's choices, answered

On 2026-12-26, all five as advised:

1. **Which first**: a lava tube, whole; then limestone, sea and ice.
2. **How many**: as in nature, one each km or two where the rock is right, none elsewhere.
3. **Gates in caves**: yes, last, always with a way out on foot, "a short one or a long one, or anything in between".
4. **The jumper inside**: "no jumper inside either for now".
5. **When**: "when best suitable": left to the sessions. Ours: after the tracks and the erosion, C1 on; arches and shelters (C10) whenever there is a gap.

## Sources

Read on 2026-12-26, on Wikipedia: Lava tube, Kazumura Cave, Rock shelter, Natural arch, Sea cave, Cave, Speleothem (the first two thirds of the longest). Told by a search, not opened: tubes' shape and slope, [USGS 92-352](https://pubs.usgs.gov/of/1992/0352/report.pdf) and
a survey of Hawaii; [passages of limestone caves](https://environmental-geol.pressbooks.tru.ca/chapter/karst-caves-cave-contents-and-subterranean-life/); [caves a km² in Slovenia's karst](https://whc.unesco.org/fr/listesindicatives/6072/);
[Synthesizing Geologically Coherent Cave Networks](https://hal.archives-ouvertes.fr/hal-03331697); [holes in a game's land and rocks laid over their edge](https://docs.unity3d.com/6000.2/Documentation/Manual/terrain-PaintHoles.html).

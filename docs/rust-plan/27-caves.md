# 27. Caves and overhangs

Part of [RUST_PLAN](../RUST_PLAN.md); it is item 13 of [better land](08-better-land.md), which asked for a plan of its own first: this one. Asked by the owner on 2026-12-26 ("a detailed, step by step research on your plans
first"). Researched the same day by Doc - Research and plans, for World - Better land. **Agreed by the owner on 2026-12-26: the item, and [the five choices at the end](#the-owners-choices-answered). C1 to C8 built on 2026-12-29: lava tubes one can walk into.** C9's limestone caves and C10's arches and hollow walls on the 30th; C9's sea and ice caves and C11 are left. **On 2026-12-30 the owner, of the caves in the game: "right now your caves aren't what I'm expecting (good start still, and good work)"; Doc - Research and plans did a second, deeper research on them, and C12, the walls, comes next by it.**

Marks: **[C]** read in the code that day (paths from `rust/`); **[R]** a page read, Wikipedia's of that name; **[S]** told by a search's answer, the page not opened; **[sum]** worked out here; **[M]** from memory or a guess.

## In short

- **A cave is two heights a place**: its floor and its roof. The land is one; a cave under it is two more. What walks, sees, hears and draws asks those two, and no other shape has to be told to anybody.
- **Its mouth makes itself**: where the land's surface lies between floor and roof, there is a hole. The land leaves out those points, the cave leaves out what stands over the land, and the two meet exactly.
- **The land is not changed.** No river, gate or erosion hangs on a cave, so this can be built beside 9 and 12.
- **First a lava tube, whole**: the simplest shape, everything working in it. Then limestone caves, sea caves, ice. Arches and rock shelters are big rocks, not caves: they need none of it and can come at any time.
- **One world in 500 should have its gate in a cave, and none has**: the game puts those gates out in the open.
- **[The second research](27-caves/01-the-second-research.md)**, asked by the owner on 2026-12-30 because the first caves aren't what they expected: real caves by kind, ours against them, walls of beds and cracks from a field built on the two heights. **"Go ahead with the caves"** (the owner, the same day): C12, the walls, first; the owner looks at them before the next one begins.
- Eleven steps at first, 53 to 88 hours; the first cave one can walk through after eight, 35 to 57.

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
| **C3** | **Built on 2026-12-29** ([as built](#c3-to-c7-its-walls-its-hole-its-light-walking-in-it-its-mouth)). Its walls: a mesh and their paint | `forms/src/caves/mesh.rs`, `draw/src/caves.rs`, `draw/shaders/pass/cave.wgsl` (new) | 6 to 10 |
| **C4** | **Built.** The hole in the land | `draw/shaders/pass/pack.wgsl` (a second program of it), `draw/src/ground.rs` | 5 to 8 |
| **C5** | **Built.** Its light, and its dark | `cave.wgsl`, `world/src/moment/light.rs` | 5 to 8 |
| **C6** | **Built.** Walking in it; the camera | `sim/src/foot.rs`, `desk/src/walking.rs` | 5 to 8 |
| **C7** | **Built.** What lies at its mouth, and what no longer grows there | `world/src/patch/stand.rs`, the grass's and stones' placing | 3 to 5 |
| **C8** | **Built.** How it sounds | `desk/src/round.rs`, `lay.rs` | 2 to 3 |
| **C9** | **Begun on 2026-12-30**: limestone built ([as built](#c9-the-other-kinds-one-whole-at-a-time)); then sea and ice, one whole at a time | `forms/src/caves/` | 8 to 14 |
| **C10** | Done on 2026-12-30. Arches and rock shelters, as rocks | `forms/src/rocks/ways.rs`, `sim/src/met.rs` | 4 to 7 |
| **C11** | Gates in caves | `world/src/map/place.rs`, C1's chamber | 6 to 10 |
| **C12** | **Done on 2027-01-01, handed over** with its second skin. Turned down on 2026-12-31 ("too simple, too \"painterly\""); its bones stayed and [its skin was made again](27-caves/13-the-photographs.md). **The owner, 2027-01-01: "much much better"; improved once more, then in, "the new reference for cave quality"**: limestone's; a lava tube's rock came with C13, [its melted lining](27-caves/14-lava-photographs.md) is still to come. [Walls that are rock](27-caves/11-the-steps.md#c12-walls-that-are-rock): beds, cracks, the scars of fallen blocks; begins with a trial of a day | `forms/src/caves/` (new: `build.rs`, `field.rs`, `nets.rs`), `world/src/caves/walled.rs`, `cave.wgsl` | 16 to 26 |
| **C13** | **Built on 2027-01-01, handed over** (the owner, that day: "the caves entrances needs to be much improve"; of a lava tube's: "very bad and unatural"): [a mouth that belongs](27-caves/15-mouths-photographs.md), a bowl of slid earth, a face of rock in beds that hang over the way in, boulders, the land going in; a lava tube's walls are built of blocks with it. Plants down to its lip (M5): put off | `forms/src/caves/mouths.rs`, `world/src/caves/` (`brows.rs`, `walled.rs`), `cave.wgsl`, `cave_mouth.wgsl`, `cavePack.wgsl` | 10 to 16 |

C1 to C3 show nothing to the player; **C4 to C7 go to the game together**, for a hole one falls through is worse than none. C10 waits for nobody. After C12, [seven more](27-caves/11-the-steps.md), 63 to 101 hours, in this order: mouths, formations and paint, light, forks, water, life at the mouth, a crystal cave.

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

### C3 to C7. Its walls, its hole, its light, walking in it, its mouth

**Built on 2026-12-29**, together: [how each works](../../rust/docs/systems/caves-made.md#how-it-is-built). What was planned otherwise, and why it was left:

| | Planned | Built |
|---|---|---|
| **C3**, its walls | Drawn from 300 m | From 1.5 km, the four nearest: a mouth is seen from far over bare lava |
| **C4**, the hole | A second program of the land's, leaving out what lies between the two sheets by a small picture | The land is untouched. The sheet of land over the opening, cut along the very line where the two meet, is laid over it and marks it; there the land is wiped and the walls show. A rim of rock closes that line: seen from low the sky showed through it |
| **C5**, its light | A mouth an oval; no word of the eye's | So, and: lit by its own floor in the sun; the air in it as dark as it is, or the sun's glow hung in the rock; the eye opens three quarters of the way (in its log), so that a cave stays dark; whoever is in it is lit by what comes in to them |
| **C6**, walking | The floor for the ground, the walls, stooping, the camera | So. The walls as squares of 0.25 m; a fallen block over 0.55 m wide stops one |
| **C7**, its mouth | Stones heaped under and beside it; nothing standing over it; ferns where it is wet | Blocks on its floor, loose rocks along its rim, nothing over the opening, the season's snow on its ramp, longer than on the level. No ferns: these lavas are dry or bare; no grass over the opening, which its patches still grew over the land as it was |

**Left for later**: the shaft of light under a fallen roof; the free camera let down into a cave (it is kept over the land); rain seen to stop at the mouth.

**What C9 needs**: each kind its own `Sheets` beside `caves/tube.rs`, its own rule of where it is (`world/src/caves.rs` `cave_of`), its rock's colour and glaze (`desk/src/caved.rs`); the rest asks only floor and roof.

### C8. How it sounds

**Built on 2026-12-29** (`desk/src/round.rs` `InCave`, `desk/src/caved/met.rs` `Hollows::met`).

- The ear's rays are answered by the two sheets: the echoes and the tail come by themselves; one's boots are on rock.
- The wind falls off with the daylight, and birds, rain and leaves are shut out by as much.
- Drops of water came with the first wet cave, [limestone](#c9-the-other-kinds-one-whole-at-a-time); lava's are dry.

### C9. The other kinds, one whole at a time

1. **Limestone**: a low tube to a chamber 15 to 40 m wide, a hole in its roof in one of three; drips of stone from roof and floor in pairs, on wet warm worlds alone; a stream's trench. In wet land with life, on a limestone world.
   - **Built on 2026-12-30** (`forms/src/caves/halls.rs`, `drips.rs`; `world/src/caves.rs` `limestone`). A passage some 4 m wide goes down 26 to 58 m to a hall, and on to a second one in two of five; a trench in its floor in nearly half; a low place before the hall in one of three, where one crouches.
   - **Where**: a world whose rock is limestone, where half a metre of rain falls a year and plants grow. In a trial, one square kilometre in every three to seven held one: worlds 1, 3 and 3002.
   - **Its stones**: rows along the roof's cracks, each over what rose under it, some met as pillars; none in cold or dry land, up to 260 in a warm wet one. White to rusty by the cave.
   - **Heard**: one stone in seven lets drops fall, each at its own pace, where it stands.
   - **A hole in a hall's roof**, in one of three where 9 m of rock or less lies over it: 3 to 9 m wide, the day falls in by it, one may fall in too and walks out by the mouth (`Halls::may_open`, `Site::settled`).
   - **Its cost**, timed on world 1 with them and without: none to be seen, before a mouth, over a hole or away from both ([figures](../../rust/docs/systems/caves-made.md#cost)).
   - Not made: water standing or running in it.
2. **Sea** (cliffs are Game - Rust conversion's, page 41 of the ground, not in here yet: a mouth in one is talked over with it when it is there): a wedge into a cliff, its floor under the water at its mouth. The sea is level, so it runs in by itself; its waves inside are the risk.
3. **Ice**: blue by what the light goes through; under glaciers' tongues. After the ice's own look is settled.

### C10. Arches and rock shelters

- One more way for a rock to be made: a fin with a hole through it, 4 to 30 m, on sandstone and limestone, one in 10 km ([38](20-the-ground/38-limestone-country.md)); a ledge with a hollow under it, at the foot of a cliff.
- Walked under by `Solid::low`: its span is one solid with an underside, its legs two others. Shade, sun and echoes are a rock's already.
- **Checked**: one walks under it and lands beside it; its shade on the ground.
- **Built on 2026-12-30** (`forms/src/rocks/arches.rs`; `Way::Arch`, `Way::Shelter`): two more ways for a rock, three forms each a world. An arch is 8 to 34 m from foot to foot, a hollow wall 7 to 26 m long, three to five fallen blocks by each; beds that stand out one over another, joints and creased edges (the first looked like smooth boulders with a door). **Where**: a world with air whose rock is sandstone, on its bare and dry ground, or limestone, on its soils too; where the ground is fairly level. Counted over 51 km² of the land of seven worlds: an arch in 3 to 50 km², a hollow wall in 2 to 25.
- **Not as planned**: a hollow wall stands by itself, not at a cliff's foot: the cliffs' own walls are the land's (page 41 of the ground), and a rock laid against one would show its edge. A hollow in a cliff is the sea caves' question, with Game - Rust conversion.

### C12. Walls that are rock

Built on 2026-12-30, from [part 9](27-caves/09-the-walls-field.md), in every cave there is: limestone in beds and blocks, some fallen out whole; a tube's lining in panels, some peeled off. How: [caves made](../../rust/docs/systems/caves-made.md). First a trial in a small program beside the game, then `forms/src/caves/` (`build.rs`, `field.rs`, `nets.rs`) and `Site::carved` (`world/src/caves/walled.rs`). Two words of the owner's that day went before part 9 where they differ:

- **No saw teeth along a ledge.** No step of the rock is smaller than half a metre; a joint between two blocks that went back unlike has no groove; and a cell that holds both walls of a ledge has a corner for each. The last was what most teeth came from: a ledge is about as deep as a cell is wide from corner to corner.
- **The style is the game's as it looks now** ([the look rules](../LOOK_RULES.md)): held against the cliffs, rocks and ground that stand in the game, in an open copy.

**Taken up again on 31 December** (the owner: the sessions "pick up their work where they left off"). Since the first look, its walls end on the land and the hole is cut along that very line (`world/src/caves/lids.rs`: `ended`, `lid`, `spilt`), or a ring of rock stood round a hole and the sky showed by a tube's mouth. **Timed alone on the 30th**, in the trial: four halls' walls 1.1 to 1.4 s, the biggest's 2.2 s, over the 2 s that part 8 allows; so what was asked many times over is asked once (`nets.rs` `crossings`, `Field::room`), the walls the same, to be timed again. Looked at on the 31st: no ring of rock, no sky by a mouth, no slab's edge (ticket 231), no grass in lines through the earth before a tube. Next: that timing, and its pictures to the owner.

**Not good enough** (the owner, 2026-12-31, shown the walls beside the old ones): "No, too low quality, find cave walls references online and go for a more realistic approach, this is too simple, too \"painterly\"". Merged that evening, before their word. **In hand**: their skin made again from [photographs looked at large](27-caves/13-the-photographs.md), first on one limestone hall, shown to the owner before the rest.

**Not as planned**: the old rings are still made, not drawn: the light, the hole in the land and the blocks are told by them. A mouth's edge is still its sheets' (C13 is the mouths). **Left**: a few chips where two cracks and a joint cross, and flecks on a flat roof that lies along its beds. **Not timed yet**: the owner holds the timings (30 December); beside other jobs a cave's walls took 1 to 3 s on a job's thread, 80,000 to 230,000 triangles.

### C11. Gates in caves

- The seed says `Cavern`: its place is drawn where its rock holds caves, and the gate stands in a chamber 30 to 60 m wide, its floor level for 12 m round, with a hole in the roof in some. `placed_environment` then keeps the cave's biome.
- **Some have no exit** (the owner, 2026-12-30: "Some caves can have no exit"): a closed cave, no mouth and no daylight, that one comes to and leaves by its gate alone. One in five [M]. Its dialling device always stands there with the gate and works, or whoever came would be shut in for good; its air is the cave's own.
- **The others have a way out on foot**, "a short one or a long one, or anything in between" (the owner): its length is the seed's, from a few steps, the daylight seen from the gate, to some 500 m in the dark [M], as often short as long. Over 200 m it is several pieces of C1 end to end, each with its own
  two sheets, made one ahead of whoever walks.
- **Checked**: over a thousand seeds, whoever walks gets from the gate to the open land, or, in one with no exit, to its dialling device from every place he can stand on; his room and his slopes those of C1; the lengths told, short, middling and long all among them.
- **Moves some gates' places**, one in 500: free while the game is in development, and all gates are to be reseeded anyway.

## Looked at and left

- **The whole land in blocks of space** (voxels): any shape, but the land would be made, drawn and walked anew. Far too much for what caves bring.
- **A door into another place** (an entrance with the cave drawn elsewhere): no hole needed, but the light, the sound and the way out must all be faked, and the owner wants no cover between places.
- **Cave systems by the way water finds** (Paris and others, 2021 [S]): true networks of many levels. For later, if caves are loved; its outlines of passages are what C9 takes.

## The owner's choices, answered

On 2026-12-26, all five as advised:

1. **Which first**: a lava tube, whole; then limestone, sea and ice.
2. **How many**: as in nature, one each km or two where the rock is right, none elsewhere.
3. **Gates in caves**: yes, last, with a way out on foot, "a short one or a long one, or anything in between"; since 2026-12-30, "Some caves can have no exit": one leaves those by the gate.
4. **The jumper inside**: "no jumper inside either for now".
5. **When**: "when best suitable": left to the sessions. Ours: after the tracks and the erosion, C1 on; arches and shelters (C10) whenever there is a gap.

## Sources

Read on 2026-12-26, on Wikipedia: Lava tube, Kazumura Cave, Rock shelter, Natural arch, Sea cave, Cave, Speleothem (the first two thirds of the longest). Told by a search, not opened: tubes' shape and slope, [USGS 92-352](https://pubs.usgs.gov/of/1992/0352/report.pdf) and
a survey of Hawaii; [passages of limestone caves](https://environmental-geol.pressbooks.tru.ca/chapter/karst-caves-cave-contents-and-subterranean-life/); [caves a km² in Slovenia's karst](https://whc.unesco.org/fr/listesindicatives/6072/);
[Synthesizing Geologically Coherent Cave Networks](https://hal.archives-ouvertes.fr/hal-03331697); [holes in a game's land and rocks laid over their edge](https://docs.unity3d.com/6000.2/Documentation/Manual/terrain-PaintHoles.html).

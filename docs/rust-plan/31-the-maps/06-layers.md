# The maps, 6: layers on a world

Part of [the maps made anew](../31-the-maps.md). Marks: **[C]** our code; **[D]** our pages; [M] my judgement; [G] a guess, to be tried.

## The answer

**A world's own computed map, one layer at a time, over its real ground**: on its ball at the World stop, unfolded flat, and finer at the Region stop. Each layer with a key in figures and the value under the pointer. **A layer is listed only where it shows something** on that world. The owner's editor already paints nearly all of them: its painter is moved to where the game can read it, and both use the one rule.

## What our worlds really compute

A planet's map [C: `world/src/map/mod.rs` `GlobeMap`; D: `rust/docs/systems/a-planets-map.md`, `the-planet-viewer.md`]: six faces of 96 by 96 cells, and finer tiles under them.

| Computed | Per cell | Kept in |
|---|---|---|
| Height over the sea, m; how mountainous | Yes | `cells` |
| The year's warmth, °C; its warmest moment; its rain, m a year; the rain's season; its driest moment | Yes | `cells`, `climate` |
| Standing water's depth, its salt, its flow, whether it reaches no sea | Yes | `water`, `wet` |
| Its plates; how far a plate's edge is, km; how much of its crust is a continent's; its ocean floor's age, Myr | Yes | `map/land.rs` `Crust` (`rounds`, `edges`, `crust`, `ages`) |
| Its ground's age, Gyr: its sea's floor, its plains, its old highlands | Yes, from how high a place stands | `map/craters.rs` `CraterWorld::ground_age` |
| By which ways its stones came to lie: in place, by wind, by frost, by ice, by rivers and shores, as lava, thrown by craters, fallen | **By cover**, so by cell | `numbers/grounds.rs` `grounds_of` (`Laid`) |
| Its bedrock (granite, basalt, sandstone, limestone, slate or quartz) and what else its crust can make; how its crust moves (plates, one lid, a lid flooded now and then, lava everywhere, ice, dead); whether its air reddens rock | **For the whole world only** | `rules::environment::rock_of`, `rules::geology` `Regime`, `grounds_of` |
| Its shelves, where its plates meet | By the Planet Viewer's steps, worked out again | `MapPlan`, `Stages` |
| Volcanoes (1,043 great ones on world 3000), live fires (2,082), craters (47) | Lists | `fires`, `craters` |
| Valleys, rivers' shapes, the last ice age | Yes | `Valleys`, `Shapes`, `history` |
| What covers the land: ice, forest, grass, desert, moor... | Yes | `numbers/covers.rs` |
| How much its woods hide the ground | From afar's pages | the Planet Viewer's step "its woods' cover" |
| What glows by night | Per world | `numbers/glows.rs` |
| The weather now: clouds, rain, wind | On the card, whole and finer round the eye | [the weather's map](../../../rust/docs/systems/the-weathers-map.md) |
| Its sights: fifteen kinds, the greatest few of each, and a few caves | A list | `world/src/tiles/sights.rs` |
| What would harm a person there | Per world | `SurvivalProblem`, read by `map/place.rs` |

**The kind of rock is one for a whole world**, not by place: the geology layer names it at the head of its key, and shows by place what the game does know there: its crust, its age, and how its ground was laid.

## The layers worth having

| Layer | What one learns | Its key | Listed when |
|---|---|---|---|
| **As seen** (first) | The world as from space; clouds on or off [C: `Afar::clouded`]; lit as now, or all in daylight | | Always |
| **Relief** | Where it is high and low, where one can set down or walk | Tints from the sea's depths to its highest, in m, the world's own range; shaded by a low star as the editor's "relief by a low star" does | The land is not flat |
| **Covers** | Forest, grass, desert, ice, bare rock: where to find what | Each kind its icon and the land's own colour for it, flattened; only the kinds this world has | More than one kind |
| **Warmth** | Where one freezes or burns, by the year or at its warmest moment | Cold blue through grey to amber, °C | It has air, or its warmth varies by 5 °C |
| **Rain** | Wet and dry lands; when it rains | Dark to cyan, m a year | It rains |
| **Water** | Rivers by how much they carry, lakes fresh, salt or frozen, basins with no way to the sea, ice | Lines wider with flow; the lakes' three tones | It has water or ice |
| **Geology** | What the ground is made of, how it came there, how old it is. Three faces, by a dropdown. **Its crust**: continents and ocean floor, the floor's age, the plates' borders pushing, parting or sliding, how far the nearest is. **Its age**: from young lava and sea floor to old cratered highlands, its craters young and old. **How it was laid**: rock in place, sand the wind brought, stone the frost split, blocks the ice carried, gravel of rivers and shores, lava, what craters threw. Over all three: volcanoes asleep or burning, chains of hot spots | The world's bedrock and what else its crust makes, at the key's head; ages in Myr and Gyr; icons as the editor's rings | Always: a dead moon still has an age and craters. A face only where it varies: no plates' borders on a world of one lid |
| **Weather now** | Cloud, rain, storms, wind, at this hour | Wind as short straight streaks | It has air |
| **Life** | Where plants grow and how thick; what glows by night | One tone, by how much of the ground the woods hide | It has life |
| **Rugged or gentle** (World); **level ground** (Region's finest only) | From afar, which lands are rough. A slope read from cells of 120 km tells nobody where to land: level ground is offered only where the land is read at 0.5 km, and says that a square of 500 m is level on the whole. Not a field of boulders nor a gully of 30 m: the ship's own look under its feet tells that [C: `displays/clear.rs`] | Two tones | Always |
| **Day and seasons** | Where it is day now; ice and snow by the season, with the map's clock | The clock itself | It turns |

- **Sights are no layer**: they are places, shown or not by kind, with one's marks ([part 5](05-marks.md)).
- **Harm** (no air, cold, heat) is told on the world's card as icons, and by the Warmth layer; it becomes a layer of its own when the person can be hurt (harm and survival, a plan of its own, later: [the backlog](../../backlog/03-the-3d-game.md)).
- One layer at a time over the ground, and how strongly: a slider, 0 to 100 %.

## Their look

- **Relief: tint, shade, and faint lines where one tint meets the next** (the owner, 2026-12-29: "with faint contour lines too to delimit them"). So a line always says a height that is in the key, and there are few: five to ten heights in a view, round figures, closer together as one nears. One pixel wide, a third as strong as a border, smooth-edged; broken off where they would crowd into a band on a cliff. They are the map's alone: **none on the land's own view** (the owner, 2026-12-23), so none at the Ground stop.
- **No marbled bands**: every other scale of colour is smooth, with no lines; the key carries the figures.
- **Colours of our interface** over the dark of space ([UI_STYLE](../../UI_STYLE.md)): cyan for what is measured, amber for what warns; covers in the land's own colours [D: `rust/docs/systems/the-lands-colours.md`], so that layer reads as the world itself made plain.
- **The key** opens from the corner's button, as the marks' legend does today: the scale with its figures and unit, or the icons with their names. **Under the pointer**: the value there, in the corner ("14 °C", "1.2 m a year", "taiga").
- Never colour alone ([part 2](02-how-others-do-it.md)).

## From the Planet Viewer

It holds what a layer needs [C: `ascended/src/planet/`]: `coloured` and `Key` (a step's colours and key), `painted` (a step's picture, 1024 by 512, made beside the frame), `near` (the finer picture of what is in view), `under` (what is under the pointer), `fiery` (volcanoes and craters), `rivers`, `lit` (the shaded relief), `drawn` (flat, or a globe). But it lives in the editor, which is never shipped, and it draws with the menus' meshes.

**So**: the part that says "this cell, this layer, this colour, this key, shown on this world or not" moves beside the map it reads (`world/src/map/layers.rs`, new); the game bakes a layer onto the card as it bakes a world's ground (`Globed`, [a world on the card](../../../rust/docs/systems/a-world-on-the-card.md)); the ball's program mixes it over the ground. The editor then reads the same rule: a rule is written once [D: `rust/docs/MAP.md`, law 4]. Its steps that show how a map is made (cells, its land before its sea) stay the editor's own.

## What a layer costs

| | | |
|---|---|---|
| Made | A picture of the whole world, beside the frame, once asked | Tens of ms [G]; never in a frame |
| On the card | 1024 by 512, or a cube of 256 a face: some 2 MB; three kept: 6 MB | [sum] |
| Drawn | One more read a pixel of the ball | Next to nothing [M] |
| Finer (Region) | The land's tiles for the view: 96 at most, some 25 ms each beside the frame, 160 kept [D]: 2.4 s of work [sum] | The coarser within 0.3 s; the finest within 1 s on four of the pool's threads, 2.5 s on one ([part 3](03-one-zoom.md)) |

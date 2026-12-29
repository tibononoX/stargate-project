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
| Plates, where they meet, continents, shelves | By the Planet Viewer's steps, worked out again | `MapPlan`, `Stages` |
| Volcanoes (1,043 great ones on world 3000), live fires (2,082), craters (47) | Lists | `fires`, `craters` |
| Valleys, rivers' shapes, the last ice age | Yes | `Valleys`, `Shapes`, `history` |
| What covers the land: ice, forest, grass, desert, moor... | Yes | `numbers/covers.rs` |
| How much its woods hide the ground | From afar's pages | the Planet Viewer's step "its woods' cover" |
| What glows by night | Per world | `numbers/glows.rs` |
| The weather now: clouds, rain, wind | On the card, whole and finer round the eye | [the weather's map](../../../rust/docs/systems/the-weathers-map.md) |
| Its sights: sixteen kinds, the greatest few of each | A list | `world/src/tiles/sights.rs` |
| What would harm a person there | Per world | `SurvivalProblem`, read by `map/place.rs` |

Not found per place, so no layer: the kind of rock. To be looked for when MP8 begins.

## The layers worth having

| Layer | What one learns | Its key | Listed when |
|---|---|---|---|
| **As seen** (first) | The world as from space; clouds on or off [C: `Afar::clouded`]; lit as now, or all in daylight | | Always |
| **Relief** | Where it is high and low, where one can set down or walk | Tints from the sea's depths to its highest, in m, the world's own range; shaded by a low star as the editor's "relief by a low star" does | The land is not flat |
| **Covers** | Forest, grass, desert, ice, bare rock: where to find what | Each kind its icon and the land's own colour for it, flattened; only the kinds this world has | More than one kind |
| **Warmth** | Where one freezes or burns, by the year or at its warmest moment | Cold blue through grey to amber, °C | It has air, or its warmth varies by 5 °C |
| **Rain** | Wet and dry lands; when it rains | Dark to cyan, m a year | It rains |
| **Water** | Rivers by how much they carry, lakes fresh, salt or frozen, basins with no way to the sea, ice | Lines wider with flow; the lakes' three tones | It has water or ice |
| **Plates and fire** | Where the ground breaks: borders pushing, parting, sliding; volcanoes asleep or burning; chains of hot spots; craters young and old | Icons, as the editor's rings | Plates, or a volcano, or a crater |
| **Weather now** | Cloud, rain, storms, wind, at this hour | Wind as short straight streaks | It has air |
| **Life** | Where plants grow and how thick; what glows by night | One tone, by how much of the ground the woods hide | It has life |
| **Level ground** | Where a ship may land or a camp stand | Two tones: under 5 degrees [G], the rest | Always |
| **Day and seasons** | Where it is day now; ice and snow by the season, with the map's clock | The clock itself | It turns |

- **Sights are no layer**: they are places, shown or not by kind, with one's marks ([part 5](05-marks.md)).
- **Harm** (no air, cold, heat) is told on the world's card as icons, and by the Warmth layer; it becomes a layer of its own when the person can be hurt (harm and survival, a plan of its own, later: [the backlog](../../backlog/03-the-3d-game.md)).
- One layer at a time over the ground, and how strongly: a slider, 0 to 100 %.

## Their look

- **No line of equal height**, on the land's own view (the owner's rule) nor, as proposed here, on the map: relief is told by tint and shade. Whether a map's layer may carry them is [the owner's choice 4](10-choices-and-sources.md); my advice is none.
- **No marbled bands**: every scale of colour is smooth, five stops at the most; the key carries the figures.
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
| Finer (Region) | The land's tiles for the view: 96 at most, some 25 ms each beside the frame, 160 kept [D] | The coarser shown meanwhile |

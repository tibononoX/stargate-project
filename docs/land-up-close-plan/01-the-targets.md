# The land up close: what it must look like, and how it is measured

Part of [the land up close plan](../LAND_UP_CLOSE_PLAN.md). What the terrain rules' sections 3.12 and 5.4 ask of Play in 3D's land, as targets
one can look at and measure, by the distance they are seen from. The phases (04-the-phases.md) build them; each is checked here. Figures the
research does not give are the owner's, set on the shots (decision D10).

## Mountains (TERRAIN_RULES 3.12)

| Seen from | What must be there | Measured by |
|---|---|---|
| 50 to 150 km | Ridgelines behind ridgelines, each paler and bluer; a crest of peaks spaced like its valleys; the snow line roughly level along a range, lower on its shaded side | The snow line's height along and across each range (phase 6); the shots. The air's veil is the real sky's next step (REAL_SKY_PLAN item 5): cited here, built there |
| 5 to 20 km | Valleys and the spurs between them; a ragged tree line; bare rock above it in bands and gullies; a grey cone of scree under each gully; snow lingering in gullies, cirques and on shaded faces; fans where side valleys open; moraines along and across old glaciers' edges | Cones, fans and moraines counted per range, only where their rules hold (phase 7); the shots |
| 0.5 to 2 km | Where ice was: cirques (floors under 20°, headwalls steeper than 31 to 36°, often a lake), arêtes, horns, cols, U valleys with hanging side valleys, lakes behind moraines; elsewhere V valleys and sharp branching ridges; couloirs between rock ribs; cornices on lee crests | Cirques' floors and walls measured on the land walked on (land.ts `heightAt`); U where ice lay and V elsewhere; side valleys' floors hanging over the main one; horns' faces counted |
| On foot | Scree at its angle, fine at a cone's top, boulders at its foot; rock glaciers and ramparts on cold dry slopes above the trees; boulders, lichen, alpine grass between; the snow and rock seen from afar underfoot too | Walking it; the slopes' histogram per material |

**Everywhere**, the five rules of 3.12, each with its gauge (phase 0):
1. Ridges sharper than valleys, valleys smooth or flat-floored, every place draining: steepest descent from a thousand places reaches a stream or
   a lake with no pit deeper than the fine bumps; crests' and floors' curvature compared.
2. Peaks, saddles and ridges as a skeleton: prominence and isolation measured on the land walked on over real ranges, against Earth's ranges of
   the same kind (a table of them kept with the gauges).
3. Roughness by height, slope and rock: the relief's spread in 100 m windows rising with height and slope, lowest where soil lies.
4. Slopes piling up just under their own material's angle (soil some 25 to 30°, loose rock 30 to 35°, scree 31 to 36°): each material's
   histogram peaking just under its angle; only rock steeper, as cliffs.
5. The rock's grain where there are layers: cliff bands level along a valley, ridges along the strike, hogbacks where the beds dip 30 to 40° and
   cuestas where they dip gently, valleys in the soft beds; granite in domes and rounded blocks (phase 8).

**By climate** (3.12's table), each to a phase or to the backlog: glaciated ranges' cirques, horns, U valleys, lakes and polished rock (phase 7);
wet ranges' V valleys, sharp branching ridges, green to all but the steepest (phases 4, 7), their landslide scars (phase 4), their waterfalls and
the cloud on their slopes (the backlog); wet tropics' fluted green walls (phase 7), their cloud forest (a cover, phase 4); dry ranges' bare banded
rock, the sharp break at their foot onto gentle rock slopes and fans (phases 7, 8), their inselbergs (marks.ts, already); cold dry ranges' rubble,
frost-shattered crests, rock glaciers, and little snow but in hollows (phases 6, 7); volcanoes as 2.12 has them (shaped today by
the terrain plan's phase 7c; up close, the backlog).

**The sun and the cold**: the slope facing the equator is warmer and drier everywhere; where water limits (dry lands) the pole side is the woodier,
where warmth limits (cold lands) the sunny side; most places swap with the seasons; it fades under some 400 mm of rain. Frost pockets in closed
concave hollows, their plants one step colder.

## Where biomes meet (TERRAIN_RULES 5.4)

| Seen from | What must be there | Measured by |
|---|---|---|
| Tens of km up | Colour shifting slowly over hundreds of km; forest branching along streams; a dry range's valleys striped by their two sides; burns as sharp-edged patches of another tone; dry lands' bands and spots; the tree line and snow line following the contours raggedly | Every transition on seed 3000 and the stored worlds: its width against its plants' tolerance over the climate's gradient (an Earth-like forest-tundra tens to hundreds of km); the shots |
| 0.3 to 3 km up | The mosaic laid on the land's shape: forest in the valleys and on the shaded (dry lands) or sunny (cold lands) sides, grass on the ridges; tree islands toward the tree line; green ribbons along rivers in dry land; the coast's and the water's zones in order | Tree cover by slope, aspect and wetness on a range of places; the zones' order; the shots |
| On the ground | A mixture, not a line: both sides' plants together, trees thinning and shrinking toward their limit, the ground cover changing before the canopy; sharp lines only at a riverbank, a burn's edge, a rock edge, a coast or a lava flow; each spot one material | Both sides' species found together over a band, neither ending on one line; the ground cover's switch outside the canopy's; tree cover's histogram where fire rules: humps under 50 % and over 60 to 75 %, few places between; trees' mean height falling to the line |

**Never** (5.4's list and the owner's, looked for magnified on every shot from phase 3 on, as the no-marbling rule asks): a straight boundary; a
band of in-between tones where two grounds meet; a boundary along a line of latitude (a gauge: the share of boundaries within 10° of east-west, and
their straightness); blobs of noise that ignore the land's shape; one width everywhere; all of a biome's plants stopping at once; flat ovals on the
ground; the land changing with the quality level or with where the chart is centred.

## The shots

A fixed set of views (phase 0), the same moments, weather and season each time, shot on the graphics card in headless Edge and set beside the last
run on a contact sheet in the hub, as the sky was checked on 2026-12-10. For each kind of place, found by the map on seed 3000 and the stored test
worlds (a glaciated range, a dry range, a wet range, a wet tropical range, a cold dry range, a volcanic range; a tree line, a forest-tundra, a
forest-steppe, a savanna and forest, a dry land going drier, a frost pocket; a coast, a salt marsh, an inland water's edge, a river through dry land):
on the ground there, 1 km up, 10 km up, and 50 km off looking at it. With them, the frame times at the four places phase 8 of the planet terrain
timed (the gate, the hills, 1,500 m up, 30 km up).

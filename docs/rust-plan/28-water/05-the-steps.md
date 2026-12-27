# The water, 5: the steps

Part of [the water made anew](../28-water.md). In building order; each is finished, checked and merged alone. The rules are [part 4](04-the-design.md)'s. Paths from `rust/`. **Registered only: not to be started before the owner says.** Hours are of work for one session.

**Costs** are ms a frame at 2560 by 1440 on the owner's card, in the view where the step costs the most. They are my guesses [M], from what the game's own pages measured: a frame of sea is 2.4 to 3.0 ms of land's colour today; its waves worked out at each pixel were 1.5 ms of it before their table; the walk over the screen was guessed at 0.2 to 0.5 ms for wet ground. **Each step ends with a timing turn in the same views; a step over its budget is not merged.** Added up at a windy shore they come to 1 to 2.4 ms more than today, at a calm lake to 0.8 to 1.9 [sum]; the land's colour has 10 ms (the owner's budget of 2026-12-23).

| | Step, and what the player sees | Hours | Budget | Waits on |
|---|---|---|---|---|
| WA0 | **The views kept, and today's costs.** Nothing | 4 to 6 | 0 | Nothing |
| WA1 | **One set of waves.** Seas by their world's pull and air; a long swell on the oceans; a pond calmer than a lake, a lake than a sea | 8 to 12 | 0 to +0.1 | Nothing |
| WA2 | **White on the sea.** Whitecaps from a fresh breeze up, foam left behind them, streaks in a gale, a white sea in a storm | 8 to 14 | +0.2 to 0.4 on sea | WA1 |
| WA3 | **The water apart from its bed.** At a shore, a lake, a river: the bed seen through and bent, deeper water thicker, legs, stones and the gate's foot under the top, a clean waterline | 25 to 40 | +0.3 to 0.8 | Nothing; best after RW5 |
| WA4 | **Light on the bed.** The bright net that dances in the shallows | 5 to 8 | +0.1 to 0.2 | WA3 |
| WA5 | **A mirror in a calm.** A still lake gives back its far bank, its trees, the hills, the gate, the jumper | 10 to 16 | +0.3 to 0.6, in a calm only | WA3 |
| WA6 | **The sea moved** (the owner's choice 1). Crests that hide what is behind them, rise on rocks and against the sky | 12 to 20 | +0.1 to 0.3 | WA1, WA3 |
| WA7 | **The shore.** Swell that turns to the beach, rises, breaks white, runs up the sand and leaves it wet; white on rocks | 20 to 35 | +0.2 to 0.4 by a shore | WA2, WA3; WA6 if agreed |
| WA8 | **What touches it.** Rings round one's legs, a wake behind them and behind a jumper, rain's rings, a splash | 10 to 16 | +0.05 to 0.15 | WA3 |
| WA9 | **Under it.** The moving top from below, shafts of light, haze by the water's kind | 14 to 22 | +0.3 to 0.5, under water only | WA3, WA4 |
| WA10 | **Tides** (the owner's choice 2). The sea's edge moves up and down the shore through the day | 10 to 16 | 0 | WA7; the land between the marks |
| WA11 | **Shown**, for the owner's yes | 4 to 6 | | The others |

130 to 211 hours. One sees the first change after WA2, the largest after WA3 and WA7.

## Each step

**WA0. The views kept.** `desk/` orders for an open copy (`rust/docs/recipes/driving-an-open-copy.md`), no code of the game's.
- Twelve views, each on the world that shows it: a boot on an ocean beach and on a rocky shore; knee-deep; a lake at dawn in a calm, and in a breeze; a river's bank; a jumper at 20 m, 200 m and 2 km over a sea in a wind of 5 and of 15 m/s; under 3 m of clear water; orbit. Worlds: a warm clear sea, a cold one, a stormy belt, a world of low pull, one of thick air.
- Their pictures kept, and the land's colour timed in each (a timing turn). Also read once: how far apart the land's mesh points are at 2, 20 and 200 m (WA3 and WA6 need it), and what the jumper and a walker do at the water's top in `sim/` (not followed here).
- Pictures of the show asked of the owner (`scripts/showRef.mjs --ask`): the jumper under the sea, a sea from the air. None is kept today.

**WA1. One set of waves.** `world/rules/sea.wgsl`: `SEA_TOLD_` (21 sizes, its numbers made by its rule), `SEA_LONGEST_`, `wavesAt` (speed by the pull; the longest by the wind's room; the swell), `seaWind_` (the air's weight); new `seaHigh_` (height and sideways move at a place, of the waves longer than asked) and the fold kept from `wavesAt`'s own terms. `world/src/moment/` a twin of `seaHigh_`; `u_seaWaves` as it is. The lake's `0.45` goes: a lake is told its size (the map's lake, a district's lake by its radius).
- Checked by: `the_waves_told_are_those_of_their_rule`, `the_sea_s_waves_come_round_where_the_eye_does`, `the_open_sea_gives_back_its_star_and_its_sky` as they are; new: card and processor agree on the height at a hundred places; the heights' spread at 5, 10 and 20 m/s within a tenth of the rule. Pictures: WA0's sea views, which must differ only by the swell's long lines; a pond, a lake and a sea in one wind; a world of 0.4 g.
- Risks: the swell's four sizes are long even lines: from 2 km they must not read as a ruled pattern (their groups, and two ways 20 degrees apart). The world's pull must be in the shaders' block (`world_`): one number, no world's number in a shader's text.

**WA2. White on the sea.** `sea.wgsl` `seaWaved` (the white laid over what the water gives back, as `white_` does for a river), `wavesAt` (the fold, now and 2 and 5 s before for the six longest sizes). `flow.wgsl` untouched: a river's white stays its own.
- Narrower than a pixel, the white is its share by the wind (the mark against the spread left), so a gale's sea pales evenly from high up and no white pops in coming down.
- Checked by: the white's share counted over a square km at 5, 8, 15 and 25 m/s against the rule (a test, on the processor's twin); pictures at 3, 8, 15 and 25 m/s from 20 m and 2 km; streaks straight and along the wind.
- Risks: patches that all look alike (each crest's white shaped by two of the soft fields `groupsAt` has); white that crawls: it must ride its crest and stay behind it.

**WA3. The water apart from its bed.** The largest step; it can be cut in three merges: the bed drawn near and the top's picture (nothing seen); the pass with colours lost and the waterline; the bending.
- Touches: the land's made shaders (`drowned`, `bedUnder` turned on by the pixel's width, not by `Under::wet` alone: `tools/today/lean.mjs` lays them); `draw/src/list.rs`, `frame.rs` (the top's picture and the water's pass in the frame's list); a new `draw/shaders/pass/water.wgsl`; `world/rules/sea.wgsl` `seaWaved` called from it; `seaDepth.wgsl` (`seaThrough`'s rates read by both); `pass/smooth.wgsl` `throughWater` left for the eye under water.
- Ice, floes and a frozen river stay the land's sheet: no top is drawn there.
- Checked by: a test that the pass and the far sheet give the same colour over the same bed at the band's two ends, within 2 of 255; `a_warm_river_is_no_ice_at_one_s_feet`; pictures: WA0's beach, knee-deep, lake and river views, and walking from 500 m to the water with no line seen; a walker's legs under the top; the gate standing in a lake.
- Risks: the join (the test above, and the walk); the bed's ground and things must be what belongs under water (reeds, stones: the land's lists say); two shadings of one pixel near a shore (the budget); the browser (a picture more: some 30 MB at this size [sum]).
- Why best after RW5: rivers and lakes change the water's height where it is told (`lined.wgsl`) until their falls are in.

**WA4. Light on the bed.** The land's made shaders where the ground is under water (`bedUnder`): its direct light times the gathering; `sea.wgsl` a small `seaGathers_` (five sizes). Checked by: pictures in 0.5, 2 and 8 m of water, calm and breezy; it moves with the ripples over it; none under ice, in shade, or deeper than 12 m.

**WA5. A mirror in a calm.** `pass/water.wgsl` (the walk, 12 steps, where the spread is under 0.02); `mirrored.wgsl` (the skyline that way: `overSeen_` says today that "a hill before the sky is not told"). Checked by: WA0's lake at dawn: the far bank and the gate in it, upright and in place; the same lake at 1, 2 and 4 m/s: breaking up, then gone; looking down from a jumper, where the screen holds nothing to find: no hole, the fall-back as bright. Risk: what the walk misses at the screen's sides: faded, as [reflections](../../render-tricks/15-reflections.md) says.

**WA6. The sea moved.** New `draw/src/` sea rings (seven rings of 96 by 96, edges 0.25 m to 16 m, twice as wide each, some 52,000 points [sum]); a vertex shader that asks `seaHigh_` for the waves at least four edges long, each fading out by two; drawn into the top's picture, so WA3's pass does the rest. Edges grow with the eye's height; nothing is drawn once the highest wave is under a pixel (some 1.5 km up in a fresh breeze).
- Checked by: climbing from a boot to 3 km with no step seen (a film of it, and the top's height at one place read each frame); crests before the horizon from 1.7 m; a rock in a swell; the sea's edge on a beach.
- Risks: this is a moved mesh, which the owner refused for the land. It is 52,000 points, not the land's millions; said so in the choice.

**WA7. The shore.** `pass/water.wgsl` and the sea rings (the swell and the wind sea given the depth: slower, higher, turned; the breaker; the white inside it; the run-up as the top's height); the ground's wet told up to the highest run (`wetShine`'s amounts, [the ground](../20-the-ground.md)). Can be cut in three merges: rising and turning; breaking and white; the run-up and the wet sand.
- Checked by: where it breaks against the rule on three beaches (0.6, 3 and 10 degrees) and a cliff; crests long and nearly straight, in pieces, never following a bump of the bed (pictures from 1.7 m, 30 m and 300 m: the owner's no-go, looked at first); the surf heard where it is seen ([the sound](../21-the-sound.md) reads the same breaking).
- Risks: the first is part 4's; a depth four times coarser must exist to be read (the land's levels are one land: `hold`).

**WA8. What touches it.** `sim/` tells the eight nearest things in water (place, speed, width) each beat; `pass/water.wgsl` adds their ripples; rain's rings by the weather's rain where there is any ([weather, 08](../../rust-weather-plan/08-wind-rain-snow-and-what-lies.md)). Checked by: standing, wading and running in a calm lake; a jumper skimming at 10 and 50 m/s; rain on a pond. Risk: none of it may show as rings drawn on top.

**WA9. Under it.** `pass/smooth.wgsl` `throughWater` (the top from below by `seaWaved`'s lean, shafts, haze by the water's card); `seaDepth.wgsl` (a card a kind of water). The sound under water is [the sound's](../21-the-sound.md). Checked by: WA0's view under 3 m, looking up, level and down; going under and coming up with no jump in light.

**WA10. Tides.** `u_seaWaves` or the world's block (the sea's height now); `world/src/moment/` the same for bodies and sound; the top's picture and the far sheet read it. Checked by: a beach over one of its world's days, the waterline at its marks; a world without a moon; a locked one (none). Waits on the land: shore ground, no plants, between the marks (a ticket for World - Better land or the ground's session, named in [part 6](06-who-and-choices.md)).

**WA11. Shown.** WA0's twelve views before and after, the costs beside the budgets, a film from orbit to the beach.

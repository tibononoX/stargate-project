# The water, 5: the steps

Part of [the water made anew](../28-water.md). In building order; each is finished, checked and merged alone. The rules are [part 4](04-the-design.md)'s. Paths from `rust/`. **The owner gave it a session of its own on 2026-12-30** ("start a new session dedicated for water work, yes"), beginning with WA0 and WA1. **The same day: "Don't bother with the before and after for now, continue onto the plan's next steps. Before after runs takes too long"**: the steps go on one after the other, each looked at in the new build alone, a few views from one open copy, and timed alone. Hours are of work for one session.

**Costs** are ms a frame at 2560 by 1440 on the owner's card, in the view where the step costs the most. They are my guesses [M], from what the game's own pages measured: a frame of sea is 2.4 to 3.0 ms of land's colour today; its waves worked out at each pixel were 1.5 ms of it before their table; the walk over the screen was guessed at 0.2 to 0.5 ms for wet ground. **Each step ends with a timing turn in the same views; a step over its budget is not merged.** Added up at a windy shore they come to 1.5 to 4.1 ms more than today, at a calm lake to 1.3 to 3.2 [sum]; the land's colour has 10 ms (the owner's budget of 2026-12-23).

| | Step, and what the player sees | Hours | Budget | Waits on |
|---|---|---|---|---|
| WA0 | **The views kept, and today's costs.** Nothing | 4 to 6 | 0 | Nothing |
| WA1 | **Real waves** ([part 7](07-real-waves-and-simulated-water.md)). A sea of tens of thousands of waves, by its wind, its world's pull and air; a long swell on the oceans; a pond calmer than a lake, a lake than a sea | 16 to 26 | +0.2 to 0.6 | Nothing |
| WA2 | **White on the sea.** Whitecaps from a fresh breeze up, foam left behind them, streaks in a gale, a white sea in a storm | 8 to 14 | +0.2 to 0.4 on sea | WA1 |
| WA3 | **The water apart from its bed.** At a shore, a lake, a river: the bed seen through and bent, deeper water thicker, legs, stones and the gate's foot under the top, a clean waterline | 25 to 40 | +0.3 to 0.8 | Nothing: RW5 is built |
| WA4 | **Light on the bed.** The bright net that dances in the shallows | 5 to 8 | +0.1 to 0.2 | WA3 |
| WA5 | **A mirror in a calm.** A still lake gives back its far bank, its trees, the hills, the gate, the jumper | 10 to 16 | +0.3 to 0.6, in a calm only | WA3 |
| WA6 | **The sea moved.** Crests that hide what is behind them, rise on rocks and against the sky | 12 to 20 | +0.1 to 0.3 | WA1, WA3 |
| WA12 | **Water simulated near one** ([part 7](07-real-waves-and-simulated-water.md)). Within some 130 m it breaks and runs up the sand by itself, parts round stones and legs, answers a jumper | 30 to 50 | +0.4 to 1.0 | WA3, WA6 |
| WA7 | **The shore.** Swell that turns to the beach, rises, breaks white, runs up the sand and leaves it wet; white on rocks | 20 to 35 | +0.2 to 0.4 by a shore | WA2, WA12 |
| WA13 | **Waves that curl over** ([part 7](07-real-waves-and-simulated-water.md#wa13-a-wave-that-curls-over)). On steeper beaches, on reefs, in a long swell, the crest is thrown forward and falls | 20 to 35 | +0.1 to 0.4 | WA7 |
| WA8 | **What touches it**, where it is not simulated. Rain's rings, a splash's column, the wake of a ship too fast or too high | 4 to 6 | +0.05 | WA12 |
| WA9 | **Under it.** The moving top from below, shafts of light, haze by the water's kind | 14 to 22 | +0.3 to 0.5, under water only | WA3, WA4 |
| WA10 | **Tides** (the owner's choice 2). The sea's edge moves up and down the shore through the day | 10 to 16 | 0 | WA7; the land between the marks |
| WA11 | **Shown**, for the owner's yes | 4 to 6 | | The others |

182 to 300 hours. **In this order**: WA0, WA1, WA2, WA3, WA6, WA12, WA7, WA13, WA8, then WA4, WA5, WA9, WA10, WA11. One sees the first change after WA1, the largest after WA3 and WA12.

## What was built since

Read on 2026-12-29 by Doc - Research and plans (the owner: "see [...] if any needs rework to adapt to our new features"). The design holds; its first four steps gain by it. The hours stand [M].

| Step | What is there now | What it changes |
|---|---|---|
| WA0 | Rapids, pools and falls (RW5), lakes' true shores (RW6), small lakes in craters, valleys and mountains (RW7), glaciers' valleys, the Tel'tak | Four views more: a fall and its pool, a round crater lake, a tarn under its wall, the Tel'tak over a lake. The cliff at a canyon's river too. Its orders are one line a picture once [driving is mended](../../ascended-editor-plan/13-driving-better.md) (DG6) |
| WA1 | A small lake is told its kind and its size (`tiles/lakes/kinds.rs`) | The wind's room over it is known: a tarn in its hollow lies calmer than its size says, the walls round it breaking the wind |
| WA3 | Falls and rapids, whose white and height are their own (`rules/runs.wgsl`, `flow.wgsl`); streams that run in and out of lakes; **RW5 is built: nothing to wait for** | A fall stays the land's sheet at first, as ice does; the pass begins at its pool. To be looked at first where a stream meets its lake, two heights and two speeds in one picture |
| WA5 | Tarns and crater lakes, which are most often calm and shut in by walls | The best place for the mirror, and the hardest: the wall it gives back is often out of the screen. One of its three pictures is a tarn |
| WA7 | Wet sand and mud hold prints (`sim/src/tracks.rs`); the surf held to a real recording (S21) | The run-up washes out the prints it goes over: one loss more in `lasts`; the surf is heard at the breaker that is seen |
| WA8 | Two ships, each with its own shape (`Spec::shape`), landing gear, a hatch; one's own legs seen through one's own eyes (PE3) | The wake by the ship's own width and foot; one's own legs are the first thing looked at. Rings at a ship's skids as it settles in shallows |
| WA9 | A ship's rooms with their own air and hatches that open; the view from inside told by what the windshield shows | A ship under water is part of its pictures: the haze outside its glass, none within. Water let in by an open hatch is not in this plan |
| WA0, WA1 | Horseshoe pools beside slow rivers, great craters filled by theirs (30th) | Still water, narrow and shut in: one more view, one more pond for the wind's room |
| All | Clouds from orbit, and a stand-in from the ground (29th), near ones later; stars that flare | What the water gives back asks the one sky the game has then: whether it gives back the clouds one sees now is not checked |

**Still waiting for the owner**: [two choices](06-who-and-choices.md#the-owners-choices), tides and how wild a sea may be; neither holds up a step before WA7.

## Each step

**WA0. The views kept.** **Done** 2026-12-30: thirteen views to time (`rust/tools/today/sea.views`), twenty to look at (`sea.looks`), and what today's sea costs, the land's colour in ms: 3.3 over deep sea at 2 m, 8 over a cold sea with floes from 20 m to 2 km, 20 over a shelf at 2 m, 27 over a warm bank from 200 m, 4.8 at a river, 2.8 at a lake, 4.1 from orbit, 14 to 15 under water. The last ones are far over what `the-sea-seen.md` had on 24 December (2.8 over the same bank): told to Rust - Optimization. **Left out**: the before pictures (the owner, above), a fall and its pool, a crater lake, a tarn, a horseshoe pool, the Tel'tak over a lake (places asked of Rivers and lakes), how far apart the land's mesh points are (for WA3 and WA6, read there), the show's pictures.
As it was planned: `desk/` orders for an open copy (`rust/docs/recipes/driving-an-open-copy.md`), no code of the game's.
- Twelve views, each on the world that shows it: a boot on an ocean beach and on a rocky shore; knee-deep; a lake at dawn in a calm, and in a breeze; a river's bank; a jumper at 20 m, 200 m and 2 km over a sea in a wind of 5 and of 15 m/s; under 3 m of clear water; orbit. Worlds: a warm clear sea, a cold one, a stormy belt, a world of low pull, one of thick air.
- Their pictures kept, and the land's colour timed in each (a timing turn). Also read once: how far apart the land's mesh points are at 2, 20 and 200 m (WA3 and WA6 need it), and what the jumper and a walker do at the water's top in `sim/` (not followed here).
- Pictures of the show asked of the owner (`scripts/showRef.mjs --ask`): the jumper under the sea, a sea from the air. None is kept today.

**WA1. Real waves.** **Built** 2026-12-30, its tests passed and looked at from 2 m to 2 km up; not handed over yet: the cost of making the waves is still to be timed. Read by the pixel they cost what the table did or up to 1.3 ms less, 0.2 to 0.4 more from 2 km up, from orbit and on a shore. How it is built: [the sea as it is seen](../../../rust/docs/systems/the-sea-seen.md). No world's wind passes 13 m/s today, so no sea is stormy until [the weather](../../RUST_WEATHER_PLAN.md) brings its storms.
As it was planned: **Its way of making the waves is [part 7](07-real-waves-and-simulated-water.md)'s since 2026-12-30**: four pictures of waves made on the card each frame, by a pass beside `draw/src/weather_map.rs`; `wavesAt` reads them in place of `SEA_TOLD_`, whose test goes with it. What follows was planned for the table, and holds for what is asked and checked. `world/rules/sea.wgsl`: `SEA_TOLD_` (21 sizes, its numbers made by its rule), `SEA_LONGEST_`, `wavesAt` (speed by the pull; the longest by the wind's room; the swell), `seaWind_` (the air's weight); new `seaHigh_` (height and sideways move at a place, of the waves longer than asked) and the fold kept from `wavesAt`'s own terms. `world/src/moment/` a twin of `seaHigh_`; `u_seaWaves` as it is. The lake's `0.45` goes: a lake is told its size (the map's lake, a district's lake by its radius).
- Checked by: `the_waves_told_are_those_of_their_rule`, `the_sea_s_waves_come_round_where_the_eye_does`, `the_open_sea_gives_back_its_star_and_its_sky` as they are; new: card and processor agree on the height at a hundred places; the heights' spread at 5, 10 and 20 m/s within a tenth of the rule. Pictures: WA0's sea views, which must differ only by the swell's long lines; a pond, a lake and a sea in one wind; a world of 0.4 g.
- Risks: the swell's four sizes are long even lines: from 2 km they must not read as a ruled pattern (their groups, and two ways 20 degrees apart). The world's pull must be in the shaders' block (`world_`): one number, no world's number in a shader's text.

**WA2. White on the sea.** **Begun** 2026-12-30: its tests pass (as much of the sea white as its wind makes it, 5 to 25 m/s, from near and from 2 km up, within a quarter; most within a tenth); looked at from 2 m to 2 km up, on two windy worlds: ragged, along the crests, what is old torn and thin; not timed yet. The first way, a crest broken by waves of all ways alike, made round spots like popcorn; a sea come upon must have its last 9 s gone through a tenth of a second at a time, or its short crests are missed. Its way since part 7: each of the first three pictures keeps, beside its waves, how white it is; a crest that folds past a mark breaks, and what it left fades in some seconds where it lies, opening into patches by a soft field of its own. The mark is set so that as much of the sea is white as its wind makes it. **Put off**: streaks along the wind, from 14 m/s: no world blows so hard before the weather's storms.
As it was planned: `sea.wgsl` `seaWaved` (the white laid over what the water gives back, as `white_` does for a river), `wavesAt` (the fold, now and 2 and 5 s before for the six longest sizes). `flow.wgsl` untouched: a river's white stays its own.
- Narrower than a pixel, the white is its share by the wind (the mark against the spread left), so a gale's sea pales evenly from high up and no white pops in coming down.
- Checked by: the white's share counted over a square km at 5, 8, 15 and 25 m/s against the rule (a test, on the processor's twin); pictures at 3, 8, 15 and 25 m/s from 20 m and 2 km; streaks straight and along the wind.
- Risks: patches that all look alike (each crest's white shaped by two of the soft fields `groupsAt` has); white that crawls: it must ride its crest and stay behind it.

**WA3. The water apart from its bed.** The largest step; it can be cut in three merges: the bed drawn near and the top's picture (nothing seen); the pass with colours lost and the waterline; the bending.
- Touches: the land's made shaders (`drowned`, `bedUnder` turned on by the pixel's width, not by `Under::wet` alone: `tools/today/lean.mjs` lays them); `draw/src/list.rs`, `frame.rs` (the top's picture and the water's pass in the frame's list); a new `draw/shaders/pass/water.wgsl`; `world/rules/sea.wgsl` `seaWaved` called from it; `seaDepth.wgsl` (`seaThrough`'s rates read by both); `pass/smooth.wgsl` `throughWater` left for the eye under water.
- Ice, floes and a frozen river stay the land's sheet: no top is drawn there.
- Checked by: a test that the pass and the far sheet give the same colour over the same bed at the band's two ends, within 2 of 255; `a_warm_river_is_no_ice_at_one_s_feet`; pictures: WA0's beach, knee-deep, lake and river views, and walking from 500 m to the water with no line seen; a walker's legs under the top; the gate standing in a lake.
- Risks: the join (the test above, and the walk); the bed's ground and things must be what belongs under water (reeds, stones: the land's lists say); two shadings of one pixel near a shore (the budget); the browser (a picture more: some 30 MB at this size [sum]).
- It waited for RW5, whose falls changed the water's height where it is told (`lined.wgsl`): built on 2026-12-27.

**WA4. Light on the bed.** The land's made shaders where the ground is under water (`bedUnder`): its direct light times the gathering; `sea.wgsl` a small `seaGathers_` (five sizes). Checked by: pictures in 0.5, 2 and 8 m of water, calm and breezy; it moves with the ripples over it; none under ice, in shade, or deeper than 12 m.

**WA5. A mirror in a calm.** `pass/water.wgsl` (the walk, 12 steps, where the spread is under 0.02); `mirrored.wgsl` (the skyline that way: `overSeen_` says today that "a hill before the sky is not told"). Checked by: WA0's lake at dawn: the far bank and the gate in it, upright and in place; the same lake at 1, 2 and 4 m/s: breaking up, then gone; looking down from a jumper, where the screen holds nothing to find: no hole, the fall-back as bright. Risk: what the walk misses at the screen's sides: faded, as [reflections](../../render-tricks/15-reflections.md) says.

**WA6. The sea moved.** New `draw/src/` sea rings (seven rings of 96 by 96, edges 0.25 m to 16 m, twice as wide each, some 52,000 points [sum]); a vertex shader that asks `seaHigh_` for the waves at least four edges long, each fading out by two; drawn into the top's picture, so WA3's pass does the rest. Edges grow with the eye's height; nothing is drawn once the highest wave is under a pixel (some 1.5 km up in a fresh breeze).
- Checked by: climbing from a boot to 3 km with no step seen (a film of it, and the top's height at one place read each frame); crests before the horizon from 1.7 m; a rock in a swell; the sea's edge on a beach.
- Risks: this is a moved mesh, which the owner refused for the land. It is 52,000 points, not the land's millions; said so in the choice.

**WA7. The shore.** By rule past some 130 m; nearer, the simulation (WA12) breaks and runs up, and this step gives it its white, its wet sand and its sound, and joins the two. `pass/water.wgsl` and the sea rings (the swell and the wind sea given the depth: slower, higher, turned; the breaker; the white inside it; the run-up as the top's height); the ground's wet told up to the highest run (`wetShine`'s amounts, [the ground](../20-the-ground.md)). Can be cut in three merges: rising and turning; breaking and white; the run-up and the wet sand.
- Checked by: where it breaks against the rule on three beaches (0.6, 3 and 10 degrees) and a cliff; crests long and nearly straight, in pieces, never following a bump of the bed (pictures from 1.7 m, 30 m and 300 m: the owner's no-go, looked at first); the surf heard where it is seen ([the sound](../21-the-sound.md) reads the same breaking).
- Risks: the first is part 4's; a depth four times coarser must exist to be read (the land's levels are one land: `hold`).

**WA8. What touches it.** Smaller since WA12, which gives rings, wakes and splashes near one: left are rain, the column, and ships beyond its reach. `sim/` tells the eight nearest things in water (place, speed, width) each beat; `pass/water.wgsl` adds their ripples; rain's rings by the weather's rain where there is any ([weather, 08](../../rust-weather-plan/08-wind-rain-snow-and-what-lies.md)). Checked by: standing, wading and running in a calm lake; a jumper skimming at 10 and 50 m/s; rain on a pond. Risk: none of it may show as rings drawn on top.

**WA12. Water simulated near one.** In [part 7](07-real-waves-and-simulated-water.md#wa12-water-simulated-near-one): it comes after WA6 and before WA7.

**WA9. Under it.** `pass/smooth.wgsl` `throughWater` (the top from below by `seaWaved`'s lean, shafts, haze by the water's card); `seaDepth.wgsl` (a card a kind of water). The sound under water is [the sound's](../21-the-sound.md). Checked by: WA0's view under 3 m, looking up, level and down; going under and coming up with no jump in light.

**WA10. Tides.** `u_seaWaves` or the world's block (the sea's height now); `world/src/moment/` the same for bodies and sound; the top's picture and the far sheet read it. Checked by: a beach over one of its world's days, the waterline at its marks; a world without a moon; a locked one (none). Waits on the land: shore ground, no plants, between the marks (a ticket for World - Better land or the ground's session, named in [part 6](06-who-and-choices.md)).

**WA11. Shown.** WA0's twelve views before and after, the costs beside the budgets, a film from orbit to the beach.

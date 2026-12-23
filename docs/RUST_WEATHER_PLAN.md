# The weather of Stargate Galaxy (Rust): research and plan

The owner, 2026-12-21: "I don't want fully dynamic weather but seeded weather so it's the same for everyone at the same time AND per planet"; "coherent and realistic with
the climates, different kinds of weather, storms, clouds etc"; "really push the research far enough so we can know what we can do with current techs and optimize it as much
as we can so we can have a very good looking weather engine"; "kinda like our 2D game does, but i don't want anything copied from 2D game".

**What it covers**: the Rust game alone (Play in 3D until 2026-12-17), every world with air: what the weather is, where and when, drawn from the ground to orbit and heard.
The 2D game's weather ([WEATHER_PLAN](WEATHER_PLAN.md)) is the 2D game's own: nothing of it is taken.

**Where it stands**: researched 2026-12-22 (the science, how games and papers do it, the engine as it is at `d99a6575`). Separate agents checked the research's figures
against their sources, then reviewed the plan against the owner's rules, the code, itself and the soundness of its model; their corrections are in. The same day, on the owner's idea,
the weather was tied to the climate map's averages and given a check against the Earth's records (parts 15 and 16), researched and checked the same way. Figures cited
**[W…]** were read in their source; **[S]** only in a summary; **[M]** are from memory, unchecked (many in parts 02 and 03); **[D]** our own arithmetic. **Nothing
built**: 16 phases, **79 to 123 h guessed, some 22 to 34 h at the pace of the Rust plan's first three phases** (some 50 to 85 h at the pace of all those done since: (the check of 2026-12-23, [part 18](rust-weather-plan/18-the-check-of-2026-12-23.md))); costs on the card are guesses until timed. **The owner answered its eighteen
questions on 2026-12-22** ([part 13](rust-weather-plan/13-questions.md)): nothing before the Rust plan's phase 10 (its light is "The new light" today, a phase of ["Finishing the game"](rust-plan/14-finishing-the-game.md), which places the weather after its last phase), then one phase at a time, each with its OK, the
wind and the fog beside the clouds. **Checked afresh on 2026-12-23** ([part 18](rust-weather-plan/18-the-check-of-2026-12-23.md)): the idea holds; the lows' number and their fronts' shape, the hours, the frame's room and the order are to be changed first, proposed there and not written in here.

**The index.** Part 01 binds every other; part 04 is the heart of it.

| Part | What it holds |
|---|---|
| [01-what-there-is-and-what-must-hold.md](rust-weather-plan/01-what-there-is-and-what-must-hold.md) | The Rust game's weather now (the 2D game's, ported), its clock, its five winds, what the climate map gives and drops, what the renderer lacks, what a frame costs; what is replaced and kept; the owner's rules |
| [02-real-weather-the-planet.md](rust-weather-plan/02-real-weather-the-planet.md) | The science at the planet's scale: circulation by spin, air and star, storm tracks, fronts, blocks, the tropics, cyclones; worlds unlike the Earth |
| [03-real-weather-the-place.md](rust-weather-plan/03-real-weather-the-place.md) | The science at the place: breezes, valley winds, fog, lake snow, föhn, clouds by height and hour, what falls and how often, storms and lightning, wind, extremes, climates |
| [04-the-model.md](rust-weather-plan/04-the-model.md) | The weather as a pure function of the seed, the moment and the place: shared inputs, two clocks, what scales by the world, six scales, blocks, rings of lows, fronts, cells, flashes, the cut by the climate, where it lives |
| [05-the-map-and-the-ground.md](rust-weather-plan/05-the-map-and-the-ground.md) | The weather's map on the card, moved with the wind; the ground's memory (wet, puddles, snow) by one rule near and far; the tests that hold the model true |
| [06-how-others-do-it.md](rust-weather-plan/06-how-others-do-it.md) | Games whose weather is shared, games whose weather looks good, the papers and ways the model takes or leaves, painterly clouds |
| [07-clouds-drawn.md](rust-weather-plan/07-clouds-drawn.md) | Clouds from under them to a dot: what others measured, their shape, their light, one cloud at every distance, their shade and the light under them, sky optics, our frame, their cost |
| [08-wind-rain-snow-and-what-lies.md](rust-weather-plan/08-wind-rain-snow-and-what-lies.md) | One wind for all, what falls, what lies after it (wet, puddles, snow, frost, rivers); their cost |
| [09-fog-storms-heat-and-the-gate.md](rust-weather-plan/09-fog-storms-heat-and-the-gate.md) | Fog, dust, ash and heat; storms and lightning, vortices; the gate in weather; worlds unlike the Earth; their cost |
| [10-sound.md](rust-weather-plan/10-sound.md) | The weather heard: wind, rain by cover, hail, snow's hush, thunder from its bolt, sound bent by the weather, life answering it, all through the medium |
| [11-cost.md](rust-weather-plan/11-cost.md) | All of it against the 10 ms budget, by case; how it pays its way; memory; how it is timed |
| [12-phases.md](rust-weather-plan/12-phases.md) | Sixteen phases ("weather 1" to "weather 14", with 1b and 2b), what each brings, how it is judged, its hours; the weather felt after them (weather 15), no forecast; the order against the Rust plan |
| [13-questions.md](rust-weather-plan/13-questions.md) | The owner's eighteen questions, each with the plan's advice and the owner's answer (2026-12-22); what was decided here |
| [14-sources.md](rust-weather-plan/14-sources.md) | The sources, W1 to W178 |
| [15-the-weather-on-the-climate-map.md](rust-weather-plan/15-the-weather-on-the-climate-map.md) | What the weather takes from the climate map (its seasons, winds, belts and storms) and what the map must add (wind speed, cloud by layer, storm belts by season, cyclone seas, thunderstorms, the day's swing, damp); the seasons' timing, the storm tracks' latitude, the cloud; what the weather inherits from the map's errors on the Earth |
| [16-the-weather-against-the-earth.md](rust-weather-plan/16-the-weather-against-the-earth.md) | The weather checked against the Earth's records, as the climate map is: Starship Simulator's claim and who else checks; three runs, one scorer; storm tracks, blocks, cloud, monsoons, rain, cyclones, the spread from year to year; what a record can bear; tuning without copying the Earth; the records and their licences |
| [17-sources-from-w179.md](rust-weather-plan/17-sources-from-w179.md) | The sources of parts 15, 16 and 18, W179 to W233 |
| [18-the-check-of-2026-12-23.md](rust-weather-plan/18-the-check-of-2026-12-23.md) | The plan checked afresh on 2026-12-23, with a small try of its model: what would break it, what would cost hours, what is small; what moved since it was written; the order and the hours; what is the owner's to decide |

**In short**
1. **The weather is a pure function** of the world's seed, the shared moment (the live clock's: at 1x the real date) and the place, from inputs every player shares:
   the same for all, from the ground or from orbit, nothing kept or sent; no player changes the clock. A forecast comes free, for development only for now.
2. **The climate decides how often, the systems decide when and where.** Lows on rings under the storm tracks, their fronts, highs, blocks and tropical cyclones,
   born, moving and dying in closed form, give each cloud layer and the rain a field; each field is made even place by place from the model itself and cut by
   the climate's shares, so neighbours get their rain from the same front passing and each place its climate's sky.
3. **Six scales**, from the climate to a gust; blocks as objects with their own lengths; showers and storms born in a fixed grid and carried by the wind; flashes
   thinned in the model, the same for all; decisions on the processor, the card only drawing.
4. **Every figure is a rule scaled by the world** (its turn, year, air, gravity, sea and star): the Earth a blueprint, never a copy. Worlds that spin slowly, lock a
   face to their star, have thin or thick air or another liquid get their own weathers.
5. **One map on the card** carries it all to the drawing, moved along the wind between its hours; **the same clouds from under them to a dot**, marched near and a
   layer in the air's own sum far, each giving way to the other pixel by pixel; the land lit by the sky with its clouds.
6. **What it hides is not drawn**, and that pays part of its way; it moves on the game's beat, holds no world's number in a shader, moves no mesh of the land or the sea, sounds only
   through its medium, and never flickers the view. **The frame had about 1 ms left standing by the woods** when this was written, and has none since 2026-12-23 (the check of 2026-12-23, [part 18](rust-weather-plan/18-the-check-of-2026-12-23.md)): the weather stays within the 10 ms aim, paying its way,
   but is not held back much: the rest of the game is to be optimized too (the owner, 2026-12-22).
7. **All of it after the Rust plan's phase 10** (the owner, 2026-12-22; "The new light" today), the model too; 1b and 2b once the climate's Earth check is merged (it is, since 2026-12-22) and the owner
   gives leave for their records; the three cloud phases coming into the game together, the wind and the fog beside them. Waves and water are a work of their own.
8. **It stands on the climate map and is held to the Earth**: its long-run means are the map's, a field it lacks made in the map ([part 15](rust-weather-plan/15-the-weather-on-the-climate-map.md));
   its storm tracks, blocks, cloud, monsoons, days of rain, cyclones and spread from year to year are scored against the Earth's records in three runs, so its own
   errors show apart from the map's, each held to what its record can say ([part 16](rust-weather-plan/16-the-weather-against-the-earth.md)).

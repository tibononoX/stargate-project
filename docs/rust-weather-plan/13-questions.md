# 13. Questions for the owner, their answers, and what was decided here

Part of [RUST_WEATHER_PLAN](../RUST_WEATHER_PLAN.md). **The owner answered all eighteen on 2026-12-22**, asked one by one: nothing is built before the Rust plan's
phase 10, then one phase at a time, each with its OK, the wind and the fog beside the clouds ([part 12](12-phases.md)). **Four things moved on 2026-12-23**, with
the check's advice: [below](#changed-on-2026-12-23), each old answer kept where it stands.

## Questions

Each has the plan's advice, then the owner's answer.

1. **The model.** Replace the weather the Rust game has now (the 2D game's, ported: one weather a world, the gate's) by this one: weather by place, from the world's
   seed, its climate and the shared moment, with fronts, storms and cells that move across it ([part 04](04-the-model.md)). Its three tests held to today's answers
   go. **Advice: yes.**
   **The owner (2026-12-22): yes.**
2. **Clouds back**, as [part 07](07-clouds-drawn.md) draws them: marched near, a layer from far, the same clouds from under them to a dot. Taken out on 2026-12-11;
   "Clouds for later" (the owner, 2026-12-21, rust-plan 11 A6). They would cost some 1 to 1.9 ms standing under a broken sky, 1.7 to 3.2 flying through them,
   about 1 from orbit, on the owner's card at 1440p (guesses until measured). **Advice: yes.**
   **The owner: yes, as planned.**
3. **How fast the weather lives.** In the world's own time: at "1x real life" a front takes a day to pass and a fair spell lasts days, as in life; a play session
   sees the weather change little, the variety coming from place to place and world to world, and the faster paces showing it move. (Desk
   runs at true real time since 2026-12-23.) **Advice: true to life.** Or a
   weather that runs faster than the day? And at the fastest paces, clouds racing as in a time-lapse, or forming and melting in place? **Advice: racing as far as
   the smoothing keeps up (some 10 to 30 times life, to be found), then forming and melting in place.**
   **The owner: true to life, and at the fastest paces as advised**; the paces themselves are a debug option only (question 12).
4. **When, against the Rust plan.** Weather 1 to 3 with 1b and 2b (the door, the climate under the weather, the model, the Earth check, the map; some 25 to 41 h
   guessed, 7 to 11 at the pace so far) draw nothing new but the sky's fog, dust and overcast, now from the model, the grass's wind and the sea's glint, 1b moving
   every world's covers a little through the evaporation. They can go now, beside phase 9, in a worktree of their own, merged with the owner's OK as phases 7 and 8
   were; 1b and 2b once the climate's Earth check is merged and their records have the owner's leave. The drawing (weather 4 on) wants linear light (phase 10): in the present 8-bit picture a sky of soft clouds
   shows bands. **Advice: the model now; the drawing after phase 10**, or before it with the clouds in 16-bit pictures laid in with a dither, if the owner wants
   clouds sooner.
   **The owner: all of it after phase 10**, the model too: nothing is built before linear light.
   **Changed on 2026-12-23** ([below](#changed-on-2026-12-23), 1 and 2): what one can see comes after the new light and the suns, the calculations could start
   earlier, and a planet's weather is seen from orbit early, behind a switch. The hours in the question are those guessed then; today's are [part 12](12-phases.md)'s.
5. **How crisp near clouds may be.** The rules settle the rest (the Witness-like look; LOOK_RULES' "flat, crisp, one coherent art style"; no light from
   nowhere): the open question is how much edge a near cloud shows. **Advice: soft shading inside the masses, crisp silhouettes, one or two octaves of edge noise
   out to some 5 km, never photographic** ([part 07](07-clouds-drawn.md)).
   **The owner: as advised.**
6. **Weather felt, not only seen and heard**: wind and turbulence pushing the jumper and the walker, snow and mud slowing a walk, flying blind in cloud, ice on the
   jumper, lightning that strikes. **Advice: seen and heard first; the weather felt later, as weather 15 (some 4 to 8 h), if wanted.**
   **The owner: later, as its own phase.**
7. **How violent at the gate.** Hurricanes, blizzards, dust walls, squall lines, tornadoes and waterspouts where their climate makes them, as often as real (rare),
   or tempered for play. **Advice: as real**: they are seeded and rare, and each world's climate says where.
   **The owner: as real, rare.**
8. **A forecast.** It comes free (the same function at a later moment): the destination's weather now and for the next hours, on the gate room's computer before
   dialling, as the MALP would send it. **Advice: yes, after weather 2, on the gate room's computer, as weather 16 (some 2 to 4 h).**
   **The owner: no forecast for now**, "or only for dev debug": none for players; at most a view of it for development.
9. **May the weather take a view over the 10 ms aim**, or must every view stay within it, the weather giving up its look first by its list? The whole frame is
   near 10 ms already (about 9 standing at world 3000's gate, 9.3 to 10.4 in the woods at night); the weather adds some 1.2 to 2.3 ms in fair weather and up to
   5.1 in a storm, before what it saves by hiding the land ([part 11](11-cost.md)). **Advice: within it: the weather pays its way** (what it hides is not drawn;
   clouds only where the sky shows) **and cuts itself by its list where a view is still over; its full size waits for the Rust plan's 9c** (DLSS and the
   quality levels), with a setting, Low to Ultra, for smaller cards.
   **The owner: within it**, "but don't hold back too much as we'll optimize the rest of the game too to gain frametime": the weather's look is planned whole,
   its cut list a last resort.
10. **Lightning far off.** The rule "two flashes of lightning are never within 900 ms" read as written thins what a night view from orbit holds (the Earth flashes
    some 44 times a second, each lighting a patch of cloud for a third of a second). **Advice: read it by the view's share**: a flash that brightens much of the
    view keeps the 900 ms; small far ones (from orbit, on the horizon) flash as they come, each still rising once and falling once.
    **The owner: by the view's share.**
11. **Rain on the event horizon.** The look rule has it calm, rings only where something touches it: in steady rain its face would always ring, as a puddle does,
    and the drops pass into it ([part 09](09-fog-storms-heat-and-the-gate.md)). **Advice: yes, the touched share only** (the face the rain slants onto), the
    kawoosh clearing what falls through it.
    **The owner: no, keep it calm**: rain, hail and snow pass into it without a ring or a splash.
12. **Two players, two clocks.** The weather is the same for all at the same moment; a player who holds or speeds the clock (or picks an hour) is at another
    moment and sees a weather of their own. Two players at one gate would then see two skies. **Advice: the shared moment is the live clock's (at 1x the real
    date); one moment for all who play together** (the server's), the clock's pace a choice of one who plays alone, who rejoins the live moment at 1x without a
    hop (at the fastest pace while behind, held while ahead).
    **The owner: no player changes the clock**: "Speeding or holding the clock will be only a debug option, players won't be able to do it and the feature will be
    removed completely" (done on 2026-12-23: rust-plan [04](../rust-plan/04-the-living-parts.md)); 1x is true real time, the baseline, the game's Earth at the Earth's own and every
    other world following; only the star system map may change its time's speed, as a preview that never moves the world. So every player sees the same weather at the
    same moment.
13. **A storm sea's outline.** By the relief rule nothing moves the mesh: a gale's or a hurricane's sea changes only its light, its outline flat on the horizon and
    at the shore, though its waves would stand up to 9 m. **Advice: keep the rule**; a parallax for the near swell later, within it, if the owner wants one.
    **The owner**: "Waves and water will be a work of its own later on"; the weather moves no mesh, "only move trees, have debris etc when needed for visual
    effects" (its idea from the 2D game's, nothing copied). The sea's, the lakes' and the rivers' answer to the wind, the rain and the cold goes to the water's own work
    ([part 08](08-wind-rain-snow-and-what-lies.md)).
14. **Some phases side by side.** CLAUDE.md asks one phase at a time. Once weather 3 is done, the wind (9) and the fog (11) touch other files than the clouds (4 to
    6) and could go in sessions of their own beside them. **Advice: in order**, unless the owner wants the weather sooner.
    **The owner: side by side**: once weather 3 (3a since 2026-12-23, the map on the card) is done, the wind (9) and the fog (11) may go in sessions of their own beside the clouds (4 to 6). The question said they
    touch other files; they meet the clouds in a few (the air's sums, what the smoothing is told), joined by whichever lands second (part 12).
15. **The weather checked against the Earth** ([part 16](16-the-weather-against-the-earth.md)), as weather 2b after the model: three runs (on the Earth's own climate,
    on our map of the Earth, against its own map), scored on storm tracks, blocks, cloud by month and kind, monsoons, how often and how hard it rains, the day's
    rain, tropical cyclones and the spread from year to year; the later phases adding lightning, snow, wind and fog. Starship Simulator's "within 10 %" was not
    found in its makers' writing, and no game publishes such a check of its weather. **Advice: yes; each statistic held to what its record can say** (its own
    spread from year to year, widened where records disagree), **and at least to what climate models reach** where the record says less; never a flat 10 %.
    **The owner: yes, each statistic to its record.**
16. **The records**, each needing the owner's leave by name, source, size and licence (part 16's table). **Advice**: NCEP R1, GPCP, IBTrACS, ISCCP-H, LIS/OTD,
    Rutgers' snow and SCOW, fetched by a script, their small derived copies (some 0.5 MB in all) in the repository with their credits; Warren and Hahn's maps,
    CRU TS, HadISD, GHCN-Daily beyond the United States and the WMO normals kept outside it until their licences are clear; ERA5 only if the owner wants a
    Copernicus account of their own.
    **The owner: none for now**: each record asked for again, by name, source, size and licence, when weather 1b or 2b first needs it.
17. **The climate map's new fields** (weather 1b, [part 15](15-the-weather-on-the-climate-map.md)): wind speed, cloud by layer in place of the map's one cloud, the
    storm belts' strength by season, each sea cell's cyclone potential, thunderstorm potential, the day's swing and damp, made in the map so the climate's check
    scores them. The new cloud moves every world's evaporation, water and covers a little. **Advice: yes** (CLAUDE.md lets the worlds' land move).
    **The owner: yes, in the map.**
18. **A slow mode from year to year** (an El Niño of each world's own). Without one, a world's years differ by its weather alone: on the Earth the North Atlantic's
    spread passes and the North Pacific's and the tropics' fall short. **Advice: not now**; those tests marked as expected failures, a slow mode later if wanted.
    **The owner: not now.**

## Changed on 2026-12-23

The plan was checked afresh that day ([part 18](18-the-check-of-2026-12-23.md)). The session Doc - Research and plans put the check's advice to the owner as the four
points below, in these words, and asked "Take the weather check's advice as well?". **The owner (2026-12-23): "Yes, take it".** The eighteen answers stand but
where one of these changes it.

1. **When it starts** (changes answer 4, "all of it after phase 10, the model too"): anything one can see comes after the new light and the suns; the
   calculations behind it could start earlier, since they change nothing in the game.
2. **Seen early** (adds to answers 4 and 14): a planet's weather watched from orbit after some 12 to 20 hours of work, behind a switch; the game keeps its look
   until the whole sky is ready. Weather 2 and 3 are each cut in two for it ([part 12](12-phases.md)).
3. **Better storms** (inside answer 1): more of them, their shape fixed from pictures before anything is built on top ([part 19](19-the-lows-and-their-fronts.md)).
4. **Snow** (changes what was decided here on the snow, below): old snow from the climate, only the last few weeks from the weather itself
   ([part 05](05-the-map-and-the-ground.md)).

**Not asked that day, so still open**: the Earth's records (question 16: no leave, nothing fetched); whether any weather work begins now. "Could start
earlier" is not a start: each phase keeps its own OK, and none has one.

## Decided here (the owner may say otherwise)

- **A day of rain is 1 mm or more** (WMO's), the threshold the model's shares are held to.
- **The odds come from the place's climate** (the map's cell, its Köppen class, its seasons), never from a table by biome: the 2D game's way, and too coarse.
- **Seeded systems that move**, not a table of weathers by zone and window (FFXIV's way: shared, but nothing moves and every zone jumps at once).
- **Two clocks**: the weather in the world's time, the shared moment the live clock's (`sim::clock::Pace::Live`); what falls and flickers in real seconds, keyed by the wall
  clock ([part 04](04-the-model.md)); at the fastest paces a shower keeps a few real seconds to rise and fall.
- **A flash rises once and falls once**, its strokes merged (LOOK_RULES over nature's 3 to 5 strokes some 60 ms apart); **thinned in the model**, by regions,
  the same for all; in the view two that light much of it never within 900 ms; never in the eye's metering; a frame test holds it.
- **What falls lands under its cloud carried downwind** over its fall, so sun showers and fallstreaks can be.
- **Snow on the ground: the old from the climate, the last two to three weeks from the weather's own falls and melts** (the owner, 2026-12-23,
  [above](#changed-on-2026-12-23)), in place of today's line on the season's warmth. Until then: all of it from the weather's falls since the snow season began,
  at daily steps, so that no snow lay without a fall; summed so, a storm's shape was stamped on the snow in rings ([part 05](05-the-map-and-the-ground.md)).
- **What decides is the processor's**: the systems in 64 bits, Rust alone; the field, the cut and the cells by one WGSL rule run as its made Rust from inputs
  every player shares; the card only draws ([part 04](04-the-model.md)).
- **Each phase judged by its tests and Claude's own pictures**: nothing asked of the owner's eyes or ears (rust-plan 06, 2026-12-20).
- **Waves and water are a work of their own**, later (the owner, 2026-12-22): the sea, the lakes and the rivers drawn there, from the weather's wind and rain
  and the ground's memory (a river's rise, a lake's ice); the weather moves no mesh of the land or the sea, bends the plants and throws debris where the look
  needs it.
- **Fog in cells on the view only when light shows in it** (shafts, a flash, the gate's glow, a lamp, a blizzard, a dust storm); fog by height always.
- **What the weather hides is not drawn**: the land under a thick deck seen from above, the land past where fog, rain or dust let through under 1 %.
- **Drops only on real glass** (the jumper's canopy, a visor), never on a lens: the game is never photographic.
- **Bows, halos, glories and coronas from the world's own matter**, by the angle from each bright body, never placed by hand.
- **Nothing copied from the 2D game**: its weather looked at for the idea only.
- **The weather's means are the climate map's**: it has no climate of its own, and a field it lacks is made in the map ([part 15](15-the-weather-on-the-climate-map.md)).
- **Each of the map's moments read as its three-month season**, as the climate's Earth check reads it; the weather adds no lag of its own (agreed with that check,
  2026-12-22), and two harmonics carry the year between them.
- **The rings follow the map's storm belt** through the year, their count fixed once a world.
- **Lows carry a depth**, and the model a sea-level pressure: one tracker, one blocking index and one front finder, written in Rust, run on the game and the
  records alike ([part 16](16-the-weather-against-the-earth.md)).
- **The table of quantiles pooled by place in the circulation**, its error measured before any score is read.
- **Tuned on the Earth's own climate only** (run A), with held-out halves and a log of each constant and what fitted it; no constant keyed to a place.

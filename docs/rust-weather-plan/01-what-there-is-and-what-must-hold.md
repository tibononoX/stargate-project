# 01. What there is, and what must hold

Part of [RUST_WEATHER_PLAN](../RUST_WEATHER_PLAN.md). Read in the code at `d99a6575` (`rust-conversion`, 2026-12-22), nothing run: file and line numbers are that commit's.

## What the Rust game has now

**One weather a world, and it is the 2D game's.** All of `rules::weather` was ported from what the 2D game reads, and today's answers hold it to the TypeScript to the last places (within 1e-11):

| Rust | Ported from | Read by |
|---|---|---|
| `rules/src/weather.rs`, `weather/sky_at.rs`, `weather/wind.rs` | `packages/shared/src/weather.ts` (the 2D game's plan, [WEATHER_PLAN](../WEATHER_PLAN.md) phase 2) | the 2D game, and today's Play in 3D borrowed it (`tuner/camera/world.ts`) |
| `rules/src/lightning.rs`, `ground.rs` | `packages/shared/src/lightning.ts`, `ground.ts` | the 2D game |
| `rules/src/weather/decks.rs`, `light/atmosphere.rs` `overcast` | `web/src/lib/skyDecks.ts`, `atmosphere.ts`: the 2D game's own files | the 2D game; borrowed |
| `rules/src/calendar.rs` | `packages/shared/src/calendar.ts` | both: the year, its seasons, the sun's height |
| `rules/src/light/air.rs` `mist_of`, `mist_veil`; `world/src/map/*` (the climate) | `tuner/camera/air.ts`, `climate.ts` | **Play in 3D's own** |

How it works: four seeded waves summed, made even by a table (`KNOTS`), cut by the gate's biome's odds in its season (`climates(biome)`) into clear, few, scattered,
cloudy, rain or snow, storm or blizzard; fog, mist, dust and ash on waves of their own; worked out every half minute and drawn between by a curve
(`rust/docs/systems/weather-and-ground.md`). Gusts, squalls and flashes come from hashed slots of time.

- **It has no place.** `Skies::of` takes the gate's biome and latitude (`world/src/sky/mod.rs`:190): the whole planet has the gate's weather, seen from 1 km or 1,000.
  Nothing moves across it, so there is nothing to draw from orbit, and two gates of one planet share one sky.
- **Its only reader is the sky** (`world/src/sky/hour.rs` `weather`, 227-238): fog and blown dust in the air near and far (`mistAlong`, `airWhole`, `mistVeil`), which
  also veil the land's light, and an overcast that dims the stars, the suns' glare, the shafts and the moons and moves the eye's metering (**since 2026-12-22, after this was written, no haze, fog or dust is drawn over the land**, until the weather: `HAZE_ON_LAND`, the owner: "no haze until weather is being worked on"; the check of 2026-12-23, [part 18](18-the-check-of-2026-12-23.md)). `wind_at`,
  `gust_factor`, `ground_*`, `lightning_*`, `rain_rate` and `sunlight_on` are called by tests alone. The only control is `--clear`. The day's rhythm
  (`Rhythm::of`) floors each bell at 5 minutes of the rules' clock, 5 hours on an Earth-like day: made for the 2D game's pace, wrong at real time.
- **Not drawn or heard**: clouds (taken out at the owner's request on 2026-12-11, `pass_sky.wgsl`:364; "Clouds for later", the owner on 2026-12-21,
  rust-plan [11](../rust-plan/11-planets-from-space.md) A6), rain, snow, hail, lightning, thunder, wet ground from rain, puddles, wind on trees or sea, gusts on the grass, any weather sound. Clouds do not
  dim the land's sunlight. Other planets' clouds are a constant of the planet (`env.atmosphere.clouds`).
- **Its clock is the 2D game's.** The rules' clock runs an Earth's day in 24 minutes (`EARTH_PACE` 60). Since 2026-12-23 desk goes through it a
  sixtieth as fast, so that an Earth's day takes a day (`sim::clock`, `desk/src/clocked.rs`; the owner, 2026-12-17: "1day on earth = real day on earth"); what is
  played, the gate and the gusts, goes by real seconds (`When::played`).
- **One wind since 2026-12-26** (weather 1: `world/rules/winds.wgsl`, [its page](../../rust/docs/systems/weather-and-ground.md)), read by what grows, the ear, the glint and the sea's waves, which had a sixth of its own, and since 2026-12-27 by a tree's lasting bend (`bend.rs` `lasting`). Before, **five winds that disagreed**: the grass's constant `WIND = [1, 0, 0.2]` "while a world has no weather of its own yet" (`world/src/moment/meadow.rs`:10), its
  gusts' phase `u_wind.w` the rules' clock in seconds (mod 100,000); the sound's way `seed % 360` (`desk/src/round.rs`:54-60); the climate's `Winds::at`, a
  way with no speed, used only while the map is made (`map/climate.rs`:368); the sea glint's own belts, 4, 6 and 10 m/s by latitude as on the Earth
  (`glintBy`, `world/rules/fromHigh.wgsl`:281-291); the rules' `wind_at`, unused. Trees did not sway when this was written; **since 2026-12-23 all that grows does**, by the grass's own `u_wind` ([plant maker 21](../plant-maker-plan/21-the-wind.md); (the check of 2026-12-23, [part 18](18-the-check-of-2026-12-23.md))); the near sea has no wind waves.

**What the climate map already gives** (`world/src/map`, [climate](../../rust/docs/systems/climate.md)): by cell (96 × 96 a face, six faces, some 96 km a cell on
an Earth, from 59 to 133), the year's warmth and its swing, rain and its season, the driest share, the belts' rain; one number a world for the tropics' edge, the jets
(`jet_count`, `jet_at`) and the backward spin; the winds' way by latitude (`Winds::at`). On the card (`u_map`, `u_water`, `u_climate`): the height, warmth, rain
and mountains; the water; the warmest moment's excess, the rain's season, the driest share and the belts' rain (`map/mod.rs`:54-56). **Worked out and then
dropped**, which the weather needs kept: Köppen's class (`making.rs`:224, kept only as `top.climate.cells`, :340), the warm coasts that cyclones reach (`storms`,
`year.rs`:473-484, only raises a coast's summer rain), the four moments of the year's warmth and rain, and a cloud by cell (`year.rs`:500). The tropics, jets
and spin the card's rule needs go in `World_`, at its end, 0 meaning "as today" (`rust/docs/recipes/a-number.md`). All the weather takes from the map, and what
it lacks (wind speed, cloud by layer, the storm belts by season, cyclone seas, thunderstorms, the day's swing, damp): [part 15](15-the-weather-on-the-climate-map.md).

**What the renderer lacks for weather** (rust-plan [03](../rust-plan/03-the-drawing.md), [05](../rust-plan/05-fast-and-sound.md)):

- see-through layers sorted and blended (the plan's row 9, "blended, sorted once"): seven programs already blend over what is drawn (the jumper's panes,
  the gate's lines, the aurora, the kawoosh's sheet laid in, the shafts: `draw/src/programs.rs`:245-266, 378-389), so drops and clouds have precedents, the
  kawoosh's own picture laid in the nearest (`a-pass.md`'s "No pass blends" is out of date);
- the colour is 8-bit and already toned (`Colour` Rgba8Unorm) until phase 10 brings linear light ("The new light" today, [rust-plan 15](../rust-plan/15-the-new-light.md)): a sky and clouds in 8 bits show bands;
- no motion vectors: the smoothing over frames reprojects by the eye alone, so what moves on its own (clouds, rain) smears unless marked
  (`smooth-edges.md`:31 plans to mark rain);
- no cloud's shade: the land has the hills' (a 2048² picture over 40 km), and trees, the gate, the DHD, the walker and the jumper cast into the sun's maps
  (4,096² near, 2,048² far); the sun's light on the land is worked out twice, `land_light` on the processor and `starLitAt` on the card, and both must take the
  cloud's;
- many shaders it will touch are made from today's game's by `tools/today` (`made/air.wgsl`, `airNear.wgsl`, `light.wgsl`, `ground.wgsl`, `pass_sky.wgsl`, the
  grass's corners, `ring_paint.wgsl`): each change goes through `lean.mjs`, as d99a6575 did, or takes the module out of `made/` as Play in 3D's own
  (`todays-shaders.md`).

**The places kept for the weather**, each saying so in its own text: `Family::Weather` in sound, empty (`sound/src/table.rs`:13); `wind(spot, hour)` with its hour
unused (`sound/src/wind.rs`); the grass's constant wind; the near ground's rings painted again as the season turns, "not yet as the ground gets wet"
(`a-world-on-the-card.md`:85; [06](../rust-plan/06-the-phases.md) 9b g); the clouds' layer between the land and the eye and their shade on the land
([11](../rust-plan/11-planets-from-space.md) A6, B "left for later": clouds, fog, dust storms); "volume in clouds", Later in [06](../rust-plan/06-the-phases.md).

**What a frame costs now**, the owner's card (RTX 4060 Ti, 2560 × 1440, Direct3D 12): **the land's passes alone** 4.05 ms standing, 7.1 at 300 m, 8.4 at 37 km
(rust-plan [06](../rust-plan/06-the-phases.md); `a-world-on-the-card.md`:79); **the whole frame standing at world 3000's gate some 9 ms** (the land 4.05, the
trees' depth 2.25 and light 1.34, what stands and the grass 0.77, the sky 0.4, the rest 0.24); **in the woods there at night 9.3 to 10.4 ms** (the game's own
panel in the owner's video of 2026-12-22). The aim is 10 ms in all ([05](../rust-plan/05-fast-and-sound.md)): about 1 ms is left standing, none in the woods,
so the weather must pay its way ([part 11](11-cost.md)).

## What it replaces, what it keeps

- **Replaced**, by a weather of Play in 3D's own: the four waves and their spells, the biome's odds table, the decks, the overcast from the 2D game's look, the
  lightning of three drifting cells in the gate's view (`Flash.x` from 0 to 1 across it), the ground followed from the gate's weather. The owner's rule of
  2026-12-13 ([CLAUDE.md](../../CLAUDE.md), "The 2D game is a separate game") makes the Rust copy Play in 3D's own to change, and the owner asked for nothing
  copied: none of its numbers, odds or lists are carried over; ideas that are simply true of weather (gusts by slots of time, a bounded look back for the
  ground) are made again from the science. `packages/shared` is not touched.
- **Its three tests held to today's answers go** by the recipe `rust/docs/recipes/leaving-todays-game.md`: `its_weather_is_today_s` (`rules/tests/facts.rs`:96),
  `its_ground_and_its_storms_are_today_s` (`more.rs`:121), `a_sky_at_any_hour_is_today_s` (`world/tests/sky_hours.rs`:52), the sky's part of it. **And what
  else stands on the old weather**: the mist's part of `light_through_an_air_is_today_s` (`rules/tests/skies.rs`:36-54), `the_knots_are_the_waves_sums`
  (`sky_at.rs`:479), `mist_of(&Weather)` (`light/air.rs`:158, to take the new answer's fog and dust), `--clear` (`desk/src/start.rs`:51-52) and `When.forced`
  (`world/src/moment/light.rs`:40, an `Option<WeatherKind>`), and the tests' forced clear sky (`world/tests/moment.rs`:74, `sky.rs`:91).
- **Kept**: of the calendar, only the year's phase (`Year::phase`) and the sun's declination: its seasons by the 2D game's biomes (`season_at`, `season_now`,
  `seasonal_temperature`, `swing`, `SEASONAL_BIOMES`) are never read by the weather; the climate map, the mist's veil, the air's light, the land's shadow; the
  server, which computes no weather and needs none.

## What must hold

The owner's rules, all of them binding on this plan:

| Rule | What it means for the weather |
|---|---|
| **Seeded, the same for all** (the owner, 2026-12-21: "I don't want fully dynamic weather but seeded weather so it's the same for everyone at the same time AND per planet") | A pure function of the world's seed, its shared moment and the place. No state kept on a server, none sent; no player changes it |
| **Coherent and realistic** ("coherent and realistic with the climates, different kinds of weather, storms, clouds etc") | From the world's own climate, place by place; systems that move, grow and die as real ones do; every kind of sky and storm where its climate makes it |
| **Nothing copied from the 2D game** ("kinda like our 2D game does, but i don't want anything copied from 2D game"; CLAUDE.md) | Its weather was looked at for the idea only (section above); nothing of its code, lists, numbers or rules is taken |
| **What the player cannot see is not drawn** (CLAUDE.md) | Clouds marched only where the depth is far and nothing hides them, held by a test of their own (tiles hidden by the depth or under the horizon not marched), since `every_renderer_asks_the_sight` (`desk/src/sight.rs`) can only list them apart (`NOT_ON_THE_LAND`); drops in its `ASKS`, each cell of theirs asking `sight.shows`; what the weather hides (land under a deck, past the fog) left out |
| **Everything keeps to the frame-rate limit** | Clouds, rain, flashes and gusts move by the game's beat; nothing on its own clock |
| **No world's own number in a shader's text** (`rust/docs/recipes/a-number.md`:15) | The weather's numbers go in `World_` and `Frame`, or a buffer; never in the text; no Rust test holds it yet, so weather 3 adds one |
| **No memory asked in a frame; every cache a `Cache`** (laws 3 and 8) | Every list of the weather with its most; held by `a_frame_asks_for_no_memory` on a world in a storm |
| **Every sound depends on its medium** | Rain, hail, thunder and gusts go through the place's air, as the rest; none without air; thunder slowed and dulled by its air |
| **Relief by parallax, never mesh displacement** | Snow, puddles and wet ground by paint and parallax on the ground as it is; no mesh moved |
| **The Witness-like painterly look** (memory) and **"flat, crisp, one coherent art style"** (LOOK_RULES) | Clouds lit as masses, warm light and cool tinted shade, soft shading inside, crisp silhouettes, textured but not photographic |
| **Plausible and varied by seed; the Earth a blueprint for rules, never a copy** | Every figure is a rule scaled by the world's spin, year, air, gravity, sea and star; no Earth map, no Earth calendar |
| **The owner is asked for no pictures and no listening** (rust-plan 06, 2026-12-20) | Each phase is judged by its tests and Claude's own few aimed pictures; what it brings is offered to the owner, theirs when they choose |
| **Seamless from the ground to space** | The same clouds from under them to a dot: one field, more detail coming near; no swap that shows |
| **Rules written once** (rust-plan 02, law 4) and **what the player touches is the processor's** (law 5) | The weather's rule in `world/rules/*.wgsl`, run on the card and as Rust made from it; what decides (a front, a cell, a flash) on the processor |

[LOOK_RULES](../LOOK_RULES.md) "Weather and ground" and "Everything" hold too: water a mirror only in a dead calm; the wind strikes plants in sudden fronts and lets
go slowly; a hurricane blows the puddles away as a faint low mist, and none fills until it calms; clouds move only with the wind and change gently, never in steps; towers as in photographs (a broad heaped skirt, a waist, a swelling leaning head, one
side white and the other blue-grey, flat tops flaring into anvils, bases uneven and soft); every sky believable, not set by hand; what lies on the ground gathers
and goes gradually; **no light from nowhere** (clouds and rain lit only by what shines there); **nothing makes the whole view flicker**: a light rises once
and falls once, and two flashes of lightning are never within 900 ms.

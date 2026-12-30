# 05. The weather map on the card, the ground's memory, and how the model is held true

Part of [RUST_WEATHER_PLAN](../RUST_WEATHER_PLAN.md). The model of [part 04](04-the-model.md) as the card needs it, what it leaves on the ground, and its tests. The map is built since 2026-12-26 ([as built](#as-built)); of the rest nothing,
its costs guesses until measured in the game's window.

## The weather map

Every game whose weather looks good draws its clouds from a map of the weather, made again on the card from a few numbers: cover, what falls, kind, heights
(Horizon's, Red Dead Redemption 2's, the flight simulators': [part 06](06-how-others-do-it.md)). The map is where the weather's logic ends and the clouds' look
begins. Ours covers the whole world, since it is seen whole from space.

- **A cube, six faces**, on the land's own faces, beside the climate's (`u_map`, `u_water`, `u_climate`, `draw/src/ground.rs`:206-221) in the world's group, but
  changing with the moment. **512² a face** on a world with air: some 18 km a texel on an Earth on average (25 at a face's middle, 12 at its edges, the faces
  being plain gnomonic), so the fronts' bands, the cyclones' spirals and the comma heads are drawn from the systems' own shapes, finer than the climate's cells;
  256² if measured too dear. **With its levels**, each pixel reading the level its footprint asks, one into the next over a band, so a body growing from a dot to
  a disc to a sky never shows its detail at once.
- **What it holds**, six pictures of four channels, 8-bit where that is enough:

  | Picture | Its channels |
  |---|---|
  | Low clouds | cover, kind (stratus, stratocumulus, cumulus), base, top |
  | Middle and high | middle cover, middle kind (sheet or heaped), high cover, high kind (streaked, wispy, round) |
  | Storm and fall | towering, anvil, how much falls, what falls (rain, sleet, snow, hail by the warmth) |
  | Columns (16-bit) | the low and middle column's thickness τ, the high one's |
  | Wind | aloft, east and north; at the ground, east and north |
  | Air | how far one sees, what veils it (fog, dust, ash or smoke), the warmth at the ground, the flashes' faint glow seen from afar |

  The middle layer's base and top come from the tropopause's height at that latitude and its kind (part 02, rule 6); the ground's state is a picture of its own
  (below).
- **Made by a compute pass** from the climate's cubes, the table of quantiles, the systems' list (a buffer, binned by the processor into coarse squares a face so
  that a texel reads only the eight or fewer systems that reach it, none dropped: a test) and the moment, by the same rule the processor runs (law 4).
- **Two maps, on whole world-hours from the epoch** (every player blends the same pair), **blended by moving them, not fading them**: each read displaced along its
  own wind aloft by its time from the moment, as flow maps are [W95], so a front's band moves; a crossfade alone would fade it out and in two texels on, pulsing
  once an hour from orbit. The next is made face by face over several frames as the moment nears it; at 300 times life a world-hour is 12 s, still in time.
  Held, none is made.
- **Two windows round the eye** for what the big map is too coarse for, the same channels: **a regional one**, 512² at some 1 km a texel (512 km), and **a local
  one**, 512² at some 100 m (51 km; Red Dead's was 62 m, Horizon drew clouds within 35 km). They hold the cells the processor decided (part 04) and the place's
  own fields; each one's mean is held to the coarser map's over many moments, so their edges do not show. Each window holds the same two moments as the map: a band
  scrolled in as the eye moves is made for both, and the next moment's window is made whole out of sight and swapped in as the hour turns.
- **Other bodies and the next world**: a moon or a planet seen from another reads its own map, from its own seed and the shared moment, at the level its size asks:
  the weather its own players would see, drawn beside by the `others` pass as it is now. The world flown to has its systems, full map, windows and ground made
  ahead, unseen, with its land (`Making::keep`), and the switch comes where both draw the same (the owner's rule of seamless travel).
- **Its cost** (to measure): Red Dead Redemption 2's map of 512² over 32 km cost 0.04 ms on a PlayStation 4 [W74]; ours is some 1.5 million texels a whole make, a
  guessed 0.1 to 0.4 ms on the owner's card, cut into six slices: **under 0.1 ms a frame**; the windows' bands some 0.03 to 0.05 ms.

### As built

2026-12-26, weather 3a ([its page](../../rust/docs/systems/the-weathers-map.md)), where it differs from the above:

- **Two hours held, not three**: a half is made anew as its hour ends, while the other stands alone. 143 MB at 512 a face; at 256 a quarter of that.
- **Its windows are made whole anew**, not band by band: one costs no more than a face. The processor's cells come into them with weather 2c.
- **What weather 2c makes is nought in it till then**: kinds, bases and tops, the anvil, what veils the air, the flashes.
- Held to the processor's rule: 0.1 % of a cover apart in the mean, at its hour and half an hour on.

## What lies on the ground

Wet ground, puddles, snow, frost, ice and hail hang on the weather that came before: a function of the past, worked out from a past of bounded length. **One
ground memory, by one rule, near and far, carried or anew**:

- **On fixed texels**: the big map's far (at 256² a face) and the local window's near; each texel's state stepped by one rule in `world/rules/`, run on the card to
  draw and, as the Rust made from it, on the processor for the four texels round the feet, read between them as the card reads them (the steps and their sound
  read it: law 5). Near, the ground adds only detail that changes nothing on average (porosity, hollows, the lee, the sun on a slope).
- **It keeps amounts, never a look** (2026-12-23, [the ground's plan](../rust-plan/20-the-ground/04-the-design.md#4-the-line-between-the-weather-and-the-ground)): water on the
  skin and water in the body (mm), snow lying (mm of water, and how fresh), the night's white (frost, rime, hail), the ground's own warmth. **What lies is the
  weather's; how each kind of ground looks and behaves under it is the ground's**: its darkening, gloss, mud, where its puddles stand, its cracks. The numbers
  the memory needs to drink and dry a point (how fast, how much it holds) are the mean of the cards of the kinds of ground there, from that plan.
- **Steps on a fixed grid of times from the epoch**, so every caller starts at the same step and a state carried forward equals one worked anew (a test); each
  step's rain and snow **summed over the step, not sampled**: the systems' at a moment at least every band's width over its speed (an hour or two for a front's
  band), or a band's passage in closed form; each cell's by the chord it draws over the point. Fewer moments stamp the storm's shape on the ground: twenty days of
  the try's rain summed from one moment a day left a chain of rings, 47 % off the hourly sum; from one every six hours, 2 % (its bands are 300 km and more; the
  plan's narrowest are tens of km).
- **Wet and puddles**: from bare ground at an anchor five drying times back (the drying time by the kinds of ground there, the sun and the wind: hours to a day or two; `e⁻⁵` leaves
  0.7 % unknown [D]), at hourly steps. **The soil's own water** (rivers, mud, the steps' sound) by the antecedent index `API_t = k API_{t−1} + P_t`, `k` some 0.9 a
  day [M] (τ ≈ 9.5 days, a look-back of some 47), held under its most.
- **Snow: the old from the climate, the last weeks from the weather** (the owner, 2026-12-23, [part 13](13-questions.md)): what lay two to three weeks ago is
  the climate's own mean for that date (its cover and depth by the season, as the map gives them); over it the falls are the model's, the melt by degree-days
  (some 4 mm of water a day per °C, [3.13](../terrain/3.13-snow.md)), rain on snow, summed at the moments above (some 170 to 500 a texel, where a whole season's
  would be 2,400 to 6,000 [D]); lasting snow (ice caps, high peaks) from the climate's cover. So fresh snow, a thaw's bare ground and the snow line's edge are
  the weather's; a winter's every fall is not. It replaces the Rust ground's line on the season's warmth (`snowNow_` from `seasonC_`, `ground.wgsl`) near and
  far alike; [land 15](../land-up-close-plan/15-the-snow.md)'s design, if built later, takes this state. Until 2026-12-23 the plan summed the whole snow season at daily steps: rings on the snow.
- **Frost and rime** from the last night alone (clear, still, a dew point under 0 °C; rime where fog meets the cold). **Hail** lies minutes to an hour by the
  warmth. **Lake ice** from the last 30 days' warmth, at daily steps, for the lakes near the eye; the climate's season elsewhere.
- **The ground's own warmth** (added on 2026-12-23 for the ground's plan): whether its top is frozen, or thawed over ground still frozen, from the same 30 days'
  warmth at daily steps as the lakes' ice. Frozen ground drinks nothing, so rain and melt stand on it; a thaw over it is the weeks of mud.
- **Under cover**: the processor knows what covers the feet (the near trees' crowns from their list, roofs, the gate room, caves), the same cover that shapes the
  rain's depth picture (part 08), so the steps under a tree sound dry where the ground is drawn dry.
- **Into the drawing** ([part 08](08-wind-rain-snow-and-what-lies.md)): wet and fresh snow laid on where the near rings are read, every beat (the rings keep the
  ground's own colour and are never painted again for what changes within a day; what moves over weeks, a drought's cracks or frost-set mud, is painted in as
  the season's is, a few tiles a frame out of view: the ground's plan, part 4, section 5); the far land's colour by the ground's picture. Puddles past the parallax's reach keep their
  share of the pixel and their gloss.

## How the model is held true

| Test | What it holds |
|---|---|
| **The same for all** | Fixed answers at fixed seeds, places and moments; the same from any order of asking, in debug and release; what decides (systems, cells alive, flashes) the processor's exactly, by integer keys; the card's field and cover within a margin (`the_card_answers_as_the_processor`); the same cells for one place asked from beside it, from 300 km and from orbit; two players at one moment, one weather |
| **Its climate's share** | 50 years at sample places of each Köppen class on worlds of each kind (a short and a long year, a backward spinner, a 100-day spinner, a locked world, a giant's moon): hours and days with rain (1 mm or more); the year's and each season's warmth, both rains, cloud by layer, wind and snow's share against the map's, a cyclone's rain counted once ([part 15](15-the-weather-on-the-climate-map.md)); the share of daylight with the star's disc shown (direct light over 120 W/m²: some 0.9 in a hot desert, 0.2 to 0.35 on a cool windward coast [W176]); each kind of cloud's frequency and amount against Warren and Hahn's atlas [W34]; few, scattered, broken and overcast skies in their shares; the light on the land against `0.25 + 0.50 n/N` of the clear sky's [W167]; dry and wet spells; the storms' and fogs' seasons and hours |
| **Against the Earth** | On the climate check's Earth, in three runs (on the Earth's own climate, on our map of it, against its own map): storm tracks, blocks, cloud by month and kind, monsoons, how often and how hard it rains, the day's rain, tropical cyclones and the spread from year to year, each against the Earth's records and held to what they can say ([part 16](16-the-weather-against-the-earth.md)) |
| **Even everywhere** | The evened fields even on and off a storm track, upstream and downstream of favoured births, windward and lee |
| **Lows enough, and theirs the sky** | A low passing a place under the track every 3 to 4 of the world's days, over ten years; a sheet of a hemisphere's lows reading as commas with trailing fronts; the share of cloudy hours the systems decide, and not the noise, by class of climate; the cells' share held under fronts and highs ([part 18](18-the-check-of-2026-12-23.md), 1.1 to 1.3, 1.10) |
| **Coherent** | No jump between two minutes, at a turn of the year, a block's onset, a low's birth or death, or a new hour's list; wet and dry agreeing against distance (10, 50, 200 km) as real rain does; a warm front's sky in its order; the wind veering as it passes (backing on a world turning backwards); no two centres within 0.3 R, no bands nearer than a fifth of their length; a dying low never turning backwards; no straight edge along climate cells or the cube's faces; a front's band from orbit moving at its speed, with no pulse on the hour |
| **Blocks** | Their lengths and the shares of blocked days against the measured ones (5 to 30 days, mean 9; 15 to 30 % of winter days by sector [W174]), over 10⁵ steps |
| **What falls, where** | Under its cloud carried downwind over its fall; never without the cloud that gives it |
| **The ground** | Carried forward equal to worked anew; no fresh snow without a fall, none gone below freezing without melt; twenty days of rain summed leave no ring of a storm's shape; near and far alike at the rings' edge and after a 10 km flight; the near ground darkening by less than a step a beat through an hour of rain |
| **Flashes** | Never two in a region's neighbourhood within 900 ms, with many storms in view, at 1x and at 300x; the same flashes for two players by one storm |
| **Any moment, the same cost** | Moments 0, 10⁹ and 10¹³ ms taking the same time, the cells and rings still in place |
| **Varied by seed** | No two worlds' years alike; a world's year never the same twice, by a spread from year to year measured and said (part 16) |
| **Its rule written once** | The processor's and the card's answers from the same WGSL; no world's number in a program's text (rust/docs/recipes/a-number.md) |
| **No memory in a frame** | `a_frame_asks_for_no_memory` and `a_beat_of_a_whole_world_asks_for_no_memory` on a world in a storm |

**Tools to see it**, the tests' own pictures (nothing asked of the owner's eyes for them: rust-plan 06, 2026-12-20): the world's map through a year, a picture a
world-week in a strip (storm tracks, cyclone seasons, the rain belt walking with the sun, the monsoon's burst); **a finder** of the next moment with a given
weather at a place; **a forced weather** (clear everywhere, or a named weather at the eye) for tests and pictures, not touching the shared moment, in place of
`--clear` and `When.forced`.

## What it costs, in all

| | Where | Guess, to measure |
|---|---|---|
| The table of quantiles | the processor's cores, when a world is made | some seconds, hidden by the trip |
| The systems' list | processor, once a world-hour | a few µs |
| The weather where the player is | processor, each beat it is asked | 10 to 30 µs, against 70 µs for today's worked out anew (guessed before the lows were made more: to be measured) |
| The ground near, after a jump | processor, a job | some 0.1 to 0.3 s, never in a frame |
| The ground far, when a world is made | card, in slices | some 0.2 to 1 s of the card's time [D: twice the moments since 2026-12-23], hidden by the trip |
| The map, made face by face; the ground, a step an hour | card | under 0.1 ms a frame |
| The windows round the eye, a band a frame | card | some 0.03 to 0.05 ms |
| Memory on the card | six pictures × 6 × 512², two moments, their levels; the ground's; two windows | some 130 MB; some 55 with the map at 256² |

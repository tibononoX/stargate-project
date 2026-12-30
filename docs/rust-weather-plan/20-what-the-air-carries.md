# 20. What the air carries: dust, salt, smoke and ash that drift with the wind

Part of [RUST_WEATHER_PLAN](../RUST_WEATHER_PLAN.md). **Proposed on 2026-12-30**, Doc - Research and plans; nothing is built nor tried. It takes the haze, dust and ash out of weather 11 ([part 12](12-phases.md)) and gives them a cause; how each colours the
sky is [the new light, part 13](../rust-plan/15-the-new-light/13-sunsets-by-place.md).

## The owner's words

- 2026-12-30: "can't we simulate the atmosphere's particles directly with our weather system? So that a volcano erupting even on world 3000 would leave particles drifting with the weather's wind and spreading so it colors the sky differently too?"

## In short

**Yes, by amounts, not grain by grain.** The weather can tell its wind and its rain at any past hour, so what floats over a place now can be worked out from where that air has been. Nobody has to store or send anything, and every player sees the same plume: the
weather's first rule ([part 04](04-the-model.md)) holds.

## What there is

| What | Now [C] |
|---|---|
| The wind | One rule at any place and hour: the belts' drift, 6 to 11 m/s, and the turn round each low, block and cyclone (`combed_`, `weatherSum_` in `world/rules/weather.wgsl`). So some 500 to 1,000 km a day, more near a storm |
| Its cost | The systems of an hour 0.43 ms on the processor; a face of the weather's map with all its rules 0.93 ms on the card at 512 a side |
| Volcanoes | World 3000 has 2,082 live sites (`LiveFire`), some of them burning now with lava in the crater (`Drawn::erupts`). Burning is a fixed fact of the map: none starts, swells or stops |
| Ash | Painted on the ground round them, by one fixed wind each. None in the air |
| Haze and dust in the sky | One amount for a whole world |

## How it would work

Four things float, each with its own colour, weight and life: **sea salt, dust, fine haze** (smoke, damp woods, volcanoes' gas turned to droplets) **and ash**. They are found in three ways, by how they are born:

1. **What wide places give off (salt, dust, fine haze): walk back up the wind.** From a place, step back along the wind by 3 hours at a time for 5 to 10 days; add what each spot passed over gives off (a rough sea its salt, dry bare ground in a strong wind its
   dust, damp woods their haze), less what rain and time have taken since. A pure function of place and moment. It gives by itself a desert's dust over the sea downwind of it, and clean air behind a front's rain.
2. **Volcanoes: puffs let go into the wind.** An eruption is an object, as a low is: its birth, strength, height and length drawn by a hash from its volcano's number and the date. While it lasts it lets go a puff every few hours; each is carried from its birth by
   the wind at its height, and grows wider and thinner. Neighbouring puffs joined end to end make the plume: narrow by the volcano, a broad veil days later, seen from orbit too.
3. **What a great eruption throws over the weather: a veil by latitude.** Above some 1.5 to 2 of the air's scale heights no rain washes it out: droplets form over some 35 days and last 1 to 2 years there, where low ones last days to weeks [S]. It spreads round the
   world in weeks, then slowly towards the poles, so its amount is a formula of latitude and age. This is the high veil that makes the rose dusks and the red afterglow.

All three are summed on the processor and on the card by one rule, into one coarse picture of the world an hour (128 a face, four amounts: under 1 MB), blended between hours as the weather's map is. The sky asks it for the air over the eye and a little towards the
sun; the look from orbit reads it whole.

**Its cost, worked out, not measured**: a walk of 60 steps over such a picture some 20 ms of the card for each hour of the world, dealt over many frames; the puffs, some hundreds, a second or less on a thread as a world opens, then nearly nothing. In a frame, one more read.

## What one would see

- **It goes at the real pace**: the clock is true time, so a plume takes a day to go 1,000 km. One does not watch it spread; one finds the sunset changed the next evening, or flies the jumper into it.
- Under the plume: a dim, dull red sun and a grey-brown sky. Beside and beyond it: clean colours. After a great eruption: weeks to months of rose dusks over a whole belt of the world.
- From orbit: a brown or grey streak from the volcano, bent round the lows.

## The steps

| Step | What | Done when | Hours, guessed |
|---|---|---|---|
| AC1 | **A trial off the game**: world 3000's real wind, one eruption and one dusty desert, 20 days, as pictures of the whole world | The plume spreads as real ones do in satellite pictures; no fine curls (the owner's rule: nothing marbled); the owner has seen it | 2 to 3 |
| AC2 | **Eruptions in time**: those that burn now swell and rest; now and then a strong one. No volcano's land changes | The same for any two players; strong ones as rare as they should be | 1 to 2 |
| AC3 | **The four amounts** by place and hour: the walk, the puffs, the veil; the picture on the card and the processor's own at the eye | The two agree; timed | 4 to 6 |
| AC4 | **The sky by them**, in place of the climate's haze of the new light's G7; the plume from orbit | No seam from the ground to orbit; the owner's look at dusks before and after | 2 to 3 |

- **What comes first**: the new light's G6 (each kind of haze its true colour), or all four would look like smoke; and G7, which gives the sky a place to ask. G7 is to ask **one function, four amounts for a place and moment**: the climate answers first, this later, and nothing is built twice.
- **Left to later**: the column itself seen from near with its lightning (weather 5 and 11), ash falling on the land and the ships (weather 8), breathing it.
- **How often a strong one**: my advice is a true pace, by each world's own count of volcanoes, with one that can be set off by order in a development copy, for the trial and the pictures.

## What to look out for

- The haze over the land is off till the weather is the game's (the owner, 2026-12-22): this colours the sky alone until then. Under a thick plume a clear far hill would look wrong: to be looked at in AC4.
- Every player's sums must agree: whole hours, `base::sums`, integer hashes, as the systems are.
- The low wind and the wind aloft are one drift today (`weatherAloft_` its speed alone): plumes at two heights part ways only once the weather tells two.
- A new air means the rim's table made again (`Rim::of`): by coarse steps, off the frame; its cost is not measured.

## Sources

- How long droplets last, low and high: Atmospheric Chemistry and Physics 25, 2025 [S] https://acp.copernicus.org/articles/25/3821/2025/ ; how fast they form, IPCC 2007 [S] https://archive.ipcc.ch/publications_and_data/ar4/wg1/en/ch2s2-7-2.html
- Ash told by puffs in a forecast wind, as real warnings are: Scientific Reports, 2021 [S] https://www.nature.com/articles/s41598-021-86039-y
- [C] our code; [S] the search's summary alone.

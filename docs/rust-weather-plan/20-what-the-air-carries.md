# 20. What the air carries: dust, salt, smoke and ash that drift with the wind

Part of [RUST_WEATHER_PLAN](../RUST_WEATHER_PLAN.md). **In the plan since 2026-12-30, as weather 11b, not begun: it waits for the owner's word**. Doc - Research and plans; read against the code by World - Weather the same day; nothing is built nor tried. It takes the haze, dust and ash out of weather 11 ([part 12](12-phases.md)) and gives them a cause; how each colours the
sky is [the new light, part 13](../rust-plan/15-the-new-light/13-sunsets-by-place.md).

## The owner's words

- 2026-12-30: "can't we simulate the atmosphere's particles directly with our weather system? So that a volcano erupting even on world 3000 would leave particles drifting with the weather's wind and spreading so it colors the sky differently too?"
- 2026-12-30, asked whether to begin with a trial: "Just make sure it's in the weather plan".

## In short

**Yes, by amounts, not grain by grain.** The weather can tell its wind and its rain at any past hour, so what floats over a place now can be worked out from where that air has been. Nobody has to store or send anything, and every player sees the same plume: the
weather's first rule ([part 04](04-the-model.md)) holds.

## What there is

| What | Now [C] |
|---|---|
| The wind aloft | At any place and hour: the belts' drift, 6 to 11 m/s, and the turn round each low, block and cyclone, some 19 m/s at its strongest round a deep low (`combed_`, `weatherSum_` in `world/rules/weather.wgsl`). So some 500 to 1,000 km a day, more near a storm. **Made to comb the high clouds**: it flows a little out of a low, and its speeds were never held to real ones |
| The wind at the ground | `windOver` (`world/rules/winds.wgsl`), 10 m/s at most; **it does not feel the lows yet**, so no storm lifts dust or spray |
| Its cost | The systems of an hour 0.43 ms on the processor; a face of the weather's map with all its rules 0.93 ms on the card at 512 a side |
| Volcanoes | World 3000 has 2,082 live sites (`LiveFire`), some of them burning now with lava in the crater (`Drawn::erupts`). Burning is a fixed fact of the map: none starts, swells or stops |
| Ash | Painted on the ground round them, by one fixed wind each. None in the air |
| Haze and dust in the sky | One amount for a whole world |

## How it would work

Four things float, each with its own colour, weight and life: **sea salt, dust, fine haze** (smoke, damp woods, volcanoes' gas turned to droplets) **and ash**. They are found in three ways, by how they are born:

1. **What wide places give off (salt, dust, fine haze): walk back up the wind.** From a place, step back along the wind by 3 hours at a time for some 5 days, by the wind at mid-step; add what each spot passed over gives off (a rough sea its salt, dry bare ground in a strong wind its
   dust, damp woods their haze), less what rain and time have taken since. **The older a step, the wider the patch it asks**, as a puff widens: walks side by side part ways round the lows, and would else make threads finer than the picture's cells. A pure function of place and moment. It gives by itself a desert's dust over the sea downwind of it, and clean air behind a front's rain.
2. **Volcanoes: puffs let go into the wind.** An eruption is an object, as a low is: its birth, strength, height and length drawn by a hash from its volcano's number and the date. While it lasts it lets go a puff every few hours; each is carried from its birth by
   the wind at its height, and grows wider and thinner. Neighbouring puffs joined end to end make the plume: narrow by the volcano, a broad veil days later, seen from orbit too.
3. **What a great eruption throws over the weather: a veil by latitude.** Above some 1.5 to 2 of the air's scale heights no rain washes it out: droplets form over some 35 days and last 1 to 2 years there, where low ones last days to weeks [S]. It spreads round the
   world in weeks, then slowly towards the poles, so its amount is a formula of latitude and age. This is the high veil that makes the rose dusks and the red afterglow.

All three are summed by one rule **in one place, the card, and read back** for the air at the eye (looks alone: nothing is decided by it; summed twice, tiny differences would grow along a long walk), into one coarse picture of the world an hour (128 a face, four amounts: under 1 MB), blended between hours as the weather's map is. The sky asks it for the air over the eye (told with `AtEye`, `world/src/weather/at_eye.rs`, where its fog is already) and a little towards the
sun; the look from orbit reads it whole.

**Its cost, worked out, not measured**: a walk of 60 steps over such a picture some 20 ms of the card for each hour of the world, dealt over many frames; the puffs, some hundreds, a second or less on a thread as a world opens, then nearly nothing; the systems of the 40 hours walked over, 0.43 ms and 18 KB each, some 17 ms on a thread, kept from one hour to the next. In a frame, one more read.

## What one would see

- **It goes at the real pace**: the clock is true time, so a plume takes a day to go 1,000 km. One does not watch it spread; one finds the sunset changed the next evening, or flies the jumper into it.
- Under the plume: a dim, dull red sun and a grey-brown sky. Beside and beyond it: clean colours. After a great eruption: weeks to months of rose dusks over a whole belt of the world.
- From orbit: a brown or grey streak from the volcano, bent round the lows.

## The steps

| Step | What | Done when | Hours, guessed |
|---|---|---|---|
| AC1 | **A trial off the game**: the wind's speeds held to real ones first, and a low wind beside the one aloft, flowing into a low and not out of it; then world 3000, one eruption and one dusty desert, 20 days, as pictures of the whole world | The plume spreads as real ones do in satellite pictures; no fine curls (the owner's rule: nothing marbled); the owner has seen it | 3 to 4 |
| AC2 | **Eruptions in time**: those that burn now swell and rest; now and then a strong one. No volcano's land changes. **The same piece as the volcanoes' VO1** ([its record](../rust-plan/33-volcanoes/09-how-we-build.md), a proposal of 2026-12-31): built once, whichever goes first; its 10 to 14 hours there are for the whole record with the sights, the address book and the land reading it, and whether the land changes is that plan's fourth choice | The same for any two players; strong ones as rare as they should be | 1 to 2 |
| AC3 | **The four amounts** by place and hour: the walk, the puffs, the veil; the picture on the card, read back at the eye. **Needs the ground's wind turned by the lows first** (put off in 2c with the breezes; the water waits for it too) | Two players see the same; a storm lifts dust and spray; timed | 4 to 6 |
| AC4 | **The sky by them**, in place of the climate's haze of the new light's G7; the plume from orbit | No seam from the ground to orbit; the owner's look at dusks before and after | 2 to 3 |

- **What comes first**: the new light's G6 (each kind of haze its true colour), or all four would look like smoke; and G7, which gives the sky a place to ask. G7 is to ask **one function, four amounts for a place and moment**: the climate answers first, this later, and nothing is built twice.
- **Left to later**: the column itself seen from near with its lightning, and ash falling on the land: since 2026-12-31 [the volcanoes' plan](../rust-plan/33-volcanoes.md), a proposal, whose [part 10](../rust-plan/33-volcanoes/10-the-line-with-the-weather.md) draws the line with this page; ash on the ships and on what stands (weather 8), breathing it.
- **How often a strong one**: my advice is a true pace, by each world's own count of volcanoes, with one that can be set off by order in a development copy, for the trial and the pictures.

## What to look out for

- The haze over the land is off till the weather is the game's (the owner, 2026-12-22): this colours the sky alone until then. Under a thick plume a clear far hill would look wrong: to be looked at in AC4.
- Every player must see the same, if not to the last digit (cards differ a little): whole hours, `base::sums`, integer hashes, as the systems are.
- Walked back through the wind aloft as it is, all low dust would seem to come from the middle of a low: hence two winds from the start. Plumes at two heights then part ways by themselves.
- Showers one by one (`cells.rs`) are not in the rain that washes the air, the map's alone: good enough here.
- A new air means the rim's table made again (`Rim::of`): by coarse steps, off the frame; its cost is not measured.

## Corrected on 2026-12-31, by the volcanoes' research

From [the volcanoes' plan, part 10](../rust-plan/33-volcanoes/10-the-line-with-the-weather.md), by Doc - High Intensity; this page's scope and its state are as they were.

1. **Volcanoes that only smoke give the air nine times the sulphur gas of those that erupt** (23 million tonnes a year against 2.6) [R: Wikipedia, Volcanic gas]. So every live volcano that smokes is a steady small source of fine haze, in the walk of way 1 or as a weak puff of way 2; an eruption is not the only time a volcano counts.
2. **The high veil goes by the sulphur thrown high, not by the ash nor the strength alone**: of two eruptions, 1.5 million tonnes of gas cooled nothing and 17 to 20 million cooled the world by half a degree [R, S]. And **by the volcano's latitude**: from the tropics it lasts years and covers both halves of the world; from near a pole, weeks to months, and its own half [R: Wikipedia, Stratospheric aerosol injection].
3. **Ash is nearly all down within a day or two and some hundreds of kilometres** (1.3 cm at 480 km in 1980) [S]; what colours a dusk a week later is the gas's haze. The ash wants a life of days, the haze of weeks.
4. **A column's height goes by the world's air and pull**, not by the strength alone: [the rule](../rust-plan/33-volcanoes/04-the-column-and-other-airs.md). A weak plume is bent over and stays low, so puffs go at two heights at the least.
5. **A long eruption that throws low hazes a continent for a season** (1783: eight months, a dry fog over Europe all summer) [R: Wikipedia, Laki]: not only great columns matter.

What a volcano hands this page is one list, `eruptions::given` (where, since when, how high, ash, sulphur gas, water and heat a second): AC3 needs nothing else of that plan.

## Sources

- How long droplets last, low and high: Atmospheric Chemistry and Physics 25, 2025 [S] https://acp.copernicus.org/articles/25/3821/2025/ ; how fast they form, IPCC 2007 [S] https://archive.ipcc.ch/publications_and_data/ar4/wg1/en/ch2s2-7-2.html
- Ash told by puffs in a forecast wind, as real warnings are: Scientific Reports, 2021 [S] https://www.nature.com/articles/s41598-021-86039-y
- [C] our code; [S] the search's summary alone.

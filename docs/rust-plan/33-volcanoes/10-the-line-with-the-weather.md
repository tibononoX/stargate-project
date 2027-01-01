# Volcanoes, 10: the line with the weather

Part of [volcanoes](../33-volcanoes.md). Marks as there. The other side is [what the air carries](../../rust-weather-plan/20-what-the-air-carries.md), weather 11b: in the weather's plan, **not begun, waiting for the owner's word**; its steps AC1 to AC4. Drawn so that either can go in alone and nothing is built twice.

## In one line

**This plan owns the eruption and the plume as a thing one sees, out to some 150 km and a day; weather 11b owns it as an amount in the air, from there round the world.** Both ask the same record and the same wind, so they agree where they meet.

## Who builds what

| | This plan | Weather 11b | The rest of the weather |
|---|---|---|---|
| **Eruptions in time** | **The record, VO1.** It is 11b's AC2, the same piece under two names: whichever plan goes first builds it as [part 9](09-how-we-build.md) says, and its hours are counted once | Asks it | |
| **The column, the umbrella, fountains, bursts, blocks, hot ash** | VO5, VO8, VO11 | | |
| **The plume downwind** | As a shape, to 150 km or a day old, fading out there | As ash and haze by place, from there on; the sky's colour under and beyond it (AC3, AC4) | |
| **From orbit** | The umbrella's disc and its shadow | The long streak, bent round the lows (AC4) | |
| **Gas of quiet volcanoes** | The plume one sees at the crater (VO2) | **Its haze downwind: to add to AC3**, below | |
| **The high veil** | How much sulphur each eruption threw, how high, at what latitude | Its amount by latitude and age; the rose dusks (AC3, AC4, the new light's G8) | |
| **Ash on the land** | Where and how thick, by each eruption's own wind; the land's paint, what dies, what grows back (VO9, VO12) | | Ash on what stands (trees, the gate, a ship), laid as fresh snow is: weather 8, by this plan's thickness |
| **Ash falling** | The streaks under the plume, near (VO9) | | Drops and flakes round the eye: weather 7, told "ash" |
| **Darkness under a plume** | The column's own shade, near (VO8) | The dimmed sun far downwind (AC4) | |
| **Lightning** | Where and how often in a column; the flash's light in it (VO10) | | The bolt as drawn, the thunder: weather 10 and 12 |
| **Cloud a column makes** (a cap, skirts) | The cap, as part of the column (VO8) | | Skirts and the heaped cloud over an eruption: weather 5, once clouds near have a base and a top |
| **Cloud on the cone** (a banner, a hat) | Nothing | | The weather's own, as on any mountain: weather 5 |
| **Rain through ash, mud rain** | | | Weather 7, by the ash in the air (AC3) |
| **Ash blown up again** | The ash's map as a field of loose dust for some years (VO15) | The walk back up the wind takes it as it takes a desert's (AC3) | |
| **Cooler days under a great veil** | | The veil's amount | One number into the weather's warmth, if the owner wants it: [part 12](12-choices-and-sources.md) |
| **Poor sight in ash** | The plume's own, near | The air's sums by place: weather 11 | |

## What the volcano hands over

One list, `eruptions::given(hours)`, for a world at an hour: for each volcano that gives anything, **where; since when; how high its top stands; ash a second; sulphur gas a second; water a second; heat a second; how bright its vent**. And for each ended eruption young enough to matter: its date, its sulphur in all, its top, its latitude. From the record alone, so 11b needs nothing else of this plan.

## What the weather gives back

| | Today [C] | Needed |
|---|---|---|
| **The wind at a height, a place and an hour** | Two winds: one at 10 m (`world/src/weather/wind.rs` `wind_at`; it does not feel the lows), one aloft made to comb the high clouds (`combed_` in `world/rules/weather.wgsl`; never held to real speeds) [D: 11b] | One door for both and what lies between, by height. Until AC1 mends them, the column leans by what there is |
| **The same at a past hour** | The weather can tell any hour [D] | The mean wind of an eruption's days, for where its ash lies |
| **Rain at a place** | The map's | Wet ash and its crust; steam where it falls on hot rock |
| **The height where it freezes; the top of the weather** | The climate's warmth by height; the air's scale height | Lightning's strength; where an umbrella stands |
| **Cloud over the eye, its base** | `AtEye`: how much is hidden; only low clouds have a height | The glow on the cloud over a vent by night: this plan hands the weather a list of glows (where, how bright, what colour) |

## Corrections to 11b, from this research

Put in its page on 2026-12-31, its scope and state unchanged:

1. **Quiet volcanoes give nine times the sulphur gas of eruptions** [R]. Its volcanoes gave to the air only while erupting: every live one that smokes is a steady small source of fine haze.
2. **The veil goes by the sulphur thrown high, not by the ash nor the strength alone** [R]: of two eruptions as strong, one cooled the world and one did not. And **by latitude**: from the tropics it lasts years and covers the world; from near a pole, weeks to months, its own half.
3. **Ash is nearly all down within a day or two and some hundreds of kilometres** [R, S]; what colours a dusk a week later is the haze of the gas. Its ash needs a life of days, its haze of weeks.
4. **A column's height goes by the air and the pull**, not by the strength alone ([part 4](04-the-column-and-other-airs.md)): low under thick air, none in next to no air. A weak plume is bent over and stays low: its puffs go at two heights at the least.
5. A long eruption that throws low (months of fountains on a fissure) hazes a continent for a season [R]: not only the great columns matter.

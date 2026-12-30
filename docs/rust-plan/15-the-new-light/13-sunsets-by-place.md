# 15, part 13. Why sunsets differ from place to place

A part of [15, the new light](../15-the-new-light.md), beside [part 12](12-sunrises-from-the-ground.md). **Researched on 2026-12-30**, Doc - Research and plans, for World - New light. Nothing of it is built, nor tried in the game.

## The owner's words

- 2026-12-30, with a picture (a search engine's summary of why sunrises and sunsets differ by place): "Have look into this and pass it onto World - New light".
- The same day, to New light, of part 12: "Yes build it, but just make sure the actual colors you see are tied to atmosphere composition and density". This page says which numbers of the air do that.
- 2026-12-30, told of the three changes below: "Yes, but can't we simulate the atmosphere's particles directly with our weather system? So that a volcano erupting even on world 3000 would leave particles drifting with the weather's wind and spreading so it colors the sky differently too?" So **G6 to G8 are agreed**; the drifting is [the weather's part 20](../../rust-weather-plan/20-what-the-air-carries.md).

Marks: [R] read, [S] the search's summary alone, [C] our code, [sum] worked out off the game, [M] judgement.

## In short

Our geometry is right already: the sun's path, how slowly it goes down, the light by height. What is poor is **the air: one recipe for a whole world, and only a quarter of its haze in the sky seen from the ground**. So a coast, a desert and a high plain of
one world have the same sunset. Three things would change the most, in this order: the haze of the place one stands in, its colour by what it is made of, and, on some worlds, a thin veil very high up.

## The picture's points, and ours

| It says | Is it so? | Ours |
|---|---|---|
| A longer slanting way takes the blue first | Yes | Has it; its colours are mended by part 12 |
| Latitude and season: how shallow the sun goes down | Yes: from sunset to 6 degrees under, on the Earth, 26 min at the equator in summer, 49 at 49 degrees, 117 at 60, never at 65 [sum] | Has it: each world's sun goes its true way, by its own day's length [C] |
| Higher ground is over the thickest air, so bolder | **Half**: from 3 km up the glow is twice as bright and the sky a deeper blue, but the orange is **half** as strong [sum] | The eye's height counts [C]; the low haze reaches too high (below) |
| Mountains hide the sun early, and glow after | Yes | Has it: the land is lit at each pixel by its own height and its own sun (`fallsAt_`, `world/rules/falls.wgsl`) [C]; not looked at for this |
| Damp sea air makes pastels, dry air bold colours | Yes, by what floats in it: salt and swollen drops are big and take all colours alike [R] | **Missing**: our haze is of one kind, as fine as smoke, everywhere |
| Thin haze very high makes vivid reds and an afterglow | Yes [S]; and the most of all [sum] | **Missing**: no layer up there |
| Thick low haze and smog mute the sky | Yes, NOAA says so plainly: clean low air is what bright sunsets share [S]. Schools' pages that thank dust and city air for good sunsets [R] have it the wrong way round for the glow; the **sun itself** does go redder | Half: the haze is there, a quarter of it |
| High clouds catch the last light, thick low ones block it | Yes: overhead, a cloud at 2 km loses the sun when it is 1.4 degrees under, at 6 km 2.5, at 10 km 3.2 [sum] | One sheet at 6 km, lit from beneath (`pass/clouds.wgsl`), a stand-in: the weather's plan brings the decks |
| Mornings softer, evenings stirred up | **No measure of it found.** Likely by place: more mist at dawn, more dust in the afternoon [M] | The weather has those hours already (`rules/src/weather/sky_at.rs`: `fog`, `mist`, `dust`); the sky does not ask |

## What our air is, beside real ones

Real ones from OPAC (Hess, Koepke and Schult, 1998) [R]: how much each takes straight up at 550 nm; how steeply that falls from blue to red (0: grey; 1.4: fine smoke); how much of it is sent on rather than kept.

| Air | Takes | Steepness | Sends on |
|---|---|---|---|
| Clean land | 0.064 | 1.4 | 0.97 |
| Ordinary land, dirty land, a city | 0.15, 0.33, 0.64 | 1.4 | 0.93, 0.89, 0.82 |
| Clean sea; warm sea | 0.096; 0.056 | 0.1 | 1.0 |
| Desert | 0.29 | 0.2 | 0.89 |
| **Ours, haze**: a coast 0.05, a jungle 0.15 (`biome_air`) | 0.15, 0.45 | **2.1 to 2.4** | 0.95 |
| **Ours, dust**: a desert 0.15 | 0.18 | 0.45 | 0.85 |

- **Steeper than any of them**: `optics` gives the haze 0.6, 1 and 1.6 by colour. Right for no real haze; sea haze is nearly grey. That is the pastel.
- **It lies too high**: its scale is half the gas's, some 4 km (`layers_of`); real low haze is in the lowest 2 km, over the sea with a scale of 1 km.
- **A quarter of it is in the sky**: since the look from high up is the game's, `Sky::air_now` is `air_everywhere`, the share that lies over all of a world (`haze_everywhere`: a quarter up to a haze of 0.2). The other three quarters are laid
  by place, by climate, in `hazePlaced` (`world/rules/fromHigh.wgsl`): over warm seas and wet land, and dust over hot dry land. The sky's picture, its light and the eye's metering never ask it, and over the land it is off, as the owner wants till the weather.

## What it does to a dusk

Worked out by 16 wavelengths in a round Earth's air, **light scattered once only**: good for comparing airs, too dark late in the dusk, and real skies are paler. Towards the sun, 2 degrees under; strength of colour as CIELAB has it, the clean air's brightness 1.

| Air | 3 degrees up: brightness, colour | 10 degrees up: brightness, colour |
|---|---|---|
| Clean | 1; orange, 61 | 1; near white, 7 |
| Clean, from 3 km up | 2.1; pale yellow, 31 | 1.3; blue, 8 |
| Sea | 0.4; orange, 58 | 0.7; near white, 5 |
| **Our coast, its haze whole** | 0.8; **red orange, 97** | 1.2; **orange, 33** |
| **Our coast, as the sky has it now** | 2.3; orange, 70 | 1.6; pale orange, 18 |
| Desert dust | 0.05; orange, 70 | 0.4; pale orange, 17 |
| Dirty land | 0.01; red, 114 | 0.2; orange, 32 |
| Clean, with a thin veil at 20 km (0.02) | 3.4; orange, 59 | 2.4; pale orange, 20 |

- **Haze shows by dimming, more than by colour**: over dirty land the glow is some 70 times weaker. The sun goes down as a dull red ball and little follows.
- **So the quarter cannot just be made whole**: with our steep haze a coast would go red orange, the reverse of the pastel it should have. Its colour comes first, or with it.
- **The high veil changes the late dusk most**: with the sun 4 degrees under, the sky 25 degrees up goes from blue to a dull rose; at 6 under, the last band is 4.6 times brighter and far redder, where the clean one is pale. That is the "purple light" seen after eruptions, some 15 to 25 minutes after sunset [S].

## What I would do

| Step | What | State |
|---|---|---|
| G6 | **The haze's own colour and height**: grey over the sea, 1.4 over land, 0.2 for dust; low, 1 to 2 km. In `optics`, `layers_of` and the rim's four numbers together. It belongs with G2 to G4: the same tables | Agreed, 2026-12-30; first |
| G7 | **The sky by the place one stands in**: `hazePlaced`'s climate for the sky's picture, its light on the land and the metering; taken a little way towards the sun, as that is where a dusk's light comes through; changing by slow degrees as one travels. **The sky asks one function, four amounts for a place and moment** (sea salt, dust, fine haze, ash): the climate answers it first, the weather's part 20 later | Agreed, 2026-12-30 |
| G8 | **A thin veil very high** on some worlds (volcanic ones often, others now and then, by seed): 0.005 to 0.1, at some 2.5 of the gas's scale heights. A formula of latitude and time, so that part 20's great eruptions can give it its cause | Agreed, 2026-12-30 |
| G9 | **The hour and the weather**: dawn's mist, the afternoon's dust, clean air after rain, damp spells that thicken a haze | With the weather's own step 11, not before |

- **G6 fits what the owner has asked for already** (colours tied to what the air is made of and how dense it is). Each is shown before and after on pictures, as part 12's are.
- Left to the weather's plan: high clouds that stay lit last, and a bank of cloud beyond the horizon that puts the show out.
- Not worth it: a rule for mornings against evenings by itself, or for city smog.

## What to look out for

- **By day too**: G6 changes hazy worlds' days, not their dusks alone. Part 12 holds that full daylight stays as it is: the owner sees both, or G6 comes in as the sun gets low.
- **No haze over the land** stays the owner's word till the weather. A hazy sky over clear far hills may look wrong at dusk: look at it first with G7.
- **No seam from the ground to orbit**: the place's haze thins out with the eye's own height, so that from some 10 km up the sky is what it is now.
- **The rim's table is one for a world** (`Rim::of`, made on the processor from `air_now`). G7 needs it again as the air changes: by coarse steps, made beside the game and given over by degrees. What one costs to make is not measured.
- G1's figures: say with them whether the air was the whole one or the quarter.
- `shafts.wgsl`, `suns.wgsl`, `sunseen.rs` and the lit part of `ship_glass.wgsl` are World - Suns' until it says they are merged.

## Sources

- Hess, Koepke, Schult, "Optical Properties of Aerosols and Clouds: The Software Package OPAC", Bulletin of the American Meteorological Society, 1998, tables 3 to 5 [R]: https://www.cfa.harvard.edu/hitran/HITRAN2012/Aerosols/papers/hess_opac_1998.pdf
- S. Corfidi, NOAA, "The Colors of Sunset and Twilight" [S: the page refuses to be read by a program]: https://www.spc.noaa.gov/publications/corfidi/sunset
- UCAR, the sky's appearance, one of the picture's own sources [R]; it says nothing of damp air or coasts: https://scied.ucar.edu/learning-zone/atmosphere/appearance-sky
- The purple light: Pinatubo's [S] https://amt.copernicus.org/articles/6/2563/2013/ ; a watcher's times [S] https://skyandtelescope.org/stargazing-and-observing/volcanoes-turn-twilights-purple/
- The picture's two others (the University of Wisconsin-Madison, the Forest Preserve District) were not read.

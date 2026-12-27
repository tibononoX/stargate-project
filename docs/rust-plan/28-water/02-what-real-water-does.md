# The water, 2: what real water does

Part of [the water made anew](../28-water.md). Figures for the rules of the parts after it. Looked up on 2026-12-27: Wikipedia's pages read by a helper that opens pages, its reports read by me. **[W]** read in the page's own words; **[W-]** from a part of the page the helper had only as a summary: to be checked before it is built on; **[sum]** worked out here; **[M]** from memory. Our own docs: [the coasts](../../terrain/2.14-coasts.md), [the sound](../21-the-sound.md), [the weather's wind](../../rust-weather-plan/08-wind-rain-snow-and-what-lies.md).

## The open sea

| | Figure | From |
|---|---|---|
| **A wave in deep water** | Its length is `g T² / 2π` (1.56 T² m on the Earth), its speed `g T / 2π` (1.56 T m/s); its groups travel at half that. Deep: water deeper than half its length. Shallow: under a twentieth of it, where its speed is `sqrt(g h)` whatever its length | [W: Swell, Dispersion] |
| **So, by gravity** | A wave of a given length runs as `sqrt(g)`: on a world of 0.5 g, 0.71 times as fast [sum] | |
| **A sea by its wind**, the wind having blown long and far enough | 5.3 m/s: 0.27 m high, 3 s; 10 m/s: 1.5 m, 5.7 s; 15.5 m/s: 4.1 m, 8.6 s; 20.5 m/s: 8.5 m, 11.4 s; 25.5 m/s: 14.8 m, 14.3 s. It takes 19 km and 2 h for the first, 139 km and 10 h, 518 km and 23 h, 1,313 km and 42 h, 2,627 km and 69 h for the last | [W: Wind wave's table; its lengths are not deep water's, so by the periods: 14, 51, 115, 203, 319 m [sum]] |
| | Height as `0.21 to 0.25 × U² / g`, period as `U / g`: so at half the pull the same wind raises waves twice as high and twice as long in time, given twice the room | [M: Pierson and Moskowitz 1964; the table above fits 0.2 to 0.23 [sum]] |
| **Ours today** | The longest wave `0.85 × U²` m: 21 m at 5, 85 m at 10, held at 90 m. Right at a moderate wind, a third of a gale's | [C: `seaWaved`] |
| **Heights are not one height** | Of waves whose significant height is 10 m, one in ten is over 10.7 m, one in a hundred over 15.1 m | [W: Significant wave height] |
| **Swell** | Wind sea come from afar: periods to 14 s and more, lengths to 200 m (rare ones over 700), long even crests, groups of 20 waves and more against some 7 in a storm's sea. A 15 s swell from 10,000 km comes 10 days after its storm | [W: Swell] |
| **What the sea looks like, by its wind** | Under 0.3 m/s a mirror; to 1.5 ripples like scales; to 3.3 small glassy crests; **from 3.4 crests begin to break**, scattered white; 5.5 to 7.9 white horses common; 8 to 10.7 many, some spray; from 13.9 foam blown in streaks along the wind; from 17.2 well-marked streaks; from 20.8 dense streaks, the sea rolls; from 24.5 the surface white; from 32.7 the air full of foam and spray. Heights: 0.3 to 0.6 m at 2 to 3 m/s, 1 to 2 at 6 to 8, 3 to 4 at 11 to 14, 5.5 to 7.5 at 17 to 21, over 14 in a hurricane | [W: Beaufort scale] |
| **White water's share** | 4 % of the sea at 15 m/s, beginning near 8 | [the weather's plan, its W128] |
| **Rows of foam and weed** | Lines along the wind, 1 to 300 m apart, seen best from 3 m/s up, not in a strong gale; the water sinks along them at 2 to 10 cm/s | [W: Langmuir circulation] |
| **Foam** | Air trapped by breaking; lasts seconds, hours to days where the water is rich in life. Gathers in the surf, along those rows, on the shore after an onshore wind | [W: Sea foam] |
| **The smallest waves** | None runs slower than 0.23 m/s, at 1.7 cm long; under 0.4 cm surface tension alone drives them, over 7 cm gravity alone | [W: Capillary wave, Dispersion] |

## Where it meets the land

| | Figure | From |
|---|---|---|
| **A wave feels the bed** | From a depth of half its length: 60 m for a 10 s swell, 5 m for a lake's 10 m wave [sum] | [W] |
| **It shortens and rises** | Its period stays, its speed falls to `sqrt(g h)`, so its crests close up; its height as `h^-1/4` in shallow water: from 10 m to 1 m of depth, 1.78 times as high | [W: Wave shoaling, Green's law] |
| **It breaks** | Where its height is some 0.8 of the depth; in deep water at a steepness of a seventh | [W-: Breaking wave; the same as [M]: 0.78, 1/7] |
| **How it breaks** | By `ξ = slope / sqrt(H / L)`, H its height off shore and L its deep-water length: under 0.5 it spills (foam sliding down its face, on flat beaches), 0.5 to 3.3 it plunges (a curl), over 3.3 it surges up a steep shore without breaking | [W: Iribarren number, Battjes 1974] |
| | A 1.5 m, 8 s swell (L 100 m): spills on a beach under 3.5 degrees, plunges to 22, surges on anything steeper [sum] | |
| **The run up the beach** | Each wave's sheet in seconds to a minute; on flat beaches long slow surges under 0.05 Hz take over | [W: Swash] |
| | How far: some `0.5 to 1 × sqrt(H L) × slope` up, in height | [M: Hunt's rule; not found in the pages] |
| **The beach's own shapes** | A berm as high as `0.125 × Hb^(5/8) × (g T²)^(3/8)` (1.2 m for 1 m waves of 8 s [sum]); cusps 0.1 to 50 m apart | [W: Swash] |
| **Tides** | The Moon alone would raise 0.54 m, the Sun 0.25: 0.79 together, 0.29 against each other, every 14 days; twice a day, 12 h 25 min apart. Real ranges: some 1 m on open coasts, next to none in closed seas, 11.7 m on the mean and 17 at the most in the narrowest funnel. Under 2 m "micro", 2 to 4 "meso", over 4 "macro" | [W: Tidal range, Theory of tides; W-: Tide for the 0.54 and 0.25] |
| | It goes as the raiser's mass over its distance cubed; ours is told against the Earth's, with the world's radius⁴ over its mass | [W; C: `tides_of`] |
| **A lake's own swing** | A basin rocks at `2 L / sqrt(g h)`: 17 min for 5 km of water 10 m deep; a few cm, to 1 or 2 m on great lakes in storms | [W: Seiche] |

## Seen through, and from under

| | Figure | From |
|---|---|---|
| **How far one sees** | A white disc is lost at 50 to 70 m in the clearest ocean, 44 m in the clearest lake; light falls as `e^(-1.7 z / Z)`, Z that depth; one sees level some 4.6 over the water's loss a metre | [W-: Secchi disk, Ocean color; the rule W] |
| **Colours lost with depth**, pure water | Red gone by 5 m, orange by 20, yellow by 50, green by 110, blue by 275 (another page: blue to 200, red by 50) | [W: Underwater vision, its table unsourced; Ocean color] |
| | Ours: 0.55, 0.15 and 0.065 a metre down and back in a warm clear sea, 2.5 times that in a cold one | [C: `seaDepth.wgsl`] |
| **Its colour from above** | Blue: clear water. Green: life in it. Yellow to brown: what rotting plants leave, then silt, which makes it thick and pale brown. Red: a bloom | [W: Ocean color] |
| **From below** | All the sky in a round window 97 degrees across (48.6 from straight up); outside it the bed's own dim picture; its rim dark; waves tear its edge | [W: Snell's window] |
| **Light dancing on the bed** | Each wave is a lens: bright lines where its rays cross. No figure in the page. By the lens's rule (water bends light as 1.33): a wave λ long and H high gathers the light at a depth of some `0.2 × λ² / H`: 1.8 m under a ripple 0.3 m long and 1 cm high, 8 m under a wave of 2 m and 10 cm, 40 m under one of 10 m and 0.5 m. So the bright net on a bed 0.5 to 5 m down is the ripples' and small waves'; deeper, the star's own width (half a degree for a sun) blurs it: 4.6 cm at 5 m, 18 cm at 20 | [W: Caustic, for what it is; the rest sum] |

## What touches it

| | Figure | From |
|---|---|---|
| **A wake** | A V of 39 degrees whatever the speed and the size, in deep water; its small waves 53 degrees off the way; only waves no faster than the mover stay with it; a second narrower V at high speed | [W: Kelvin wake pattern] |
| | The wake's waves are as long as `2π v² / g`: 0.6 m behind a wader at 1 m/s, 64 m behind a jumper's wash moving at 10 [sum] | |

## Other worlds

| | Figure | From |
|---|---|---|
| **Titan's seas** | Methane, ethane and nitrogen; 170 m deep in one; flat to 3 mm over 100 m when first measured, later waves 1 cm high and 20 cm long; a wind under 1 m/s should raise waves there | [W: Lakes of Titan, cut short] |
| **Brine** | The sea 3.5 %, salt lakes 5 to 28 %, the saltiest 34 to 43 %; pink where salt-loving life blooms | [W: Hypersaline lake] |
| **Acid crater lakes** | Turquoise, with rafts of sulphur | [W-: Volcanic crater lake] |
| **Thin and thick air** | A wind pushes the water by the air's weight times its speed squared: the same wind in air a tenth as dense raises a sea as a wind a third as fast does on the Earth | [M: the drag's rule; not looked up] |

Not found in these pages: a rule for the run-up; a beach's slope by its grain; the least wind that ruffles water (the Beaufort table: 0.3 m/s); a wake in shallow water; any figure for caustics.

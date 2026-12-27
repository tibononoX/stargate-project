# The water, 1: what there is, and its faults

Part of [the water made anew](../28-water.md). Read on 2026-12-27 in the code (paths from `rust/`) and in the game's own pages; **nothing was looked at in the game**, so the order of the faults is by reading and by the owner's own words, not by pictures. **[C]** read in the code; **[P]** said by the game's own page; **[sum]** worked out here; **[M]** my judgement.

## What draws water today

| | Where | What it does |
|---|---|---|
| **One sheet with the land** | `landAt` gives `max(h, surface)`; the land's made shaders | Water has no mesh of its own: where water stands, the land's mesh lies flat at its top, and the pixel is painted as water where the depth kept at the mesh's points is over nought [P: [24, part 2](../24-rivers-and-lakes/02-what-is-wrong.md)]. So nothing is seen *through* it: what is under is worked out, not drawn |
| **Its colour** | `world/rules/seaDepth.wgsl` `seaSeen`, `seaThrough`, `seaBed`, `seaOver`; `shallows.wgsl` | The light goes down to the bed and back, each colour lost at its own rate (0.55, 0.15, 0.065 a metre, red first; 2.5 times sooner in a cold sea); the bed is what lies there: pale or grey sand, sea grass, coral, rock; banks, reefs, tidal flats as land. The water's own colour from 40 to 260 m down [C] |
| **Its waves** | `world/rules/sea.wgsl` `wavesAt`, `seaWaved` | 17 sizes half an octave apart from 90 m down, two a size, in groups; each leans the surface where it is wider than a pixel, and goes into the pixel's roughness where narrower. Slopes by the wind as Cox and Munk (0.003 + 0.00512 a m/s). The longest raised is `0.85 × wind²` m. **Slopes only: the surface has no height** [C] |
| **Its wind** | `seaWind_` | The one wind of the place (`windOver`), a lake's 0.45 of it [C] |
| **What it gives back** | `seaWaved`; `mirrored.wgsl` | The sky the leaned surface faces, by Fresnel's share as a rough sea has it (Bruneton's fit); the star spread over the slopes. **The sky alone**: no hill, tree, gate or jumper [C, P] |
| **A river's run** | `world/rules/flow.wgsl` (RW4) | Speed and way at each point, ripples and lanes carried 2.5 s, white water as it nears its waves' own speed [P] |
| **From under** | `moment/under.rs` `Under`; `pass/smooth.wgsl` `throughWater` | The eye under the top: the land drawn by its bed with no water over it, then every colour lost by its way through the water, the sky in a round window 41 degrees off the level. Beds to 250 m (`DEEPEST`) [P] |
| **The open sea alone** | `world/rules/openSea.wgsl` `seaFirst`, `openSea` | Its own small program where nothing but sea shows; the floor worked out only where it can show [P] |
| **Ice** | `openSea.wgsl` `seaLies`, `lakeIce.wgsl` | Floes and winter ice by the water's warmth: [terrain/4.9](../../terrain/4.9-sea-ice.md), not this plan's |
| **Wet ground, puddles' shine** | `sea.wgsl` `wetShine`; `made/crowns.wgsl` `woodsMirrored_` | A film of water on the ground: the sky by its slant, the trees' colour under a wood [P] |
| **Sound** | [the sound](../21-the-sound/09-what-was-built.md) | The sea and its surf, a still shore that laps by its wind, rivers by their run |
| **Tides** | `rules/src/history.rs` `tides_of`; `map/shapes.rs` | A world's tides against the Earth's, from its moons and star (mass × radius⁴ over distance³). They choose a mouth's kind and lay tidal flats. **The sea's level never moves** [C] |
| **Bodies in it** | `sim/` | One walks through any water onto its bed ([backlog 03](../../backlog/03-what-waits-3.md)); the jumper's altimeter meets the sea's top (`flying.rs` `Land`). Not followed further |

What it costs today, ms a frame for the land's colour at 2560 by 1440 on the owner's card [P: [the sea as it is seen](../../../rust/docs/systems/the-sea-seen.md), 2026-12-24]: standing by a cold sea 2.7, over it from 1 km 3.0, a warm sea from 200 m 2.8, a planet of seas from 900 km 2.4. The waves' table worked out at each pixel was 1.5 ms: it is kept as numbers. Looking for the shore's trees from each pixel was 2.2 ms: ruled out.

## Its faults, the largest first

1. **The sea is flat.** Its waves are light on a level sheet. Standing by it, a real sea 1 to 2 m high hides its own troughs, rises against rocks and the horizon and comes at one; ours shows a ruled line at the water's edge and no crest before another. The game's page says it: "from under some 3 m of height it shows at the water's edge" [P]. From a jumper over 20 m or so the slopes alone do [M].
2. **Nothing happens where it meets the land.** No wave shoals, breaks or runs up; no foam line, no wet sand left, no surf on rock. The sea ends in a still line, and the surf is heard where none is seen [C: no word of foam or surf in the rules but a river's white water].
3. **No white on the sea.** No whitecaps at any wind, no foam streaks, no storm sea: a gale only roughens the glint. The weather's plan names them as its own ([rust-weather-plan/08](../../rust-weather-plan/08-wind-rain-snow-and-what-lies.md), "The design", 1) and says it moves no mesh [P].
4. **Calm water gives back the sky alone.** A lake at dawn has no hills, no trees, no gate in it; a wooded bank draws a pale line where the sky's light stands for the trees [P]. The look rule: a mirror only in a dead calm ([LOOK_RULES](../../LOOK_RULES.md), "Weather and ground").
5. **Shallows are a colour, not a depth.** The bed shows "through the shallows' colour alone" [P]: it does not shift as one walks (no bending of the view), no light dances on it, legs and stones under the top are not seen from over it, and what stands in the water is cut by a hard level line.
6. **Nothing touches it.** No rings from rain, no wake behind legs or a jumper, no wash under a jumper flying low, no splash; one walks into it as into air [C: none found].
7. **Under it, half is there.** Colours lost by depth and the round window are; lacking are the waves seen from below, the light's shafts, haze by silt, plants and life on the bed, and any sound of being under [P].
8. **The swell is short and the same everywhere.** The longest wave is 90 m and grows by the wind where one stands: no swell come from a storm far off, no shelter in a bay or behind an island, a pond as rough as a lake (0.45 of the wind for any) [C]. An ocean's swell is 100 to 300 m long.
9. **Every sea is the Earth's.** The waves' speeds are written with 9.81 m/s² (`SEA_TOLD_`'s table), whatever the world's pull; the air's weight plays no part in what a wind raises; a sea is water's colours, a salt lake's a mix towards one green [C].
10. **The sea's level never moves** though each world's tides are known (above) [C].
11. **The water's edge lies between the mesh's points**, so on a steep shore it climbs the first triangle [P: 24, part 2]. A risk more than a fault seen; any wave that runs up a beach meets it.
12. **Rivers and lakes share 1, 4, 5 and 6**; their beds, banks, heights and falls are [rivers and lakes'](../24-rivers-and-lakes.md).

Not at fault, by reading: the colour by depth and what lies on the bed; the glint and the sky's share at every height, with no switch from orbit down; the groups that keep the waves from weaving a cloth; a river's run; the cost.

No picture of a sea, an ocean or water is kept among the show's references (`scripts/showRef.mjs`, tags "Sea", "Ocean", "Water": none) [looked up].

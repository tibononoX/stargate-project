# 11. Planets from space to the ground

Part of [RUST_PLAN](../RUST_PLAN.md). The owner, 2026-12-17: "look into how we can drastically improve the planets look from space, down to the ground, I mean their LODs and how smooth it switches and how detail is kept all the way from and to space, and should we
include it during the rework too?" **Agreed the same day** ("Yes, add it"), the air with it. It takes in [DETAIL_PLAN](../DETAIL_PLAN.md)'s phases 4 to 6 and item 6 of [part 08](08-better-land.md). Nothing here is built; hours are guesses.

## What one sees today

World 3000, today's own pictures kept for comparing (`rust/worlds/space`, `37km`, `fly-5km`), which Rust now draws the same. Causes marked **?** are guesses, to be measured first.

| From | Seen | Cause |
|---|---|---|
| 3,000 km | Pale flat patches, a colour a biome, with a hard line round each | One mean colour a cover; covers chosen one or the other, with nothing between |
| | No mountains, no valleys | A pixel is wider than they are: their slopes are averaged to flat |
| | All under a blue-white veil | The air's light too strong, or toned twice **?** |
| | A yellowish disc under the eye | Known ([BUGS](../BUGS.md)); in its light or its air |
| | Ice with edges in steps | The map's cells showing |
| | No clouds | Taken out by the owner, 2026-12-11, till the weather comes |
| 37 km | Hardly anything: one blue-green | The same veil; nothing between the size of a biome and that of a tree |
| 5 km | Haze on all sides, pale specks in rows | The veil; far trees drawn by groups, alone against the painted ground **?** |
| On the way | Ponds gone between 25 and 80 km; tree line dropping on ridges; crests that move; relief ending at a line at 220 km | Each thing has its own distance at which it goes |

So there are two troubles: **what is drawn from high up is poor**, and **how one becomes the other shows**. The second cannot be mended alone: a smooth way down to a flat picture is still flat.

## The rule

DETAIL_PLAN's, made a law: **a thing keeps its place, its width, its height and its mean colour at every distance; coming nearer only adds to it.** And for what is smaller than a pixel: **it is not dropped, its effect is kept** (how much light it sends back, how much shade it holds, how much of the pixel is water).

## A. The look from high up

1. **The air, measured first.** Light through and light added, looking straight down from 5, 37 and 400 km, at noon and at evening, held to what the Earth's air gives; then each world's own by its air. If the veil is a fault, this alone changes the most, for an hour's work.
2. **Mountains one can see from orbit.** Each square of the map keeps, with its mean height, **how its slopes are spread**: how steep, which way they face. A far pixel is lit by that spread, not by its mean: ranges have a bright and a dark side, and a texture. At low sun they throw shade, from a map of horizons made once with the world.
3. **Colours with something between.** No human marks (cities, fields, greenhouses): the owner, 2026-12-21, "We won't need human marks for now". Between a biome (hundreds of km) and a tree: bare rock where it is steep, darker valleys where it is wet, lighter dry slopes, sand by the rivers, soils by their rock, burnt and new growth. From the world's own numbers, the same rule from one's feet to space.
4. **Borders as they are.** One cover gives way to the next over kilometres, by height, slope and wet, in patches; no line. Ice ends in tongues down valleys, in floes on the sea.
5. **Water.** Rivers and ponds keep their share of a pixel when thinner than one; the sun's glint on seas by the wind; shallow and deep.
6. **Clouds**: not here (the owner, 2026-12-21: "Clouds for later"). Their place is kept (a layer between the land and the eye, its shade on the land), for the weather's plan. **Without them a world like the Earth will still look bare from space**: they are half of what one sees of it.

**A1, measured on 2026-12-20: the veil is no plain fault.** (`rust/rules/tests/air_from_above.rs`, the card's own sum by its own tables.)

| Straight down, the star overhead | The air's light, of a white ground's (red, green, blue) | Let through |
|---|---|---|
| The Earth's clear air, from 400 km | 0.026, 0.051, 0.110 (the Earth's, measured from orbit: some 0.02, 0.05, 0.12) | 0.87, 0.83, 0.74 |
| the same from 37 km; from 5 km | the same; 0.017, 0.029, 0.056 | the same; 0.92, 0.90, 0.84 |
| the same at evening, the star 10° up, from 400 km | 0.050, 0.092, 0.194 | the same |
| World 3000's own air, from 400 km | 0.038, 0.072, 0.137 | 0.79, 0.70, 0.57 |

- The sums are right: one scattering gives what theory does (0.015, 0.032, 0.070), all of it what is measured over the Earth. Nothing is toned twice: the land's light and the air's are added, then go through the eye's curve once (`pass_colour`).
- **Why world 3000 is veiled all the same**: (1) its own air has haze (0.06), as the Earth's on a hazy day: straight up it scatters more than its gas does in red and green; (2) from above, any air's blue is two to four times what a wood sends back (a ground of 0.1 gives 0.062, 0.050, 0.032 there): true of the Earth too, whose pictures from space are shown with their air taken out; (3) **the eye's opening**: 8.2 at 3,000 km where it is 5.7 on the ground at the same hour (44 % more: the black round the planet is metered with it), 3.8 at 37 km: the whole picture is lifted to pale; (4) the light scattered many times counts a ground that sends back a quarter of its light everywhere: over dark woods and seas some 15 % too much.
- So nothing is mended in phase 4, and the picture stays today's. For this phase (5b): haze by place (B2) and what the eye is metered by from high up are what change the most; then (4).

## B. The air

The owner, the same day: "Can that include atmosphere improvements?" **What is there is sound, and stays**: each world's air worked out from its gases, dust, haze and ozone by height, light scattered many times, six bodies that light it, eclipses, northern lights
(`rust/docs/systems/the-airs-light.md`). What is missing is how it lies on the land and how it is seen from outside:

1. **Its strength, first** (A1): the veil. Also looked at: the eye's opening, which from high up may lift the air's blue with the dark land **?**.
2. **Haze by place.** Today one air lies over a whole world. Thicker and whiter over warm seas and wet lowland, tan over deserts, clear over cold high ground, lying in valleys with the peaks out of it. It is the climate's, steady: not weather, no fog banks, no storms.
3. **Shade in the air.** Mountains and the world's own edge cut the light in it: rays between peaks at a low sun, a valley's air dark while its ridges burn, the world's shadow rising at dusk. At half size, smoothed over several frames. **In phase 9**, not 5b (the owner, 2026-12-21: "Leave it for phase 9"): the world's shadow at dusk is in the sum already; what is left needs a horizon map made once per world.
4. **The edge of the world from space.** Its air in its true thinness: a sharp blue line, layers of haze seen edge on, the night's faint glow; a sunset as a band of red to blue along the line between day and night, and the land under it lit red.
5. **Depth.** Far ridges one behind the other, each paler and bluer, down to the horizon: finer steps in the air's table where one looks along the ground, so that no band shows.
6. **One air from outside to inside**: the same sum from 3,000 km to the ground, with no change of rule on the way in.

Left for later: clouds and their shade, fog, dust storms (the weather); the glow of a ship coming in (with play, or after).
The law holds: **no light comes from nowhere**, and a world without air has none of it.

**The veil stays true** (the owner, 2026-12-20, asked whether to clear it: "True to life, as long as it takes into account atmospheric composition, density etc realistically"): no clearing by hand; each world's air seen from outside follows its own gases, density, dust and haze, by place.

## C. The way down

1. **Detail by what the eye would see** (part 08, 6): a piece is split when its error is over a pixel, not at a distance. Told for height, and also for colour, water and the line against the sky.
2. **Fades the eye cannot find.** With smoothing over several frames ([part 09](09-edges-and-crash-reports.md)) one level gives way to the next pixel by pixel, over half a second, for next to nothing. Never a cut, never two levels changed at once in the same place; coming back, a level holds a little longer, so that nothing flickers.
3. **Asked for ahead.** Pieces, pages and trees along the way one flies, as far as two seconds on. A tile takes 3.7 ms where it took 55 to 90: there is room now.
4. **Woods that keep their height** (DETAIL_PLAN phase 4; in the backlog since 2026-12-21, the owner: "Put this one in the backlog instead"): past the last tree drawn, the land rises by the crowns' height and has their colour and their shade. The groups of far trees and the painted wood are made from the same trees.
5. **One budget** for pieces, pages, trees and things: short of time, all get a little coarser together, the farthest first, instead of one thing dropping.

## How it is judged

- **A flight, always the same**: from 3,000 km to standing, and back, by day, at evening, over five worlds (wooded, dry, cold, an airless moon, one of seas). Each frame is compared with the same one drawn as fine as can be, and with the frame before: **a pop is a peak**, and has a place and a name.
- **Aims**: no point moves by more than a pixel from one frame to the next but by one's own flight; mean colour within 3 ΔE all the way; no more time a frame than today's Rust.
- **The last judge is the owner**: pictures at 3,000, 400, 37 and 5 km beside today's, and beside photographs of the Earth from the same heights; then they fly it.

Painterly stays the rule ([LOOK_RULES](../LOOK_RULES.md)): the photographs say what is there and how strong, not how it is painted.

## When: during, as a phase of its own after play

**The rest, sub-phase 9b** (the owner, 2026-12-21: "Can you make a whole phase for those items?", then "phase 5 is 100%, should be complete" and "put all the secondary phases inside the main 9th one", as sub-phases): what 5b left (the near tiles' borders, tongues and floes, small streams, the second measure and its three slow pops, the ridges' measure, the floes' flicker), with the ground repainted by season and wet and `surface.ts`'s two gains in the one land shader; its list in [part 06](06-the-phases.md), "Phase 9's sub-phases", 9b. After the owner's OK.

**Phase 5b, between Play (5) and the Gate (6).** Its first part was made there; **the rest (steps 2 to 6) comes right after phase 6, before phase 7** (the owner, 2026-12-20, who had first put it after phase 9: "Phase 5 isn't finished, have it finish it after finishing phase 6, then start phase 7 and continue on").

- **Not before**: the way down can only be judged in flight, with the trees in. Until then today's pictures are what holds phases 4 and 5.
- **Not after phase 9** (and so, since the owner's word, after phase 6): gate, sound and screens do not look at the land from high up, so nothing is compared twice; and what comes after (erosion, finer shapes, the weather's clouds) is built on this.
- **A1 (and B1) sooner**: the air is measured at the start of phase 4, as it may be a plain fault. If it is one, it is mended there and said.

| | Step | Ends when | Time |
|---|---|---|---|
| 1 | The flight and what tells pops | today's Rust has its list of pops | 1 h |
| 2 | C1 to C3, C5 | the list is empty but for woods and water | 2 to 4 h |
| 3 | C4, and water's share | five ridges' lines move by under a pixel | 1 to 2 h |
| 4 | A1 to A3 | **shown to the owner: the first pictures** | 2 to 3 h |
| 5 | A4, A5 | the same, on five worlds | 1 to 2 h |
| 6 | B2 to B6 | the same, at noon, evening and dusk; the air under 0.5 ms more a frame | 2 to 4 h |

**In all 9 to 16 h**, 1 h of it already counted in phase 5 (part 08, 6, which moves here). After it, the views from high up that phase 9 compares are the new ones the owner has seen, no longer today's.

**Step 1, done on 2026-12-20: the flight, and today's Rust's list of pops.** `desk --world=3000 --hour=14 --now=1765000000000 --clear --size=640x360 --pops=30` (straight down from 3,000 km to standing by the gate in 30 s, and back up; `--pops=20,300`: level at 300 m for 20 s; `rust/desk/src/pops.rs`). Each frame is drawn once all it waits for is there, and compared with the frame before in 144 parts of the picture: a part pops when it changes three times more than it had been changing and than it goes on changing (what sweeps by goes on), by its mean colour or by the share of its points that change much (a small thing that comes or goes). `--pops-see=1068,1102` flies it again and writes those frames' pictures. What it finds on world 3000:

| Where | What | How much |
|---|---|---|
| 100 km, both ways | The whole picture's tone at once, paler and bluer above | all 144 parts by 12 of 255: the sky's rule for an eye in space begins there in one frame (`ORBIT_FROM`) |
| 1.7 km down to 300 m | Far trees' dark groups change shape and place, a part of the picture at a time | 49 frames each way, a part by 6 to 34 |
| level at 300 m | Far woods' shade shifts a little every 1.7 s (some 50 m flown) | a part by 10 to 16, 120 frames of 1,200: likely the sun's map of the trees laid anew |
| under 40 m | Crowns by the eye | mostly one's own flight through them; not told apart yet |
| level at 3 km; 3 to 100 km; over 100 km | Nothing but two single parts | |

**The first of them mended the same day** (B6, begun): the whole picture's change at 100 km was not the sky's rule for space (turning each of its three parts off changed nothing) but the air's sum: today's game leans its eight steps along a ray towards the eye inside the air and towards the far end outside it, and changes from one to the other in a frame as the eye crosses the air's top (107 km over world 3000), where the first is far off for an eye looking down. The lean now goes from the one to the other through even steps as the eye rises from a quarter of the air's height to its top (`rust/tools/today/lean.mjs`, over the shaders written from today's): under that, and outside the air, it is today's to the bit. The flight has no part left over 3 km but three single ones; the ten views still match today's pictures (37 km: 0.15 of 255).

**The look from high up was behind a switch till the owner had seen it; the game's own since 2026-12-21** (the owner: "Make --high-look the default"; `world::sky::Sky::from_high`, on wherever the game draws; `desk --old-look` the way back, today's look, which the tests that compare with today's ask for). What moved as it became the default, world 3000 at 14 h, 640 x 360, of 255: from 400 km the picture's mean 89.8 111.2 134.0 (90.9 113.4 135.7 with `--old-look`); from 37 km 85.6 108.1 136.3 (82.8 107.4 136.5); at the gate flying 2 m up 0.23 apart on average, 4 at most; on foot the same to the bit. (Haze by place, B2, first reached the sky's light, its picture and the eye's metering too, through `airLight`: the gate 15 % darker on foot. Since 2026-12-21 it is in the far air's picture alone, `airPlaced_`.) In it so far, 2026-12-20: the eye metered by the planet itself, not with the black round it (A1's third cause: what is under the horizon is divided by the share of it the planet fills, 0.30 at 3,000 km); the picture is a little darker and fuller from 400 km up, the veil still there. And what is too fine to see of the land's big forms kept in two ways (A2, A3; `rust/world/rules/fromHigh.wgsl`): the share of it too steep for soil shown as bare rock, and its slopes' shade on one another under a low star, both from how mountainous the map says the land is (measured over 200,000 places: a root mean square slope of 0.106 + 0.45 of it). Over world 3000 at 14 h neither can be told in a picture: its continent is not mountainous enough, and its star is high. **What the pictures show is that the veil is nearly all of it**: from 37 km the land is one blue-green either way. A1 found the air's sums right; so whether the air seen from above is to be made clearer than it is in truth is the owner's to say (asked on the status page, 2026-12-20).

Not found by it, since they come by and by and not in a frame: ponds going between 25 and 80 km, the tree line on ridges, relief ending at 220 km (the table above). They need the other measure, each frame against the same drawn as fine as can be: not built. The list is of what is drawn once it is there; what comes late in a quick flight is not in it.

**Step 2, measured on 2026-12-21, after phase 6**: the same flight, with the trees, grass, things, the gate and the jumper in: over 300 km 1 frame with a pop (a part by 7.5 of 255), 30 to 300 km 2 (5.5), 3 to 30 km none; 300 m to 3 km 103 frames, 123 parts (the far trees' dots dropped or turned into groups, each at its own distance: the woods, step 3); under 300 m 158 frames, 954 parts (crowns flown through at 25 m, the woods again). The list is empty but for woods, so step 2 ends here without C1 to C3 and C5 built: the land's own pieces show no pop. What comes by and by (ponds going between 25 and 80 km, the tree line on ridges, relief ending at 220 km) needs the other measure, each frame against the same drawn as fine as can be, still not built.

**Step 3, 2026-12-21**: C4 for the far woods (`b0999a6d`): a tree thinned out shrinks over a band, one going to the next group is drawn at both over a band, the wood's cover kept: the pop flight finds nothing from 300 m to 3 km where it found 98 to 104 frames; the dots' pass cheaper. Not done: the woods' height past the last tree (the land does not rise by the crowns), water's share of a pixel (ponds still go between 25 and 80 km), the ridges' measure.

**B2, haze by place, begun 2026-12-21** (behind `--high-look` till it was made the game's own, 2026-12-21; `world/rules/fromHigh.wgsl` `placedDensities`, laid into the far air's steps by `tools/today/lean.mjs`): the world's own gases, dust and haze, their amounts where a ray goes by the climate there: haze by the water warm air holds (7 % a degree) and how wet it is, thick over warm seas and wet lowland, thin over cold ground; dust over warm dry land. World 3000 from 400 km: a little bluer over its warm sea (the picture's mean 85.6 106.4 129.3 with the high look, 90.9 113.4 135.7 without, the eye's metering included). The air near the eye and the sky's tables kept one air.
- **Clean air, and the rest by place** (the owner, 2026-12-21, of a world 3000 from 400 km washed out under a blue veil, unlike an ISS photo: "Do 1 & 2 right now"). Its haze was the same everywhere and thick: 0.06 of haze, 0.18 at 550 nm with 0.036 of dust, a hazy summer day at every place and hour (the Earth's: clean air 0.05 to 0.08, 0.12 to 0.15 on the whole, humid lowland 0.2 to 0.4, deserts 0.3 and more, most of it in the lowest 1 to 2 km). Now, with the look from high up alone: (1) a share of the haze is everywhere (`rules` `haze_everywhere`: a quarter up to a haze of 0.2, all of it from 0.5, a Titan's), and the sky's light, its picture, the star's light through the air and the eye's metering take that air alone (`Sky::air_now`): world 3000's 0.045, the Earth's clean air (straight down from 400 km it adds 0.026 0.054 0.117 and lets through 85 % 81 % 70 %, where it added 0.038 0.072 0.137 and let through 79 % 70 % 57 %). The world's `haze` itself and the climate's rules that read it unchanged. (2) The rest lies low where the climate puts it (`fromHigh.wgsl` `hazePlaced`), a layer of 1.5 km over the sea, high ground out of it: 0.6 of the rest at a mild wet place (15 °C), more with the water warm air holds, three tenths of it where it is dry, at most 1.6 of it; over the sea a quarter by the root of that (its salt); the dust over hot dry land up to 9 times the world's own (0.3 more). World 3000 at 550 nm: 0.14 over its land on the whole, 0.12 over its sea, its hot dry land up to 0.4; at the gate (1,190 m up, 22 °C, wet) 0.11, where the one air had 0.22. Along each way of the far air's picture, and in the near air on foot as it is where the eye is (`nearPlaced`). With `--old-look` today's to the bit.
  World 3000 at 14 h: straight down at the gate from 400 km against 300 m over the same 600 m, the ground's share of its light 0.45 0.33 0.14 of red, green and blue (0.40 0.29 0.11 before, 0.45 0.34 0.13 with `--old-look`). Not the 0.6 0.5 0.2 aimed at: what is left is mostly the gas's own light over dark woods: from above the clean air adds 0.054 of a white ground's light at 550 nm, the Earth's clean air 0.051. The view 32° down from 400 km (`rust/out/iss2.png`): the land under the eye clearer and darker, its desert's edge sharp, the haze thicker toward the limb; still a blue-grey veil over the woods. On foot at the gate the same within 3 of 255 (linear means 0.051 0.082 0.043, 0.050 0.083 0.043 with `--old-look`): there the low haze is about what the one air had. From 37 km 32° down a little darker and clearer (0.089 0.151 0.247 against 0.094 0.159 0.262).

**Step 3's water's share, and step 5 (A4, A5), begun 2026-12-21**, behind `--high-look` till it was made the game's own the same day (`world/rules/fromHigh.wgsl`, laid in by `tools/today/lean.mjs`; with `--old-look` today's to the bit, the ten views of the whole test as before):
- **Borders** (A4): a cover's border is as wide as the land's heights within a pixel (a plain's 150 m, 1,050 m where it is all mountains, as warm as the air is that much higher or lower): a wide pixel over a range holds its woods, its grass and its rock by how much of it is so high. The covers, the snow, the ice and the bare rock all end by the same ragged edge, the land's own at 6, 24 and 80 km, kept at every distance, a pixel too wide for it given its share: no edge follows the map's 120 km cells any more (world 123's ice from 3,000 km: its stepped, checkered edge now ragged).
- **Ice**: in tongues down mountain valleys, some 25 times as wide as their river, to where the summer is 6 °C warmer than where ice lies; on the sea in floes of 9 km in fields of 60, more of them the further in, within today's band.
- **Water** (A5): a lake district's lakes, three sizes, drawn by a level of the map only when wider than its cells, keep their share of a pixel once that level is gone: the map's water holds the district's share (`draw/src/ground.rs`), and what its levels leave out is laid over the land as lake (some 12 % of a pixel at most on world 3000). Rivers already kept theirs. The sea's depths within a wide pixel seen together (its banks of 6 to 80 km, a fifth of the land's), so a wide shelf's shallows show. The star's glint from a pixel wider than 30 m spread by the wind (Cox and Munk; 4 m/s under the sun's path, 6 in the trades, 10 in the westerlies): from 3,000 km a broad soft patch where it was a small bright spot, as much light in it.
- Figures, world 3000 with the switch, from 3,000 km 118.3 128.5 143.5 of 255 (118.3 128.6 143.5 before these), from 400 km 85.9 106.6 129.5 (85.6 106.4 129.3); 5 and 37 km unchanged. The pop flight with the switch: over 3 km 11 frames with a single part (6 with these parts off), the 8 more being one hole among the floes leaving a corner of the picture at 700 km, both ways (a small thing moving out, by 3 to 5 of 255); 3 to 300 m nothing, as before.
- Not done: the woods' height past the last tree (C4's rest); the five ridges' measure; small streams the map's levels leave out (only the lakes' share is kept); the near land's own tiles do not have the ragged edge, the tongues or the floes, so under the switch their snow line and the far land's may differ by up to some 1.5 °C where the two meet. The wind over the sea is by belts, not the weather's.

**B3 to B6, begun 2026-12-21**, behind `--high-look` till it was made the game's own the same day (`world/rules/fromHigh.wgsl`, `tools/today/lean.mjs`, `world/src/sky/given.rs`; with `--old-look` today's to the bit):
- **B6, one air**: there were three. The sky's and the planet's from space were the true sum (`airLight`, the world's gases, dust and haze); the land's under 15 km was the near air's (`airAt`: Koschmieder's law by the sky's colour), the true sum crossfaded over it from 15 to 300 km. Now, while one flies, at any height, `airAt` gives the far air's picture's sum (that picture made from the ground up, where it was from 700 m), the weather's fog and dust and the gate country's low mist on it as before; what is nearer than the picture's nearest (300 m) has so much of it. So every land pass, trees and grass too, has one air, and haze by place (B2) lies on the land from 3,000 km to the ground. On foot the near air stays: the two differ by little (world 3000 from 40 m, 9 of 255 at most, at the far woods; from 3 and 5 km, 3 of 255 and less, world 114 within 1).
- **B5, depth**: the far air's picture sums each way in 16 steps where it had 8, closer together at its lower end, where the air is thickest (the land below the eye: its far end). No band was seen before or after over world 3000 at 3 km; the far ridges were already paler and bluer one behind the other, by the sum.
- **B4, the edge of the world**: looked at, not changed. From 400 and 3,000 km the limb, the day's edge and the glow are the sum's of the world's own air: a thin blue line (some 2 pixels at 640 x 360 from 400 km: the air's lowest 30 km are 1.2° there), the day fading through purple and warm grey at its edge, looking towards the low star a white, pinkish glow over the haze. Measured with the same tables over world 3000, sideways along the day's edge its limb is blue at every height (its gas scatters blue 3.5 times as much as red; its haze, thick, stops the view under 5 km): a red band shows only towards the star, through the haze's forward light, under a pixel high from 400 km. The land under the day's edge gets the reddened light (red 22 times blue with the star 6° up) but little of it: by 6° world 3000's hazy air has taken nine tenths of the red. The light scattered many times is read from a table 3.7° of the star's height a column (`many`, 32 x 32), so the night comes on over some 4°: finer near the horizon would sharpen the day's edge (a table of the star's height's root, as `sunThrough`'s), not done (it changes every picture, on foot too). The night's air glow is there (`airLight`, its shell) and too faint to see beside the day.
- **B3, shade in the air**: not done. The world's own shadow is there already (each step of the sum is lit by as much of the star's disc as shows over the planet's edge: the dark band rising in the sky at dusk). The mountains' needs a map of the horizon round each place, made once with the world (8 ways, a few MB), and each step of the sum lit by it: in the far air's picture (96 ways round) only valleys' air darkening far off, for some 0.1 ms; rays between peaks at a pixel, a sum of their own at half size, smoothed over frames, some 0.5 to 1 ms at 2560 x 1440.
- Cost, 2560 x 1440, world 3000 with the switch: 16 steps in place of 8, 0.02 ms (3 km: sky 3.41 ms either way); the picture made from the ground up and read by every land pass, 300 m up, land 7.77 ms (7.41 without the switch, all of its parts).
- Figures with the switch, world 3000: from 3 km near level at 14 h 107.6 132.6 154.7 of 255 (107.2 132.3 154.6 before these); from 3,000 km at 14 h, the limb in view, 35.1 39.1 45.5 (35.0 39.1 45.4); from 400 km at 17 h, the limb in view, 41.4 49.4 64.7 (41.2 49.2 64.3); 3 of 255 at most anywhere. The pop flight with the switch (`--world=3000 --hour=14 --now=1765000000000`): over 300 km 9 frames with a single part (the floes' hole at 700 km), 300 m to 300 km none, under 300 m 116 frames, 552 parts (crowns flown through: 116 and 548 with B6 off, the same flight).

**The owner's eyes**: at steps 4 and 6 the pictures are made, the question put on the status page in `ask`, and the work goes on with phase 6 meanwhile. (The owner, 2026-12-20: no pictures or side-by-sides for them; so what changes the look from high up stayed behind `--high-look` and was said on the status page, not shown, till the owner made it the game's own, 2026-12-21.) What they want otherwise is mended when they have answered.

**On the status page** it is part of phase 5 (nine phases, nine chevrons): its steps there, after play's.

**Risks**: spreads of slopes that glitter (kept wide, and smoothed over time); more contrast that shows faults of the map hidden by the veil till now (likely: they go in the list, and the worst wait for erosion, part 08, 9); memory for the spreads (two numbers a cell: some MB).

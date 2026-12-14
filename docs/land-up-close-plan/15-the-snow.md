# 15. The snow: phase 6's design

Part of [the land up close plan](../LAND_UP_CLOSE_PLAN.md): phase 6's snow ([part 06](06-phases-4-to-8.md)) made buildable, 2026-12-13, from a
study of the science and of what games do. The rules and their figures: terrain [3.13](../terrain/3.13-snow.md) and
[3.14](../terrain/3.14-snow-on-things-avalanches-scree.md); the techniques: [render tricks, section 10](../render-tricks/02-snow.md). A design:
nothing is built.

**In short.** Snow becomes one closed-form year worked out in each pixel from the day and the place's own climate, then moved by a few terrain
terms the land already carries, each read as a shift of the local snow line. Phase 6's checks then hold by construction rather than by tuning:
a wind term antisymmetric across ridges keeps each ridge's total and sets the lee's share with one number a world; the same shifts put summer snow
in gullies, a lower line on shaded faces, and lines that tilt across ranges while staying level along them. The snow's edge is ragged because the
land is, so the noise that draws contour lines goes. Cornices, avalanche paths and scree are decided on the processor (salt 2090); footprints in a
small texture round the player.

## What there is today

- **A threshold read every frame**: the ice cover and the year-round line where the summer is under −1 °C, the season's snow where the season's
  warmth is under −1 °C, ±0.3 °C (glTrial.ts `coversHere`, `snowNow_`, `linesAt`). The summer is moved by where a spot lies and how its slope faces
  (cover.ts `shiftedBy`: +3 °C times the sine of the slope facing the equator).
- **Seven copies of that rule**, their constants repeated: the ground (glTrial.ts), the grass (turf.ts), things (thingsGlsl.ts, thingPlaces.ts),
  the globe (globeGlsl.ts `groundAt`), the planet viewer (system/season.ts `SNOW`), the rocks' viewer, the sound (hearing.ts, by its cover's season's
  look). No test compares the JS and GLSL figures.
- **No amount**: no snowfall, depth, building up or melt; dry worlds get snow by their temperature alone. `linesAt` and the globe ignore aspect; the
  globe has no seasonal snow; the snow's colour is fixed (`u_snow`); trees get none, only the painted canopy whitening ×0.55; the year-round line's
  edge is moved by noise of 260 and 120 m.
- **No wind by place in any shader**: climate.ts `windsAt` (the eased winds) has no GLSL twin, uniform, texture or test; phase 4 planned its twin.
- **What is there to build on**: the 70 m big forms' height and slope (`mesh`, terrain.ts `BIG_FORMS`), the tile's valley floor, ridge and hollow
  (`v_shape`), the land's lapse, the place's summer, half swing and rain (`own_`); salts 2090 to 2092 defined, unused.
- **What is full**: the land's atlases, G and the far shader's samplers (16 units). The budget: snow and scree 0.2 ms of the plan's 1.5
  ([part 03](03-the-design.md), "What it costs").
- **To check first** (read in the code, not run): on worlds without seasons `u_season` is held at 1, and `coversHere`'s season, the things'
  `warmNow` and glTrial.ts `seasonDrop` mirror it for the south, so the southern half seems to get its winter all year while `tonesNow` keeps both
  halves in summer (cover.ts `southLater` is 0 there); on worlds locked to their sun the day side may count as south. Whatever the new rule reads
  of the season must not inherit it.

## The design

1. **One closed-form year a pixel.** No stored state: the calendar sets the day ([part 03](03-the-design.md): no simulation).
   - The air through the year: T(t) = Tm + A·cos(2π(t − t_w)), Tm the place's mean at the pixel's height (its summer less its half swing, lapsed),
     A its half swing, t_w its warmest day with the calendar's lag.
   - Snowfall: the climate's yearly precipitation P (the climate's, **before** phase 4's shifts) spread over the year (or by its wet and dry
     seasons where climate.ts has them), times snow's share 1/(1 + e^((T − T₅₀)/w)), T₅₀ = 1.0 °C + 0.08·(88 − RH %) + 0.03·(100 − kPa), w 0.6–1.05
     °C (3.13). In closed form: the days colder than T₅₀ come from an arccosine, as below, the logistic's width folded in by evaluating that count
     at T₅₀ ± w and blending; a proposal, held to a day-by-day sum by a test.
   - Melt: the positive degree-days of the cosine between two days, Tm·Δφ + A·(sin φ₂ − sin φ₁) over the interval clamped to where T > 1 °C
     (φ = ±arccos(−Tm/A)), times 1.2 mm a degree-day, plus 0.23·(1 − α)·G mm a day with G the season's sunlight on the slope (3.13). Where the air
     is dry and thin, the sun's energy over 2.84 MJ/kg instead: sublimation.
   - The snow's water now: what fell less what melted since the first snowy day of the cold season, never under 0; where a year's snowfall beats
     a year's melt, the remainder lies all year: the snow line falls out of the same sums.
   - Depth: the water over a density relaxing from some 70 kg/m³ (120 at 0 °C) towards 300 then 450 with the pack's age; white from some 40 mm
     of water (15 cm); albedo from 0.85–0.9 fresh to some 0.5 old and wet over some 22 days, new snow resetting it.
   - The weather's own snowfalls (weather.ts) ride on top as a short layer melting by the same factors: "gathers and goes gradually, by the heat
     it gets" (LOOK_RULES). Its age drives the albedo, the glints and the footsteps.
   - Cost: a handful of transcendentals. Cheapest: the local snow line and how fast the snow's water grows above it worked out per vertex; per
     pixel only the pixel's height against that line, moved by its own offsets.

2. **Every terrain term a shift of the snow line.** Each multiplies snowfall; near the line a multiplier m moves it by its change to the
   equilibrium's warmth over the lapse (3.13: m = 0.5 some +350–420 m, m = 2 some −600–710 m, m = 3 some −1,100–1,300 m).
   - **Wind**: m = 1 − 2a·Ŝ − 2b·Ĉ, Ŝ the 70 m slope dotted with the cold season's storm wind, Ĉ the pixel's height less the 70 m height (a
     high-pass at the crest band's scale) with the tile's ridge and valley at the massif's; a = (r − 1)/(r + 1), r each world's (1.6 by default,
     1.1 to 2.7 by how steady its storms' way is), b 0.5–1, m held at 0 or over; then each world's loss (0–10 % medium ridges, 10–20 % high, 20–40 %
     plateaus). Needs the storm wind by place: `windsAt`'s GLSL twin, with its test (the pairs of part 03), r and the loss in the block every shader
     reads or uniforms, never in a shader's text.
   - **Hollows**: snowfall ×2 to 4 where fed: lee hollows (`v_shape`'s hollow), gullies and couloirs, the feet of walls steeper than 60°, avalanche
     deposits (item 6). Summer snow below the region's line comes from this alone.
   - **Aspect**: the melt's sunlight term by the day's geometry (east keeping snow longer than west), or half of `SHIFTS.sunWarm`; never its full
     3 °C (3.13: too strong for snow). `linesAt` and the globe take it too.
   - **Steep rock**: the season's pack whole to 40°, none at 60°; above, ledge snow only, from the rock's triplanar height; warm fresh snow holds
     steeper (to 75° at −5 °C) and sluffs within two or three days to the foot. Replaces `linesAt`'s 900 m × steepness.
   - **The edge**: a height blend against the ground's own height, its band widened with the pixel; at most a low bias of a few tens of metres; no
     thresholded noise (render tricks 10: why it draws contour lines). `linesAt`'s 260 and 120 m noise goes.

3. **One shared rule in place of the seven.** One module and its GLSL (say snow.ts, `SNOW_GLSL`), its constants one TypeScript object written
   into the GLSL as `APRON` is; each world's values in the shaders' shared block. Read by the ground and the far land, the grass (blades sinking by
   the depth, hidden past some 0.3 m), things and their places, the globe (with its seasonal snow), the planet viewer, the rocks' viewer, and the
   sound. Checked: the closed form against a day-by-day sum on the processor; the JS against the GLSL at the shots' places (scripts/bench/gpucheck.ps1,
   Vitest having no WebGL); seasonless worlds the same all year, north and south.

4. **Snowfall needs water.** No precipitation, no snow, however cold: dry worlds get frost and bare ground; hyper-arid ranges keep no seasonal
   snow even high up; cold dry thin air loses snow to sublimation, its extent set by its snowfall. Humidity and pressure move T₅₀.

5. **Snow on trees and things.**
   - The crowns' load as a state of the weather, one uniform a region, kept on the beat: loading towards L\* after each fall, held in calm cold,
     dropped after some 3 hours of thaw or in winds over 9 m/s (3.14). Crowns whitened as one mass by their proxy normal against up times the load;
     impostors the same from their baked normals; the painted woods by the same load (the ×0.55 goes). Bare broadleaves: a line on thick limbs,
     every twig only in wet snow near 0 °C. A few falling particles when a crown lets go.
   - Under woods: the ground's snow × 0.5–0.7 in cold continental climates, near 1 in mild wet ones; melting first under trees where the winter
     averages over −1 °C; wells near the eye only (perhaps stamped into the footprint texture round each trunk in reach).
   - Things: the up mask from their own normal, height-blended; the depth read at their foot; a buried rim; a plant or block shows until the snow
     is as deep as it is tall; tall shrubs lie down. Rime and hoar: rare, by the weather.

6. **Avalanche paths, cornices and scree on the processor** (salt 2090; avalanche.ts ⇔ its GLSL, as part 03 pairs them).
   - Release: slopes of 30–60° at a fixed scale (28° in snowy climates), weighted to peak at 38–40°; none rougher than the season's snow buries, on
     gully floors or crests; patches of 500 m² or more, above the tree line or in forest gaps wider than 15 m; lee and shaded aspects favoured by
     the same wind and sun terms.
   - Paths down the steepest descent, merging into gullies; β found, the end at α = 0.96β − 1.4°, ± 2.3° by seed; forest corridors only for 300 m
     of drop or more, the rest short sluffs; at most some 1.5 large paths a km of valley wall. Their plants step with how often they run (grass and
     shrubs, then pioneer broadleaves, poles, mature forest beyond a sharp trimline), read by `woodsAt`, the trees' rule (treePlaces.ts and its
     GLSL) and `thingsOf`. Deposits: concave tongues breaking to 14° at 90 % of their length, biggest blocks last; their snow ×2–4, a dirty cone in
     each gully mouth into summer. Paths stay a function of the land, never a stored list: phase 7 recuts it.
   - Cornices: lip meshes on convex edges with a lee over 25°, the storm wind within 45° of square to the edge, a fetch upwind, storms of one to two
     times the drift threshold and not routinely over 25–30 m/s; 1–3 m early in winter, up to 5–8 m on long plateau rims by midwinter; broken
     blocks on the slope below in late spring.
   - Scree: talus at 35–38° by rock under rock steeper than 40°, sorted fine to coarse where the bedrock breaks small, unsorted where it breaks in
     metre blocks (part 14's kinds), gentler and cleaner where avalanches sweep it; pale and sharp where fed, dark with lichen where old. Rocks
     placed on the processor; the pixel tinted by the nearest piece.

7. **Footprints near the player**: a 512² texture over some 32–64 m, scrolled toroidally, stamped by blending, filled again on the game clock;
   a normal and a packed tint within some 30 m, parallax of at most 8 steps within some 10 m. Sinking 0.7–0.9 of the fresh layer, at most 40–60 cm,
   near none on crust, postholing in wet spring afternoons (GROUNDS.md's flat 20 cm goes); walking slowed 2.5, 3.3, 4.1 times at 15, 25, 35 cm.

8. **Footsteps and the place's sound**: hearing.ts reads the shared rule's depth, age and warmth. Today's thresholds stay (packing from −5 °C,
   creaking wholly by −14 °C: within the sources); fresh powder muffled even in hard frost, old packed snow creaking, crust cracking. Fresh snow
   softens the place through its own acoustics (lib/ambience/engine.ts): reflections above 500 Hz drop, far sounds lose some 4–7 dB at 1–4 kHz,
   coming back as it hardens.

9. **Its look**: albedo no brighter than some 0.8; the real sky's shade as drawn, a warm bounce on faces turned down; a sky tint where it is thin;
   sparse glints fixed in the world; sastrugi on worlds whose storms reach 20 m/s; drift tails behind the gate, the DHD and boulders.

## What it costs (guesses, to be timed on the owner's card)

Coverage and season 0.05–0.08 ms; wind and hollows, edge, steep rock, shading, sastrugi some 0.01 each; glints 0.01–0.02; footprints 0.02–0.03;
paths and scree 0.01–0.02; cornices under 0.01: some 0.13–0.2 ms. Glints and parallax go first if the card disagrees. No new texture unit, no
full-screen pass; trees within their own shaders.

## Checked

- At equal heights, the lee's snow against the windward's near each world's r: 1.6 on the mean, within 1.1 to 2.7.
- Snow summed over a ridge flat ground's less its loss: at most 10 % on medium ridges.
- The snow line level along a range's axis (some 1 m a km), rising 7–25 m a km into its dry side, 70–320 m lower on shaded faces.
- The cover some 10 days longer per 100 m of height, read off the closed form by a test.
- Summer patches only in hollows, gullies, couloirs, wall feet and avalanche cones.
- Paths at most some 1.5 a km of valley wall, only where release, drop and tree line allow; the closed form against a day-by-day sum; JS
  against GLSL on the card; footsteps; seasonless worlds the same all year; the shots, magnified (no contour lines); each term timed against its
  share of the 0.2 ms.

## What the study corrects in the plan

- **"Lee slopes some twice the windward's"**: the measured ratio is 1.6 on the mean (1.1 to 2.7); twice is a world whose storms come one way.
  The check is a ratio per world.
- **"The snow line level along a range"**: along its axis only; across it, the line rises into the dry side.
- **Phase 4's moisture shifts must not dry snowfall**: floors a third wetter, ridges a quarter drier, sunny 30° slopes a fifth drier are for the
  plants; on snowfall they would break the ridge's total and charge the sunny side twice. Snow reads the climate's precipitation before them.
- **Phase 4's aspect warming is too strong for snow**: its 3 °C × sine of the slope parts opposite faces by 460–545 m at 30°, against the measured
  70–320 m: half of it, or the melt's sunlight term.
- Avalanches start at 30–60°, most often near 39°, not only on 30 to 45° slopes.

## Still open

- How big cornices grow on Alpine-sized ridges: no source; Svalbard's figures only.
- Tree wells' profiles: only one end-of-melt figure (18 % under one spruce).
- The real cost a pixel on the owner's card, and how much register pressure snow adds to the land's large program.
- Where a footprint texture fits with every sampler taken: one more layer of the ground's 512² RGBA8 array, if kept by blending alone; to confirm.
- Whether one 70 m curvature scale catches the 20–50 m crest band; Sx if lee slopes behind higher ridges are missed.
- The storm wind by place in the shaders (`windsAt`'s twin), and how steady each world's storms are (its r).
- The middle steps of a path's plants, and paths' widths: unmeasured.
- The seasonless south (above): a bug or not, to settle before building.

Waits on: D3, D5, and the owner's OK for phase 6.

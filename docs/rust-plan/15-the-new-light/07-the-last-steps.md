# 15, part 07. What the last steps came to

A part of [15, the new light](../15-the-new-light.md): what [part 05](05-what-each-step-came-to.md) is to the steps before, from L4a on: the air's shade, the open gate by day on the owner's word, what the whole costs.

## L4a. Shade in the air between peaks

Built on 2026-12-25 ([the land's shadow](../../../rust/docs/systems/the-lands-shadow.md), "The far air's own"), with the switch on, in flight alone.

- **A second picture of the land's shade**, 2,048 points a side, wider and coarser than the ground's (100 to 1,000 km), of the pieces that are there, by the star; drawn again as one goes, as the sun turns, as pieces come.
- **Each step of the far air's sum** loses the star's own light by as much as the land shades of it, asked at four places along the step (at one for a far tree). What the air scatters a second time stays: a valley's
  air is never black.
- **What it does** (2.5 km over the mountains of view 8, the sun lower and lower): nothing by day; 0.2 of 255 on the mean and 11 at the most two hours before the night; 1.3 and 17 as its last
  light is on the peaks; nothing once it has set for all the air in sight. The valleys go dark and blue under the ridges' haze, softly, by the valleys' own shapes.
- **How high over the ground it is asked** was chosen of three by picture: the far air's table has a row each 800 m, and a pixel of the land lies between two. Asked as high as the upper one, the shade of a valley was
  all but lost; at its own height, the lower one is under the ground and shades it by day; half a row up keeps two thirds of it.
- **None with the sun high** (it goes from 20 degrees up to 45): hills shade little air by then, and the table's ways, some 4 degrees apart, run into the hill beside what they are for, whose inside is all shade.
- **What it costs** (2560 x 1440, the card's time, L3c against this, standing still): 11.85 and 11.88 ms in view 8, 5.90 and 5.88 from 400 km, 9.37 and 9.47 over far trees, 9.59 and 9.58 at the last light: nothing one can
  tell from the noise. Its picture drawn again as one flies was not timed apart.
- **What a fresh reading found**, mended: the pieces made last stayed as they were half come, for as long as one hovered; back in a world left, its air could be all shade for a moment; drawn four times a second in fast
  flight for pieces it does not hold; drawn for nothing where there is no air; a test that no longer compiled.
- **Held by a test**: once nothing is owed, all its pieces are in their own shape, it is not drawn again while nothing moves, and a scene that had none is given it at once.


## The open gate by day

The owner, 2026-12-25, of L2c's gate, with a clip of the show (SG-1 9.03; kept in their references, `clips/gate-opening-by-day_gate.mkv` and three of its frames, for the light and not the colour): "Gate's chevrons and event horizon itself looks too dim during the day (it should clearly emit light and be stronger than this)"; then "Don't touch the
color of the event horizon itself tho".

- **What was wrong**: by day each lamp was drawn by the little it casts (their dimming of 2026-12-20), so the pool was lit water, a dull blue with grey glints; and that went against [LOOK_RULES](../../LOOK_RULES.md):
  it gives off its own light, never lit from outside.
- **Now** (`draw/shaders/glows.wgsl`): as bright as it is painted, by night as before; twice that by day (`BY_DAY_`); nothing from outside on it. The same for the kawoosh, the chevrons, the DHD's keys and dome. What
  they cast on the land is not touched.
- **Twice, by their clip**: its sand in the sun is as bright as Chulak's (0.098 of the screen's light and 0.097), so the pools can be held side by side, from the middle to the rim:

  | | Middle | | | Rim |
  |---|---|---|---|---|
  | The show | 0.50 | 0.38 | 0.23 | 0.09 |
  | L2c's | 0.16 | 0.09 | 0.03 | 0.02 |
  | Today's | 0.56 | 0.30 | 0.11 | 0.05 |
  | Twice, as built | 0.65 | 0.41 | 0.19 | 0.09 |

- **Its colour**: the eye's curve pales what is bright (twice the light alone moved the blue by 4 of a hundred), so what is made stronger is the light the screen gives, its red, green and blue in the painting's own
  proportions: within 1.2 of a hundred of today's, ring by ring (L2c's were off by up to 6). Held by a test, with its strength (`desk/tests/light.rs`).
- **The owner's word on it, 2026-12-25**: "Those versions are much better I like it a lot, so stay on that line". `BY_DAY_` and the painting are the reference from then on. ("If you think you can improve it more do it, but it's the right direction".) Tried
  the same day, to come nearer the clip's flatter pool: what is dark 2.6 to 3 times, what is brightest 1 to 1.2. The middle came down from 0.64 to 0.61 alone, and the rim lost its deep blue: left as it was.
- **No shadow on it** (the owner, 2026-12-25: "it is emitting light, can't be shadowed"): L2c's took the sun's light, so the ring's shadow fell on it. Its shader asks for no sun, no sky and no shade now, and a test
  holds that it never does again, nor the kawoosh's (`draw/src/glow.rs`).
- **No sun shines through it**, in either light: seen in an open copy at 8 h on Chulak, the sun behind the gate made a white ball over its water, and its second sun a red one. Two causes. How much of the sun is seen was
  counted before that water was drawn, and another sun's was held by nothing at all, not by a hill: all the suns are counted now, once the water's place is there (`draw/src/sunseen.rs`). And the sun's rays, spread from what is
  bright round it in the view (`Shafts.pool`: the water's middle, m), took the water's white glints for a bright sky: none come from its disc now (`offPool_`, `draw/shaders/shafts.wgsl`). (A first mend, of the water's cover, did nothing: its test passed with
  the fault put back, and it is out.) The burst of the kawoosh itself still hides none.


## The northern lights

The owner, 2026-12-25, of their pictures: "Aurora borealis can be bumped visually and follow their colors, on your screen it looks too faint and not pretty enough". This takes the place of the plan's "aurora at its true
amount".

- **What was wrong**: they were drawn as bright as they are, a few hundredths of what a screen shows, then greyed with the whole sky by the eye's night sight.
- **Their strength**: twelve times what they are at first; the owner, the same day, of its pictures: "They're a bit too strong now I think, and also they should light up their ground". Seven times then, and thirteen since their curtains are summed as they are (below), which is as bright in the picture
  (`STRONGER`, `world/src/sky/northern.rs`, one number for them and their light on the land), held under `RICHEST_` (`draw/shaders/northern.wgsl`) so that a strong one keeps its colour, laid after the night sight. Their colours are still their world's gases' (`rules/src/light/aurora.rs`).
- **Their light on the land** (too strong, the owner on 2026-12-26: "this is too strong and looks bad"; done otherwise since, `CAST`, `COLOURS` and this `RICHEST` gone: [part 08](08-the-nights-light.md)): it was told as weak as it is, by the gate's own place for the whole planet, and greyed by the night sight. Now it is worked out under the middle of their ring, every two seconds, and falls on each
  pixel of the land by how far under the ring it stands (`northernOn_`, `world/rules/northernOn.wgsl`; `share`, the same for what stands by the eye), from the ground or from orbit alike; as the sky's light: no sharp shadow, for they
  are half a sky wide. As true as they are shown it was not to be seen: `CAST` times that, held under `RICHEST` (four strengths looked at side by side, from the ground and from 300 km up; at more, the land glares from orbit). The eye sees its colours by it (`COLOURS`), and is not closed by it, or the stars would go out. Thick cloud keeps `CLOUDED` of it.
- **Their curtains, sharp and at less cost** (`draw/shaders/made/pass_aurora.wgsl`): in steps as wide as a curtain, each with its light, their feet were shelves and their rays a smear. Steps cut in five mended half of it for
  more than twice the cost, and the owner's card felt it ("Your current new northern lights test is putting my GPU to hard times lol"). Now the way of the look is gone along in long steps, and only where it goes through a curtain
  is that one's light worked out, once, times how much of the way is within it (`through_`). At 2560 × 1440, the card at rest between frames, three views: **6.8, 4.8 and 4.4 ms**, against 8.7, 6.8 and 9.0 as they were and 20.9,
  12.6 and 14.2 cut in five. As bright from the ground as before; from 300 km up a quarter less, for the wide steps had counted a curtain seen from above too much.
- **Not touched**: where and when there are any.

## Bands in the soft skies

The owner, the same day: "some faint banding on in the skies, is it fixable?" Standing still there is none to measure (0.03 of a step of the screen; 0.3 with no noise at all). Today's end put its noise in before the frames were
averaged, which wipes it out as one looks round; what is shown takes it at the very end now (`pass/smooth.wgsl`), as the new light's does (`tone`).

## The woods in wet ground

The owner, 2026-12-25: "the wet ground reflects a bit the sky but ignores completely the trees, making it look weird", then "Build step one" ([reflections](../../render-tricks/15-reflections.md)). With the switch off too.

- **What it does**: where crowns close over wet ground it gives back their own colour in the light they have, and of the sky no more than their gaps let through (`woodsMirrored_`, `world/rules/made/crowns.wgsl`; the crowns' colour round the eye: `world/src/moment/woods.rs`). In the open, the sky alone, as before.
- **Its one number**: no lower than 20 degrees up, rough as such ground is. At 13 a slope with a few trees went black at dusk; held to dense woods alone, the jungle's ground was blue again.
- **Seen**: the jungle by world 3000's gate at 10 h and 14 h, a wood at 15 h, a slope with few trees by day and at dusk, before and now.
- **Its cost, found and taken out** (2560 x 1440): by the gate 0.7 ms a frame, in a wood 0.4, in the jungle nothing that shows. All of it was one value, the ground's light from below, worked out at the shader's start and held on the card until the crowns' light asked for it; read where the eye is (`u_groundLight`), it takes nothing that can be measured, and its pictures differ from the ones before no more than two of the same build do. To know for the next shader: what looks like many sums may be one value held long; leave out one word at a time (`tools/today/tries.mjs`).
- **Not begun**: trunks, the gate and the jumper in their place (step two), and still water (step three): on the owner's word. (Their colours alone, on all that shines: the next section.)

## What else shines: the sky and the trees in it

The owner, 2026-12-25: "Is there any other surfaces that could use the new reflections? I was thinking stuff like jumper's windshield, water, ice etc"; shown the list, "Yes, step one". So the rule alone, no shape of anything:

- **What gives back**: clear ice, wet ground, the jumper's glass and paint, the gate's and the DHD's metal. All read one text, `world/rules/mirrored.wgsl`: the sky in the way they look, through the place's fog; round the jumper, the gate and its DHD the trees of the wood they stand in. All water as before.
- **Left alone**: the windshield from the pilot's seat (the owner, 2026-12-22: the view through it "should be identical to external view"); the event horizon ("Don't touch the color of the event horizon itself").
- **Water as it is now gets no more work** (the owner, 2026-12-25: "don't bother too much with water, as we'll fully rework it later anyway, you can turn of reflections if it's too costly for our current water"). The trees on its shores, looked for along the way from each pixel, cost 2.2 ms of a frame before a river: taken out; it keeps the sky it had. A salt flat's film and a bog's pools too are as they were: with the sky low over the land in them, a pale line ran along a river's wooded bank. Whoever reworks the water: the look was right, the looking for them was dear.
- **Done**, 2026-12-25. Seen before and after, and in an open copy: the gate's and the DHD's rims less blue in a wood, the jumper's back taking the trees' colour at dusk; the pilot is still seen through the windshield, and the view from the seat is as it was (`through_the_windshield_the_land_is_as_outside`).
- **What it costs**, the card's time for the land a frame, 2560 x 1440, alone, before and after: the gate 11.15 and 11.20 ms, the jumper from behind 11.32 and 11.43, clear ice near 13.88 and 14.02.
- Real shapes (the walk over the screen's depth) wait for the owner's word.

## What the whole of it costs

Measured on 2026-12-25, last thing, with all its steps in and the wet ground's mend, the switch off and on (2560 x 1440, the card's time a frame, ms, standing still):

| View | Off | On | |
|---|---|---|---|
| 1 the gate | 10.89 | 11.21 | +0.33 |
| 3 dusk | 11.60 | 12.25 | +0.65 |
| 5 the kawoosh | 12.43 | 12.99 | +0.56 |
| 6 the open gate | 13.83 | 13.94 | +0.12 |
| 7 a wood | 7.99 | 8.43 | +0.45 |
| 8 mountains, a low sun | 11.06 | 12.06 | +1.00 |
| 9 from 400 km | 5.70 | 5.97 | +0.27 |
| 11 the cabin by night | 9.11 | 9.54 | +0.42 |
| 12 under the sea | 18.99 | 19.42 | +0.42 |
| 18 the last light | 9.59 | 9.86 | +0.27 |

Where the sun is in the view it is dearest: its light spread (0.3), the pass that tones asking for it (0.2 more), the glow (0.16 to 0.34 under water), the scene drawn into floats (0.1 to 0.4).

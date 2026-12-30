# The water, 4: the design

Part of [the water made anew](../28-water.md). What is proposed, as rules with their figures; the steps that build it are [part 5](05-the-steps.md). **[C]** read in the code; **[W]** a page read ([part 2](02-what-real-water-does.md)); **[sum]** worked out here; **[M]** from memory or my judgement: where a figure is [M], the step that uses it sets it by pictures.

**Since 2026-12-30, [part 7](07-real-waves-and-simulated-water.md) says how the waves are made (1 below: its sizes give way, its laws stay) and what is simulated near one (3 and 4 below then hold past some 130 m).**

## In short

Four things, in this order of need:

1. **One set of waves, told once** (`sea.wgsl`), which gives its slopes as today and, new, its heights, where it folds into white, and the same on the processor. By its world's wind, pull and air, and by how much room the wind has.
2. **Near the eye the water is drawn apart from its bed.** The land is drawn as its bed, as it already is for an eye under water; the water's top is told in a small picture of its own; a pass after the scene's light lays the water over what is behind it. From that alone come the bed seen through and bent, legs and stones under the top, a true waterline, mirrors of what stands by calm water, and all that touches the water.
3. **Far off nothing changes**: the level sheet with its slopes and its colour by depth, as today, into which 2 fades where a pixel grows wider than some 0.25 m.
4. **The sea's top is moved, near the eye, by its own waves**: a mesh in rings.

Nothing in it needs an artist's hand or a download, and the browser's version has it whole.

## 1. The waves

| | Rule | From |
|---|---|---|
| **Sizes** | Today's seventeen from 90 m down, and four longer for a swell: 127, 180, 255, 360 m (the square of 2,048 m and its 600 s hold whole numbers of each, as `the_waves_told_are_those_of_their_rule` asks) | [C]; a swell's lengths [W] |
| **Speed** | `sqrt(g k)` by the world's own pull, where the table has 9.81 | [W] |
| **The longest a wind raises** | `8.3 × U² / g` m (today's `0.85 × U²` on the Earth), no more than its room allows: `0.013 × (g F / U²)^(2/3) × U² / g` for a wind with F metres of water behind it | The first [C], Pierson and Moskowitz's [M]; the second from the Shore Protection Manual's `g T / U = 0.286 (g F / U²)^(1/3)` [M]: 7 m on a lake of 5 km at 8 m/s, 0.5 m on a pond of 100 m [sum] |
| **Slopes** | As today: Cox and Munk's spread by the wind, shared evenly between the sizes | [C] |
| **Heights**, new | Each wave as high as its slope over its wave number; the whole scaled so that four times the heights' spread is `0.21 × U² / g`, or with little room `0.0016 × (g F / U²)^(1/2) × U² / g`: 2.1 m at 10 m/s on the open sea, 0.3 m on that lake, 4 cm on that pond | Unscaled, ours come to 3.4 m at 10 m/s [sum]; the two laws [M], which give 1.9 m for [W]'s 1.5 m at 139 km |
| **Crests pinched** | Each point moved towards its crest by its wave's height times `Q`, the sum of `Q × slope` kept under 0.8 so that no crest loops | GPU Gems 1 [part 3](03-how-others-do-it.md) |
| **Where it folds** | `fold = Q × sum of (slope × cos(phase))`, the very terms `wavesAt` adds up: white where it passes a mark. The mark is set so that the white's share of the sea is `3.84e-6 × U^3.41`: none under 3.4 m/s, 0.5 % at 8, 4 % at 15, 22 % at 25 | The share [M: Monahan and O'Muircheartaigh 1980], which gives the weather plan's own 4 % at 15; the first white at 3.4 m/s [W] |
| **White that lingers** | The same sum 2 and 5 s earlier, fainter: a patch left behind each breaking crest. From 14 m/s streaks along the wind, 5 to 50 m apart, straight | Foam lasts seconds [W]; streaks [W: 1 to 300 m; the Beaufort table for 14 m/s] |
| **Swell** | On a sea over 500 km across: the wind sea of its world's windiest belt, a third as high, 10 to 14 s, from that belt's side; long even crests, in groups of twenty. None on a lake | [W] for what a swell is; the third and the 500 km [M] |
| **Air** | The wind pushes as the air's weight times its speed squared: the wind used is `U × sqrt(air's weight / 1.2 kg/m³)`. No air, no waves | [M] |
| **On the processor** | The same heights from the same table (`world/src/moment/`), for what floats, wades or lands, and for the sound: a test holds the two to each other at a hundred places | The game's rule: one land on both |

## 2. Near the eye: the bed, the top, the pass

- **Where**: wherever a pixel of water is under 0.2 m wide, fading out to 0.3 m (some 250 to 375 m off in the game's view, 60 degrees tall on 1,440 lines [sum]). Past it, today's sheet. In the band between, the water's pass gives more and more of today's colour by depth and less of what is behind, so no line shows.
- **The bed** is the land drawn lowered by the depth it keeps (`drowned`, `bedUnder`: what `Under::wet` turns on for the whole view today), with its own ground and things on it.
- **The top** is drawn into a picture of its own, the size of the screen: how far off it is, and its kind (sea, lake, river, with the river's run). The land's pieces that hold water are drawn there a second time at their water's height: their points know it. Nothing of it is drawn where no water is in view near.
- **The pass** (in the frame's list after the scene's light, before `smooth`): for each pixel whose top lies before what is behind it:

| | Rule | From |
|---|---|---|
| **The way through** | From the top to what is behind, along the view: the true length in water | |
| **Bent** | What is behind is read a little aside, by the surface's lean times the depth, at most 0.3 m of bed; read again unbent where that lands on something before the water | Catlike Coding, GPU Gems 2 [part 3](03-how-others-do-it.md) |
| **Colours lost** | By that length, each colour at `seaDepth.wgsl`'s own rate, and the water's own colour added: the same law as far off, so the two agree | [C] |
| **The waterline** | Water thinner than 3 cm fades out; where it meets a thing, a rim of light a hand wide, tilted by the thing's own ripples (below) | [M] |
| **What it gives back** | `seaWaved`'s, as today; in calm water, what the walk finds (below) | [C] |

- **A mirror in a calm.** Where the slopes' spread is under 0.004 (a wind under 0.2 m/s) the pass walks the screen's depth along the bounce, 12 steps, and gives back what it meets: the far bank, its trees, the gate, the jumper, the hills. Each ripple wider than a pixel bends the bounce, so the picture breaks as a real one does; from 0.004 to 0.02 (3.3 m/s) less and less of it is given, then none. Where the walk finds nothing: the sky that way, the wood's own rule under trees (`woodsMirrored_`), and the land's skyline that way, dark under it. (The look rule: "a mirror only in a dead calm"; the Beaufort table [W]; [reflections](../../render-tricks/15-reflections.md), 23.4 to 23.6)
- **Light on the bed.** The bed's own light, where it lies under water less than 12 m deep, is multiplied by `1 / (1 - depth × bend)`, held between 0.5 and 3: `bend` is the sum of the waves' `slope × k` there, of the five sizes that gather light at that depth (`0.2 × λ² / H`), softened by the star's width. It moves with the waves, since it is the waves. ([sum], part 2)

## 3. Where it meets the land

All of it from the depth, which the pass has at each pixel, and from the swell and the wind sea of 1. No shore is placed.

| | Rule | From |
|---|---|---|
| **A wave feels the bed** from a depth of half its length: it slows to `sqrt(g h)`, so its crests close up and turn to lie along the shore, and it rises as `h^-1/4` | [W] |
| **Its phase near the shore** | By the time it still needs to reach the shore, `2 × sqrt(h / g) / s`, s the beach's slope over some 100 m: the depth and the slope taken from the land four times coarser than the wave is long, never from the ground's own bumps | [sum]. **The risk of the whole plan**: lines along the depth are the owner's no-go if they wiggle. Real breakers are long and nearly straight; ours must be, or the step is not merged |
| **It breaks** where it is 0.8 of the depth high: a 1 m swell of 8 s in some 1.5 m of water, 15 to 150 m off a beach of 6 to 0.6 degrees | [W-, M]; [sum] |
| **How** | By `ξ = s / sqrt(H / L)`: under 0.5 a white roller that slides in with its foam trailing, most beaches; to 3.3 a steeper front and a burst of white; over 3.3, on rock and shingle, no breaker: the water heaves up the rock and falls back white | [W] |
| **Each crest is a piece** | 20 to 100 m long, by the wave set's own groups, never a line all along the coast | [M]; groups [W] |
| **Inside the breakers** | White water thinning to the beach; each wave as high as 0.6 of its depth | [M] |
| **The run up the beach** | The top rises and falls by `ξ × H` at the water's edge with each wave, and by half as much with each group of them: 0.5 m for that swell on a beach of 3 degrees, 10 m of sand [sum]. The waterline is where top and bed meet, so it follows the beach's true shape | Hunt's rule [M] |
| **Left behind** | A thin line of foam at the highest run; the sand wet and dark up to it, drying up the beach: told to [the ground](../20-the-ground.md) as wet, which it knows how to draw | Foam gathers on the shore [W] |
| **A lake's shore** | The same with its own small waves: lapping, no breaker under 0.2 m | [The sound](../21-the-sound/09-what-was-built.md) laps the same way |
| **Ice's edge** | No surf where floes lie: the swell dies in the first 100 m of them | [M]; the ice itself is [4.9](../../terrain/4.9-sea-ice.md)'s |

## 4. What touches it, under it, tides, other worlds

- **What touches it** is told one by one, eight at most near the eye (one's legs, others', a jumper): each a place, a speed and a width. A pixel within reach adds their ripples to its lean: rings a hand to 0.3 m wide round what stands in it; behind what moves, a V of 39 degrees, its waves `2π v² / g` long, lasting some 10 s. Rain: rings by the weather's rain, so many a square metre, each some 0.3 m wide for a second. A jumper going in or out: a ring of white and a column of spray. Never rings painted on top: slopes, which tilt the glints. (A wake [W]; the gate's own rule in [LOOK_RULES](../../LOOK_RULES.md): "not fake ripples on top")
- **From under**: the top is the same top seen from below. Inside the round window (97 degrees) the sky, torn at its rim by the slopes; outside it the bed's dim picture. Shafts of light along the star's way, by the waves' own gathering (the bed's rule above, read along the view, 8 steps, under water only). Haze by the water's kind: one sees 40 m in a clear warm sea, 15 in a cold green one, 3 in a river, under 1 in a glacier's milk. (The window [W]; the sights [M] but for the clear sea's [W-])
- **Tides**: the sea's level rises and falls by `0.5 m × the world's tides × its coast's share` (`tides_of`, `COAST_TIDES`: 0.15 to 0.85 m either way on a world like the Earth), twice in each turn of its greatest raiser round its sky. Only the water's height moves: the land between the marks must be shore, not meadow, which is the land's to say. ([C]; the Earth's open coasts some 1 m in all [W])
- **Other worlds**: pull and air are in 1. Our worlds have no sea but water today (none found in `rules/src`): the water's colours and losses are one card of numbers, so another liquid is another card.
- **Swimming** is put off by the owner. This leaves ready for it: the top's height at any place on the processor, the eye under a moving top, and the bed seen from both sides.

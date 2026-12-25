# Reflections at a low cost

Part of [docs/RENDER_TRICKS.md](../RENDER_TRICKS.md); section 23. Researched 2026-12-25, asked for by the owner: "how we could add in reflection that'd be cheap?
For example, right now the wet ground reflects a bit the sky but ignores completely the trees, making it look weird." For the Rust game: 2560 x 1440 on an
RTX 4060 Ti, 60 frames a second, no hardware ray tracing, also in a browser; painterly: a soft smear, the right colour in the right place.

How sure: a letter in brackets is a source at the end; **[s]** worked out here (a sum, not a source); **[us]** read in our code; **[c]** common knowledge;
**[p]** a proposal or a guess, to be tried. Nothing here was tried in the game.

## 23.1 The answer in short

1. **First, a rule and no picture: under trees, wet ground gives back the trees' colour, not the sky's.** Our game already knows at each point how thick the
   wood is, how much sky shows through it at each slant (`woodGaps`), and the crowns' colour and light. Wet ground asks none of it. Almost free [p], never flickers,
   has no edges. It mends most of what looks weird.
2. **Then, a short walk over the screen's depth for the wet points alone**: a few steps along the bounce, reading the frame before. It puts each trunk's
   smear, the gate and the jumper in their right place. 0.2 to 0.5 ms guessed [p]; to be timed. Where it finds nothing, the rule of 1.
3. **Not now**: a picture all round the eye (wrong for a wood, 23.5), a second drawing upside down (a lake at most, 23.6).

The two go together: every source that ships the walk says it can't stand alone [W, L, PP]. For us the rule is what it falls back on.

## 23.2 What is wrong today [us]

- `wetShine` (`rust/world/rules/sea.wgsl`) gives back `ambient`: **one colour for the whole sky**, not the sky in the bounce's direction. (The sea does better:
  `seaWaved` reads the sky's picture that way.)
- The share given back is about right: at 8 m, 18 % by ours, 20 % by the sum below for soaked ground; at 30 m, 40 % against 30 %, a little too much.
- It is dimmed by `canopy_`, but `canopy_` is the woods' colour painted **where trees are no longer drawn**. Under trees that stand, it is 0. There
  only a 28 % dimming at most is left (`sky *= 1 - 0.28 wood`). So a wet path in a deep wood shines like a wet path in a field.
- What it should be, by the game's own rule: with 70 % of the ground under crowns, looking up at 17 degrees, `woodGaps(0.7, 0.3, 0.95)` leaves **3 % of the sky** [s].
  The other 97 % is trunks and leaves, far darker and green or brown.

## 23.3 What a wet ground's reflection looks like

A mirror gives a sharp picture. Rough wet ground gives a **streak**: stretched up and down, narrow from side to side, longer the farther one looks; near one's feet
it is round and faint. On a large smooth puddle it is sharp and not stretched, at any angle [LA]. Everything is reflected, not only lamps, and in colour, at night too [LA].
Water gives back 2 % looking straight down and nearly all of it at a grazing angle [LA].

Worked out for level ground, the eye at 1.7 m, by the usual rule for rough surfaces (GGX, water's 2 %) [s]. "Soaked" is our `wetShine` at its closest (0.12),
"damp" at its broadest (0.30):

| Ground at | Seen, down | A mirror looks up | Soaked: most of it comes from | From side to side | Longer than wide | Given back, soaked / damp |
|---|---|---|---|---|---|---|
| 2 m | 40° | 40° | 24 to 50° up | ± 8° | 1.5 times | 3 % / 2 % |
| 4 m | 23° | 23° | 12 to 31° | ± 4° | 2 | 9 / 5 |
| 8 m | 12° | 12° | 7 to 23° | ± 2.6° | 3 | 20 / 9 |
| 15 m | 6° | 6° | 6 to 22° | ± 2° | 4 | 26 / 11 |
| 30 m | 3° | 3° | 6 to 22° | ± 2° | 5 | 30 / 13 |

What follows for us:

- **A blurred, stretched, few-sample reflection is right, not a cheat.** Two or three bounces one above the other are enough; none are needed from side to side.
- **Far off, rough ground looks higher than a mirror would**: about 12° up where a mirror looks 3°. So the walk aims at the middle of the streak, not
  at the mirror's direction [s].
- **Near the feet it hardly matters** (3 %): just where the screen has nothing to offer (23.4). Good luck, and the reason cheap ways work.
- **The smear begins sharp where a thing touches the ground** and softens with height: the blur grows with the way gone from the wet point to what it meets [c].
- **A puddle is its own case**: smooth, so nearly a mirror; the same walk with one bounce, its small waves moving it.

## 23.4 The walk over the screen's depth

From the wet point, along the bounce, step by step over the depth of what is drawn; where the ray goes behind something, take the colour there.

**What it cost others.** The last column is what those figures would be at 2560 x 1440 on our card, every pixel shining: the low end if the card's sums hold it back, the high end if
its memory does [s]. A wide guess, no more. Wet ground covers a part of the screen, so ours is less.

| Who | How | Cost, card, size | Ours, whole screen |
|---|---|---|---|
| McGuire and Mara [M] | 25 steps a pixel, full size | under 1 ms, GeForce Titan, 1920 x 1080 | 0.4 to 1.8 ms |
| Assassin's Creed 4 [A] | Half size; finds where it matters, walks there alone, blurs by gloss | Xbox One: about 1 ms on average, 2 at worst; the walk itself 0.29 | not given (size not said) |
| The Surge [SU] | Tiles picked first, every other pixel, blurred copies of the frame before, smoothed over frames | 1.39 ms, Xbox One, 1280 x 720; the walk 0.21, the blurred copies 0.43 | 0.3 to 1.3 |
| Frostbite [F] | Half size, a ray a pixel at random within the roughness, four neighbours shared | 2.19 ms, PlayStation 4, 1600 x 900; the mixing 0.8 | 0.5 to 3.4 |
| By a pyramid of depth [PP] | Big steps where nothing is near | 3.2 ms + 0.35 to make it, GTX 1070, 3840 x 2160; a plain walk at low quality 0.95; step by step 20.6 | 0.5 to 1.4 |

In all of them **the walk is the small part; the blur and the mixing cost more**. AMD's own page gives no time [AMD].

**The cheapest that fits us** [p]:

- **Inside the pass that colours the land**, no pass of its own: it already reads the depth (`Res::Depth`), and gate, jumper, stones, grass and trees are in it by then. Only wet points
  walk, only where more than some 3 % is given back, and it fades out far off.
- **8 to 12 steps**, short near the point and longer after, begun at a place that changes by pixel and by frame; the smoothing of edges over frames averages it.
  No pyramid: it pays for long, sharp reflections; ours are soft and near.
- **The colour from the frame before** (`Res::History`), read at a **quarter of its size**: a small copy, blurred as it shrinks. Assassin's Creed 4 blurs as it shrinks too [W], The Surge
  and Unity's walk read a blurred copy of the frame before [SU, U]. The softness is had once for all points, and a single bright leaf can't flicker.
- **The sum behind the guess**: a third of the screen wet, every pixel of it, 10 steps, is 12 million steps; McGuire's Titan did 52 million in under 1 ms. So some 0.2 ms for the
  steps, and as much again for the small copy and the rest.

**What is on the screen to be found** (the game's own view, 60° tall on a wide screen) [s]:

- For anything far: the share found is 54 % with the view level but 10° down, 20 % at 20° down, **nothing at 30° down** (soaked ground, the whole view's wet ground together).
  With the view level, 84 %.
- Things near do better, for the ray meets them low. Looking straight at a puddle 5 m off: a tree 3 or 10 m past it is found (met 1 m and 3.4 m up), one 30 m past is not (10 m up, over the view).
  From 8 m off on, all of them are.
- So **trunks are found, tree tops seldom**. Trunks have an exact place one would miss; the tops are a mass whose colour is enough, and the rule gives it.

**How the edges are hidden**: the share of what was found fades to nothing near the screen's sides and top, and near the last step; the rest is the fall-back [L, W, c]. Where the ray goes behind
something and comes out again, nobody knows what is there: say "not found" past a set thickness. No thickness at all is quicker but draws long false streaks [M].
Holes are filled from their neighbours at a small weight, never zero (Assassin's Creed 4: 0.3) [W].

## 23.5 What stands in when the screen has nothing

| Way | Who | Its cost | For a wood |
|---|---|---|---|
| **The wood as a rule**: so much sky through the crowns at that slant, the rest their colour | Nobody found saying so; the game's own `woodGaps` and `crownLight` [us, p] | A few sums a wet point | **Best first step**: right on the whole everywhere, off screen too; no single trunk in its place |
| Less sky, nothing put in its place | An old engine's manual warns of sky seen in a reflection where a roof covers it [ST] | Nothing | Stops the shine; the ground then looks dry or black where it should be green |
| A small picture all round the eye | GTA V: six faces of 128 x 128, every frame, some 30 draws a face, only land, sky and some buildings, far low shapes; no cars, no people [G] | Not given; few pixels, the drawing lists are what costs | **Poor**: seen from the eye, so a tree 3 m behind a puddle 8 m off shows in the wrong place. Good for the jumper's and the gate's metal |
| Pictures kept at many places | Ghost of Tsushima, relit as the sky changes [T] | Baked ahead | Not for worlds made from a seed |
| A skyline: how high things stand each way, and their colour | Nobody found using it for reflections. Ours exists for hiding (512 ways, `sim/src/skyline.rs`), but takes everything as low as it may be; the woods' true heights are in `desk/src/crests.rs`, by squares of 22 m | A row of 512 points a frame, one read a wet point [p] | The same wrong place near; right for what is far: **the edge of a wood seen over a wet field**. A third step, if missed |

**The rule in full** [p]: at the wet point, `cover` is how thick the wood is there (`stood_ * crownsC_`) and `up` the slant of the middle of the streak (the table of 23.3).
`open = woodGaps(cover, up, 0.95)`; given back is `open` x the sky **in that direction** (the picture the sea reads) + `(1 - open)` x the crowns' colour in their light, darker low down where trunks
and shade are. A steep bank or the walls of a valley, the same way by the land's own shade.

- **Its fault**: the wood is known where the point is, not where the bounce goes. In the middle of a path under trees `cover` may be low while trees stand all round. Take the wood's cover
  over some 20 to 30 m, not at the point (the squares of the crests, or the wood's smooth measure before its gaps are cut).
- **The star's glint** needs nothing new: it is held by the shade already (`open_`).

## 23.6 A lake and the sea

- **Drawing the world a second time, upside down**: exact, off screen too. Unreal says to count on half the frame; in its two examples it added 23 ms (a wide land, a strong PC) and
  1.7 ms (small simple ruins) [E]. A smaller picture saves little where corners and lists are the cost [E]. GTA V's is 240 x 120, yet some 650 draws [G]. **For us, no**: our woods are nearly
  all of the frame, and lakes lie at many heights.
- **Throwing the screen's points across the water** (each point above the water is written where its mirror falls, the nearest to the water wins): Ghost Recon Wildlands, **0.3 to 0.4 ms on consoles at
  a quarter size** [GR]; 0.95 ms at 3840 x 2160 whole on a GTX 1070 [PP]. One flat level at a time, mirrors only, no roughness [PP]. The writing that keeps the
  nearest is allowed in a browser (`atomicMax`) [c]. Good for one large calm lake.
- **The same walk as for wet ground** [p]: over a lake one looks far and level, just where the walk finds the most (84 %), and the far shore is on the screen. One bounce, moved by the water's
  waves, more steps (some 24, longer). Far Cry 5 took this road: its rivers slope, so a mirror's plane would not do [FC]. **Begin here; the thrown points only if a calm lake shows holes.**
- **The sea**: its waves break any picture; the sky by direction, as now, and the walk near a shore.

## 23.7 What goes wrong, and what is done

| Fault | What is done |
|---|---|
| Grain that boils as one moves | The blurred small copy; two or three bounces, not one at random over the whole streak; the colour found held under a ceiling so that a bright leaf or the star can't sparkle; the walk's start moved by an even pattern (blue noise), not by chance [F, c] |
| Leaves in the wind | The frame before has them a hair aside: hidden by the blur. The smoothing over frames must not hold the ground's old colour: it is kept within what its neighbours show, as ours does already for edges [us]; to be looked at in a gale |
| Reflections that vanish at the screen's edge as one looks down | Fade, and a fall-back of **the same brightness**: that is why the rule is made first. The eye sees a jump in light, not a change of picture [W, p] |
| The player's own body | One's legs in a puddle at one's feet are right. A hand, a weapon or the cockpit's frame near the eye must not be met: left out by the thickness, and by leaving out what is under 1 m from the eye [p] |
| The ground meeting itself | On bumpy ground the first step lands on the point it left: skip it, and refuse what faces the same way as the ray [GD] |
| Light in the wrong numbers | The frame before must be read **as light**. With the new light on, it is kept so; with it off, it holds the screen's numbers, to be turned back first (`reflects`) [us] |
| Its own shine seen in the shine | The frame before has the wet ground's reflection in it: a few hundredths, it dies out by itself [c] |

## 23.8 In what order, and what to look at [p]

1. **The rule**, and the sky by direction in `wetShine`. Look at: a wet path in a deep wood, its edge, a field beside it; noon, dusk, night. Nothing should shine under the trees but where the sky shows.
2. **The walk** for wet ground, behind a switch, timed alone in the wood's view. Look at: a trunk behind a wet hollow at 5 and 15 m; the gate over a wet place, its horizon lit at night
   (**the strongest picture this gives**: a blue streak toward the player); then turning, walking, looking down.
3. **The same for puddles, lakes, rivers.**
4. Only if missed: the wood's edge by a skyline; a small picture all round for the metal of the jumper and the gate.

By the Graphics setting: Low, the rule alone; the walk from Medium, its steps by the level.

## Sources

Read 2026-12-25. **[LA]** Lagarde, "Observe rainy world" (seblagarde.wordpress.com, 2012). **[M]** McGuire, "Screen Space Ray Tracing" (casual-effects.blogspot.com, 2014).
**[W]** Wronski, "The future of screenspace reflections" and "GDC follow-up: Screenspace reflections filtering and up-sampling" (bartwronski.com, 2014). **[A]** Wronski, "Assassin's Creed 4: road to next-gen graphics"
(GDC 2014, the slides; their table's rows are paired with their times by us). **[SU]** "Screen Space Reflections in The Surge" (slides, slideshare.net; the times by a summary of the page).
**[F]** Stachowiak, "Stochastic Screen-Space Reflections" (Frostbite, SIGGRAPH 2015, slides). **[PP]** Cichocki, "Optimized pixel-projected reflections for planar reflectors" (SIGGRAPH 2017, with notes).
**[GR]** Génin, "Screen Space Planar Reflections in Ghost Recon Wildlands" (remi-genin.github.io). **[G]** Courrèges, "GTA V: Graphics Study" (adriancourreges.com, 2015).
**[E]** Epic, "Planar Reflections" (dev.epicgames.com). **[U]** Unity, "Screen Space Reflection" (High Definition pipeline 17). **[AMD]** "Stochastic Screen-Space Reflections" (gpuopen.com, a part of the page).
**[L]** "How (Most) Reflections In Games Work" (larstofus.com, 2024). **[GD]** Godot, change 66756 (github.com).

Told by a search only, the page not opened: **[T]** Patry, Ghost of Tsushima (SIGGRAPH 2021); **[FC]** Far Cry 5's open world (SIGGRAPH 2018, too large to read); **[ST]** Stingray's manual on reflections.
Refused: Guerrilla's page on Killzone Shadow Fall, a study of The Witcher 3, Unreal's on its sky light, Skyrim's community shaders. **Not found**: any game telling how its wet ground reflects a wood, nor what a small
picture all round the eye costs in milliseconds.

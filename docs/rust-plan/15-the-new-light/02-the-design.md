# 15, part 02. The design

A part of [15, the new light](../15-the-new-light.md). What is built, and why so; the order it is built in is [part 03](03-the-steps.md). The
techniques and their sources: [RENDER_TRICKS, sections 15 and 16](../../RENDER_TRICKS.md). Nothing here is built; a figure not measured says so. Held against the code again on
2026-12-24, at L1; what L2a needs, by file and function: [part 04](04-what-l2a-needs.md).

## Six rules

1. **Everything drawn writes light**, in the eye's own units (what the game already works out before each `asSeen`), into one picture of 16-bit floats.
2. **Everything mixed is mixed in light**: a fade, a pane, a glare, the frame before.
3. **One pass tones**: the curve, the screen's encoding, the noise. Today's own function, moved there, not changed. **The night's blue-grey stays in each program** (settled at L2a, 2026-12-24): it is a light for a
   light, not a tone, and a program alone knows how much more light a lamp-lit pixel truly holds than it is told (`lampSeen_`, ticket 139); laid once at the end, what a flashlight shows would go grey.
4. **One function says what light comes in**; each material answers it in its own way. No material reads a light's number by itself.
5. **What glows has a true amount of light**, the same number that lights the ground round it. Nothing is added after the curve.
6. What already holds, holds: light only from real sources and no rule for the night; no world's own number in a shader's text; what is not seen is
   not drawn; the gate's lights as dim as the owner set them; D3D12 and Vulkan alike.

## The switch

- **`desk --new-light`**, off until the owner's yes, as the look from high up was ([part 11](../11-planets-from-space.md)); then the game's own, with
  `--old-light` the way back for a while; then the old way is taken out (step L5).
- **One number in the block every shader reads** (`fr.u_light.x`: 0 today's, 1 the new; `.y` is left free for the suns, which come after it): a program that ends differently in the two ends with both,
  chosen by it. No program is compiled twice, no world's number enters a text.
- **One list of passes with two ends**: up to `through` the passes are the same; from `smooth` on, each end has its own, run by the switch (a pass
  already runs `Always`, `Climbing` or `Shown`: two kinds more). It can turn while the game runs: which passes run is asked each frame. The pictures are the same in both.
- **The scene's picture is 16-bit floats in both.** With the switch off it holds the screen's numbers exactly as now, each program ending with today's
  own lines: the default game is today's to within one step of 255 (nothing is rounded to 8 bits before the smoothing any more), and stays so at every
  step. With it on, the same picture holds light. This is what "today's look kept meanwhile" rests on; what it costs is the first thing measured.
- **Until a program has its own step**, with the switch on it writes `lightOf` of today's colour: nearly right, never black, and plainly a stand-in. The way back the smoothing has
  for the sea is not good enough for it (47 of 255 off at worst): a true one, 1.6 at worst by day, is written down in [part 04](04-what-l2a-needs.md), 5.

## The frame with the switch on

| Pass | What changes |
|---|---|
| air … sky | The same passes and programs; each ends in light. The aurora over the land is added (one, one: a second program for `over`, since a blend belongs to its program and no number chooses it) |
| through | The jumper's glass and glows, light already, laid over before the curve; the gate's sheet and kawoosh by their share as now, `lightOf` until L2c |
| **smooth** | In light: reads the scene, the depth, the kept picture **times this frame's exposure over the last one's**; writes `Smoothed` alone. Its sum: below |
| **glow** (new, 4 to 6 small passes) | `Smoothed` halved again and again, then brought back up: the eye's glare for every source. From a quarter of the size if half is too dear |
| rays | Reads `Smoothed` in place of the shown picture; finds the light by its amount, the same test without the curve: between about 0.93 and 2.42 of the eye's unit, which is what today's 0.8 and 0.96 of white are through it |
| **tone** (in the place of `shafts`) | One triangle over the view: `Smoothed` + the glow's share + the rays + the sun's own glare (its sum as today, since its disc is past what a float holds); under water, each colour lost with depth, here and exactly; then today's curve; then today's noise; into `View`, 8 bits |
| hud, keep, show | As now. The HUD, the menus and the trip through the gate stay painted, after the curve: a display's brightness follows the eye as a real one's dimmer does, and nothing of the world is in the trip |

The count of passes over the whole picture stays the same: `tone` takes `shafts`'s place, and `smooth` no longer writes two pictures.

## The eye and the curve: kept

- **The curve is the game's own, unchanged** (why: [section 15.2](../../render-tricks/07-light-in-true-amounts.md): it keeps a bright colour's strength
  longer than any published one; no other comes within 19 of 255 of it on greys). It becomes two functions, the curve and the screen's encoding, so
  that a screen of another kind needs only the second.
- **The metering stays on the processor**, from the light itself. It is told of the lamps near (from the lamps' own list, below): a torch in a cave.
- **A ceiling**: what a program writes is held under 60,000 and over 0, in the one function they all end with. A 16-bit float tops at 65,504.
- **A place for the eye's own white** (three numbers before the curve, all 1 now): what [the suns](../14-finishing-the-game.md) will need under a
  red or a blue star. Not used by this plan.

## The smoothing, in light

The same pass, its sums in another space. Three candidates, the choice by measure ([section 15.4](../../render-tricks/07-light-in-true-amounts.md)):

- **Through today's own numbers**: each of the nine samples through 1 − e^−x and a square root, the box and the clip there, the result brought back.
  Today's edges to within a few steps; nine exponentials a pixel.
- **By a root** (found at L2a, and what it uses): each colour x as the root of x / (1 + x), and back: a root and a division a sample, no exponential. That same edge: 150 for 151; over 100,000 pairs of colours,
  3.5 of 255 from today's edge on the mean, for 10 by weight.
- **By weight**: each sample × 1 / (1 + its largest colour), and back. Cheapest; edges between today's and plain light's (a pixel half 2 and half
  0.05: 175 of 255 for today's 151); thin twigs before a bright sky lose a little weight.

In all: the kept picture corrected by the exposure, so nothing trails when the eye opens; the kept picture begun anew when the switch is turned. What is
seen through goes on being smoothed with the rest. DLSS, when its day comes ([part 09](../09-edges-and-crash-reports.md), 4), takes this pass's place
and is given exactly what it reads: light, depth, motion, the jitter, the exposure's number.

## What glows

| Thing | Today | With the switch on |
|---|---|---|
| A chevron, a DHD key | Lit as stone; a glow added after the curve | Lit as it is; **its own light added before**, as it is painted, twice that by day (the owner, 2026-12-25) |
| The event horizon, its foam | Painted, × a gain | **Its glow, 300 cd/m² × the exposure, plus what it reflects of the sun and sky as water does**: bright to an eye open in the dark, a lit pool at noon. Glow alone would be a dim screen in sunlight (settled so by the owner: [the index](../15-the-new-light.md)). **Not so any more**: seen by day it was too dim for the owner (2026-12-25): its own light alone, as it is painted, twice that by day ([part 07](07-the-last-steps.md#the-open-gate-by-day)) |
| The kawoosh | Painted, into its own picture | The same rule |
| The jumper's nozzles, headlight, cabin lamps | **True amounts already** (20,000 cd/m² and less, × the exposure), toned one by one, then laid over | The same amounts, their curve and their blend no more the screen's: done as L2a turns them to light. Left for L2c: that what they cast is the same number |
| Stars, the aurora, lava, fires, the sun | Light already | Unchanged |
| The HUD, holograms, menus, the trip | Painted | Painted, after the curve |

One test holds it: what a lamp casts and what is drawn of it come from one number (`sim/src/gate_light.rs` and its like). The bloom then gives each of
them its halo, with no drawing of lights alone.

## One light

- **`falls(at, n)`**, a module of the game's own: the sun's light × its shadows (the two near pictures, the land's own, later the clouds' shade: the
  one seam the weather needs, [its part 07](../../rust-weather-plan/07-clouds-drawn.md)); the sky's from above; the ground's from below; the lamps', from
  their squares; the fires'. It is written as a loop over the bodies that light the place, however many, so that phase 8's suns are more of the same. **It gives each light's way, its colour and how
  open the place is to it, not one sum**: a crown, a wet stone, a hull ask where the light comes from. Today one light shines and the rest are folded into the sky's
  (`land_light`, `starLitAt`: [part 01](01-what-there-is.md)): at L3a the loop turns once, to the number; the suns' step 2 gives it more. It is the only text that reads `u_direct`, `u_ambient`,
  `u_groundLight`, the shadow pictures and the lamps' lists (23 files do today, and the processor for the DHD, the gate's lines and the jumper), but for two that light nothing: the sea's depth, in
  `tone`, by the day over it; and `sort`, which looks where the lamps reach. The texts it takes the place of are not alike ([part 01](01-what-there-is.md): how the land's shadow is read, the lava among the
  lamps): **it is told how to ask**, as each did, so that L3a stays to the number; that they all ask one way is L3b's, shown.
- **A thing is lit by where it is, never by the ground below it**: `falls` is asked at a place, in the air or out of it. Out of the air: the sun's own
  from there, no sky's, the planet's by how much of the view it fills, as the web game's `spaceLit` has it for the jumper (ticket 97 was this case:
  a ship black in space over the night side). The mend made for the ticket is on the processor (`space_lit`, `sim/src/aboard/lamps.rs`), which tells the jumper its
  light: `falls` reads what it tells; it is not written a second time.
- **Each material's answer keeps its own text**, moved, taking what `falls` gives: the land's bands, `litLight` and `crownLight`, `stone`, `person`,
  `paint_ship`, the gate's stone and patina. The painterly look is theirs and is not touched ([section 16.1](../../render-tricks/08-one-light-lamps-and-shade-in-the-air.md)).
- **First as today, gaps included**, to the number; then the gaps one at a time, each shown: shadows on the ship, its lamps on its pilot, the DHD lit
  as the gate ([part 03](../03-the-drawing.md) said so).
- The copies end here: of the lamps' two functions 21, of `landOpen` 15, of `stone` and `litLight` six each, of `litBy` five, of `litTree` two, of `asSeen` one.

## Lamps by squares of the screen and depth

- **Who**: every lamp of the place in one list (place, reach, colour, strength; a disc's or a patch's size), a few hundred at most. The limits of
  today (ten fires, eight lava lamps) end.
- **How**: each frame, on the processor, each lamp is given to the boxes it reaches: squares of the screen × slices of depth growing with distance,
  from half a metre to where no lamp shows; two lists in the frame's block (a box's first lamp and count; the lamps). A pixel reads its box's lamps
  alone; beyond the last slice, none. A first size to try: 24 × 14 × 16 boxes.
- **What `sort` already writes** (`Tiles`, `Drawn`, `Burning`; read on 2026-12-24): the land's squares of 8 × 8 pixels by their kind, and which volcanoes' fires reach each. Land alone, no slices
  of depth, nothing for trees or things: the lamps' boxes are lists of their own.
- **Built otherwise** (L3c, [part 05](05-what-each-step-came-to.md)): boxes of the ground the lamps light, not of the screen. What stands on the ground asks for its light at its corners, before a pixel is
  known; the reeds, the stones, the far things have no square of the screen then.
- Its worth is measured, not assumed: today's lists cost every lit pixel the whole list while the gate is on; the boxes cost one reading where no lamp is.

## Shade in the air between peaks

Two halves ([section 16.3](../../render-tricks/08-one-light-lamps-and-shade-in-the-air.md); [part 11](../11-planets-from-space.md), B3):

1. **The far air's own steps ask the land's shadow** (`landOpen`) for the sun's share of their light: valleys' air dark under lit ridges, a range's
   shade lying in the air behind it. In the far air's picture, summed **each frame in flight, never on foot** (there the land's air is a plain law of distance, and this changes nothing); no pass more.
   **The land's shadow is too short for it**: 40 km under 28 km up, while the far air's 64 distances go to some 410 km from the ground and 780 from 10 km up; from there the first 40 km are
   under one's feet, and what shades from farther toward a low sun is cut off too. So L4a makes a second, coarser one for the air alone (a guess: 1024² over 250 km, by the same code), and
   the map of the horizon stays the step after. What to mind there (read on 2026-12-24):
   - The air is lit by the star and by up to six more, each along its own way, and the land's shadow is aimed along one, the strongest's at the eye: **only that one's own share is cut**, and only its
     light scattered once, or a moon's shadow falls on the sun's light.
   - The sky's own tables must not ask it: they hold a stand-in that reads as all shade. `airPlaced_` (`fromHigh.wgsl`) tells them from the far air's picture, but not the dots, which sum their own air
     and leave it false; set there, it would change their haze too: a variable of its own.
   - `airLight` steps in the planet's frame, in its radii; `u_landSee` works from the eye, in the eye's ways, in metres: a turn and a scale a step.
   - The picture is made only while its light is over the eye's own level: from a height the sun still lights the air when it is some degrees under it, the best minutes there are. The second one goes by the
     land's level.
   - `Shade` (`world/src/pieces/shade.rs`, `draw/src/shade.rs`) has its size, its reach and its name as constants: they become what it is told. A stand-in is bound for the sky's tables, as `u_landMap`'s.
2. **Rays at a pixel**, at half size, some 16 steps through the same shadow picture with a noise, smoothed over frames, cutting the sun's share alone;
   run only when the sun stands low enough for a peak's shade to cross the view; added in `tone`.

**How much will show**: the planet has no haze for now (the owner, 2026-12-22, until the weather is worked on); clean air scatters little near, so half
1 will read from some tens of kilometres and half 2 faintly. Both are built for the air as it is; the haze, when it comes back, shows them fully.

## What it leaves ready

- **The suns** (phase 8): `falls` loops over them; the eye's white has its place; a disc past the ceiling keeps its own glare; the metering takes each.
- **The weather**: one seam for the clouds' shade; float pictures; one noise at the end, so soft skies no longer band.
- **DLSS**: the smoothing in light, before the effects, with the exposure's number.
- **HDR screens**: the curve and the encoding apart; only `tone` and `show` know the screen ([section 15.7](../../render-tricks/07-light-in-true-amounts.md)).

## What must hold, and what tells

- With the switch off, each view of step L1 within one step of 255 of its kept picture, at every step of the plan.
- No program but `tone` calls the curve or adds the noise, once the old way is out; until then, only inside the lines the switch chooses.
- No text but `falls` reads the lights' numbers, the shadow pictures or the lamps' lists.
- A ship in space over the night side is lit by its sun (view 10).
- What a lamp casts and what is drawn of it are one number.
- Nothing written into the scene is infinite or below 0.
- Read as text, as the game's other such tests are; each with its line in the system's page.

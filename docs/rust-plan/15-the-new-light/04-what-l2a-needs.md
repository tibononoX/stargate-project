# 15, part 04. What L2a needs, by file and function

A part of [15, the new light](../15-the-new-light.md), for whoever builds [L2a](03-the-steps.md): the scene in floats, the switch, the pass that tones. Written on 2026-12-24
at the end of L1, from the code of that day (six readers, two who checked them, the main points read again), **by reading alone: nothing of it is built or timed**. Paths are
from `rust/`. Lines move, so it goes by names.

## The idea that keeps it small

**Change what two functions give, not the 21 files that call them.** Nearly every program ends in `dithered(asSeen(light))`. With the switch on, `asSeen` gives its light back
untouched and `dithered` adds no noise and holds it under the ceiling: every program that only lights then ends in light with no line of its own touched. Today's curve goes on
under names of its own, for the few programs that mix after it and for the pass that tones.

In `world/rules/made/globe.wgsl`, by entries of `tools/today/lean.mjs`:

| Name | Switch off | Switch on |
|---|---|---|
| `curved(x)` (new), `encoded(t)` (new) | today's `asSeen` cut in two at `s1`: rods and curve; the screen's encoding | the same |
| `shown(x)` (new) | `encoded(curved(x))`, never switched | the same |
| `asSeen(x)` | `shown(x)` | `x` |
| `dithered(c)` | today's, **held between 0 and 1** (part 7) | `clamp(c, 0, 60000)`, no noise |

- `made/flora.wgsl` has a copy of each: `asSeen_ship` (called by `seen__ship` alone) and `dithered_2` (`pass_trees` alone): the same change, or a call to the first.
- `tone` is taken as a function's name (`world/rules/made/cover.wgsl`), `u_light` as a field in the gate's, the DHD's, the ship's and the trip's blocks: no clash, but a search mixes them.
- `modules.mjs` **cannot be run any more** (since 2026-12-23 it stops half way, its made files already deleted): a made text is changed by `lean.mjs` alone (`node tools/today/lean.mjs`,
  then count by a search what each entry changed: one that no longer fits is passed over in silence). `nearPacked.mjs` cuts at `  o = vec4f(dithered(c), 1.0);` and `salted`
  (`draw/src/programs.rs`) at `  return o;\n}`: keep both forms.

## 1. The switch and its number

- **`fr.u_light: vec2f`** in `Frame` (`world/rules/made/blocks.wgsl`), right after `u_auroraOn: vec2f`: 8 bytes lie unused there before `u_b`, so nothing after it moves and the block keeps its
  size. `.x`: 0 today's, 1 the new. `.y` stays free (the suns may want a switch of their own: part 02). An entry of `lean.mjs`, as `u_seaWaves` has; a comment beside it holds no ": ",
  which `world/tests/common/frame.rs` would count as a field.
- **The scene keeps it, not `Sky`**: a field of `Scene` (`draw/src/scene.rs`), since it also chooses the list's end. `Scene::told` (`draw/src/whole.rs`) writes it into both blocks, "fr" and `w.sky`,
  by its offset, right after `shafts::made_blind`, which is the model; `Scene::look` does it for the kept views. Written on the card alone, it never reaches the copies of the block others make
  (the sky's tables, the Ascended Editor's Texture Viewer, which draws `near_kept` with no pass that tones after it): they stay 0, as they must.
- **Carried by name to**: `Scene::made` (from `by`, for `new_beside`); `Scene::again` (a lost card), beside `marks`, `edges`, `hidden`; `Flown::over_to` (`desk/src/switching.rs`, after
  `look_from_high`); a world opened anew (`desk/src/open.rs`, `flown.rs`, `desk/src/views.rs` `opened`). `Smooth::as_with` runs after a scene beside is told, so it is not the way.
- **The option**: `--new-light` in `desk/src/told.rs`, as `--edges` (its help, its field, `Told::read`), set where `edges` is: `window.rs` twice, `shot.rs`, `main.rs`. (`--high-look`, the model named
  before, is now the default; its way back is `--old-look`.) Refused with `--before-air`, a measure of the old end.
- **Turned while the game runs: yes.** `Scene::passes` (`draw/src/frame.rs`) is asked each frame which passes run. `F1` and `F2` are free: beside `F7` in `Running::pressed` and `KEYS` (`window.rs`), and
  in `ui/src/dev.rs`; an open copy then turns it by the order `key F1`, with no order more. As it turns: every scene of `others.ahead` turned in the same beat; `scene.smoothing().anew()`
  (written, called by nobody yet); not before `Scene::lacks` says the other end's programs are there.

## 2. The scene's picture

`draw/src/pictures.rs`, `made`: `Res::Colour => one(F::Rgba16Float, 8)`. **Not the constant `COLOUR`**, which `View`, the trip and the Ascended Editor share. Every program's target follows by itself
(`programs.rs` `targets`). 14.7 MB more at 2560 × 1440, and as much for each scene drawn beside (three at most). Its fourth number, 0 to 255 told as a share (`swift.wgsl`: how fast what sways
goes; 254, what goes with the jumper), comes back exactly from 16 bits. To read it back for a test: `COPY_SRC`, and a reader of 8 bytes a pixel (`ask_layers_at` counts 4).

## 3. The list's second end

`draw/src/list.rs`: `When` has two kinds more, today's end and the new light's; `Scene::passes` keeps the one the switch says. `FRAME` stays one list (a test and the overview read it as text):

| Pass | Reads | Writes | Its programs |
|---|---|---|---|
| `smooth`, `rays`, `shafts` | as now | as now | today's end |
| `smoothLight` | `Colour`, `Depth`, `History` | `Smoothed` alone | the new one's |
| `raysLight` | `Smoothed` | `Shafts` | " |
| `tone` | `Smoothed`, `Shafts`, `Depth` (the sea) | `View`, begun anew | " |
| `hud`, `keep`, `show` | as now | as now | both |

- They need names of their own: a program takes its targets from the first pass that names it (`Order::draws`). Rows in `draw/shaders/programs.txt`, files under `draw/shaders/pass/`.
- `raysLight` is passed over with no sun near the view, as `rays` is (the arm `"rays" | "shafts" if !self.sun_laid`); **`tone` never is**, and belongs to no layer (`draw/src/layers.rs`): it lays the
  glare and the rays only when they are told.
- Nothing else of the list changes: pictures are kept for both ends, none shares memory today that would stop.

## 4. Each program's last line

| Programs | L2a, switch on |
|---|---|
| `trees`, `sown`, `afar`, `stones`, `sownFar`, `stoneFar`, `person`, `blades`, `cards` | Nothing to touch: one `asSeen` at the very end |
| The land and the open sea (`pass_colour`, `near_kept`, `open_sea`) | Nothing to touch. The fade between two airs (between 500 and 4,500 m up, `u_globe.x`) is then mixed in light at once: L2b's first item comes with it |
| `ship`, `shipGlass`, `shipGlow` | Nothing but `seen__ship`: their lamps are true amounts already (20,000 cd/m² for the headlight and the nozzles, 4,000 for a lit panel), only their curve and blend were the screen's. The glass's and the glows' item of L2b comes with it. Material 20 adds its pool after `paint_ship`: the pool needs the light's own form |
| `gate`, `dhd` | A glow added after the curve: `asSeen` becomes `shown` there, and `pass/gate.wgsl`, `pass/dhd.wgsl` give `lightOf` of it (L2c gives the glow its amount) |
| `sky` | On foot (`u_globe.x` 0 and `u_auroraOn.y` 0) one curve over one sum: light as it stands. Higher, `shown` as today and `lightOf` of the end, till L2b. **Its last screen, the glare's, cuts the sky at 1 even with no glare**: passed over with the switch on, kept with it off (the kept views lay their glare by it) |
| `others`, `over` | `shown` in place of `asSeen` (`others` first of all on what the other scene drew, which is light now), the whole then by `lightOf`. A blend cannot be chosen by a number: `over`'s stays a screen till L2b gives it a second program |
| `dots` | Its curve is at the corners, packed 0 to 4 in 10 bits: `lightOf` at the pixel (L2b moves the light) |
| `gateLines`, `sheet`, `lay` | Never light: `lightOf` in our wrappers. `sheet` and `lay` come multiplied by their cover: `lightOf(c / a) * a` |
| `near_packed`, `pass_near`, `ring_paint`, `pass_skyview`; what stands behind `u_skyHdr.x <= 0.5` | Never seen: leave them (`near_kept` is cut from the first two) |

## 5. The way back from the screen's numbers

The `lightOf` that `pass/smooth.wgsl` has for the sea is not today's curve undone: through it and back, a colour moves by 13 of 255 on the mean and 47 at worst (sums of 200,000 colours,
2026-12-24). A true one exists by day, since the brightest of the three has the same share in both halves of the curve:

- the encoding undone: with `u` the eighth root of the light, `c = 0.662 u⁴ + 0.684 u² − 0.324 u − 0.0225 u⁸` (`asSeen`'s own numbers): from `reflects(c)`, one step of Newton;
- `m = −log(1 − the largest)`, `k = 0.25 + 0.6 smoothstep(2, 14, m)`, `g = (1 − e^−m) / m`; each colour `x` solves `(1 − k) x g + k (1 − e^−x) = t`: two steps of Newton from `−log(1 − t)`.

Then 0.07 of 255 on the mean, 1.6 at worst. What it cannot undo is the night's blue-grey: a painted thing seen by an eye open so wide that one unit is under some 0.5 cd/m² loses colour (a chevron's
orange 255, 211, 61 comes out 255, 202, 134 at 0.1). Known and named: L2c ends it.

## 6. The three new passes

- **`smoothLight`**: `smoothed` of `pass/smooth.wgsl` with each reading weighted by 1 / (1 + its largest colour), the nine **and the kept picture's five** (their curve has negative
  parts), and back. The setting "in each frame alone" has thresholds in the screen's numbers (0.03, 0.125 of the most): judged on `shown` of its five. No water: that is `tone`'s. The kept
  picture's exposure is L2d's; until then what is kept trails for some 20 frames as the eye opens, said in the step's "done".
- **`raysLight`**: `pass/rays.wgsl` on `Smoothed`, bright between 0.93 and 2.42 of the eye's unit. That is today's test for a grey; a blue sky or a red sun crosses a little elsewhere.
- **`tone`**: `throughWater` first where the eye is under water (light in, light out; it needs `Depth`, `u_seaWaves` and the smoothing's `wide` and `up`); then `shown`; then, till L2b, **today's
  own screen** of the glare and the rays (`pass/shafts.wgsl`: the rays' colour, `Sky::shafts`, is a colour of the screen and no amount of light); then today's noise, under a name `dithered`'s
  switch does not reach; into `View`. The noise reads `gl_FragCoord`, which the pass has to set.

## 7. Switch off: what keeps it today's

An 8-bit picture cuts at 0 and 1 before and after each blend; a float one does neither, and keeps what is no number at all.

- `dithered` holds its answer between 0 and 1: sixteen programs at once.
- `gateLines`: `min(.., 1)` in its shader (its light has no top before its cover).
- `here` of `pass/smooth.wgsl` holds what it reads between 0 and 1: the ship's glows and pool, panes over panes.
- What is no number: the hold must stop it (`max(x, 0)` does on Direct3D), or the kept picture keeps nine tenths of it for ever.

## 8. What names every pass or program, and fails or goes stale

`draw/src/layers.rs` (`NONE`, a list of nine); `draw/src/list.rs`'s own tests; `desk/src/sight.rs` (`NOT_ON_THE_LAND`, and lines of `list.rs` read as text); `overview/src/view/runs.rs` (`PASSES`, a list of
19) with `overview/tests/shown/figures.rs`; `draw/src/programs.rs` `deep` and its test, for a second `over`; the made pages (`cargo run -p tools -- docs`: `frame.md`, `programs.md`), and
[the frame list's page](../../../rust/docs/systems/frame-list.md); a page or a test that says "no tone apart". New with it: a test that no text but `tone` and those of part 4's table calls `shown`; and
the line in the shaders' page: a new program ends in `dithered(asSeen(light))`.

## 9. How it is judged

- **Off**: `node tools/today/light.mjs take <folder>`, then `compare.mjs --sets <L1's> <folder>`: within 1 in every view, the views named by L1 as a little apart held to their own figure.
- **On**: the plan asked for the wood at noon and the land from high up within 2; neither can be. A wood is edges, and edges averaged in light move (an edge half 2 and half 0.05: 175 for
  151); from high up, the limb and the sky go through a screen. **Judged so**: with `--edges=off` (`smooth` gives each pixel back as it is), on foot, by day, no gate: the wood, the snow, the far
  trees' land within 2. Then with the edges, what moved is edges alone (the picture of the difference).
- **Time**: `--warm` first (every lit program's text changes, so all are compiled again), then `light.mjs time`: the float picture with the switch off against L1; on against off.
- **Nothing infinite, nothing below 0**: a test that reads `Colour` back (part 2) with the switch on: the sun in view, and an eye open for the night before a lamp. The sun's disc is some 800,000 before
  the air: without the ceiling it is no number in 16 bits.

## 10. Who else is in these files

By 2026-12-24: Game - Rust conversion (the grounds) in `near_kept`, `near_packed`, `pass_near`, `pass_colour`, `ring_paint`, `globe.wgsl`, `blocks.wgsl`, `pictures.rs`, `programs.rs`, `programs.txt`; World -
Plant generator in `stones/lit.wgsl`, `pass_specks`, `near_kept`, `scene.rs`. By this way L2a touches of those only a few lines of `globe.wgsl`, `blocks.wgsl`, `pictures.rs`, `programs.txt` and `scene.rs`.
Merge `rust-conversion` before it begins, and tell both.

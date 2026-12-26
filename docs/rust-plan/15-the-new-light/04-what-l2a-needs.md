# 15, part 04. What L2a needs, by file and function

A part of [15, the new light](../15-the-new-light.md), for whoever builds [L2a](03-the-steps.md): the scene in floats, the switch, the pass that tones. Written on 2026-12-24
at the end of L1, from the code of that day (six readers, two who checked them, one more who held this page against the code), **by reading and by sums alone: nothing of it is
built or timed**. Paths are from `rust/`. Lines move, so it goes by names.

## The idea that keeps it small

**Change what two functions give, not the 21 files that call them.** Nearly every program ends in `dithered(asSeen(light))`. With the switch on, `asSeen` gives its light back
untouched and `dithered` adds no noise and holds it under the ceiling: every program that only lights then ends in light with no line of its own touched. Today's curve goes on
under names of its own, for the few programs that mix after it and for the pass that tones.

In `world/rules/made/globe.wgsl`, by entries of `tools/today/lean.mjs`:

| Name | Switch off | Switch on |
|---|---|---|
| `rodded(x)`, `curved(x)`, `encoded(t)` (new) | today's `asSeen` cut in three: the night's blue-grey (up to `m`), the curve (up to `s1`), the screen's encoding | the same |
| `shown(x)` (new) | `encoded(curved(rodded(x)))`, never switched: today's `asSeen` | the same |
| `mixed(x)` (new), for the few that mix after it | `shown(x)` | `encoded(curved(x))`: no blue-grey, which `tone` lays, once. Laid twice, a grey of 0.3 at 0.1 cd/m² a unit is 126, 142, 167 for 127, 138, 156 (sums), and the sky would change at 500 m up |
| `asSeen(x)` | `shown(x)` | `x` |
| `dithered(c)` | today's, **held between 0 and 1** (part 7) | `clamp(c, 0, 60000)`, no noise |

- `made/flora.wgsl` has a copy of each: `asSeen_ship` (called by `seen__ship` alone) and `dithered_2` (`pass_trees` alone): the same change, or a call to the first.
- `tone` is taken as a function's name (`world/rules/made/cover.wgsl`), `u_light` as a field in the gate's, the DHD's, the ship's and the trip's blocks: no clash, but a search mixes them.
- `modules.mjs` **must not be run any more** (it deletes the made files before it writes them, and since 2026-12-23 it stops in between): a made text is changed by `lean.mjs` alone (`node tools/today/lean.mjs`,
  then count by a search what each entry changed: one that no longer fits is passed over in silence). `nearPacked.mjs` cuts at `  o = vec4f(dithered(c), 1.0);` and `salted`
  (`draw/src/programs.rs`) at `  return o;\n}`: keep both forms. (Since 2026-12-24 the other sessions change made texts by hand; `lean.mjs` run again passes over what no longer fits.)
- **The lamps by night, since 2026-12-24** (ticket 139): `asSeen`'s blue-grey goes by `dot(x, grey) * fr.u_adapted.y + lampSeen_`, a private number of the pixel's own that `lampsSeen` sets. `rodded`
  keeps it as it is with the switch off. **With it on, `tone` lays the blue-grey once for the whole picture and does not have that number**: what a lamp lights would go grey by night (at 66 lux, half
  of the way). **Settled, 2026-12-24: the blue-grey stays in each program.** With the switch on `asSeen(x)` is `rodded(x)`, a light for a light, and `tone` lays the curve and the encoding alone. So `mixed`, below, is not made: the few that mix after the curve call `shown`, today's whole `asSeen`, then the true way back, and come out as today to the number, the painted chevron's orange by night too (5's last lines). Views 5 and 15
  show it, and a look at the flashlight by night, which no view has.

## 1. The switch and its number

- **`fr.u_light: vec2f`** in `Frame` (`world/rules/made/blocks.wgsl`), right after `u_auroraOn: vec2f`: 8 bytes lie unused there before `u_b`, so nothing after it moves and the block keeps its
  size. `.x`: 0 today's, 1 the new. `.y` stays free (the suns may want a switch of their own: part 02). An entry of `lean.mjs`, as `u_seaWaves` has; a comment beside it holds no ": ",
  which `world/tests/common/frame.rs` would count as a field.
- **The scene keeps it, not `Sky`**: a field of `Scene` (`draw/src/scene.rs`), since it also chooses the list's end. `Scene::told` (`draw/src/whole.rs`) writes it into both blocks, "fr" and `w.sky`,
  by its offset, right after `shafts::made_blind`, which is the model, and `Scene::look` for the kept views. **What sets it writes it too, at once**: `look` gives up at its first line when the
  eye and the size are the last ones, while `Scene::passes` has already turned to the other end: the curve would be laid twice. Written on the card alone, it never reaches the copies of the block others make
  (the sky's tables, the Ascended Editor's Texture Viewer, which draws `near_kept` with no pass that tones after it): they stay 0, as they must.
- **Carried by name to**: `Scene::made` (from `by`, for `new_beside`) and `Flown::over_to` (`desk/src/switching.rs`, after `look_from_high`): a world opened in place, one flown to, one
  reached by the gate and one made again all go through these two. **A lost card**: the game goes by `Running::again` (`desk/src/window.rs`) and `Flown::again`, which makes a plain
  `Scene::new` and carries nothing (not the edges either, today): set there, the old scene still in hand; `Scene::again` serves the kept views alone. `Smooth::as_with` runs after a scene
  beside is told, so it is not the way.
- **The option**: `--new-light` in `desk/src/told.rs`, as `--edges` (its help, its field, `Told::read`), set where `edges` is: `window.rs` twice, `shot.rs`, `main.rs`. (`--high-look`, the model named
  before, is now the default; its way back is `--old-look`.) Refused with `--before-air`, a measure of the old end, and with `--levels` (F4):
  its colours are the screen's, mixed in after `asSeen`.
- **Turned while the game runs: yes.** `Scene::passes` (`draw/src/frame.rs`) is asked each frame which passes run. `F1` and `F2` are free: beside `F7` in `Running::pressed` and `KEYS` (`window.rs`), and
  in `ui/src/dev.rs`; an open copy then turns it by the order `key F1`, with no order more. As it turns: every scene of `others.ahead` turned in the same beat; `scene.smoothing().anew()`
  (written, called by nobody yet); not before the other end's programs are there: `Scene::lacks` answers for the end the switch says now, so it needs the end as an argument. Turned sooner,
  nothing is drawn.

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
- `raysLight` is passed over with no sun near the view, as `rays` is (the arm `"rays" | "shafts" if !self.sun_laid`), and goes in its layer, "Sun in the eye" (`draw/src/layers.rs`); **`tone` never
  is**, and belongs to none: it lays the glare and the rays only when they are told, so that layer hidden must tell it so.
- Nothing else of the list changes: pictures are kept for both ends, none shares memory today that would stop.

## 4. Each program's last line

| Programs | L2a, switch on |
|---|---|
| `trees`, `sown`, `afar`, `stones`, `sownFar`, `stoneFar`, `person`, `blades`, `cards` | Nothing to touch: one `asSeen` at the very end |
| The land and the open sea (`pass_colour`, `near_kept`, `open_sea`) | Nothing to touch. The fade between two airs (between 500 and 4,500 m up, `u_globe.x`) is then mixed in light at once: L2b's first item comes with it |
| `ship`, `shipGlass`, `shipGlow` | Nothing but `seen__ship`: their lamps are true amounts already (20,000 cd/m² for the headlight and the nozzles, 4,000 for a lit panel), only their curve and blend were the screen's. The glass's and the glows' item of L2b comes with it. (Material 20, a pool of light on the ground, is no part of the Rust ship: leave it) |
| `gate`, `dhd` | A glow added after the curve: `asSeen` becomes `mixed` there, and `pass/gate.wgsl`, `pass/dhd.wgsl` give `lightOf` of it (L2c gives the glow its amount) |
| `sky` | On foot (`u_globe.x` 0 and `u_auroraOn.y` 0) one curve over one sum: light as it stands. Higher, `mixed` and `lightOf` of the end, till L2b, **`globeOver` with it** (`world/rules/made/globe.wgsl`: it calls `asSeen` itself, for a screen that needs 0 to 1). **Its last screen, the glare's, cuts the sky at 1 even with no glare**: passed over with the switch on, kept with it off (the kept views lay their glare by it: with the switch on they have none, since only `Scene::told` tells `tone`'s) |
| `others`, `over` | `mixed` in place of `asSeen` (`others` first of all on what the other scene drew, which is light now, and so seen by this world's eye, no more by its own), the whole then by `lightOf`. A blend cannot be chosen by a number: `over`'s stays a screen, one less the source, till L2b gives it a second program: **what it gives held at 1** (light passes 1 from 209 of 255 on, and would darken what is under it) |
| `dots` | Its curve is at the corners, packed 0 to 4 in 10 bits, its encoding at the pixel: there only the second half of `lightOf` is wanted, from the curve's own answer (L2b moves the light) |
| `gateLines`, `sheet`, `lay` | Never light: `lightOf` in our wrappers. `sheet` and `lay` come multiplied by their cover: `lightOf(c / a) * a`, and **nothing where the cover is 0**, as over most of `lay`'s square |
| `near_packed`, `pass_near`, `ring_paint`, `pass_skyview`; what stands behind `u_skyHdr.x <= 0.5` | Never seen: leave them (`near_kept` is cut from the first two) |

## 5. The way back from the screen's numbers

The `lightOf` that `pass/smooth.wgsl` has for the sea is not today's curve undone: through it and back, a colour moves by some 10 of 255 on the mean and 47 at worst (sums of 200,000
colours, 2026-12-24). A true one exists by day, since the brightest of the three has the same share in both halves of the curve:

- the encoding undone: with `u` the eighth root of the light, `c = 0.662 u⁴ + 0.684 u² − 0.324 u − 0.0225 u⁸` (`asSeen`'s own numbers): from `reflects(c)`, **`u` held at 0.5 or more** (the fit is
  flat under it: without that, a dark grey of 1 comes back as 18), two steps of Newton; the light held at 0.9999 at most (at 1 the next line is no number; white is then 9.2 units);
- `m = −log(1 − the largest)`, `k = 0.25 + 0.6 smoothstep(2, 14, m)`, `g = (1 − e^−m) / m`; each colour `x` solves `(1 − k) x g + k (1 − e^−x) = t`: two steps of Newton from `−log(1 − t)`.

Then 0.01 of 255 on the mean, 1.8 at worst, 0.1 in the dark. What is painted, no light (a chevron, a key, the horizon, the gate's lines), loses colour as `tone` lays the night's blue-grey over it, seen by an
eye open so wide that one unit is under some 0.5 cd/m²: a chevron's orange 255, 211, 61 comes out 255, 199, 133 at 0.1. Known and named: L2c ends it.

## 6. The three new passes

- **As built, 2026-12-24: not by weights, by a root.** What is smoothed and kept is `evened(x)`, each colour's root of x / (1 + x): an edge half 2 and half 0.05 comes out 150 of 255 for today's 151 (by weights 175), and what is
  kept can never pass 1. The rest of this line is the first idea.
- **`smoothLight`**: `smoothed` of `pass/smooth.wgsl` with each reading weighted by 1 / (1 + its largest colour), the nine **and the kept picture's five** (their curve has negative
  parts), and back. **What it reads of the scene is held at 60,000 again**: `dithered` holds what each program gives, not what a blend adds up, and a glow of the ship over its own nozzle may
  pass what 16 bits hold, for an eye open to some 0.2 cd/m² a unit. The setting "in each frame alone" has thresholds in the screen's numbers (0.03, 0.125 of the most): judged on `shown` of its five. No water: that is `tone`'s. The kept
  picture's exposure is L2d's; until then what is kept trails for some 20 frames as the eye opens, said in the step's "done".
- **`raysLight`**: `pass/rays.wgsl` on `Smoothed`, bright between 0.93 and 2.42 of the eye's unit. That is today's test for a grey; a blue sky or a red sun crosses a little elsewhere. `Smoothed` has
  no water in it, which `View` had: what it reads goes through `throughWater` first, or a bright sky throws rays under the sea.
- **`tone`**: `throughWater` first where the eye is under water (light in, light out; it needs `Depth`, `u_seaWaves` and the smoothing's `wide` and `up`); then `shown`; then, till L2b, **today's
  own screen** of the glare and the rays (`pass/shafts.wgsl`: the rays' colour, `Sky::shafts`, is a colour of the screen and no amount of light); then today's noise, under a name `dithered`'s
  switch does not reach; into `View`. The noise reads `gl_FragCoord`, which the pass has to set.

## 7. Switch off: what keeps it today's

An 8-bit picture cuts at 0 and 1 before and after each blend; a float one does neither, and keeps what is no number at all.

- `dithered` holds its answer between 0 and 1: sixteen programs at once.
- `gateLines`: `min(.., 1)` in its shader (its light has no top before its cover).
- `here` of `pass/smooth.wgsl` holds what it reads between 0 and 1: the ship's glows. **Panes over panes are not quite covered**: 8 bits cut after each blend, `here` after them all; a glint
  of the sun on a pane seen through a second one may be 23 of 255 lighter (sums). Each pane's own answer held to its cover mends it: `min(c, a)` where the glass is laid. View 11 tells.
- What is no number: the hold must stop it (`max(x, 0)` does on Direct3D), or the kept picture keeps nine tenths of it for ever.

## 8. What names every pass or program, and fails or goes stale

`draw/src/layers.rs` (`NONE`, a list of nine); `draw/src/list.rs`'s own tests; `desk/src/sight.rs` (`NOT_ON_THE_LAND`, and lines of `list.rs` read as text); `overview/src/view/runs.rs` (`PASSES`, a list of
19) with `overview/tests/shown/figures.rs`; `draw/src/programs.rs` `deep` and its test, for a second `over`; the made pages (`cargo run -p tools -- docs`: `frame.md`, `programs.md`), and
[the frame list's page](../../../rust/docs/systems/frame-list.md); a page or a test that says "no tone apart". New with it: a test that no text but `tone` and `smoothLight` calls `shown`, and none but those of part 4's table `mixed`; and
the line in the shaders' page: a new program ends in `dithered(asSeen(light))`.

## 9. How it is judged

- **Off**: `node tools/today/light.mjs take <folder>`, then `compare.mjs --sets <L1's> <folder>`: within 1 in every view, the views named by L1 as a little apart held to their own figure.
- **On**: the plan asked for the wood at noon and the land from high up within 2; neither can be. A wood is edges, and edges averaged in light move (an edge half 2 and half 0.05: 175 for
  151); from high up, the limb and the sky go through a screen. **Judged so**: with `--edges=off` (`smooth` gives each pixel back as it is), on foot, by day, no gate: the views `02-snow`, `07-wood` and
  `07-jungle` within 2 (both sides taken so: `light.mjs take <folder> 02-snow,07-wood,07-jungle --edges=off`). Then with the edges, what moved is edges alone (the picture of the difference).
- **Time**: `--warm` first (every lit program's text changes, so all are compiled again), then `light.mjs time`: the float picture with the switch off against L1; on against off.
- **Nothing infinite, nothing below 0**: a test that reads `Colour` back (part 2) with the switch on: the sun in view, and an eye open for the night before a lamp. The sun's disc is some 800,000 before
  the air: without the ceiling it is no number in 16 bits.

## 10. Who else is in these files

By 2026-12-24: Game - Rust conversion (the grounds) in `near_kept`, `near_packed`, `pass_near`, `pass_colour`, `ring_paint`, `globe.wgsl`, `blocks.wgsl`, `pictures.rs`, `programs.rs`, `programs.txt`; World -
Plant generator in `stones/lit.wgsl`, `pass_specks`, `near_kept`, `scene.rs`. By this way L2a touches of those only a few lines of `globe.wgsl`, `blocks.wgsl`, `pictures.rs`, `programs.txt` and `scene.rs`.
Merge `rust-conversion` before it begins, and tell both.

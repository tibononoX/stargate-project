# 12. The jumper's HUD, built into its glass

Part of [RUST_PLAN](../RUST_PLAN.md). The owner, 2026-12-21: "a better UI and a HUD better built into the Jumper itself"; the pick and its second round in
[jumper-plan/14-hud.md](../jumper-plan/14-hud.md) (its pictures `edge-*`); 2026-12-22, on the second round with the path's lines made flat: "Alright start building
it!". It is phase 8's HUD ([06](06-the-phases.md), row 8), which the plan had said would "stay as they are" until the owner reopened it. Hours are guesses.

## What there is

- **Today's** (WebGL): five panes on the dashboard before each pilot's seat (`jumperHud.ts`, `hudPicture.ts`, `glHudPane.ts`), the target marked on the glass as
  Elite's (`navMark.ts`, `glNavMark.ts`). The pick leaves them on purpose: the HUD moves onto the glass and its edge.
- **The Rust game**: the HUD of this plan, on the glass (`rust/docs/systems/the-jumpers-hud.md`), its phases built; what its last one still has to do: [part 7](12-the-jumpers-hud/07-the-polish.md).
  When this plan was written it had none, but what one is built on: the frame's passes after the smoothing (`draw/src/list.rs`), the cockpit drawn into the depth, the glass's outline
  (`forms::jumper::windshield::glass`), the eye from the seat (`desk/src/piloting.rs`), the flight's figures (`sim::ship::Body`, `sim::flying::Flying`), the game's two faces (`ui/src/look.rs`).

## How it is drawn, in every phase

1. **A pass of its own**, `hud`, onto the view after the sun's light through what stands (`shafts`): crisp, never smoothed over frames nor kept in their
   history, never spread as the sun's shafts.
2. **On the glass.** Every mark lies where its way from the eye meets the pane's plane, at that depth: what is nearer than the glass (the pillar, the dash) hides
   it as it hides the land, and each pixel is cut where the glass ends (its outline, as today's nav mark is), whichever way one looks.
3. **Collimated.** What marks the world (where it goes, the horizon, places, the path) is placed by the view's turn alone, so it stays on what it marks as
   the head and the seat move; what belongs to the frame (the rail, the tab, the displays) is fixed to the glass.
4. **No memory asked in a frame.** desk lays it out each frame into lists kept from frame to frame, told the card in one write; its letters are a picture made
   once (again when the window or the view's width changes) from the game's faces by `ui`; figures written a digit at a time. No egui each frame.
5. **Sizes by angle.** The second round's pictures are 1,584 px wide at 91.5° (771 px a radian): a point there is 1/771 of a radian here. Letters 20′ at least.
6. **Readable**: lit in its own colour, no dark edge, as Elite Dangerous's (the owner, 2026-12-22; 14-hud's research had a dark edge); a colour a meaning (gold the jumper and destinations, white names, cyan the land and what
   displays show, blue the frame, red-orange danger only), saturated so each holds against a bright sky (the owner, 2026-12-22: "Use saturated"); its brightness eased in and out.

## The phases

One at a time, each with its tests, then the owner's eyes; the next only on their OK. Phases 4 to 8 at once on the owner's word, 2026-12-22: "Finish the
HUD plan".

| | Phase | Ends when | Time |
|---|---|---|---|
| 1 | **The painter and the edge**: the pass, its program, the letters' picture, the lists; the rail along the pillar and the sill (doubled, its node at the corner; straight along the rim since 2026-12-23, its notches and its rise taken out: the owner), lit as the power comes up; the mode's tab with the throttle; the nose; where it goes; speed and height with their companion, beside the nose until the polish moved them onto the sill and left the nose unmarked (radio height in flight, height over the sea in hover, apoapsis in space) | seen from the pilot's seat in hover, flight and space; no memory asked flying powered; a mark at infinity stays on its way as the head turns; nothing drawn off the glass | 3 to 5 h. **Built** 2026-12-22, its tests run (rust/docs/systems/the-jumpers-hud.md); the owner's look from the seat to come |
| 2 | **Flight**: the horizon on the land out of the pillar's level tick, the heading under where it goes; the ground under its path every 15 s, the minute named with its distance | flown over world 3000 beside `edge-flight` | 2 to 3 h. **Built** 2026-12-22, its tests run (below); the owner's look from the seat to come. **The lines on the ground taken off**, 2026-12-23 (the owner) |
| 3 | **Hover**: the ground's relief as a hologram on a beam out of the sill's middle, brighter higher, too steep hatched amber, the gate on it | set down by the gate beside `edge-hover`; the relief read without a frame slowed | 2 to 4 h. **Built** 2026-12-22, its tests run (below); the owner's look from the seat to come |
| 4 | **Space**: its path till it meets the ground (Kepler's; the drive counted, or said not), the X where it does, its apses; where it goes docked on the edge when off the glass | beside `edge-space`; a path into the ground marked before it gets there | 2 to 3 h. **Built** 2026-12-22, its tests run ([part 3](12-the-jumpers-hud/03-space.md)); the owner's look from the seat to come. **The path's line, its chevrons and its X taken off**, 2026-12-23 (the owner) |
| 5 | **Places and destinations**: the land's places (far from where one looks a diamond, near it a name and one fact), a destination docked on the rail when out of sight, the target kept | world 3000's places marked; the gate docked when behind | 3 to 4 h. **Built** 2026-12-22, its tests run ([part 4](12-the-jumpers-hud/04-places.md)); the target kept moves to phase 6 |
| 6 | **Displays**: H calls one out of the pillar, its rows on its spine; F held picks a row and runs its line to the world; the orbit's comes by itself, warned in amber first; the key, the dimmer | beside `edge-flight-display`, `edge-space-display`, `edge-flow` | 3 to 5 h. **Built** 2026-12-22, its tests run ([part 5](12-the-jumpers-hud/05-displays.md)), with the target kept; the dimmer waits for the cockpit's |
| 7 | **The land's information** from the planet's making, in the rows (rock, cover, water, air) | the rows from world 3000's own numbers | 2 to 3 h. **Built** 2026-12-22, its tests run ([part 6](12-the-jumpers-hud/06-the-land.md)), with the HUD lit with no dark edge |
| 8 | **The polish** (the owner, 2026-12-22, on phase 2: "a good start, we'll have polish pass at the end of plan"): what the owner sees from the seat in every mode, mended together | the owner's OK | as the owner's look asks. **Begun** 2026-12-22 ([part 7](12-the-jumpers-hud/07-the-polish.md)); kept open by the owner, 2026-12-23: its session tried it in the open game that day: nine things to put right (the owner: "Fix all nine"), mended and flown in the open game. The owner, 2026-12-24: "Jumper has my okay"; to be closed by them |

**In all 17 to 27 h**, and the polish.

How each phase was built and checked:

| Part | What it holds |
|---|---|
| [01-the-edge-and-flight.md](12-the-jumpers-hud/01-the-edge-and-flight.md) | Phases 1 and 2: the painter, the edge, the figures; the horizon, the heading, the track on the land |
| [02-hover.md](12-the-jumpers-hud/02-hover.md) | Phase 3: the relief, what stands on it in 3D and the landing, the trees by their own models |
| [03-space.md](12-the-jumpers-hud/03-space.md) | Phase 4: the path in space, where it meets the ground, its apses; what is out of sight docked on the glass's edge |
| [04-places.md](12-the-jumpers-hud/04-places.md) | Phase 5: the land's places, the destinations bracketed or docked; the units (m, km, ls, ly; c) |
| [05-displays.md](12-the-jumpers-hud/05-displays.md) | Phase 6: the displays out of the pillar, their rows, the cursor and the target kept, the orbit's by itself |
| [06-the-land.md](12-the-jumpers-hud/06-the-land.md) | Phase 7: THE LAND's own rows from the planet's making; the marks lit with no dark edge |
| [07-the-polish.md](12-the-jumpers-hud/07-the-polish.md) | Phase 8: the owner's notes from the pictures, and what each changed |

## Risks

- The hologram shows every tree within 35 m, past it only those tall enough for how far they are (30 m at 200 m), none from 80 m over the ground
  ([part 7](12-the-jumpers-hud/07-the-polish.md)): a far wood shows thinner than it is. What it costs is on the processor, where all that stands within 200 m is walked each frame.
  Its programs are made as the game opens: till they are, nothing that stands is drawn on it.

- The depth the cockpit leaves is a hair aside each frame (the edges' smoothing): where a mark meets the dash's edge it may shimmer by a pixel.
- Letters stand upright on the screen, not laid slant on the glass: a little off where the glass is seen at a slant.
- Shared files with the phase 9 sessions (`desk/src/flown.rs`, `draw/src/list.rs`, `draw/src/programs.rs`, MAP): small edits, merged often.
- Phase 2: a line's ground is read by the land's exact rule at a point (`bedAt`), not on its triangles as drawn, and far land is drawn coarser: a line may sit
  a few metres off it, under a pixel at its distance. Each of the eight points reads another tile: two are read anew a frame, in turn, and one at once where
  it has moved 200 m or was not held; between, its height is kept.
- Phase 3: too steep is 15°, a guess, until the jumper has a rule for where it may set down; a lake's water is not raised (the sea's is), the relief
  shows its bed.
- Phase 2: in fast flight low over the land the first minute's line lies under the heading's figures and is left out (the farthest line before it named):
  for the owner's look, as the mockup never shows that case.
- No option starts one in the pilot's seat: the pictures are drawn by a test that sits, powers and flies it (`desk/tests/hud.rs`). In the window, a run resumed
  where one sat does (`--resume`, with `seated: 1` and a powered jumper in `rust/resume.txt`): so the owner's look from the seat is opened (2026-12-23).

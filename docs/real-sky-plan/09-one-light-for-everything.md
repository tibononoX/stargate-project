# One light for everything in the world

Every thing drawn in Play in 3D takes the same lights, through one place in the code, so that a light added once reaches all of it. Asked for by the
owner on 2026-12-14 ("Can't we have a common renderer for everything in the world?"), after the flashlight was found not lighting the puddle jumper.
Part of [the real sky](../REAL_SKY_PLAN.md); the light itself is [05](05-the-light-from-the-star.md).

## What there was (2026-12-14)

Mapped from the code. The light's numbers were shared: glTrial.ts gives every program of the scene the same uniforms each beat (the star's and the sky's
light, `u_direct`, `u_ambient`, `u_groundLight`; the sky's and the air's through glSky360.ts `setSky` and `setGlobe`; the gate's through gateWorld.ts
`shine`), the flashlight's in one block (torch.ts). How each drawing added them was its own, written by hand in each shader:

| Drawn by | The star and the sky | The gate's light | The flashlight | The air before it |
|---|---|---|---|---|
| The land, near and far, grass, rocks, plants, him (glTrial.ts) | yes | yes (him: his own glow) | yes | yes |
| The land coloured once from high up (glLandOnce.ts) | yes | yes | no | yes |
| The near trees (forest.ts) | yes | **no** | yes | yes |
| The far trees' dots (forest.ts) | yes | **no** | **no** | yes |
| The gate's stone (gateWorld.ts) | yes | yes | yes | yes |
| The gate's lines, the DHD (gateWorld.ts) | yes | **no** | yes | yes |
| The puddle jumper (ships/glShip.ts, its own program and uniforms) | yes | **no** | yes (2026-12-14) | **no** |

So a light was in some drawings and not others, by who remembered it: the flashlight missed the jumper; the open gate lit the grass but not the trees by
it, nor the DHD 10 m in front of it.

## What it will be

Not one shader for everything: grass, trees, stone and the jumper are built too differently, and each keeps its own look (LOOK_RULES: its surface, how
it takes the sun and the sky). What becomes one is the rest of the light:

- **The place's lamps** (camera/lamps.ts `lampsOn`): every light of the place but the sky's bodies, on a face, before the eye's curve: his flashlight
  and the gate's light now, any lamp to come. One function, in every shader of a thing lit; where a drawing works the gate's light out at its corners (the
  grass, the rocks), it hands it in.
- **The gate's light Play in 3D's own** (the owner, 2026-12-14: "redo the gate light with our latest light engine"), in the scene's units as the sun's
  and the flashlight's: the event horizon a disc as bright all over, HORIZON_CD (10,000 cd/m², both its faces, what of it is over the ground), its light
  on a face as square as each is to the other over the square of their distance, summed over 12 points of it, at most what a sky of it would give;
  the kawoosh a ball of the same light as it comes out (KAWOOSH_CD, lib/vortex.ts plumeLamp's size and strength); each lit chevron a lamp of
  CHEVRON_CD (150 cd, an orange glass some 0.04 m² at a lamp's 4,000 cd/m²). Its numbers in one block (`Gate_`, bound at 3), written once a frame as
  the flashlight's; the event horizon's waves still thrown over its blue, and whoever walks before the disc still shadows it, as before. Before: the 2D
  game's spill (lib/glSpill.ts, its gains and shares) made as bright by a factor (gateWorld.ts spillExposure), the gate's stone given the 2D's own
  variant at its corners, him and the DHD a glow of the 2D's each (lib/gateShine.ts shineOn).
- **The air before it**: `round_` / `airAt` (glsl.ts) in every one, the eye's curve after (`asSeen`).
- **The numbers once**: every program of the world, the jumper's too, among those glTrial.ts gives the scene's uniforms each beat.
- **A test that holds it**: every program the scene asks for that lights something reads the lamps and the air (sceneLight.test.ts), so a drawing that
  skips one fails, and a lamp added to `lampsOn` is in all of them at once.

## Phases

1. **The lamps, one function** (done 2026-12-14): lamps.ts; glTrial.ts's kinds (him too, his glow of the 2D's gone), the trees near and their dots far
   (at each dot's middle, its side to the eye), the gate's stone and lines, the DHD, the land from high up through it; the gate's light redone as above.
   The test: sceneLight.test.ts (17 programs of the scene's 55 light what they draw, all with the lamps and the air).
2. **The jumper in the scene's light** (done 2026-12-14): its program asked for with the scene's and given its uniforms with them (glTrial.ts, the
   same program its renderer gets once parked); its faces placed on the chart (`u_park`, parkedMatrix); the air before it and the land's shadow on it
   (glsl.ts round_ at its corners), the place's lamps on every face of it, its glows through the air without the air's own; its eye named `u_shipEye`,
   the scene giving its programs `u_eye` as the eye's opening. In the test with the rest.
3. **Checked** (2026-12-14): world 3000 from 24 m before its gate, the same view before and after, by day the same (no light was missing there), at 2 h
   with the gate open the trees round it, the DHD and the jumper in its blue light where before they stood black, the trunk before it dark on its side
   away from it; the jumper by the flashlight as it was. Not measured: the frame time (the pane was hidden, the page throttled; its longest frame 25 ms).
   What it costs: nothing while the gate is dark and the flashlight off (a uniform tested); with the gate open, 12 points summed for each pixel within
   100 m of what is lit pixel by pixel (the land near, stone, trees, the DHD, the jumper; the grass, rocks and far trees at their corners).

## Rules

- Nothing changes but what was missing: the same picture where every light was already there; the gate's light redone at the owner's word.
- A drawing's own look stays its own; only the lamps and the air are shared.
- What the player cannot see is not drawn (CLAUDE.md): the lamps cost nothing where they are off or out of reach (the flashlight off, the gate shut: one
  test of a uniform).

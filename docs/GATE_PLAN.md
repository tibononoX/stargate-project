# Our own Stargate (asked for by the owner, 2026-12-07)

The owner is thinking of getting rid of the SVG gate and making our own: a Milky Way gate modelled by code, as the DHD and the SGC's ramp are.
**The SVG gate (Alphathon's Stargate.svg, CC BY-SA 3.0) stays the game's until they say the new one is better**; only the tool that compares
the two shows ours. One phase at a time, each on their OK. No new dependency.

## What was chosen (the owner, 2026-12-07)

- **The show's gate, in the new DHD's style** ("Get the colors and details in line with the new DHD, and show accurate"; first proposed: today's
  colours and black lines): cool, dark slate, paler steel on the chevrons, worn bright edges, flat tones, straight-cut patches of patina, never
  marbled; the lamps red-orange round a yellow heart.
- **Its proportions are their pictures'** ("measure the references I gave you"). Two of them solved at once: both cameras and the gate's shape, from
  its circles, the ridges between its symbols (a 39th of a turn apart) and its chevrons; they agree within a pixel or two
  (`lib/gate3d/layout.ts`). Found that way: the frame's face leans in towards the symbols and stands well above them; the arms reach nearly to
  its outer edge; only the outer end of a lit chevron's big lamp shines, the glass below it is dusky; the side lamps shine on
  the slope towards the wedge.
- **Never blocky: the subtle details are there.** The small patterns (leaves, pyramids, slots, zigzag, the maze by the chevrons, the cuts on the panels),
  the shoulders beside each chevron and its six slats are those of the full-size replica by Les Enfants de MacGyver, whose photographs
  the owner pointed to. No picture is in the repo.
- **The symbols are our own drawing** (`lib/gate3d/signs.ts`): the show's signs, as strokes, for the ring now; the DHD, the keyboard and the address book
  could take them later in place of the font, which has no licence. How each lies on the ring (most are turned from how the
  address book has them, four mirrored) was measured on today's drawing, which the owner finds accurate.

## Phase 1: standing still (done 2026-12-07, for the owner to judge)

- `lib/gate3d/`: layout.ts (measures), signs.ts, mesh.ts (a ninth of the frame with its chevron, drawn nine times; the symbol ring, which can
  turn; engraved lines, fainter as they get thinner than a pixel), look.ts (its light: as much as today's stone has, from the side the
  sun is on; which chevrons are lit), glGate3d.ts (two programs; its lip's and its chevrons' shadows on it worked out in the shader).
  `features/gate/GateModel.tsx` takes GateArt's place in `features/SceneStage.tsx` (its `model`), for the tool alone.
- **The tool**: /tools/gate on the hub (`web/gate.html`, `src/tuner/GateTool.tsx`): the two gates side by side or in turns (the space bar), on eight worlds (two suns,
  a cave, Earth's ramp among them), by day with the sun on it or behind it, at dusk, at night, on a computer or a phone, whole or close
  up, chevrons lit, open, our ring turned by hand.
- **It fits what stands round today's gate**: as big from in front within 1 %, its chevrons in the same places, the event horizon's edge behind its rim.
- **What it costs** (RTX 4060 Ti, 2026-12-07): its shapes 15 to 19 ms to make, once; its first picture 0.2 s after it is asked for in Edge, 0.4 s in Floorp, from
  cold, the programs compiled and the canvas made; then about 0.5 ms a picture (0.6 in Floorp), from 650 px to twice that. Drawn again
  only when something of it changes. Download: about 13 KB compressed, against about 43 KB for the SVG's art.
- Tests: `web/test/gate3d.test.ts`.

To know when judging it: the top chevron hides most of the symbol under it, as on the prop; today's drawing has smaller symbols, lower down.

## Phases to come

2. **It moves**: the ring, the top chevron, the chevrons, the iris, by the same `GatePose` (`lib/glGate.ts`) and `lib/gateMotion.ts`.
3. **It belongs to the place**: both suns apart, the aurora, its shadow on the ground, its own lights on its stone, the characters through and behind
   it; its back and its side. From the owner's pictures: the shoulders are pairs of blocks, front and back, a maze in relief between
   them all round its edge; the big lamp goes over the edge, its front half lit; the back has panels of ribs and triangles, no symbols.
4. **The switch**: for everyone; the SVG art, `gateRaster.tsx` and their credit on /legal go, with docs/GL_PLAN.md phase 4 (a still picture
   for players without the graphics card).

Later: each planet's own point of origin on the ring, other gate types (docs/BACKLOG.md).

## Not settled, not verified

- The production's drawing of the DHD differs from the font on a few signs (Corona Australis, Orion, Andromeda): ours follow the font, as the DHD's keys
  do, so that a player finds them on both.
- A real phone and a weaker graphics card.

# Our own Stargate (asked for by the owner, 2026-12-07)

**A proposal: nothing is built yet, it waits for the owner's OK and pictures.** The owner is thinking of getting rid of the SVG gate and
making our own: a Milky Way gate modelled by code, as the DHD and the SGC's ramp are. The SVG gate (Alphathon's Stargate.svg, CC BY-SA
3.0) stays the game's until they say the new one is better. One phase at a time, each on their OK. No new dependency.

## To settle with the owner

- **The look.** Proposed: the prop's shapes and proportions, measured from their pictures; today's colours and thin dark lines, in flat,
  crisp tones.
- **The symbols.** Proposed: the same 39 signs, redrawn as our own shapes, raised on the ring. The font of the DHD, the keyboard and the
  address book has no licence either: they could take the same shapes later.
- **The pictures**: the whole gate from the front; a chevron close up, lit and unlit; the symbol ring; the top chevron; one from the side,
  for its depth. The back and the iris can wait for phases 2 and 3. Never committed: the repo is public.

## What the place asks of it

- Seen from 12 m, dead ahead, the eye about 1.3 m under its middle (`lib/mount.ts` `VIEW`), its front stays a true circle and its outer
  side is hidden. If it is 0.5 m deep, its inner wall shows by about 5 px at the foot to 17 px at the top on a gate 800 px tall; an open
  wormhole hides part of that. What will be seen of the third dimension is mostly its relief under the light.
- The platforms, the SGC's clamps, the event horizon, the kawoosh, the characters and the chevrons' light all go by today's art: the ring
  377.9 units in radius (6.7 m across), its opening 284.2 (5 m), the chevrons' places. The new one keeps those; where the prop differs,
  the owner is shown both.

## Phases

1. **Standing still, to be judged.** Its measures and mesh (`lib/gate3d/`), the nine chevrons lit and unlit, drawn with `lib/gl3d.ts`, again
   only when something changes. A tool page on the hub: the new gate and the SVG one side by side and in turns, on real worlds, by day, at
   dusk, at night, under two suns, at desktop and phone sizes. Its cost measured: download (the SVG's is about 43 KB compressed), compile
   time in Edge and Floorp, the graphics card's time. Tests.
2. **It moves**: the ring, the top chevron, the chevrons, the iris, by the same `GatePose` (`lib/glGate.ts`) and `lib/gateMotion.ts`.
3. **It belongs to the place**: the suns, the hour, the aurora, its shadow, its own lights on its stone, the characters through and
   behind it, its back.
4. **The switch**: for everyone; the SVG art, `gateRaster.tsx` and their credit on /legal go, with docs/GL_PLAN.md phase 4 (a still picture
   for players without the graphics card).

Later: each planet's own point of origin on the ring, other gate types (docs/BACKLOG.md).

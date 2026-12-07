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
- **Never blocky: the subtle details are there**, those of the show's close-ups and of the full-size replica by Les Enfants de MacGyver, whose photographs
  the owner pointed to. No picture is in the repo.
- **Its chevrons, shoulders and patterns as accurate as can be** (their second round, the same day: "redo the proportions and the shoulders", "it's mostly
  repeated patterns and forms"). A close-up of the top chevron from in front solved as the others were, its two sides agreeing within a few
  thousandths; what repeats, counted on it and on the replica's panels (`layout.ts` `STEP`, `RUNS`, `ZIGZAG`, `SCREWS`). Found that way: the wedge's rails are broad;
  the V is a slab floating over the ring, a ridge along it; the shoulders are thick plates leaning back over the edge, their tips out
  past it; between two chevrons 25 arches under their comb and 13 scales, each parted by a slanting crest (the "rope"), on the slope
  down to the symbols; the rim's 75 slots go in runs with screws between, its zigzag and triangles are not the same both ways; a
  maze in relief beside each V, and all round the gate's side, seen on end past its edge. Its signs a little smaller and finer than the SVG's.
- **Nobody's 3D model is copied** (the owner, 2026-12-07: "don't steal from SGN"; it holds for good). The screenshots of SGN's gate they sent only show angles the
  show doesn't: nothing is measured or traced from them. What was (a round never committed) was thrown away and done again from the show's
  stills and the replica's photographs.
- **The true angles and depths** (their third round: "notice the angles, patterns"): four close-ups of the show, a full view of it and the replica seen from its side,
  solved together. Found that way: its face is a shallow cone, five times as thick at its edge as at the opening; the scales lean about 50°; the V leans as the face
  does; the shoulders are flat plates whose tips stand out past the edge.
- **Never a dark ring, nor a dark space, between the rim and the water**, nor inside the idle gate (the owner, twice); the water and the iris come right up to the rim.
  The opening's inner side is a thin band (9 cm deep, the water in its middle), patterned as they asked: two lips, a channel between them, a rail in
  uneven bars, blocks across it, notches: our own design (`layout.ts` `INSIDE`). Open, what is behind the water goes (`look.ts` `filledAt`).
- **The symbols are the DHD's, redrawn as the gate has things** ("use the DHD ones to redraw the proper shapes, according to the rest of the gate, don't just slap them on
  the ring"; "give them a coherent size"). `lib/gate3d/signs.ts`: along the middle of each of the DHD's shapes, slim bars, all as broad, their ends spread into small
  feet, as on the show's ring; a few plates (Crater's cup, Libra's body) in the ring's own stone, only their edges worn. All as big as one another, but Norma and
  Canis Minor, a little smaller as on the prop. How each lies on the ring (most are turned from how the address book has them) was measured on today's drawing,
  which the owner finds accurate; Bootes, Eridanus, Hydra and Sextans, mirrored there, are the way round the production's drawing and the DHD's keys have them. The
  DHD, the keyboard and the address book could take them later in place of the font, which has no licence.
- **A 3D model viewer** ("add a 3d asset viewer to the tools so I can visualize your work in 3d"): /tools/models on the hub (`web/models.html`, `src/tuner/models/`): our gate all
  round, the DHD, the SGC's keyboard, the man and the woman, each drawn by its own renderer, turned, slid and brought nearer by hand; views to start from; the light
  where one wants it, or going along; the gate's chevrons, iris, ring and lock. Earth's ramp is not in it: it only has the faces the game shows.

## Phase 1: standing still (done 2026-12-07, for the owner to judge)

- `lib/gate3d/`: layout.ts (measures), signs.ts, mesh.ts (a ninth of the frame with its chevron, drawn nine times; the symbol ring, which can
  turn; engraved lines, fainter as they get thinner than a pixel), look.ts (its light: as much as today's stone has, from the side the
  sun is on; which chevrons are lit), glGate3d.ts (two programs; its lip's and its chevrons' shadows on it worked out in the shader).
  `features/gate/GateModel.tsx` takes GateArt's place in `features/SceneStage.tsx` (its `model`), for the tool alone.
- **The tool**: /tools/gate on the hub (`web/gate.html`, `src/tuner/GateTool.tsx`): the two gates side by side or in turns (the space bar), on eight worlds (two suns,
  a cave, Earth's ramp among them), by day with the sun on it or behind it, at dusk, at night, on a computer or a phone, whole or close
  up, chevrons lit, open, our ring turned by hand.
- **It fits what stands round today's gate**: as big from in front within 1 %, its chevrons in the same places, the event horizon's edge behind its rim.
- **What it costs** (RTX 4060 Ti, 2026-12-07): its shapes 15 to 27 ms to make, once; its first picture 0.2 s after it is asked for in Edge, 0.4 s in Floorp, from
  cold, the programs compiled and the canvas made; then about 0.6 ms a picture, 0.75 at twice the size. Drawn again
  only when something of it changes. Download: about 13 KB compressed, against about 43 KB for the SVG's art.
- Tests: `web/test/gate3d.test.ts`.

To know when judging it: the top chevron hides most of the symbol under it, as on the prop; today's drawing has smaller symbols, lower down.

## Phase 2: it moves (the owner's OK and done 2026-12-07, for them to try)

- **By the same motions as today's gate**, not a copy of them: what both read from the server's gate state and clock, and the moving parts' transitions,
  are in `features/gate/useGateMoves.ts` (taken out of `GateArt.tsx` and `useGlGate.ts`, which use it too: the game's gate moves as before).
  Nothing of the server, the sounds, the event horizon or the kawoosh changed.
- **The ring** turns, its signs passing under the chevrons' feet. **The top chevron** locks as today: its V, slats and all, slides down over the symbol,
  its wedge up a little, its shadow with it (`mesh.ts` `MOVES`). **The lamps** come up in a tenth of a second and go in four (`look.ts` `Lamps`).
- **The iris is the show's**, from the owner's clip of one shutting (`layout.ts` `BLADES`, `SHUTTING`; the first one, with the SVG's clockwise swirl, blunt blades and even
  pace, was replaced the same day): twenty blades that hide behind the rim and swing in by one end, anticlockwise, leaving a round hole; their
  long points come through on top, and shut they make a star, 0.4 of the way out, its points hooked, dark gaps between them. On its way it is a
  funnel, bright at the top, nearly black at the foot; shut, it lies flatter, its light more even (their four pictures of it). Its metal is in
  small patches cut straight, as galvanised steel; its seams are fine and dark. Each blade's shadow falls on the next. In the same 3 s as today's it rushes in, slows, then shuts, the
  hole as wide at each moment as in the clip (read ten times a second); opening is the same backwards.
- **Tried on the tool**: "Dial them both" runs the game's own gate rules on the page (`src/tuner/dialler.ts`), as Earth does or with a DHD, with the game's
  sounds if wanted; the iris shut and opened; both gates move together.
- Filmed side by side with the SVG's round a chevron's lock and an iris shutting: the same places at the same moments (but the iris, which since goes by the show's clip). Drawn again at each beat while
  something moves: 0.6 to 0.7 ms a picture.
- Tests: the V short of the rim, the iris without a gap shut and hidden open, the lamps (`web/test/gate3d.test.ts`); `web/test/dialler.test.ts`.

## Phases to come

3. **It belongs to the place**: both suns apart, the aurora, its shadow on the ground, its own lights on its stone, the characters through and behind
   it; its back and its side (the viewer has a first version of them, `src/tuner/models/gateBack.ts`: the lamps and the shoulders right across its edge, the maze
   between them, the ribbed panel; the rest of its back is still its front's shapes, mirrored, its scales among them). From the owner's pictures: the shoulders are pairs of blocks, front and back, a maze in relief between
   them all round its edge; the big lamp goes over the edge, its front half lit. The back is black-grey, with no symbols: the same comb, arches and
   rim, then, where the symbols would be, panels of ribs (three thin ones between two broad, a small block at their ends) with a framed
   triangle each side of the chevron, which is the same but unlit; the maze goes on under its V. (The pictures are kept outside the
   repo, with the session's notes.)
4. **The switch**: for everyone; what is clicked on it (stepping through, a ripple where one presses, the shut iris stopping both); the SVG art, `gateRaster.tsx` and their credit on /legal go, with docs/GL_PLAN.md phase 4 (a still picture
   for players without the graphics card).

Later: each planet's own point of origin on the ring, other gate types (docs/BACKLOG.md).

## Not settled, not verified

- The production's drawing of the DHD differs from the font on a few signs (Corona Australis, Orion, Andromeda): ours follow the font, as the DHD's keys
  do, so that a player finds them on both.
- A real phone and a weaker graphics card.

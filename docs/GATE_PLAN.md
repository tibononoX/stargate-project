# Our own Stargate (asked for by the owner, 2026-12-07)

A Milky Way gate modelled by code, as the DHD and the SGC's ramp are. **It is the game's gate since 2026-12-08** (the owner: "implement it"), wherever the graphics card
draws the scene. "Players without the graphics card can keep the old gate for now": the SVG gate (Alphathon's Stargate.svg, CC BY-SA 3.0), downloaded only then. "Today's" below is
that one. No new dependency.

## What was chosen (the owner, 2026-12-07)

- **The show's gate, in the new DHD's style** ("Get the colors and details in line with the new DHD, and show accurate"; first proposed: today's
  colours and black lines): cool, dark slate, paler steel on the chevrons, worn bright edges, flat tones, straight-cut patches of patina (grey since 2026-12-08), never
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
  solved together. Found that way: its face is a shallow cone, five times as thick at its edge as at the opening; the V leans as the face
  does; the shoulders are flat plates whose tips stand out past the edge.
- **What is carved in it, as on the replica** (their fourth round, 2026-12-08: "actual shapes, not just lines"; the ring's lines, which they traced in red: "rarely pure vertical", most
  crossing the symbols). Traced by hand on the replica's photographs once their cameras were worked out (`lib/gate3d/carving.ts`): the maze beside each V is flat plates, one on another, of the
  same stone as its floor, a crisp dark edge on the side away from the light; long straight cuts go through the signs and past the ridges, from the lip to the rim, and lie on the frame and
  the shoulders too.
- **The symbols hardly sunk in the frame** (their remark: "it's a bit more out"). Their depth had been a guess. On two close-ups of the replica taken low over it, solved together: the ring
  lies 2.7 cm under the frame's lip and 3.3 cm under the rim's edge, 3.2 and 1.8 cm further out than it was; the lip is 2.5 cm further out; the scales lean about 34°, not 50;
  the V's foot floats 1.3 cm over the signs; the maze is 1.3 to 3 cm deep, not 7.
- **Its edge and its back are their own shapes** ("chevrons should be separated at the top", the back one dark; "the part replacing the back of the ring slanted, not just mirrored"): see phase 3.
- **Its lines** (their fifth round, 2026-12-08): none ends in the middle of the stone, anywhere, and never many at the same place ("keep 4 out of 7", "NO LINES end up ABRUPTLY", "avoid crowded
  lines"). Each straight cut goes right across what it is cut in; the traced ones were laid out again by a search that keeps any three apart (`carving.ts` `RING_CUTS`, 26 over a third of the
  ring), some going on over the frame, the shoulders and the outer side (`gateBack.ts` `EDGE_CUTS`). The ridges between symbols go from the rim to the lip; the V has no scratches.
  `web/test/openEnds.ts` looks at every line's ends on the front, the side and the back.
- **It stands 20 cm higher than the SVG's** (the owner: it is thinner, "raise it a little bit from the ground and platforms"; `layout.ts` `RAISED`): its opening goes as deep under the platform as
  the SVG's, and is as wide there as Earth's deck. The ground is lower on the screen for it (`GateBox.raised`).
- **The maze round its edge** is as wide as between a chevron's front and back rails and as high as its glass (`COLLAR`); **the wedge leans as the V does** (`WEDGE`).
- **Its stone** (`lib/gate3d/texture.ts`): first the owner's own dark grey, set with the texture tool they asked for; too dark once on worlds, so in the tint of a photograph they sent of a
  replica outdoors: warm weathered grey, the symbol ring a little paler than the frame, the chevrons of nearly the same grey, their unlit glass a dull red (the owner's own two colours); about as light on a world as today's gate. Their
  numbers kept for the rest: patina in tones only (no coloured patches), a fine grain, thin dark cuts. Its back of the same stone as its front. **How dark its shadows are is the scene's light's alone** (`look.ts`), not a setting.
- **In the Rust game, since 2026-12-25** (the owner: "improve the gate's textures"): that stone worked as metal, soft rubs and smudges, a cast grain, the jumper's gloss, in tones only; its
  scales smooth on both sides of one clean sharp fold ("these rectangles split in two shouldn't be ridgy", "the middle line crossing it" sharp). Its engraved lines round where they curve, joined edge to edge ("less jagged"). rust/docs/systems/the-gate-drawn.md.
- **The texture tool** (/tools/textures, the 3D model viewer's Textures; `src/tuner/models/`): a click on a part brings up its colour; sliders; undo, hold to see how it was, "Copy changes" to
  paste to whoever makes them the gate's own. The gate is lit evenly, or as on a real world at an hour and in a weather picked (`WorldLight.tsx`): its scene in a corner, its light on the gate.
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

## Phases 3 and 4: it belongs to the place, and the switch (done 2026-12-08)

- **Which gate** (`features/gate/Gate.tsx`): ours once the scene's canvas is there, its programs asked for first; the SVG's with the graphics card off, missing or lost. Clicks: an unseen circle over the
  event horizon (stepping through, a ripple where one presses), none while the iris is shut.
- **At its height**: the ground, the platform, the characters, the kawoosh, the ripples, Earth's ramp's light (`centreOf`, `onDisc`, `Ground.raised`). The dark line at its foot lies under its two feet only (`mount.ts` `feetOf`).
- **Its own light on its stone** (`glGate3d.ts` `u_own`): the event horizon's, the kawoosh's and the lamps', added as `lib/glSpill.ts` adds them to the land.
- **The sky's**: a close pair's two suns each from where it is (`look.ts` `skyLookOf`); the aurora's light comes with the land's.
- **Its shadow** (`glCast.ts`, `shade.ts`, `features/gate/GateShadow.tsx`), and its platform's, on the ground and the steps: a ring, whole while the gate is open. The characters' and the DHD's are no darker in it.
- Played against a server in headless Edge: dialled from Earth, opened, clicked through, walked through to Chulak; the SVG's with the card off, clicked through too.

## To come

- The SVG art, `gateRaster.tsx` and their credit on /legal go with docs/GL_PLAN.md phase 4 (docs/BACKLOG.md).
- Its back and its side are made already (2026-12-08, `src/tuner/models/gateBack.ts`, `backCarving.ts`), for the model viewer, the only thing that shows them: the game sees the gate from in front.
   Measured on the owner's pictures of the replica (kept outside the repo, with the session's notes). Along the edge each chevron is two, one behind the other: the front one's red glass as far as
   the middle, the back one's dark slab, each between its own rails; a pair of shoulder blocks beside them, the collar of plates between, right round. The back is of the front's stone, without symbols,
   scales or lamps: the same comb, arches and rim, and between them a slanted panel that bends twice on its way down: five bars each side of a chevron, each with a plate at its head and at
   its foot and two thin ridges before it, a framed triangle beside the maze, and halfway to the next chevron two framed plates, slanted rails and a broad piece whose round head is under a hood.

Later: other gate types (docs/BACKLOG.md).

## Each gate's own point of origin (done 2026-12-17; the Rust game's drawn anew 2027-01-01)

- **Every gate has one of its own**, as in the show, in both games: drawn from its address (shared `origin.ts`), never stored, under 2 ms the first time. To the rules and the
  database all are one glyph, 41 (`OWN_ORIGIN`), that no address holds: so every such gate reaches every other, both ways. Migration 8 gave it to the gates already there; no address
  changed. **Only the worlds whose the show tells keep theirs** (the owner; `lore.ts` `poo`, `originGlyph`): Earth, Abydos, Tollan, Chulak and nine more. Where that is one of
  the 38 shared glyphs, the addresses that hold it stay out of reach from there, one way back: 1.6 % of the pairs of the address book's worlds.
- **The Rust game's are pictures of things** since 2027-01-01 (the owner: "see if we can improve it, for more varied and better unique symbols"): the ones before were mostly one bent
  line or a lopsided box of one breadth, a picture only one in twenty-five. Now, as cut in stone long ago: 44 figures (a body over the horizon, a bird, a gate, a beast, nails of cuneiform,
  plates, a stack, a sign of strokes with a solid one), each drawn in many ways, leant, drawn a little askew as by hand, its strokes from fine to broad, now and then with something small
  beside it. One in three is a few stars joined up by bent lines, a wedge at an end or apart, in the ring's own manner (one in sixteen at first; the owner, the same day: "we still have symbols
  looking close to the original ones, right?"). Which figure is the address's alone. Held as before unlike the 40, unlike a bent cross and fit to be cut; and no two pieces nearly
  touching. Left out because they read as of today: Wi-Fi, a map pin, a bolt, an anchor, a crown, a smiling face, a peace sign, a lampstand. P7J-989 has the show's own: a leaning cone of six
  stripes. In `rules::origin` (`figures` and its four files, `pen`, `crowd`, `stars`, `joined`); on a sheet, as they are cut: `cargo run --profile live -p forms --example origins 224 16 1 > sheet.svg`.
  The address book draws the line round the whole sign, its pieces that meet as one, and keeps it. Looked at in the game the same day: on the ring's top and the DHD of world 21, on Camelot's ring and in its book, and on P2X-338's DHD. The web game's stay as they were, as the next point has them.
- **Special places tell their own sign** in the Rust game since 2027-01-01 (the owner: "made to look like something representing a feature of the star system or the planet it is on [...] Not
  always, but on special places (tbd) common enough to add variety"; of the list and the show's worlds: "Yes, build it"; of the three sheets of all the new signs: "Put them in"), some one world in four:
  - always: a black hole (0.6 % of 3,000 seeds), a neutron star, pulsar or magnetar (1.2 %), a world under the sea, in a cave or an ice cave (0.3 %);
  - one time in two: giant mushrooms (3 %), spires (2 %), floaters (2 %);
  - one time in three: a volcanic world (6 %), crystals (9 %), one side always to its sun (13 %), three moons (15 %), two or three suns by day (19 %), a giant it goes round (20 %, ringed or not).

  The rarest first, where a world has several. Each is drawn in several ways, held to the same rules as the others. Which world has one is `rules::origin`'s `special`, the pictures `places`; so a
  sign is asked for with its gate's address **and its world's seed** (`origin_of`).
- **Forty of the show's worlds have a sign picked by hand**, of what the show tells of the place (`rules::origin`'s `shown`, a line and a drawing each): Thor's hammer on Cimmeria, the fire rain on
  Edora, the sword in its stone on Camelot, the ziggurat of P2X-338. The book's worlds had next to nothing to tell by their seeds (79 % are forest, plains or rocky round one plain sun). The 13
  whose sign the show tells keep it (`canon.rs`), and the rest have one as any other gate.
  On sheets: `cargo run --profile live -p forms --example origins 40 10 hand > sheet.svg`, and `200 16 places` for worlds whose sign tells of them.
- **In the glyphs' own style** (the web game's; the owner: "most of them are simple, without an accent or detached shape"): of the 40, 27 are one piece. A few stars joined up, lopsided, uneven, in twelve
  families; one in six with a small piece apart, one in twenty-five a rarer picture. Drawn again while like one of the 40 (0.7 as it stands, 0.85 any way round, as on the ring: they are up to
  0.83 to one another), like a cross with bent arms, or where an outline would fold over itself once cut in stone. How it was settled: docs/point-of-origin/ (draft.html, a page to open).
- **Anywhere among the others** (the owner: "randomly on the ring and the DHD, not always at the same place"; "Rotate the ring [...] to make sure the POO is always the one on top"): shared
  `ring.ts`, by the gate's address. The ring keeps the others' usual order, round, from another one on each gate; its slot 0, on top at rest, is always its point of origin. The dialling turns the
  ring by the same list (`ringAngleOf`), the DHD has its key at any of 38 places (`originKey`). Earth's ring is the show's. On the SGC's keyboard it is on Q.
- Where it is drawn: `gate3d/signs.ts` `originSign` (carved, its strokes brought down to the other signs' bars), `dhd/symbols.ts` (the keys), `keyboard/prints.ts`, features/OwnSign.tsx (in the
  page's text, in outline as the font's), features/gate/RingSigns.tsx (the old art's ring).
- Tests: shared `origin.test.ts`, server `db.test.ts` and `lore.test.ts`, web `gate3d.test.ts` and `dhd.test.ts`. Dialled in the 2D game from a DHD and by the turning ring, in 3D by itself.

## Not settled, not verified

- The production's drawing of the DHD differs from the font on a few signs (Corona Australis, Orion, Andromeda): ours follow the font, as the DHD's keys
  do, so that a player finds them on both.
- A real phone and a weaker graphics card.
- The shut iris stopping a click, and the kawoosh catching someone at its new height, weren't tried in the game.
- Someone standing in the gate's shadow is still lit by the sun.

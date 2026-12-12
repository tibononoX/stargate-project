# The land up close: decisions, chores and risks

Part of [the land up close plan](../LAND_UP_CLOSE_PLAN.md).

## Decided (the owner, 2026-12-11)

Phases 0 to 5 go ahead, one after the other. D1: yes, Play in 3D opens other worlds. D5: as many salts as needed, if cheap. D2: worlds may move:
keeping them as they are is not a priority at this stage. D3: seasons must be a thing, by cheap ways and tricks. D7: the 2D world is separate, a
reference, not a rule: the 3D tree line need not match it. The others (D4, D6, D8, D9, D10, D14) taken as recommended below, the figures (D10)
set on the shots and shown to the owner. Later that day: the map read smoothly between its points in phase 7 (the stairs on steep flanks: part 04, phase 2); the covers'
cost cut to be seen side by side with what it saves before it is chosen, the aim 60 frames a second, steady, on the owner's computer.

## The owner's decisions it needs, with recommendations

| | Decision | Recommended |
|---|---|---|
| D1 | Other worlds and `?at=` in Play in 3D: it is fixed to seed 3000 (planet.ts `SEED`, its radius baked into the shaders as they load), so the test worlds can't be seen in 3D | Yes, for admins, seed 3000 still the default; the seed read from the address before those modules load |
| D2 | The worlds move: heights in phase 2 (every world's gate placed again: the rolling land judged on the tiles) and phase 7 (and 8 if it goes ahead) | Yes: twice, never in the cover phases; each commit names the worlds that moved. Since 2026-12-12 as often as it helps (the owner's rule, CLAUDE.md) |
| D3 | Every season in 3D (the owner's rule; Play in 3D paints only summer today): the tones and the snow by season | Yes, in phase 3 (tones) and phase 6 (snow) |
| D4 | The gate's country no longer coloured by its own climate (`HOME`), and the colour's own noises (±1.5 °C, ±45 % of rain) dropped or moved into the climate the trees read: the 3D planet viewer's "From space" colours change with phases 2 and 3 (its pair, system/surface.ts) | Yes |
| D5 | The salts 2090 to 2093, written into the terrain rules (3.12's and 5.4's own 2056 to 2058 are taken by volcanoes.ts) | Yes, with a test that each is used by its one rule only |
| D6 | The ground plan stays on hold. This plan changes which material a spot is, and where litter, edge plants and rocks stand, drawn with today's models; never how a material is drawn up close | Keep it on hold, narrowed so |
| D7 | The tree line at the growing season's 6.4 °C and higher on great masses of mountains: every world's tree line moves, and `biomeAt`'s forest edge with it (some gates' named biome changes); the 2D game's (`heightLines`, a 9 °C summer) then differs on the same world | Yes in 3D and in `biomeAt`; whether the 2D scene follows is the owner's |
| D8 | Stunted trees and krummholz (four species today, their style not final); the backlog's item on Play in 3D's trees | Phase 5 scales today's models and the trees' item stays in the backlog; krummholz waits for the trees' style |
| D9 | The dry lands' patterns (marbling's risk) | Bands and spots only, from the smooth land, judged magnified; gaps and labyrinths to the backlog |
| D10 | Every figure the research does not give: the materials' angles, the share kept to rock, how small trees get at the line, how close they gather, the mass effect's reach and height, the tolerances in the checks | The owner's, set on the shots of phases 0 and 2 |
| D11 | Finer streams | Level 3's chords if their lists stay under some 12 to 15 ms a tile; level 4 only if measured cheap; never level-5 tiles |
| D12 | Prominence and isolation | Measured in phase 0; the uplift tuned offline (a section-14 departure) only if they differ, at a cutover |
| D13 | The rock of each province (2.10) | Not before phase 8; likely its own plan, with the atlas |
| D14 | Slopes held pointwise in the patch, in place of 3.12's amplification passes (thermal erosion's rubble to the slopes' feet, deposition, each once) | Yes, written as a section-14 departure; looked at again in phase 7 (a per-tile pass for valley fill and fans) |

## The rules' chores, at every phase

- New tunables (`ANGLE`, `TONES`, the cover's widths) get "Save as new defaults" in the `camera` editor (web/src/defaults/camera.ts).
- Play in 3D's "?" texts read again by hand (tips.test does not reach them): its Graphics and World sections, the flying tip, the pieces' size
  (from the code, not typed); the 3D planet viewer's texts about the land (made.ts `how`).
- New tools (the contact sheet, the bench's page) in the hub (web/src/hub/tools.ts); new files in docs/layout/05-web-scene-gate-tools.md, cut
  into two parts when it passes 200 lines (183 today).
- The terrain rules' section 14 kept true as rules are carried out (and D12's and D14's departures written there); their order of work's step 11
  points here.
- "Never on one another", and feet never flat on the ground, for every new thing that stands (tree islands, boulders on cones, rocks by cliffs).
- Each sound by what is really underfoot, through the place, from phase 3 on.
- The journal, each day; the backlog's items leave it as their work starts.

## Left out, for the backlog

Krummholz (D8); the dry lands' gaps and labyrinths (D9); waterfalls from hanging valleys and at knickpoints; morning fog in frost hollows; clouds
caught on ranges' windward sides and on wet slopes; volcanoes up close; the land's aerial perspective (the real sky's item 5); 4.8's finer looks
(heath, rainforest, reg, badlands) until the terrain rules' step 4 names them.

## Risks, and what is unknown until built

- **Valley-ness at 460 m samples blurs narrow floors** to half a sample: small streams stay unflattened until phase 7; where two rivers' fields
  meet at a divide, how the mix shows is unknown until seen. The hollow's flood stops at a tile's border: a hollow across two tiles may differ.
- **The rolling land in the map's frame** moves every gate; ownSearch may find no spot within 1° in the new relief: then a wider `APRON`.
- **A pointwise slope limiter only approximates a talus's pile-up**: the histogram may only reach its angles once phase 7's sides are cut.
- **The cover may pop as patches refine**: read at a fixed scale, it should not; seen only in flight.
- **30 km up is already 7.0 ms**: `COVER_GLSL` per pixel there, the far shader's samplers (14 of 16), and Firefox's compile times for the far
  land and the maker with chords.
- **Trees and colour may still disagree from the air** (trees at exact places, colour from vertices at coarse depths): the tree line in two places.
- **The choosing field may still read as noise blobs**; its scales cost per pixel.
- **Phase 7's lists** grow sixteenfold a level; the processor's tiles already take 55 to 90 ms.
- **No weak graphics card has been timed** (the backlog's item).

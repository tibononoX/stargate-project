# One star system in one page (Play in 3D)

The owner's request, 2026-12-15: "What are our options to have a fully seamless, fullscale star system that allows planetary landings without loading
times? Maybe the way we built the worlds around "pages" isn't right?", then, of the options laid out (1: keep the pages; 2: one page, the world swapped
in place; 3: one scene for the whole system), "Do 2 and 3". Play in 3D only (`web/src/tuner/camera/`); the 2D game is untouched. One phase at a time,
each with the owner's OK before the next.

## What there is

A world is worked out once, as its page opens, from its address (voyage.ts, its header): `planet.ts` reads the seed, the body (`?body=`, a planet's index
or a moon's id) and where one lands, and keeps them as constants (SEED, BODY, ENV, INDEX, MOON, GATED, LAND...); `globe.ts` its radius and the chart's
origin; some 26 more constants are derived from them as their modules load, and some 40 module-level variables hold what is made of them (world.ts 11,
land.ts, relief.ts, mapClient.ts, heavens.ts...). Another world is another page: made ahead in an iframe as the ship nears it, unseen, the ship handed
over where both pages draw the same (docs/real-sky-plan/10 phase 8, 11 phase 5), the first page then let go.

What that costs (the play logs and the owner's flights of 2026-12-14 and 15):
- Two whole games during every approach: two WebGL contexts, every program compiled twice (5 s with the shaders' text cached, 25 s without:
  worldPrograms.test.ts), two sound graphs, two map workers.
- The hand-over only where both pages draw alike: a planet and its moon had to be made to match (11 phase 5); each new thing drawn must too.
- What crosses is packed and unpacked (`Handed`): each arrival a place for bugs (the pilot on foot for a moment, the page's own planet not drawn from
  far, a callback before its word was known: 2026-12-15).
- One world's land at a time: a moon's land and its planet's are never both in detail.

What carries over to all of it: every body where it is in the system's frame (heavens.ts, space.ts), each from the eye (the floating origin for what is
near it: farOrigin.ts), each body by its stage as it comes (a dot, a disc, a ball: docs/real-sky-plan/08 and 10), maps made in workers for any seed and
body (mapClient.ts `other`), and the shaders the same for every world, its numbers in one block (worldBlock.ts; CLAUDE.md "No world's own number in a
shader's text"): one set of programs can draw any world.

## Option 2: one page, the world swapped in place

1. **The world as a value** (done, 2026-12-15; no change seen). `planet.ts` and `globe.ts` export their world as variables (`export let`: an ES module's
   exports are live, every importer sees them change), set by `setWorld` (a world asked for: its body, where one comes down), which then tells every
   module holding something made of the world (`onWorld`; `placeWorld` and `onPlaced` stay for its environment once its gate's place is worked out).
   Found with the bundler's parser (rolldown parseAst): 9 values made of the world as their modules load (the radius, the trees' cells, the air, its
   refraction and its eye, the ground's bulges, a locked day, the world's name), made again there; and what keeps one world's data (the made planet and
   its gravity, the chart's origin and the page's shift, the land's function, its tiles' reads, its sea, climate and craters, the sounds' covers, the
   sky's heavens, neighbours and aurora, the rocks and floors round one, the air for the jumper's speed) let go. What is the system's (its galaxy's
   stars, its small moons' shapes, which planets one may land on) or the player's (the torch) kept. Tests: worldSwitch.test.ts (a page on the gate's
   world switched to planet II in place is, every value and its land's heights, a page opened on planet II; and back; it fails with any of those let
   go missed), worldBound.test.ts (the parser's search: every value made of the world as a module loads is set again in its onWorld). Still one
   world a page: nothing switches it yet.
2. **The next world made in the same page, unseen** (done, 2026-12-15). `globe.ts makeAhead`: a world asked for (its body, where one comes down) made
   beside the page's own, none of that touched: its map by a worker of its own (mapClient.ts: two run at once), its planet of it (`planetOf`, its
   world there worked out but not placed), its finer levels round where the ship is over it as they come (`aim`, by its height: from far, none).
   `takeAhead` places it in the page's stead (planet.ts setWorld, then its planet the page's, its world placed, its land settled): the page is then as
   one opened on it, every value and its land's heights. And a planet still coming by its worker for a world left is dropped, never made the page's.
   In the page, with `?ahead` while phase 3 is not done: made where the page ahead is, aimed each beat, given up with it, its progress in the debug
   panel ("World ahead"). Nothing on the graphics card is made for it beforehand: the hand-over is at SWAP_AT, 240 of its radii, where its own page
   draws it as a disc, as the sky draws the others (from its baked ground, made for the sky already), its land only from 200 radii in (space.ts
   HOME_DISC); its land's tiles come as the ship goes lower, as on a page opened in space. Measured in Chrome, seed 3000 nearing planet II (8,410 km)
   from 900 of its radii (`?planet=1&away=900`): its page made ahead ready in 10.4 to 10.9 s (its programs already in the browser's cache), a whole
   second game (its own graphics card's context and programs, its own sky, its own map worker; its land's buffers alone 52 MB on the card, as the
   page's own); made in the page, its map in 1.6 s alone (4.7 s beside its page made ahead), 3.5 MB of it, 6.6 MB with its 22 finest tiles round where
   one comes down, 1 km over its ground, in half a second. Tests: worldSwitch.test.ts (made ahead, the page's world untouched; placed, as a page
   opened on it; its tiles where aimed; not placed before it is made; a planet for a world left dropped).
3. **Switched in place** (done, 2026-12-15). Where the ship goes over (SWAP_AT, 240 of a planet's radii; a big moon's sphere), once the world made
   ahead is ready (its planet made, its covers and its air's light kept from their workers): the next beat, the world placed in the page's stead
   (`takeAhead`), and the page's main effect made again over it (CameraTrial `worldRun`) from an arrival held in memory (voyage.ts `arrivalInPlace`):
   what the page made ahead would have been handed (the ship from that planet's middle, the jumper as it is, the eye's opening), the page set up as
   one arriving by ship is, then let out once the ship is placed. Its scene kept (glTrial.ts `worldPlaced`: its programs, its sky and the eye's
   opening, its shadows' maps, the gate, the grass's cards), what it made of the world it left let go: the world's numbers given again in the
   context's one block (worldBlock.ts), its land (its terrain's atlas freed, glTerrain.ts dispose), its trees and things made anew, its grass, its
   old near land, its far land, its shadows and its land's map made again. No page of its own is made for a ship any more;
   the gate keeps its trip and its page under the tunnel. voyage.ts's approach, follow and swap are no longer called (removed with the hand-over,
   phase 6).
   What the page stopped for, and how it was taken out, timed in a headless Edge (a script beside the bench's, scripts/bench/browser.mjs), the free
   camera going over to seed 3000's planet II: the land's light as the new air's sky makes its table (glTrial.ts starLit, skyLight.ts manyTable,
   half a second): worked out ahead by a worker (airWorker.ts, world.ts `airAhead`, kept by air: skyLight.ts `keepMany`), and the land's last
   light held a few beats meanwhile (`HELD_LIGHT`); the forest's covers of the map (coverMap.ts coversOf, 0.1 s): worked out by the map's worker
   too and kept (`keepCovers`); what every scene makes the same (the gate and the DHD, 0.2 s; the grass's cards, 0.1 s; the gate's side and back,
   each model's corners): made once a page; the scene kept. The longest frame at the switch from 1.6 s to 0.15 to 0.2 s, then, the scene kept, 67 to
   75 ms (React making the page again, some 45 ms of it), a few of 40 to 58 ms after; `performance.mark('world switch')` marks it for a bench. Flown
   so (headless, the play log's `switch`, a picture): the free camera and the jumper from the gate's world to planet II; the jumper to the gate
   world's big moon (Moon b, 1,820 km), fallen 3 km after it onto its ground and at rest there, seated, its land a moon's (a picture); from outside
   Moon b's sphere back to World 3000; from planet II to World 3000. Seated each time, the jumper where it was, its view the same; the cockpit as
   the pilot left it (ships' dimmers, the head turned, the keys held: JumperHanded, flyHand.ts handedOn, the jumper's session). Put right after
   (2026-12-15; flown and timed in the packaged Stargate 3D Dev): over in the jumper, the camera is in his eyes where he sits from the first beat;
   eased up to him from the ground as after one who walks, the first two pictures were from 1.6 million km under the jumper, its cockpit nowhere in them,
   all that stands near the ground made for them (the longest frame 375 ms; now 67 to 83). The map's bounds for the planet terrain come from its worker
   too and are waited for (quadtree.ts `keepBounds`, 0.1 s). Flown fast far off a planet, the map's finer levels went over every tile of the faces it
   hardly faced (lod.ts `within`: 10 frames a second all the way in; now 60). Not heard: the sound across it. Tests: inPlace.test.ts,
   worldSwitch.test.ts (the air worked out ahead is the one the world has once placed), jumperCarried.test.ts.

## Option 3: one scene for the whole system

4. **The system's worlds held at once**, each at its stage (a dot, a disc, a ball, land) by where the eye is and how big it is in view, within a memory
   budget (the farthest let go first); the eye's frame the body whose pull holds it (space.ts), what is near drawn from the eye (farOrigin.ts).
5. **More than one land at once**: each world near enough or big enough in view drawn as land, its own terrain and tiles, culled and budgeted as the
   page's own is now (CLAUDE.md "What the player cannot see is not drawn"); a moon's land under the jumper with its planet's land in its sky, and the
   other way round. Where a ball is enough (its relief under a pixel), it stays a ball: measured.
6. **No hand-over**: no world is the page's own; the gate's world one body among the others; land streams in and out by distance, the swap point gone,
   and with it the matching the pages needed. Last, if the owner wants it: through the gate to another system, that system made in the same page under
   the tunnel.

## Working with the other sessions

Every phase touches much of `camera/`. While it is built: each session merges rebuild before it commits; no new module-level constant made of the world
(a seed, a body, a radius): read it where it is used, or make it again on `onWorld` (phase 1 on; worldBound.test.ts holds it); a new thing drawn for a world holds its own per world
(phase 2 on). Each phase merged as soon as it is done, so that the others build on it.

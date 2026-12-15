# 05. The land on the ground, and the first load (measured 2026-12-15)

The owner, on world 3000's planet 2: "when on the ground, where does the land ms from the GPU go"; then "find out what those 11ms are"; and "why it
takes so long to load initially, preparing the 3d view and the loading making the planet just before". Measured in Stargate 3D Dev (`--drive`), on
their RTX 4060 Ti. Nothing is changed yet.

## The land on foot: 13.8 ms of a 16.4 ms frame

2560 by 1440, High, planet 2 (`?seed=3000&body=1&land=0.0316,-69.8047&hour=21.7`), a low sun. The rest of the frame: what lies about 0.7 ms, grass 0.3,
sky 0.2. The land's program cut short after each of its stages, each stage's cost what it adds; and parts left out of it whole:

| Its stages, in order | Adds | Left out of the whole |
|---|---|---|
| Its vertices and triangles (one plain colour) | 0.5 ms | |
| Its climate, its slopes | 1.3 | |
| The relief finer than its mesh | 2.8 | 3.2 slower (below) |
| **Its craters** (a world without water alone) | **4.2** | how fresh they are (relief.ts `craterFresh`): saves **3.5** |
| Its covers | 0.4 | |
| Its light, its ground's colours | 0.9 | |
| **Its ground's textures** | **2.9** | saves 3.5; their depth alone (parallax) 2.0 |
| Shadows, lighting | 0.4 | |
| Lamps, the air, the rest | 0.4 | |

- Craters' freshness and the textures left out together: 7.0 ms, the two savings added.
- Freshness is worked out for every pixel of every frame: four lattices of craters, 27 cells each, though it never changes.
- The relief finer than the mesh is for land meshed coarser than 70 m. Left out, the land took 17.0 ms, in three loads of three: how the card's
  compiler lays the program out, not its arithmetic. Not explained further.
- The card's four samples a pixel (`?noaa`): 1.1 ms here (8.3 from 10 km up, land-up-close-plan/07).
- Not the cause, though suspected: the planet's far colours worked out over the near land's. Painted red where they are, nothing was.

**Keep the card busy when timing a part left out.** With less to draw the card catches up with the page and waits for its commands, and the timer
counts the wait: the same program read 10 to 16 ms from frame to frame, and savings came out as costs. Measured right with the land drawn twice more,
untimed, just before each timed draw; then every round agreed within some 0.5 ms. `landProfile.mjs` does not do this: its smaller differences are not sure.

## The first load: 69.5 s, 12.7 s once its programs are kept

World 3000 by its gate, the dev server. The browser keeps the programs it compiled, until a shader's text changes: then the first load again.

| | First | Again |
|---|---|---|
| "Making the planet…" | 8.0 s | 4.7 s |
| "Preparing the 3D view…" | 61.2 s | 7.8 s |

- **Preparing the 3D view** waits for 62 programs. Compiled alone, one after another: the land's **37 to 40 s**, the land's from 3 km up 28 s, where
  the trees and stones stand (treePlacesGlsl.ts) 18 s, the planet's from above 11 s; the 26 biggest together 132 s. All are asked for at once, so the
  land's, the last ready, shares the processor with the rest: 57 s.
- The old ground's program is never drawn: glTrial.ts's `else this.ground = ...` goes with `terrain && landTrials`, since 2026-12-11, so the page
  compiles it with the new terrain too (`prepare` makes no piece of it then). A small one: 1.6 s at most.
- The land's alone without one part: without any craters 30 s, without the planet's far land 27.5, without its ground's textures 29, without the
  craters' freshness 37.6.
- **Making the planet** is two things: its map in its worker, some 3 s; then the page held some 5 s as the 3D view starts, the old words still up: the
  galaxy's stars 2.1 s (world.ts `galaxySky`), the gate's signs' picture 1.1 s (symbols.ts `symbolAtlas`), the bloom's programs waited for 0.8 s
  (glBloom.ts `compile`, not through lib/glProgram.ts).
- Not looked into: what the 7.8 s of the second load wait for.

# 01. Today's code: how it is built, what is kept, what is left

Part of [RUST_PLAN](../RUST_PLAN.md). Read at a7a78a83 by five readings of the code (imports counted by a script, the main loop, the world's making, a frame's drawing, sound to network, tests and
plans). Paths from `web/src/tuner/camera/` unless given.

## Its size

410 files reached from `CameraTrial.tsx`, some 119,000 lines: `tuner/camera` 175 files and 54,600 lines, `lib` 73 and 21,900, sound 35 and 11,400, ships 22 and 6,100, characters 30 and 5,700, trees 5
and 4,400. `packages/shared` besides.

## What holds it back

| | What is there | What it costs |
|---|---|---|
| **Two knots** | `CameraTrial.tsx` (3,338 lines, imports 117 files): one closure with 110 changeable variables, and one beat of some 1,500 lines doing input, walking, flight, frames, travel, camera, sky, sound, HUD, drawing, figures, log, in a fixed order. `glTrial.ts` (2,892 lines, imports 79): every pass, its state, the light, shadows, worlds, the HUD's picking | Nothing in it can be tested, moved to another thread or changed alone |
| **The world is global** | 13 `export let` in `planet.ts`, then `globe.ts`, `land.ts`, `treePlaces.ts`, `cover.ts`, `world.ts`, `worldBlock.ts`... `setWorld`, `keepWorld`, `placeKept`, `within` swap them; 9 files hook in by `onWorld` | Two worlds only by swapping; one star system a page; a gate trip loads another page in a frame |
| **Results by the side** | `TREE`, `SLOPE`, `WATER_READ`, `OVER` in `land.ts`: a call leaves its other answers in shared places | No two calls at once |
| **Rules written twice** | Some 23 of land and placing, in TypeScript (64-bit) and GLSL (32-bit), and more of light and air; held together by tests that look for the same constants in the text | Every change made twice. Card and processor differ: millimetres mostly, whole cells where a rule jumps |
| **Four kinds of position** | The gate's chart (flat, its origin moving every 1.5 km), from the planet's middle (`Aloft`), from a body among the stars (`Far`), the free camera's own (`craft`, `FarEye`); `shift` over them | The hand-overs are the beat's most tangled 150 lines; things in 32-bit chart metres tear far out |
| **A beat as long as the frame** | Walking and flight cut each frame's time in steps, whose length changes with the frame | Not the same twice; no replay, no checking another player's |
| **Cycles** | globe, mapClient, worldMap, place, land, worldBlock, treePlaces, thingPlaces, mapWorker (9 files); globeMap and mapCraters; made, surface, surfaceTexture; galaxySky and its worker | The map's worker loads the walking code |
| **Made, read back, sent again** | Map tiles: drawn on the card, read back, uploaded to the other context. Trees and stones: worked out on the card, read back, culled by tile on the page, drawn | Beats late; card and page wait for each other |
| **Light and tone by shader** | Seven answers to the same sun (land, things, grass, leaves and rocks, gate, DHD, person, ship, moon rocks); each shader ends with its own exposure and tone; bloom and shafts after it | One light looks different by object. Bloom works on what is already toned. The ship takes no tree's or gate's shadow, and its lamps do not light its pilot |
| **Depth by slices** | `depthRange` in 2 or 3 slices, the scene drawn once a slice; the scene's depth drawn again for the kawoosh and again for the bloom | Draws doubled |
| **Units by hand** | 32 texture units, several shared by trust in the order (`5`, `22`, `23`, `25`, `26`, `28` to `31`) | A pass moved breaks another |
| **Programs** | 62 waited for; the land's the biggest; a variant is a text cut and pasted | The first load: 49 s on world 3000 |

## What is right, and crosses over

- **The land's design**: a cube's map and its plan, tiles each made alone, the quadtree of pieces with their parent's shape to move from, made so many a beat; lattices fixed to the planet.
- **Seeds**: each rule its own stream of whole numbers (`seededRandom`, `salts.ts`); hashes by face and cell.
- **The rule modules** that are pure: nearWater, riverBends, riverPixels, fire, craters, relief, wetGround, climate, valleys, coasts, skyLight, planetAir.
- **No world's number in a shader's text** (`World_`); programs by kind of world and by distance; the relief apart from the colours.
- **The pure parts of play**: jumperFly, jumperSpace, space, airSpeed, binds, the rig and its motion, onFoot, systemWorlds, ships' shapes and solids, `gate.ts`'s machine of 12 phases, the sound's jobs
  (`render.ts`), its score, its air and echoes.
- **One star's light** feeding the sky, the land and the meter; the eye's meter.
- **What was measured**: every cost and every thing tried in docs/frame-rate-plan and docs/land-up-close-plan. Read them before doing again what failed.

## What is left behind

The chart and its moves; `onWorld` and its hooks; frames of pages and their hand-over in the address; the skyline by sectors (the depth does it); transform feedback; the second graphics context;
`depthRange`; texture units; React's state in the beat; browser clocks, pointer lock, WebHID's permission; everything kept for Firefox.

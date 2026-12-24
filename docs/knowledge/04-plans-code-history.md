# Knowledge, part 04: plans and decisions; code, measures, history

Part of [KNOWLEDGE](../KNOWLEDGE.md), the way in to all we gathered: find your row, open that one file, read only the part you need.

## Plans and decisions

| What | Where |
|---|---|
| **What is wrong in the game**, mended or not | The Rust game: its tickets ([WORKFLOW, 8](../workflow/8-overview-plans-tickets.md)); before 2026-12-23, [a record](../bugs/the-rust-game-till-2026-12-23.md). Today's 3D game and the 2D's: [BUGS](../BUGS.md) |
| **What waits**, not started or put off, and why | [BACKLOG](../BACKLOG.md): [before the cutover](../backlog/01-before-the-cutover.md), [the worlds](../backlog/02-the-worlds.md), [the 3D game](../backlog/03-the-3d-game.md), [what the older sessions left, and what the owner was asked and never answered](../backlog/04-from-the-older-sessions.md) |
| The rebuild's phases, what must match the old app | [rebuild-plan/02](../rebuild-plan/02-3-phases.md) |
| **Every plan of the Rust game**, a row each, with where its phases are, in the nine categories of "Finishing the game", their sum (the owner's overview reads it) | [RUST_PLANS](../RUST_PLANS.md); the order they go in, and the work with no plan of its own: [rust-plan 14](../rust-plan/14-finishing-the-game.md) |
| Where a plan stands | its own index (`docs/NAME_PLAN.md`, `docs/rust-plan/NN-name.md`), then its phases' "Done": never here, where it would grow old |
| **The owner's standing rules** | CLAUDE.md (how to work, what must hold), [LOOK_RULES](../LOOK_RULES.md) (how it must look) |
| Their decisions, by subject: terrain | [terrain/10-13](../terrain/10-13-progress.md) (section 13) |
| planets and seeds · weather · sound | [planet-plan/01](../planet-plan/01-what-there-was.md) · [weather-plan/03](../weather-plan/03-the-clouds-as-the-time-is-moved-by-hand.md), the Rust game's [rust-weather-plan/13](../rust-weather-plan/13-questions.md) · [sound-plan/05](../sound-plan/05-the-violent-worlds-storms.md) |
| the land up close (D, E and G) | [05](../land-up-close-plan/05-decisions-and-risks.md), [08](../land-up-close-plan/08-each-pixel-once.md), [10](../land-up-close-plan/10-one-ground-at-every-distance.md) |
| the biomes (B) | [biomes-plan/06](../biomes-plan/06-decisions-and-risks.md) |
| the plants: how high, how thick, how they differ from world to world (B10 to B13) | [biomes-plan/06](../biomes-plan/06-decisions-and-risks.md) |
| the land from orbit · frame rate (F) | [planet-terrain-plan/04](../planet-terrain-plan/04-phases-5-to-8.md) · [frame-rate-plan/04](../frame-rate-plan/04-decisions-and-rules.md) |
| the gate · the DHD · the character ("What was chosen") | [GATE_PLAN](../GATE_PLAN.md) · [DHD_PLAN](../DHD_PLAN.md) · [character-plan/01](../character-plan/01-what-was-chosen.md) |

**Written, but on branches not merged yet**: nothing now (2026-12-13). A line a branch here (read with `git show <branch>:<file>`); once merged, its row goes in the tables above and its line here goes.

## Code, measures, history

| What | Where |
|---|---|
| **Where a file is and what it does** | [LAYOUT](../LAYOUT.md): [root and shared](../layout/01-root-and-shared.md), [server, mobile, desktop, CI](../layout/02-server-mobile-ci.md), [web core and sound](../layout/03-web-core-and-sound.md), [maps, land, sky, graphics](../layout/04-web-maps-land-sky-gl.md), [scene, gate, character, DHD](../layout/05-web-scene-gate-tools.md), [Play in 3D, the viewers](../layout/06-web-play-in-3d-and-viewers.md) |
| **Working beside the other sessions**: turns at the computer, notes that reach a session at work, who merges, one kind of build, names, plans, tickets, what to tell the owner's overview | [WORKFLOW](../WORKFLOW.md), a line a rule; each in full in `docs/workflow/` |
| **What the sessions' tokens go to**, what is right as it is, what would save and how much, how it is measured (2026-12-24) | [WORKFLOW, 9](../workflow/9-tokens.md) |
| Running the project, its API and realtime | [README](../../README.md) |
| **Where a frame's time goes** in Play in 3D, and how to measure it | [FRAME_RATE_PLAN](../FRAME_RATE_PLAN.md); from high up, [land 07](../land-up-close-plan/07-the-cost-from-high-up.md) and [09](../land-up-close-plan/09-each-pixel-once-built.md); on foot, and where the first load's time goes, [frame rate 05](../frame-rate-plan/05-on-the-ground-and-the-load.md); what the Rust game's weather would cost a frame, [rust-weather-plan/11](../rust-weather-plan/11-cost.md) |
| **WebGPU and Rust** for Play in 3D: what there is to convert, the architecture and textures it asks for, what it gives, phases; **the trial in Rust**, done: the land's pictures, times and compiling against WebGL's, what was learnt | [WEBGPU_PLAN](../WEBGPU_PLAN.md) (section 9) |
| **The Rust game's new light** (planned 2026-12-23): where today's game tones, mixes and lights by a rule of its own, with files; the design and its switch; steps, hours, the owner's choices | [rust-plan 15](../rust-plan/15-the-new-light.md), its parts in rust-plan/15-the-new-light/ |
| **Flying the jumper better** (agreed 2026-12-23, the outside camera first): its outside camera, the feel of speed, the arrival, its displays, marks on the land; phases | [rust-plan 16](../rust-plan/16-flying-better.md) |
| **The Rust game in the browser** (in hand since 2026-12-23), to replace Play in 3D completely: how it runs in a page, measured; threads in WebAssembly; what of the web's 3D code other tools use; serving it | [rust-plan 17](../rust-plan/17-in-the-browser.md); the page as built, ../rust/docs/systems/the-page.md |
| **Where mountains stand** (researched 2026-12-23, option A taken): ranges laid out as a planet's own, from orbit down to a valley; three options, one recommended in seven steps, hours, the owner's choices | [rust-plan 18](../rust-plan/18-where-mountains-stand.md) |
| **The suns** (researched and planned 2026-12-23, the owner's six choices taken as recommended): what the scene draws of a star today, the design on the new light's, the show's suns as a table and where it differs from the science, six steps with hours | [rust-plan 19](../rust-plan/19-the-suns.md), its parts in [19-the-suns/](../rust-plan/19-the-suns/01-what-there-is.md) |
| **The ground** (researched and planned 2026-12-23, the owner's eleven choices taken as recommended): the ground today read in the code (eleven kinds, where each lies, its cost), real ground by climate and rock, its ten states and each kind's answer, the design (a kind's card, two faces by place, kinds laid by the land's shape, the line with the weather), more kinds biome by biome (ice and clinker only), how the ground marks what stands on it and what crosses it (one rule for the gate, trunks, boots; prints), how to make textures that look good and do not look alike (part 9: why today's do, the recipe, the propositions a kind), the ground in layers (part 10, proposed 2026-12-24: how others lay stones and leaves on a base, how each sits in it, what it costs), seventeen steps with hours, risks, what to measure first | [rust-plan 20](../rust-plan/20-the-ground.md), its parts in [20-the-ground/](../rust-plan/20-the-ground/01-what-there-is.md) |
| **The sound, held against today's games** (researched and planned 2026-12-23, the owner's nine choices taken as recommended): what the Rust game's sound lacks, each sound from its place, the steps S1 to S11, the line with the weather's sound; the editor's audio tuner, which comes first | [rust-plan/21](../rust-plan/21-the-sound.md), [its steps](../rust-plan/21-the-sound/06-the-steps.md), [the audio tuner](../ascended-editor-plan/10-the-audio-tuner.md) |
| **How plants look, at home on the new ground** (researched and agreed 2026-12-24): why plants and the new ground look like two games (nine causes with their places in the code), the design (one scale of light, shade kept and painted, each plant its own, shared sheets of leaves and barks, the grass's turn to cards), family by family, what it costs and what may pay, the steps PL1 to PL8, the owner's five choices, how it is built on top of the light and the ground | [rust-plan/22](../rust-plan/22-how-plants-look.md), [the causes](../rust-plan/22-how-plants-look/01-the-causes.md), [its steps](../rust-plan/22-how-plants-look/06-steps-risks-choices.md) |
| **Play in 3D in Rust**: how today's code is built and what holds it back, the architecture to follow, the renderer, play, sound, budgets, tests, phases (its phases 0 to 9b done; the record: [the phases](../rust-plan/06-the-phases.md)); better land, edges smoothed over frames and crash reports, the sound's groundwork, planets from space, the jumper's HUD (its parts 08 to 12); **what is there now**, a page a system; **its weather**, a plan of its own | [RUST_PLAN](../RUST_PLAN.md); ../rust/docs/MAP.md; [RUST_WEATHER_PLAN](../RUST_WEATHER_PLAN.md) |
| **How long the Rust game takes to load**, part by part, what holds it up and what of it is kept on disk | [a world's load](../../rust/docs/systems/a-worlds-load.md) |
| What slowed the 2D game, browser by browser | [rebuild-plan/05](../rebuild-plan/05-admins-the-super-admin-and-unique-seeds.md) ("What the first logs found"), [GL_PLAN](../GL_PLAN.md) |
| Firefox and Floorp on the graphics card (Play in 3D dropped them, 2026-12-14: Chromium only, [GROUND_PLAN](../GROUND_PLAN.md) "What must hold") | [GPU_TERRAIN_PLAN](../GPU_TERRAIN_PLAN.md) |
| The old database: what its data looks like (counts only) | [rebuild-plan/01](../rebuild-plan/01-1-target-architecture.md) (section 2) |
| The old app | [LEGACY](../LEGACY.md); how the live one looks: `git show origin/dev:frontend/...` |
| **What was done each day** | [JOURNAL](../JOURNAL.md), then `git log` |

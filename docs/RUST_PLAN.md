# Stargate Galaxy in Rust: the architecture and the plan

(Play in 3D, until the owner named it so on 2026-12-17: the older name stands in what was written before.)

The owner, 2026-12-16 and 17: "Full rust for it, we'll use WebAssembly later for the web part"; "If we rewrite the game, it's to make it future proof, so we don't hit hard limits later on"; "we'll
need a plan and an architecture to follow, to do it properly (the current version is based on a test, the rust conversion will need to take it more seriously and have a flawless, optimized
architecture to get the most out of the conversion)"; "Plan it for the code to be optimized and robust, it doesn't need to be readable by humans, but make it as efficient as possible in the plan".

**What it covers** (the owner, 2026-12-17: "It's only for Play 3D, 2D game not part of it, also multiplayer isn't a focus for now, but the architecture will need to plan for it later on"): Play in 3D alone; playing
together is planned for, not built.

**Where it stands** (branch `rust-conversion`, 2026-12-23): the conversion's phases 0 to 8 are done, 9a and 9b too: the game is played in Rust, from the ground to space and through the gate. What is left is [Finishing the game](rust-plan/14-finishing-the-game.md) and, after it, [the weather](RUST_WEATHER_PLAN.md). Part 06 has each phase's figures. What is there now, system by system: `rust/docs/MAP.md`.
Every plan here was held against the code on 2026-12-23: a page's own "Where it stands", at its top, says what of it is built.
The owner, 2026-12-17: "And do all phases without asking me to continue if all goes well": from phase to phase to the end of 9, where part 06's end of each is met; what stops it is in part 06, "Going on". Since 2026-12-23 each phase left has its session and begins as part 14 says.
Today's code was read at a7a78a83 (2026-12-17), nothing run; what is a target or a guess says so.

**The index.** Read the part you work in, and part 02, which binds every part.

| Part | What it holds |
|---|---|
| [01-today.md](rust-plan/01-today.md) | How today's code is built, measured: what holds it back, what is kept, what is left behind |
| [02-the-architecture.md](rust-plan/02-the-architecture.md) | The laws; the crates and who may use whom; a world as a value; one kind of position; rules written once; what must be the same for every player; threads, memory, caches |
| [03-the-drawing.md](rust-plan/03-the-drawing.md) | The renderer: the packet it draws from, its passes, its data on the card, its light, what picks what is drawn, its programs |
| [04-the-living-parts.md](rust-plan/04-the-living-parts.md) | The fixed beat, bodies and ships, the gate and travel, sound, screens, network, saving |
| [05-fast-and-sound.md](rust-plan/05-fast-and-sound.md) | Budgets, what is measured by itself, how failures are met, the tests and what crosses over from today's |
| [06-the-phases.md](rust-plan/06-the-phases.md) | The order, what each phase ends with, times, what runs side by side, risks, what the owner decides |
| [07-the-docs.md](rust-plan/07-the-docs.md) | Every system of the game documented as our own framework: the pages, what each says, the tests that keep them true and the code from knotting, how a session works |
| [08-better-land.md](rust-plan/08-better-land.md) | Better land and details (finer shapes, erosion, grounds, grass, lights, tracks, caves): how each fits, which come during the conversion, which after |
| [09-edges-and-crash-reports.md](rust-plan/09-edges-and-crash-reports.md) | Crash reports; edges smoothed over several frames, today's four samples gone; DLSS; menus and options streamlined |
| [10-sound.md](rust-plan/10-sound.md) | The sound's groundwork: how it gets to the ear, wide sounds, the mixer, the place kept for the weather, recordings and their terms |
| [11-planets-from-space.md](rust-plan/11-planets-from-space.md) | Planets from space to the ground (phase 5b): their look from high up, the air, how detail changes unseen on the way down, how it is judged |
| [12-the-jumpers-hud.md](rust-plan/12-the-jumpers-hud.md) | The jumper's HUD built into its glass (phase 8's HUD): how it is drawn, its seven phases, built, and the polish, its last mends in hand, a page each |
| [13-one-flow-from-space.md](rust-plan/13-one-flow-from-space.md) | One flow of detail from space to the ground (the owner, 2026-12-22): how realistic games and papers do it, why ours shifts, a design and its steps (0 to 6 done; what was built, with its figures: [13-one-flow-from-space/what-was-built.md](rust-plan/13-one-flow-from-space/what-was-built.md)) |
| [14-finishing-the-game.md](rust-plan/14-finishing-the-game.md) | **Every plan left, in nine categories** (a sum of [RUST_PLANS](RUST_PLANS.md), never told by hand): the work that has no plan of its own, in what order all of it goes and why |
| [15-the-new-light.md](rust-plan/15-the-new-light.md) | **The new light** (researched 2026-12-23, nothing built): the light as it is today, the design (one picture of light in floats, one pass that tones with the game's own curve, one function for the light that comes in, lamps by squares, shade in the air), its steps behind a switch, the owner's choices; its parts in [15-the-new-light/](rust-plan/15-the-new-light/) |
| [16-flying-better.md](rust-plan/16-flying-better.md) | **Flying better** (agreed 2026-12-23; its displays being built first, the outside camera next): the jumper's outside camera, the feel of speed, the arrival, displays as quick as Elite's, what lies on the land; what was found (Canonn's measures of supercruise beside ours, NASA's tests, cameras) |
| [17-in-the-browser.md](rust-plan/17-in-the-browser.md) | **In the browser** (in hand since 2026-12-23): the same game in a page of the site, taking Play in 3D's place completely (the owner, that day); where it stands, threads, what of the web's 3D game goes and when, serving it |
| [18-where-mountains-stand.md](rust-plan/18-where-mountains-stand.md) | **Where mountains stand** (researched 2026-12-23; option A agreed and begun that day): the owner finds the mountains repetitive and noisy, and the measures say so at every size; belts each with an age and an inside, old ones as edges that were, low land, noise under the rivers, a grain; two dearer options; the owner's choices (17 is the browser version's, on its own branch) |
| [19-the-suns.md](rust-plan/19-the-suns.md) | **The suns** (researched and planned 2026-12-23, the owner's choices taken; nothing built): the rules know ten kinds of star and the scene draws one sun; each kind its own sight from a planet, in space and from close, on the new light's design; the show's suns; six steps, 31 to 53 hours as a guess. Parts in [19-the-suns/](rust-plan/19-the-suns/01-what-there-is.md); the science and the techniques in [render tricks 17 and 18](RENDER_TRICKS.md) |
| [20-the-ground.md](rust-plan/20-the-ground.md) | **The ground** (researched and planned 2026-12-23; the owner's choices taken; nothing built): eleven kinds painted twice and used once, laid by chance, with no state; the design: a card of numbers a kind, two faces chosen by the place, kinds laid by the land's shape, five amounts from the weather and never a look, the same near and far; more kinds only for ice and lava; how the ground marks what stands on it (the gate's foot, trunks, boots) by one rule; how to make textures that look good and never alike, chosen by the owner from pictures before the rest; since 2026-12-24 a proposal to lay the ground in layers, a base and the stones, sticks or leaves on it; seventeen steps, some 76 to 120 hours as a guess with the weather's share. Parts in [20-the-ground/](rust-plan/20-the-ground/01-what-there-is.md); the tricks in [render tricks 19 to 21](RENDER_TRICKS.md) |
| [21-the-sound.md](rust-plan/21-the-sound.md) | **The sound, held against today's games** (researched and planned 2026-12-23; the owner's choices taken; nothing built): the groundwork of 10 stands; the sound hears one biome and one ground a world and is told nothing of the map's covers, water and trees; thirteen gaps, each with how much a player hears it; made, recorded or grains, sound by sound; how a place sounds by hour, season, weather and air; the 32 covers one by one; each sound from its place; free recordings and their terms; eleven steps after the editor's audio tuner, some 66 to 100 hours as a guess. Parts in [21-the-sound/](rust-plan/21-the-sound/) |
| [22-how-plants-look.md](rust-plan/22-how-plants-look.md) | **How plants look, at home on the new ground** (researched and proposed 2026-12-24; not agreed by the owner, nothing begun, no row among the plans): plants are flat shapes lit by another rule than the ground, with no shade where they stand; the mends: one scale of light, shade worked out when a plant is grown and painted on its ground, each plant a little its own, ten shared sheets of leaves and barks by the Texture Viewer's way (14 MB), the grass's turn to cards; 0.2 to 0.5 ms more where plants fill the view unless the outline read pays, all guesses until its first step measures; eight steps, 67 to 101 hours as a guess. Parts in [22-how-plants-look/](rust-plan/22-how-plants-look/) |
| [RUST_WEATHER_PLAN](RUST_WEATHER_PLAN.md) | The weather, a plan of its own (2026-12-22, nothing built): seeded by place, the same for all, drawn from the ground to orbit and heard; its phases "weather 1" to "weather 14" |

**In short**
1. **Nothing is global.** A world is a value one can have several of. Today it is 13 module variables that 9 modules follow by hand.
2. **A rule is written once** and runs on the processor and the card. Today some 23 are written twice, in two languages.
3. **One kind of position**, 64-bit, in a named frame. Today four, handed over by hand in the middle of the main loop.
4. **The game and its drawing meet at one packet a frame.** Today one function of 1,500 lines does both.
5. **The game goes at a fixed beat**, 120 a second, whatever the frame rate. Today physics follow each frame's length.
6. **The card picks what is drawn**; nothing is read back from it to draw. Today trees and stones go card, page, card.
7. **One light, one scene in linear light, one tone at the end.** Today each shader lights and tones its own.
8. **Nothing is allocated, compiled or waited for during a frame**, and tests hold it.
9. **Every system has its page**, read before it is touched and kept true by tests; files and functions have a length they cannot pass. Today nothing stopped two files from taking in the whole game.

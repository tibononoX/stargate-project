# The Rust game's plans, a row each

Every plan of the Rust game (Stargate Galaxy), finished ones too. The owner's overview reads its page Plans from this table and from the pages it links (the owner, 2026-12-23: "an overview
of ALL the plans we have for rust, for quick viewing and progression bars"; [the overview](../rust/docs/systems/the-overview.md)). Nothing else has to be told: write each plan's page as usual.

- **A new plan: its row here, in the same change.** "Its phases": links to the sections that list them (a table with a phase a row, headings "A1. Name", or a numbered list), and to the pages that say how they went.
- **A phase is done, or in hand, where its own row or heading says so in bold** (**Done**, **Built**, **Begun**), or a sentence of those pages does: "Step 3, done", "A7 and A8 built", "Slice 4, at work".
- **"How it stands"**: only what those pages don't say in such words; in the same words here, then anything more in plain ones.
- **A plan is given to a session, or left by it: its line in "Who works on them"**, below, the same day (the owner, 2026-12-23: "plans should show somewhere which sessions are currently
  contributing to it"). The session's title exactly as the Claude app has it, several cut by commas; a session renamed is renamed here. Whether it is at work the overview sees by itself.

The plan followed now, "Finishing the game" ([14](rust-plan/14-finishing-the-game.md)), with its steps, is told to the overview by `scripts/tell.mjs` ([WORKFLOW](WORKFLOW.md), section 8): it takes its work from the plans below, and is not in the table.

| Plan | In plain words | Its phases | How it stands |
|---|---|---|---|
| One flow from space | Detail that flows from space down to your feet, with nothing changing in sight | [steps](rust-plan/13-one-flow-from-space.md#the-steps), [what was built](rust-plan/13-one-flow-from-space/what-was-built.md) | |
| The jumper's HUD | Flight, hover, space and places shown on the jumper's own glass | [phases](rust-plan/12-the-jumpers-hud.md#the-phases) | |
| The Ascended Editor | A program of its own to see and set all that the game makes: worlds, plants, stones, models | [phases](ascended-editor-plan/04-the-phases.md), [the Planet Viewer's](ascended-editor-plan/05-the-planet-viewer.md#phases), [the Model Viewer's](ascended-editor-plan/06-the-model-viewer.md#its-phase), [driven while open](ascended-editor-plan/07-driven-while-open.md), [driven by goals](ascended-editor-plan/08-driving-by-goals.md#the-phases), [the Texture Viewer's](ascended-editor-plan/09-the-texture-viewer.md#its-phase), [in short](ASCENDED_EDITOR_PLAN.md) | A1, A2 and A3 done. |
| The plant maker | Grass, cacti, bamboo, mushrooms, stones, bushes, small plants and climbers, each world its own | [slices](PLANT_MAKER_PLAN.md#the-slices) | Slices 0 to 8 done. What is left of them is in "Finishing the game", "Plants and stones". |
| Trees from a seed | Each world its own species of trees, no two alike | [phases](SEEDED_TREES_PLAN.md#the-phases) | Phases 1 to 4 and 7 done: the trees are in the game, and all that grows was the plant maker's. Trees that never look like their neighbour are in "Ready to play", with more of everything; those that glow at night wait in the backlog. |
| Trees that bend, sag and fall | Trees that lean to the light and the wind, boughs that sag, fallen trunks laid along the ground | [phases](seeded-trees-plan/10-light-wind-and-weight.md#phases) | |
| The new light | Everything lit the same way, the colours set once at the end, shade in the air between peaks; today's look kept behind a switch until the owner's yes | [steps](rust-plan/15-the-new-light/03-the-steps.md#the-steps), [in short](rust-plan/15-the-new-light.md) | Planned on 2026-12-23, its choices settled by the owner that day; nothing built: a phase of "Finishing the game". |
| The suns | Each kind of star its own sight, from a planet, in space and from close: its colour, edge, face, corona and flares, a black hole's disc, two suns' shadows; the show's suns | [steps](rust-plan/19-the-suns/04-the-steps.md#the-steps), [in short](rust-plan/19-the-suns.md) | Researched and planned on 2026-12-23; nothing built; the owner took all six choices as recommended the same day: a phase of "Finishing the game", after the new light. |
| The ground | Every kind of ground in every climate, varied and believable, ready for the weather, at a low cost: two faces a kind chosen by the place, kinds laid by the land's shape, a card of numbers a kind, wet, puddles, frost and drought from five amounts; ice and clinker new; one rule for how the ground marks what stands on it and what crosses it | [steps](rust-plan/20-the-ground/06-the-steps.md#the-ground), [in short](rust-plan/20-the-ground.md) | Researched and planned on 2026-12-23; nothing built; the owner took all eleven choices as recommended the same day. **First come its textures, seen in the editor's Texture Viewer and chosen by the owner from pictures** ([part 9](rust-plan/20-the-ground/09-making-the-textures.md#the-steps)); its look waits for that. Its two steps on speed are in "Finishing the game", "Speed"; its textures and look in "The land"; its gloss in "Ready to play"; the rest comes with the weather. |
| Flying better | The jumper: a better outside camera, speed that is felt and read, quicker displays, marks laid on the land | [phases](rust-plan/16-flying-better.md#the-phases), each phase's steps in its parts 3 to 7 | Agreed on 2026-12-23, the outside camera first; begins once the jumper's HUD is done. Nothing built. |
| In the browser | The same game in a page of the site, taking the place of today's Play in 3D completely | [phases](rust-plan/17-in-the-browser.md#the-phases) | What makes it fast agreed on 2026-12-23 (its first five phases). The browser's fast sums: done. In hand: its shaders made side by side, the jobs' own threads. |
| Where mountains stand | Ranges laid out as a planet's own: each its age and its shape, old ones across the continents, plains at their feet, valleys that drain | [steps](rust-plan/18-where-mountains-stand.md#the-steps-of-option-a), [in full](rust-plan/18-where-mountains-stand/02-the-steps.md#option-a-recommended-order-in-what-there-is) | Option A agreed on 2026-12-23, the planet's layout first: in "Finishing the game", "The land", before the owner's walk. Steps 1 to 4 done and merged (2026-12-23): ready for the walk; steps 5 to 7 wait for the owner's word after it. |
| The weather | Weather that is the same for everyone, by planet: clouds, rain, snow, fog, storms, seen from the ground to orbit, and heard | [phases](rust-weather-plan/12-phases.md) | Nothing of it is in the game yet, and no phase has its OK. What one can see comes after the new light and the suns; its calculations could start earlier (the owner, 2026-12-23). First a planet's weather seen from orbit behind a switch, after some 12 to 20 h; some 50 to 85 h in all, a guess. [Checked on 2026-12-23](rust-weather-plan/18-the-check-of-2026-12-23.md), its advice taken that day. |
| Better land | Finer shapes, erosion, new grounds, tracks, caves | [items](rust-plan/08-better-land.md#the-answer) | Items 1, 3, 4, 6, 7 and 8 done. 2 was measured, and not worth building then. Of 10, the moss, the small stones and the litter are in. The many lamps (5) come with "The new light", more of everything (11) in "Ready to play". Erosion over a whole planet, tracks and caves wait in the backlog. |
| Smooth edges, DLSS, crash reports | Edges smoothed over several frames, reports kept when the game stops, simpler menus, DLSS | [items](rust-plan/09-edges-and-crash-reports.md) | Items 1, 2, 3 and 5 done. DLSS comes with the finishing touches. |
| The sound's groundwork | How sound gets to the ear, a mixer, each biome's wind, animals and water where they are | [steps](rust-plan/10-sound.md#how-it-goes-in-phase-7) | Steps 1 to 4 done. The families of sounds made again come later, with the weather. |
| Planets from space | Air, mountains, colours, borders and water that look right from orbit, and a way down with no pops | [steps](rust-plan/11-planets-from-space.md#when-during-as-a-phase-of-its-own-after-play) | Steps 1 to 6 done. What was left of them is in "Finishing the game", "The land" and "Speed". |

## Who works on them

Only those given to a session, and not finished.

| Plan | Whose |
|---|---|
| Finishing the game | [phase by phase](rust-plan/14-finishing-the-game.md) |
| The jumper's HUD | UI - Jumper HUD |
| Flying better | UI - Jumper HUD |
| In the browser | Game - Browser version |
| Where mountains stand | Game - Rust conversion |
| The Ascended Editor | Tool - Ascended Editor |

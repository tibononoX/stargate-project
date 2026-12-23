# 14. Finishing the game: all that is left before it takes the web game's place

Part of [RUST_PLAN](../RUST_PLAN.md). The plan the owner's overview shows first, "Finishing the game" ("The plan followed now" until 2026-12-23).

**Where it stands, step by step, is in the overview alone** (its page Plans; `node scripts/tell.mjs steps`), told as [WORKFLOW](../WORKFLOW.md), 8 says: never here, where it would soon be wrong. Here: what it
holds, why in this order, and where each phase's work is written.

## Where it comes from

The evening of 2026-12-22 the owner asked "What's left of our plans?", then gave the order: "let it finish the space to ground plan, then once done make it continue and finish phase 9 of
rust conversion"; "bugfixes and optimization pass"; "have it do phase 10 as well after optimization"; "And yes I'd add the rework of the suns"; the plants going on beside. Then "display the
remaining "phases" [...] minimum of 7 phase for the gate and maximum of 9". It was put in better order the next day (the owner: "reorganize this plan and name it better"), and again that
afternoon, once each kind of work had its own session (the owner, of the bugs: "That part is being taken care of already, can you reorgranize the "Finishing the game" plan with the new workflow we have
currently?").

## The eleven phases, in order

One phase, one session: phases of different sessions go on side by side, those of the same session one after the other.

| Phase | What it holds | Written in | Whose |
|---|---|---|---|
| 1. The clock at real time | A day on Earth lasts 24 hours, every world's its own real length, the same moment for all players; holding, speeding or picking the hour for debugging alone | [04](04-the-living-parts.md), its first section | Game - 3D design |
| 2. The land | One flow of detail from space to one's feet; where mountains stand, the planet's layout; then the owner's walk; its last details: the snow's ridges, mountains at every size, small stones, moss and soil round the rocks; the ground: its textures chosen by the owner from pictures, then every kind varied and lying as the land has it | [13](13-one-flow-from-space.md); [18](18-where-mountains-stand.md), steps 1 to 4; [20](20-the-ground/06-the-steps.md), T1 to T4, then G3 to G5, G7, G14, G15, G17; [06](06-the-phases.md), 9b and 9c's item x | Game - Rust conversion |
| 3. Plants and stones | Each world its own kinds, a family at a time; the old models out; the wind in them | [PLANT_MAKER_PLAN](../PLANT_MAKER_PLAN.md) | World - Plant generator |
| 4. Through the gate | A ride as long as the loading; woods and plants there as one steps out | [06](06-the-phases.md), 9c's items v and w | Game - Rust conversion |
| 5. The jumper | The HUD's nine mends, then flying better: the outside camera, the feel of speed, the arrival, the displays, marks on the land | [12](12-the-jumpers-hud.md), its polish; [16](16-flying-better.md) | UI - Jumper HUD |
| 6. Speed | Measured in every kind of view, the slowest first; the look unchanged | [13, what was built](13-one-flow-from-space/what-was-built.md), its table of costs; [20](20-the-ground/06-the-steps.md), G1 and G2 | Debug - Optimization |
| 7. The new light | Everything lit the same way, the colours set once at the end; shade in the air between peaks | [15](15-the-new-light.md) | |
| 8. The suns | From planets, in space, from close; each kind of star | [19](19-the-suns.md) (planned 2026-12-23, its choices taken); [06](06-the-phases.md), "To do after phase 9" | |
| 9. The sound | An audio tuner in the Ascended Editor; the sound told of the land it is on; then a family at a time, heard and chosen by the owner before it goes in the game | [21](21-the-sound/06-the-steps.md); [the tuner](../ascended-editor-plan/10-the-audio-tuner.md) | |
| 10. Ready to play | More grass, stones, saplings and dead wood; what the first plan's phases left over; the older mended bugs checked; the wormhole's look and sound; the ground's gloss; quality levels; a lost card; DLSS; the installer | [06](06-the-phases.md), 9c, phase 10 and "Left for later"; [09](09-edges-and-crash-reports.md), 4; [20](20-the-ground/06-the-steps.md), G6 | |
| 11. In the browser | The same game in a page of the site, then in Play in 3D's place | [17](17-in-the-browser.md) | Game - Browser version |

It ends when the owner plays it in place of the web game, on their computer and in the browser. After it: [the weather](../RUST_WEATHER_PLAN.md). Its place was said anew on 2026-12-23 (the owner): nothing of it that one can see before "The new light" and "The suns"; its calculations change nothing in the game and could start earlier; each of its phases begins on its own OK, and none has one ([its order](../rust-weather-plan/12-phases.md#the-order)).

## Beside them, all along

Work with no end is no phase: it has a session that stays, and a page of the overview of its own.

- **Bugs**: Debug - Tickets, from the page Issues. Each session closes the tickets it mended ([WORKFLOW](../WORKFLOW.md), 8). A failing test is a ticket too. Until 2026-12-23 this was phase 5, "Bugs": its first and
  third steps are that page now; its two with an end, what the earlier phases left over and the older mended bugs looked at (the owner, that day, asked whether to do it then: "Not now"), are in Ready to play.
- **Merging**: Tool - Merging. **What to look into or plan next**: Doc - Research and plans. A plan it writes comes in here once the owner agrees to it, never before.

## Why in this order

- **The clock at real time is first** (the owner, 2026-12-23: "The realtime clock needs to be done", then "Can you move it as a priority feature? So that realtime is implemented soon?"): it needs nothing of the
  other phases, and its session's turns went before the others' until it was merged, the same day ([WORKFLOW](../WORKFLOW.md), 1). A player no longer holds nor speeds it; the options' "The hour here" leaves their menu with it.
- **The land is one phase**: "Space to the ground" had only the owner's walk left, and the last details are the same session's, on the same ground, to be walked over at once.
- **The mountains' layout comes before the walk** (the owner, 2026-12-23: "Yes, before my walk"): it moves every world's land, so a walk before it would be to do again. The inside of a range (steps 5 to 7 of 18) is agreed too; when, the owner says after the walk.
- **The ground came in on 2026-12-23** (the owner, of its plan's choices: "Yes, all of them"), a share in each phase it leans on: what gives time back in Speed, timed before anything is built; the look in The land, once the owner has chosen each texture from pictures ("before going further in the ground work", the same day) and after the mountains' layout,
  which moves the hollows and rises it follows; the gloss after the new light, or it would be built twice; what answers the rain with the weather.
- **The sound came in on 2026-12-23** (the owner, of its plan's choices: "Yes, all of them"), a phase of its own since it leans on no other: the tuner is Tool - Ascended Editor's, after the Texture Viewer; its first two steps need no listening. The weather's sound stays the weather's,
  the wormhole's own stays in Ready to play.
- **The jumper and the browser came in on 2026-12-23**, the day the owner agreed to the first ("Have [UI - Jumper HUD] work on that whole plan when it's done with its current one") and said what the second is for ("The browser version should replace completely the Play in 3D from the current rebuild branch").
- **Speed stays a phase**, though its session stays too: its steps have an end, the views over their budget. What the light, the suns and the added plants cost is measured again with the quality levels.
- **Quality levels, DLSS and the installer come late**: the light, the suns and the added grass and stones change what a frame costs, so levels set before them would be set again.
- **More of everything comes after the plants**, whose new kinds it multiplies, and beside the quality levels, which say how much each card can bear.
- **The browser is last for its end alone**: its first phases go on now, each on the owner's yes; taking Play in 3D's place waits for all the rest.
- **The light and the suns stay behind a switch** until the owner's yes, today's look kept meanwhile.
- **The wormhole's look and sound** are in Ready to play, not in Through the gate (the owner, 2026-12-23: "Wormhole visual and sound itself will need some more improvements but that's for later").
- **DLSS waits**: NVIDIA's terms are the owner's to accept ("It'll wait").

## Changing it

A step begun, done or added: `scripts/tell.mjs`. A phase moved, renamed, or its work given to another: the table above, in the same day. Another page names a phase by its name, never by its number, which moves.
A step keeps its own name there (`p6-03`) when it moves to another phase, so the figure in it is not its phase's. Hours are guesses, those of the pages linked; Ready to play has half of what was guessed for Bugs, with half of its steps. The plans
of before are kept beside the overview's files (`plan-2026-12-23-before.json`, `plan-2026-12-23-morning.json`).

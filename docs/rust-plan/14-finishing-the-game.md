# 14. Finishing the game: all that is left before it takes the web game's place

Part of [RUST_PLAN](../RUST_PLAN.md). The plan the owner's overview shows first, "Finishing the game" ("The plan followed now" until 2026-12-23).

**Where it stands, step by step, is in the overview alone** (its page Plans; `node scripts/tell.mjs steps`), told as [WORKFLOW](../WORKFLOW.md), 8 says: never here, where it would soon be wrong. Here: what it
holds, why in this order, and where each phase's work is written.

## Where it comes from

The evening of 2026-12-22 the owner asked "What's left of our plans?", then gave the order: "let it finish the space to ground plan, then once done make it continue and finish phase 9 of
rust conversion"; "bugfixes and optimization pass"; "have it do phase 10 as well after optimization"; "And yes I'd add the rework of the suns"; the plants going on beside. Then "display the
remaining "phases" [...] minimum of 7 phase for the gate and maximum of 9". It was put in better order the next day (the owner: "reorganize this plan and name it better").

## The nine phases, in order

| Phase | What it holds | Written in | Whose |
|---|---|---|---|
| 1. Space to the ground | One flow of detail from space to one's feet; ends with the owner's walk | [13](13-one-flow-from-space.md) | Game - Rust conversion |
| 2. The land's last details | Snow's ridges, mountains at every size, coasts, frozen lakes, floes; the ground's small stones, moss and soil round the rocks | [06](06-the-phases.md), 9b and 9c's item x | Game - Rust conversion |
| 3. Plants and stones | Each world its own kinds, a family at a time; beside the others, not after them | [PLANT_MAKER_PLAN](../PLANT_MAKER_PLAN.md) | World - Plant generator |
| 4. Through the gate | A ride as long as the loading; woods and plants there as one steps out | [06](06-the-phases.md), 9c's items v and w | Game - Rust conversion |
| 5. Bugs | The tickets, the worst seen first; the mended ones looked at; failing tests; what the phases forgot | The overview's page Issues; [06](06-the-phases.md), "Left for later" | Debug - Tickets |
| 6. Speed | Measured in every kind of view, the slowest first; the look unchanged | [13, what was built](13-one-flow-from-space/what-was-built.md), its table of costs | Debug - Optimization |
| 7. The new light | Everything lit the same way, the colours set once at the end; shade in the air between peaks | [15](15-the-new-light.md); before it, [06](06-the-phases.md), phase 10 | |
| 8. The suns | From planets, in space, from close; each kind of star | [06](06-the-phases.md), "To do after phase 9" | |
| 9. Ready to play | More grass, stones, saplings and dead wood; quality levels; a lost card; DLSS; the installer | [06](06-the-phases.md), 9c and phase 10; [09](09-edges-and-crash-reports.md), 4 | |

It ends when the owner plays it in place of the web game. After it: [the weather](../RUST_WEATHER_PLAN.md).

## Why in this order

- **Bugs and speed are two phases**: each has a session that stays, and they go on beside the others. Measuring what costs most was asked twice; it is once, under Speed.
- **Quality levels, DLSS and the installer come last**, moved from before the light: the light, the suns and the added grass and stones change what a frame costs, so levels set before
  them would be set again.
- **More of everything comes after the plants**, whose new kinds it multiplies, and beside the quality levels, which say how much each card can bear.
- **The light and the suns stay behind a switch** until the owner's yes, today's look kept meanwhile.
- **DLSS waits**: NVIDIA's terms are the owner's to accept ("It'll wait").

## Changing it

A step begun, done or added: `scripts/tell.mjs`. A phase moved, renamed, or its work given to another: the table above, in the same day. A step keeps its name there (`p6-03`) when it moves to another
phase, so the figure in it is not always its phase's. The plan before 2026-12-23 is kept beside the overview's files (`plan-2026-12-23-before.json`).

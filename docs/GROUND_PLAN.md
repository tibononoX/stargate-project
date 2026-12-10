# The ground, redone (asked for by the owner, 2026-12-08)

"A whole redo of the ground, to put it up to date with the graphics, sounds etc. We'll need new assets, more detail and coherence, generation driven
procedurally by real data and a believable ground in our art style."

**Not started.** The owner, 2026-12-08: "Go 3D, add it to the plan but don't start any work yet". Every phase waits for their OK, the first one too.

**Tried in the free camera's trial** (the owner's request, 2026-12-08: "improve the ground a lot now, and the lighting, to make it on par with the 2d version"; `web/src/tuner/camera/`, one forest world in its summer, nothing of it
in the game): `turf.ts` (what the ground is at each place, one answer for its pixels and its blades; grass bending in the wind and underfoot), `things.ts` (firs, trees, ferns, flowers, mushrooms, stones, logs, made by code, rougher
far off), `light.ts` (the 2D land's light shared between the sun or a moon and the sky; stone and people shaded by the game's own rules, the sky's blue as low as the 2D shows it, the sun's glare in the air), shadows near and far, the clouds' drifting over the land. Phase 0 can start from it.
**Its cost** (the owner's request, 2026-12-08: "optimize ... without sacrificing visual quality"; an RTX 4060 Ti, 1920 x 1080, a frame): 8 to 12 ms down to 1.5 to 2.6, the same picture. Only what the eye sees is drawn (`cull.ts`), each kind by a
program of its own, the air and the clouds' shadows worked out at the corners; the near and far shadows kept until one has gone some way, whoever walks in a map of their own; the sky's clouds a strip a beat (`lib/glDecks.ts` `strips`), only the half one sees.

**The index.** The text is in HTML files in [docs/ground-plan/](ground-plan/), one per part (the owner's rule, 2026-12-10: every .md is an index,
CLAUDE.md): read only the part you need.

| Part | What it holds | Lines |
|---|---|---|
| [01-what-was-chosen-the-owner-2026-12-08.html](ground-plan/01-what-was-chosen-the-owner-2026-12-08.html) | What was chosen (the owner, 2026-12-08) · What is wrong today (looked at on twelve real worlds, clear weather, 2026-12-08) · The idea: one ground, in metres · The phases · Never a downgrade (the owner, 2026-12-08) · The gate in the free camera's world (2026-12-08 and 09) · What must hold · The first planet, whole (the owner, 2026-12-09: "build me the 1st planet then, I want to be able to take the freecam out in space, and see realistic light, like we do on the 2d sky so far") · Its land from its geology (the owner, 2026-12-09: "realistic terrain formations, and realistic biome repartition, deduced from real parameters ... keep the planet static"; then "just drop the original test map and let the new planet map generate the terrain"; "you can move the gate anywhere, your focus is realistic terrain") · What the 3D world is to become (the owner, 2026-12-09: "we'll come to that"; nothing started) · Not settled | 179 |

# The planet's terrain, in phases

The owner's request, 2026-12-09: implement the terrain research (docs/TERRAIN_RULES.md sections 3.8 to 3.11: mountain ranges, deep time, rivers,
lakes; commit f8e22b7 on the research's branch), "again data driven, add any parameter you need to the planet", "in phases to follow instead of trying
to oneshot everything". What is already there: the planet's map from its geology (frozen plates, continents, ranges, volcanoes, its sea, warmth and
rain; `web/src/tuner/camera/globeMap.ts`), its finer levels round the eye (`lod.ts`, made in a worker), the star system viewer showing each step
(`web/src/tuner/system/`). GROUND_PLAN.md says how the 3D world carries it.

Every phase: data from the world's own facts (shared `geology.ts` and the map), new draws only from their own streams (TERRAIN_RULES section 8),
places by hash, never a running sequence; tests; the viewer shows it; its cost measured where the graphics card or the page pays; its own OK
before the next one (the working rules).

**The index.** Its text is in [docs/terrain-plan/](terrain-plan/), one file per part (the owner's rule, 2026-12-10, CLAUDE.md): read only the part
you need.

| Part | What it holds | Lines |
|---|---|---|
| [01-phase-1-the-planet-s-history-and-tides-a.md](terrain-plan/01-phase-1-the-planet-s-history-and-tides-a.md) | Phase 1: the planet's history and tides, as data (done 2026-12-09) · Phase 2: mountain ranges' look (done 2026-12-09) · Phase 3: water's way on the first level (done 2026-12-09) · Phase 4: valleys carved (done 2026-12-09) · Phase 5: water in 3D (done 2026-12-09) · Phase 6: the gate placed on the planet as it is (done 2026-12-09) · Phase 7: rivers' and lakes' shapes (done 2026-12-09) | 166 |
| [02-phase-7b-the-climate-map-cell-by-cell-do.md](terrain-plan/02-phase-7b-the-climate-map-cell-by-cell-do.md) | Phase 7b: the climate map, cell by cell (done 2026-12-09) · Phase 7c: volcanoes, from the research (done 2026-12-09) · Phase 8: the marks of deep time (done 2026-12-09) · Checked against the rules (2026-12-10) · Phase 9: water at one's feet · The owner's decisions (TERRAIN_RULES section 13) | 193 |

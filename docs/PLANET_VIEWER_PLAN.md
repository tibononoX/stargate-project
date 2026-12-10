# The star system viewer and the 3D planet viewer

The owner's request (2026-12-09): "The star system viewer should just let you see the star system, and when clicking on a planet, besides giving you
some info, should give you the option to open the 3D Planet Viewer (the current planet info tool we have, as a separate tool, which should have
options to edit the variables, much like the 2D version)."

Today one tool, /tools/system (web/system.html, src/tuner/system/), shows a seed's star system as its first step, then the planet step by step as it
is made (its body, plates, continents, history, sea, mountains, warmth, rain, climate, rivers, valleys, shapes, biomes, gate). It becomes two tools,
each on the hub (web/src/hub/tools.ts), admins only, its code in assets/tools, nothing kept in the browser (what is shown is in the address).

**The index.** The text is in HTML files in [docs/planet-viewer-plan/](planet-viewer-plan/), one per part (the owner's rule, 2026-12-10: every .md is an index,
CLAUDE.md): read only the part you need.

| Part | What it holds | Lines |
|---|---|---|
| [01-phase-1-two-tools-done-2026-12-09.html](planet-viewer-plan/01-phase-1-two-tools-done-2026-12-09.html) | Phase 1: two tools (done 2026-12-09) · Phase 2: its variables, by hand (done 2026-12-09) · Phase 3: its look, its speed, its finer levels mended (done 2026-12-09) · Phase 4: its last step, from space (done 2026-12-09) · Phase 5: its ground baked, and Apply (done 2026-12-09) · Later: the other planets | 118 |

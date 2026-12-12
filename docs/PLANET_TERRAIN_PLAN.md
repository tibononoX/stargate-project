# Play in 3D's land as one surface, from orbit to the ground

The owner's request, 2026-12-10, after a video coming down from high up: above 3,000 m "the terrain is a flat texture, there's no relief
whatsoever, and this needs work too, as I want to lod and generate it in a similar way as Elite Dangerous does". One terrain, its relief real
geometry at every height, finer as one comes nearer, no switch at any height, no flat painted land.

How it was planned: Elite Dangerous's planets and the techniques that fit WebGL2 researched on the web; Play in 3D's land mapped; three designs
made independently (reusing the most, the closest to Elite, the gentlest on Firefox and the owner's graphics card) and judged; this plan is the
winner (the third) with the best of the other two grafted on. One phase at a time, each with the owner's OK; `npm run check` before each commit.

**The index.** Its text is in [docs/planet-terrain-plan/](planet-terrain-plan/), one file per part (the owner's rule, 2026-12-10, CLAUDE.md): read
only the part you need. Where it stands: phases 0 to 8 done (2026-12-10): the plan is done; part 06 is a fault of it put right since (2026-12-12).

| Part | What it holds | Lines |
|---|---|---|
| [01-elite-and-the-jump.md](planet-terrain-plan/01-elite-and-the-jump.md) | What Elite Dangerous does (what is known) · The jump at 3,000 m: mended (phase 0) | 23 |
| [02-the-design.md](planet-terrain-plan/02-the-design.md) | The design: the mesh, its heights, its look, frames, precision, making and keeping, what stays, sliders, its cost | 46 |
| [03-phases-0-to-4.md](planet-terrain-plan/03-phases-0-to-4.md) | Phases 0 to 4, done: the jump, the quadtree, the new far land, precision and depth, the old switches out | 66 |
| [04-phases-5-to-8.md](planet-terrain-plan/04-phases-5-to-8.md) | Phases 5 to 8, done · Land that never loaded, mended (2026-12-12) · Decided (the owner, 2026-12-10) · Unknown until built | 97 |
| [05-phase-6-design.md](planet-terrain-plan/05-phase-6-design.md) | Phase 6's design: the relief on the sphere, a chart that moves, what is made keyed by the planet, far from the gate | 29 |
| [06-small-steps-alone.md](planet-terrain-plan/06-small-steps-alone.md) | Borders in teeth and dotted lines between the pieces: the card's 32 bits; everything read in small steps, each piece drawn a hair past its edges; measured | 73 |

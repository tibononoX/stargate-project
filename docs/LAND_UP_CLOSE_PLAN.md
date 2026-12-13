# Play in 3D's land up close: mountains, and where biomes meet

The owner's requests, 2026-12-10, researched that day into the terrain rules' sections 3.12 and 5.4: "Do researches about mountains and
specifically what they look like, what shapes them and how we can improve their looks in smaller level of grandeur (starting to think about human
perspective views and visuals now, the end result of why we built this whole thing)", and "how the transition between biomes happens and how can we
make it look as real as it gets from a human point of view on the ground, and flying above". Then, 2026-12-11: "draft the plan".

How it was planned: the two sections (docs/terrain/3.12-mountains-up-close.md, 5.4-transitions.md) read whole; Play in 3D's land mapped by three
readers (how its heights are made at every scale, how its ground and plants are chosen, the rules and tools that bind the work); three designs made
independently (the data first, what is seen first, cost and safety first) and judged; this plan is the second, the judge's winner, with the best of
the other two grafted on and what all three missed mended; then checked by two readers, one rule by rule against the research, one name by name
against the code, and corrected. One phase at a time, each with the owner's OK; `npm run check` before each push.

**The index.** Its text is in [docs/land-up-close-plan/](land-up-close-plan/), one file per part (the owner's rule, 2026-12-10, CLAUDE.md): read
only the part you need. Where it stands: drafted 2026-12-11; phases 0 to 5 OK'd by the owner that day (their decisions in part 05) and built that day, 1 to 5 in
part: each phase's "Done" in parts 04 and 06 says what is in and what is left, and what a review of them all fixed. The covers cost some four
and a half times their share: the cut proposed in phase 3's "Done" waits for the owner, as phase 6 does. The ridges' teeth and the uplands' steps are fixed (phase
2's "Fixed": world 3000's gate moved with the second); the map's folds on steep flanks go to phase 7 (the owner's decision). From 10 km up
the land is slower than 60 a second: where its time goes, the relief made once, and what is left, part 07; each land pixel shaded once, planned
in part 08 and built (its phases 1 to 3, part 09): from 10 km up at 1920 by 1080 the land 23 ms a frame, 9.6 so, on by default. Before phase 6, the owner asked for one ground at every distance
(its colour, light, detail, trees and things): planned in part 10, 2026-12-11; its phase 1 (one colour and one light at every distance) built that evening, its phase 2 (the ground's textures painted in code) the next night; its phases come before phase 6. The grass, reworked whole between them
(2026-12-12): part 11. Its phases 3 and 4, the trees (one place each, drawn to 10 km): part 12, the same day; its phase 5, rocks, bushes and flowers alike: part 13, that
evening. Part 10 is done; phase 6 (snow, scree, avalanche paths: part 06) is next: its rocks are made (part 14), its snow designed in full (part 15,
2026-12-13).

| Part | What it holds | Lines |
|---|---|---|
| [01-the-targets.md](land-up-close-plan/01-the-targets.md) | What the land must look like, from 150 km off to one's boots, and how each look is measured; the "never" list; the shots | 58 |
| [02-the-land-today.md](land-up-close-plan/02-the-land-today.md) | How the land is made today at every scale, what each place knows, its tests and costs, and what 3.12 and 5.4 find wrong with it | 67 |
| [03-the-design.md](land-up-close-plan/03-the-design.md) | Where each rule lives, what is made and kept, heights kept pointwise, the ground's choice, the pairs and their checks, the cost, what moves worlds, salts | 140 |
| [04-the-phases.md](land-up-close-plan/04-the-phases.md) | Phases 0 to 3: the measures and the shots, what the tiles know, relief from water, one ground a spot; each phase's "Done" (2026-12-11) | 197 |
| [05-decisions-and-risks.md](land-up-close-plan/05-decisions-and-risks.md) | The owner's decisions (D1 to D14: those taken on 2026-12-11, the rest's recommendations); the rules' chores; what is left out for the backlog; risks and what is unknown until built | 63 |
| [06-phases-4-to-8.md](land-up-close-plan/06-phases-4-to-8.md) | Phases 4 to 8: the land decides where, trees, snow and scree, ice and each climate's forms, rock; 4 and 5's "Done" | 103 |
| [07-the-cost-from-high-up.md](land-up-close-plan/07-the-cost-from-high-up.md) | The land's cost from 10 km up: where its 20 ms go, the profile, the relief made once, what is left for 60 a second | 54 |
| [08-each-pixel-once.md](land-up-close-plan/08-each-pixel-once.md) | Each land pixel shaded once from 3 km up: one sample a pixel, then once a pixel; the edges, px, precision, fallbacks, the setting; phases 0 to 4; the owner's decisions E1 to E9 | 189 |
| [09-each-pixel-once-built.md](land-up-close-plan/09-each-pixel-once-built.md) | Part 08's phases 1 to 3 built: what it is, measured, what went wrong on the way; the first load cut (the relief compiled once), a loading bar; no clouds in 3D for now; what is not done | 86 |
| [10-one-ground-at-every-distance.md](land-up-close-plan/10-one-ground-at-every-distance.md) | One ground at every distance, before phase 6 (the owner's request): what is wrong (two colours, two lights, little detail, trees placed twice and gone at 2.1 km, things only near); rules R1 to R6; phases 1 to 5, all built (one colour, one light; painted textures: their Done; the trees: part 12; the rest: part 13); the owner's decisions G1 to G4 | 169 |
| [11-the-grass.md](land-up-close-plan/11-the-grass.md) | The grass (2026-12-12): its ground's colour, blades to 32 m then painted cards to 1 km, as much of it at every distance, its borders the ground's; measured; what it fixed in part 10's phase 2; what was seen on the way | 53 |
| [12-the-trees.md](land-up-close-plan/12-the-trees.md) | The trees (2026-12-12; part 10's phases 3 and 4): one place each by one rule on the planet's lattice, which kind by how cold it is; each drawn by its size on the screen, to 10 km, standing on the land as it is drawn there; what hills hide left out; the woods past them in their own colour, season and shade; measured; what is not done | 94 |
| [14-the-rocks.md](land-up-close-plan/14-the-rocks.md) | The rocks redrawn (2026-12-13): how real rock breaks and wears, by bedrock; ten forms a world, cut as cracks cut a block, worn or as they broke by where they lie; painted from two blocks of noise, moss, lichens and a desert's skin by their ground; near and far alike; what whoever walks meets of them; the viewer; measured | 106 |
| [13-rocks-bushes-and-flowers.md](land-up-close-plan/13-rocks-bushes-and-flowers.md) | Rocks, bushes, logs, ferns, stones and flowers (2026-12-12; part 10's phase 5): one place each on two lattices, as many as there were, clear of the trees, told as their ground is (its colours, its season, its snow); each its model then one point of the card's, as much colour as the model (what small points lose, and why); measured; what is not done | 82 |
| [15-the-snow.md](land-up-close-plan/15-the-snow.md) | Phase 6's snow designed (2026-12-13): what there is today (one threshold, seven copies); one closed-form year a pixel; every terrain term (wind, hollows, aspect, steep rock) a shift of the snow line; one shared rule; snowfall needing water; snow on trees and things; avalanche paths, cornices and scree on the processor; footprints and footsteps; the cost, the checks, what it corrects in the plan, what is open | 159 |
| [16-the-ground-in-relief.md](land-up-close-plan/16-the-ground-in-relief.md) | The ground in relief near (2026-12-13): parallax with its own shadows, what stands up from the ground in it (the gate's and the DHD's berm, the rocks' lips, the contact shade), its materials next (height blending, wetness, colour variation, more of them) | 65 |

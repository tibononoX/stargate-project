# The planetary model (the owner's request of 2026-12-05)

The owner's request: planets of different sizes, the size deciding the planet's conditions (gravity, its air, its
life...), in one coherent model whose data flows down to the details, as Elite Dangerous' Stellar Forge or Space
Engine do. Storm statistics with it, varied from star to star (not always Earth's). And a note: **a star system map
comes later**, so the model is laid out as a system from the start.

One phase at a time, each with its OK (the working rules).

**The index.** Its text is in [docs/planet-plan/](planet-plan/), one file per part (the owner's rule, 2026-12-10, CLAUDE.md): read only the part
you need.

| Part | What it holds | Lines |
|---|---|---|
| [01-what-there-was.md](planet-plan/01-what-there-was.md) | What there was · The model as phase 1 built it (pure, packages/shared/src/system.ts) · What reads it (downstream) · The owner's decisions (2026-12-05) | 95 |
| [02-phases.md](planet-plan/02-phases.md) | Phases | 170 |
| [03-orbits.md](planet-plan/03-orbits.md) | The shapes of orbits (2026-12-22): what real systems show, eccentricity and tilt by how many planets, the rule, its sources; a giant's real width in its moon's sky | 88 |

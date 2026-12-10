# Stargate rebuild plan

Goal: rebuild Stargate React from scratch as a clean, typed, data-driven app, with **feature parity first**
and **every existing account and planet carried over** from the current database. New features come after parity.

Conventions follow Questline so both projects work the same way: TypeScript (ESM), Node 22, npm with a lockfile,
Express 5 + zod + helmet + express-rate-limit + argon2, **SQLite via better-sqlite3**, Vitest (+ supertest),
`npm run check` = `tsc --noEmit` + tests, multi-stage non-root Docker images deployed with CapRover.

---

**The index.** Its text is in [docs/rebuild-plan/](rebuild-plan/), one file per part (the owner's rule, 2026-12-10, CLAUDE.md): read only the part
you need.

| Part | What it holds | Lines |
|---|---|---|
| [01-1-target-architecture.md](rebuild-plan/01-1-target-architecture.md) | 1. Target architecture · 2. Database and migration | 117 |
| [02-3-phases.md](rebuild-plan/02-3-phases.md) | 3. Phases: Parity checklist | 184 |
| [03-planet-environments-the-owner-s-request.md](rebuild-plan/03-planet-environments-the-owner-s-request.md) | 3. Phases: Planet environments (the owner's request of 2026-12-03, ahead of parity) | 320 |
| [04-the-open-event-horizon-as-in-the-show-th.md](rebuild-plan/04-the-open-event-horizon-as-in-the-show-th.md) | 3. Phases: The open event horizon, as in the show (the owner's request of 2026-12-07); The gate's light on what is round it (done 2026-12-08, for the owner to look at) · The wormhole opening and closing (the owner's request of 2026-12-07): Event horizon (the owner's request of 2026-12-03); Android app (the owner's request of 2026-12-04); Password recovery (the owner's request of 2026-12-04) | 181 |
| [05-admins-the-super-admin-and-unique-seeds.md](rebuild-plan/05-admins-the-super-admin-and-unique-seeds.md) | The wormhole opening and closing (the owner's request of 2026-12-07): Admins, the super admin and unique seeds (the owner's requests of 2026-12-04); Performance log (the owner's requests of 2026-12-04); What the first logs found (2026-12-04); The land behind the gate, redone (the owner's requests of 2026-12-04); Lava channels and lakes (the owner's request of 2026-12-05) | 178 |
| [06-the-land-on-the-graphics-card-webgl2-the.md](rebuild-plan/06-the-land-on-the-graphics-card-webgl2-the.md) | The wormhole opening and closing (the owner's request of 2026-12-07): The land on the graphics card (WebGL2; the owner's requests of 2026-12-04 and 2026-12-05); The weather engine, rebuilt (the owner's request of 2026-12-05); The sea (the owner's request of 2026-12-06: "fix and improve the ocean water"); Hidden worlds (the owner's request of 2026-12-06); The hub (the owner's request of 2026-12-07); The puddles' reflections, the rain's band, the cooling worlds (the owner, 2026-12-07); Out of scope until parity ships | 186 |

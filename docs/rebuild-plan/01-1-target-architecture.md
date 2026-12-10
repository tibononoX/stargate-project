# Stargate rebuild plan: 1. Target architecture

A part of [REBUILD_PLAN.md](../REBUILD_PLAN.md), its index.

## 1. Target architecture

```
stargate/                       one repo, npm workspaces
  packages/shared/              pure TypeScript, no IO: glyph catalog, address rules, gate engine, socket event types (zod)
  server/                       Express 5 (REST) + socket.io (realtime) + DB + static web files
  web/                          React 19 + Vite 8 + zustand
  scripts/import-legacy.ts      one-shot importer from the current MySQL database
```

- **One image, one CapRover app, one origin.** The server serves the built web files, `/api` and `/socket.io`.
  No CORS, cookie `SameSite=Strict`, CSP `connect-src 'self'`. No `VITE_*` URLs left: everything is relative.
- **The server owns the gates.** Today each client runs the dial sequence and the first client on a planet "hosts" it.
  In the rebuild, clients only send intents (press a glyph, press the red button, toggle the iris, step into
  the wormhole). The server checks them, runs the sequence with real timers, and broadcasts the gate state.
  The host model, the relayed client state and the stale-closure bugs all go away, and players can't cheat by sending fake events.
- **The gate engine is pure and shared.** It's `step(world, event, ctx) -> { world, cues, changed, outcome }` over every gate at once, unit-tested with fake
  clocks, the same way Questline's quest engine is. The server runs it. The web app only draws `state` and plays `cues`.
- **Data-driven special cases.** Earth/Abydos ids, the exclusive glyphs A/n, the Earth-only iris, the SGC alarms and the
  admin colour (today hard-coded as username "Tibuntu") become data: glyph and planet columns, plus the user's role.

### Gate engine (packages/shared)

- `GateState`: `phase` (`idle | dialing | encoding | locking | sealing | failed | locked | opening | open | closing |
  failing | resetting`), `direction` (`outbound | inbound`), `dialed: GlyphId[]`, `chevrons`, `ring`
  (`{ from, to, startedAt, durationMs }` so a player who joins mid-roll sees the ring at the right angle), `peer`,
  `iris` (`{ closed, movingUntil }`), `since` / `until` / `litAt` / `timeoutAt`.
- Events: `pressGlyph`, `pressActivate`, `toggleIris`, `enterWormhole`, `tick`. `step(world, event, { now, planets })`
  first plays every deadline due by `now`, so timers are just "call `tick` at `nextWakeAt(world)`".
- Both dial modes: **EARTH** (the ring rolls to each symbol, the chevron locks, the red button opens the gate) and
  **DHD** (instant chevrons, a sound for each press).
- Rules kept exactly as today: 6 distinct symbols + the current planet's point of origin. While you dial, the destination's
  chevrons light up once the symbols so far match only one planet. A busy destination fails the lock. Travelling with the
  destination's iris closed plays the "death" sound on your side and the iris hit on theirs.
- All timings live in one `timings.ts`: roll speed (**330 ms per symbol**, production's `VITE_GATE_ROLL_SPEED`; the sample env says 400), 15 s locked-but-not-opened,
  15.8 s inbound timeout, 30 s idle dialing, 38 min wormhole auto-close.

### Socket protocol (typed with zod in shared)

- client → server: `gate:pressGlyph`, `gate:activate`, `gate:iris`, `gate:enter`, `chat:send`.
- server → client: `world:snapshot` (you, your planet, its gate, who's there, recent chat), `gate:state`, `gate:cue`
  (one-off sounds and animations), `presence`, `chat:message` (only the new message, not the whole log), `planets:changed`.
- Identity comes from the handshake: the session cookie gives a user, otherwise the server assigns a guest name.
  Chat names are never sent by the client. Rooms use the planet id, not the name. Each event type is rate-limited per socket.

### Web

- Zustand store fed by socket events. Components are thin views over it (address book, DHD, chat, user list, menu).
- **Gate SVG**: run SVGO on the Inkscape art. The static layers (background, frame) become one optimised `.svg` asset.
  The dynamic parts are small components: the ring (CSS rotation driven by `ring`), one `<Chevron index>` repeated over
  8 angles, the lock chevron, the wormhole and the iris. Expected: ~17.7k lines of JSX down to a few hundred, with no visual change.
- **Audio**: one `AudioManager` built on the Web Audio API. Each sound is decoded once and cached, with a master volume,
  unlocked on the first click. A data map links each cue to a file. Convert .wav to .mp3 and drop the unused files: of
  the 12 alarms only `sgc_alarm` and `sgc_offworld-alarm` are used, and there are spare chevron/test files. Assets go
  from ~25 MB to roughly 2–3 MB.
- Only the `sg1Glyph` font is used, so the 6 other fonts are dropped. Assets are imported through Vite (hashed, cached for a year).
- The planet background keeps **the same seeded generator**, so every existing planet looks the same after migration.
- One breakpoint (650 px). Plain CSS (Sass isn't in the stack): the live app's SCSS flattened, same class names and
  values, rounded corners included (the owner first asked for none, then for the original styling back, 2026-12-03).
  Same layout on mobile and desktop as today.

---


## 2. Database and migration

**Engine: SQLite** (decided 2026-12-03), the same setup as Questline: better-sqlite3, one file in `DATA_DIR` on a
CapRover persistent volume, the entrypoint hands the folder to the `node` user, WAL mode, foreign keys on.
Schema changes go through numbered SQL migrations applied at startup and recorded in a `schema_migrations` table.
Backups are a nightly `VACUUM INTO` copy of the file. MySQL is only read once, by the importer.

Current schema (`legacy/backend/database.sql`): `user`, `planet`, `glyph`. **Confirmed against production** (dump of 2026-11-28,
MySQL 8.0.31, database `stargate_db`): exactly these three tables and columns, utf8mb4, no foreign keys, no unique constraints.

### What the production data looks like (audit of the 2026-11-28 dump, run 2026-12-03)

- 255 users (ids 1–255), 235 planets (ids 1–235), 40 glyphs (ids 1–40, letters `A`–`Z`, `a`–`n`). One Admin.
- Every password is `$argon2id$v=19$m=4096,t=3,p=1`: argon2 verifies them as they are.
- No duplicate emails (even ignoring case), gate addresses or planet names. Every `current_location_id` points at a real planet.
  Every address is 6 distinct known letters, none uses A or n, none contains its own point of origin.
  Only Earth (poo 1) and Abydos (poo 40) use the exclusive glyphs. Planets 1–3 have no owner (the built-in planets).
- **To handle in the importer:**
  - 23 users have no planet: signups where the second request (`POST /planets`) failed, spread over 2022–2026.
    Import them, make the planet optional, and offer to create one on their next login.
  - Usernames aren't unique: 49 users share a name with someone else (ignoring case). Logging in uses the email, so
    nothing breaks, but the rebuild can't add a unique index on names without renaming people. Decided in Phase 3: names stay
    non-unique, as today (the user list may need to show something extra to tell two players apart).
  - 2 emails don't look like emails. Import them as they are, since they're those players' login.
  - 9 planet names have spaces at the start or end. Trimming them creates no duplicates.
  - Colours aren't only gradients: 574 `linear-gradient(`, 128 `rgba(`, 3 `radial-gradient(`, at most 169 characters.
    Validate them as "a CSS colour or gradient", not as a gradient.
  - Seeds go from -9 to 1110110000: the background generator must keep its handling of seeds of 0 or less.
- Production settings worth knowing (already gone in the rebuild): the JWT lasts 30 days but the cookie only ~2.7 days, the cookie isn't
  marked Secure, the app connects to MySQL as root, and the CORS list only has localhost (it worked because everything shares one origin).

| Today | Rebuild | Note |
|---|---|---|
| `user.password` (argon2id) | same | Existing hashes keep working: nobody has to reset their password |
| `user.creationDate`, `current_location_id`, `role` `Admin/User` | `created_at`, `current_planet_id`, `role` `admin/user` | renamed during import |
| `planet.*` | same columns + `UNIQUE(gate_address)`, `UNIQUE(planet_name)`, foreign keys to user and glyph | gradients kept as CSS strings |
| `glyph(id, letter, label)` | `glyphs` + `ring_slot`, `exclusive` | ring positions come from today's `gateSymbols.js` |
| — | `session(token_hash, user_id, expires_at)` | revocable sessions replace the stateless JWT; everyone logs in once after cutover |
| — | planet flags `has_iris`, `alarm` | replaces hard-coded Earth checks |

Ids are kept as they are, so links between users and planets survive unchanged.

**Importer** (`npm run import:legacy -w @stargate/server -- --dump <dump.sql[.gz]> [--out <file.db>] [--force]`):
- Reads a **mysqldump file** (all databases or just `stargate_db`), not a live connection: it can't write to the old
  database, and it needs no MySQL driver. At cutover: take a fresh `mysqldump` in the old container, then run it again.
- Validates every row with zod and writes a fresh SQLite file in one transaction (MySQL `TIMESTAMP` → ISO-8601 text, enums → lowercase text with `CHECK`).
- Prints a report: counts per table, then rows it rejected or fixed and why.
- Re-runnable from scratch, so the final import at cutover is the same command run once more.
- Audit checks: duplicate emails/addresses/names, users with no planet (half-finished signups), addresses that aren't 6
  distinct letters or that contain their own point of origin, `current_location_id` pointing at no planet.

---


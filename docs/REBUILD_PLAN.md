# Stargate rebuild plan

Goal: rebuild Stargate React from scratch as a clean, typed, data-driven app, with **feature parity first**
and **every existing account and planet carried over** from the current database. New features come after parity.

Conventions follow Questline so both projects work the same way: TypeScript (ESM), Node 22, npm with a lockfile,
Express 5 + zod + helmet + express-rate-limit + argon2, **SQLite via better-sqlite3**, Vitest (+ supertest),
`npm run check` = `tsc --noEmit` + tests, multi-stage non-root Docker images deployed with CapRover.

---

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

## 3. Phases

Each phase ends with `npm run check` passing.

0. **Safety.** Rotate the admin password, since its hash and your email are public in `database.sql`. Dump the production
   schema and data. Run the audit queries. Tag the current code `legacy-v1`.
   **Partly done 2026-12-03:** the dump exists (VPS backup of 2026-11-28, outside the repo) and is audited (section 2).
   Still to do: rotate the admin password; change the MySQL root password and the JWT secret
   (both were shared in a chat; changing the JWT secret logs everyone out); tag `legacy-v1`; take a fresh dump at cutover.
1. **Skeleton.** Workspaces, tsconfig, Vitest, `check` scripts, a GitHub Actions CI on Node 22, a Dockerfile in the Questline style.
   **Done 2026-12-03** on branch `rebuild` (old app moved to `legacy/`). Verified locally: check, build, the built server and the dev servers.
   The Docker image is verified by GitHub Actions since `rebuild` was pushed (2026-12-03): docker build plus a health check pass.
   It still gets a real run on the owner's CapRover test app.
2. **Shared domain.** Glyph catalog, address rules (reachable / one-way / unreachable), gate engine and its tests: both dial
   modes, wrong point of origin, busy destination, iris block, every timeout. No IO.
   **Done 2026-12-03** (`packages/shared/src`: `glyphs.ts`, `address.ts`, `timings.ts`, `gate.ts`; 35 tests in `packages/shared/test`).
   The engine works on the whole network at once (`GateWorld`, a sparse map of non-idle gates), so a link between two
   gates is one pure step and needs no `peerUpdate` messages. The server calls `step()` for each intent and again at
   `nextWakeAt()`. Cues carry an absolute time `at`; the server turns it into a delay when it emits them.
   Where the old code only worked by accident, the engine makes a choice (each is commented in `gate.ts`):
   - DHD press sounds play `dhd_usual_<n>` for glyph n. The old app played n+1, so `dhd_usual_1` never played.
   - Dialling out from a gate that shows an incoming preview cancels the preview. The old app mixed both on one gate.
   - A lock that takes over a gate which was itself dialling out also clears that gate's preview on its own target. The old app left it lit.
   - The destination is claimed at the lock check, so two diallers can't both get it. Its `dhdLock` sound keeps the old delay.
   - The 30 s idle timeout counts from the last glyph pressed.
   - Nobody can travel once closing starts. The old app allowed it for the first 2.4 s.
   - Roll time uses exactly 360/39° per slot; the old app divided by 9.23 (0.008 % apart).
3. **Data.** Schema, repositories, importer. *Done when* the production dump imports with matching counts and a known
   account's old password verifies.
   **Done 2026-12-03**, the owner's password check included.
   - `server/src/db`: migrations (append-only, the 40 glyphs seeded in migration 1), `openDatabase` (WAL, foreign keys,
     refuses a database newer than the code), repositories for users, planets, glyphs, sessions (token hashes only).
   - `server/src/import`: a mysqldump reader and the importer (zod on every row, one transaction, foreign-key and integrity
     checks, report by id and reason only). CLIs in `server/src/cli`: `import:legacy` and `verify-password` (hidden prompt).
   - The 2026-11-28 production dump imports in under a second: 255 users, 235 planets, 40 glyphs, nothing rejected, 9 names trimmed.
   - The importer also reads phpMyAdmin exports (`VALUES` then one row per line, spaces after commas, its
     `SET time_zone = "+00:00"`). The phpMyAdmin export of 2026-12-03 imports the same way: 255 users, 235 planets,
     nothing rejected; the only change since 2026-11-28 is one player's saved location.
     Every user and planet column matches the dump after conversion (compared by digest), and all 255 hashes are kept as they are.
   - The owner's old password verifies against the import of the 2026-12-03 export (`npm.cmd run verify-password -w
     @stargate/server -- --db <imported.db> --email <email>` printed OK), so the argon2 hashes carry over unchanged.
4. **HTTP API.** Signup (user + planet **in one transaction**, one request), login, logout, `me`, planets, glyphs.
   zod validation, helmet + CSP, rate limits on auth, errors that don't leak internals. Tested with supertest.
   **Done 2026-12-03** (`server/src/api`, `server/src/auth`; endpoints listed in the README; 23 API tests, and tried
   end to end through the Vite dev proxy).
   - Sessions: 32 random bytes in an httpOnly, SameSite=Strict cookie `sg_session` (Secure when `NODE_ENV=production`),
     30 days, only the SHA-256 stored. Logout deletes the row. Writes whose `Origin` isn't this site get 403.
   - Passwords: argon2id at OWASP's settings (19 MiB, t=2). Old hashes verify and are rehashed on the next login.
     A wrong password and an unknown email give the same 401, and take the same time.
   - Signup: one request, user and planet in one transaction, new players start on `START_PLANET_ID` (Earth), as before.
     Every field is checked (shared address rules, colours must be CSS colours or gradients: no `url()`), and every
     conflict (email, planet name, address) comes back at once as a 409. Guest-like names (`Guest1234`) are reserved.
     All 705 production colours and every production name pass the new rules.
   - `POST /api/me/planet` lets the 23 old accounts without a planet create one.
   - Rate limits per IP: 10 failed logins / 15 min, 5 signups / hour, 300 API requests / minute.
   - Dev: `npm run seed:dev` gives an empty database the three built-in planets. The Vite proxy keeps the browser's
     `Host` (`changeOrigin: false`) so the origin check works in development too.
5. **Realtime.** Presence, planet rooms, a gate runtime (engine + timers) per planet, links between two gates, iris, travel
   (saves the location of logged-in users), chat. Integration tests with real socket.io clients.
   **Done 2026-12-03** (`server/src/realtime`, protocol in `packages/shared/src/protocol.ts`; 12 integration tests with
   real socket.io clients at 1/100 of the timings, 4 unit tests on a fake clock; tried live through the Vite proxy).
   - One `GateRuntime` for the whole network (the engine is network-wide): every intent and deadline goes through
     `step()`, with one timer for `nextWakeAt()`. A late timer catches up in one step, so a room may get the final
     state without a short phase in between; the cues (sounds) are all sent.
   - Identity comes from the session cookie at the handshake; guests get `Guest1000`–`Guest9999`. The client never
     sends a name. Sockets opened from another site are refused. Intents are checked with zod and rate-limited per
     socket (gates: bursts of 20, 10/s; chat: bursts of 5, one per 2 s), each answered through an ack.
   - The iris works for logged-in players only, as before. A traveller may close the wormhole from the other side.
     Travel saves logged-in players' location.
   - Chat: Global and planet channels, the old server notices (connected, joined, left, disconnected, incoming
     activation, wormhole opened/closed, vortex closing), the last 1,500 messages in memory. New messages are sent
     one by one (the old app re-sent the whole log), planet messages only to that planet; arrivals get the last 100
     of Global and of their planet.
   - Gates keep running when their planet empties; their timeouts clean up. (The old app tried to close the gate when
     the last player left, but sent it only to the empty room, so the other side stayed open.)
   - A signup reloads the planet list in the runtime and sends `planets:changed`.
   - `npm audit` reports `ws` 8.21.3 inside `socket.io-client`, which only the tests use. Production dependencies have
     no advisories (the server's `ws` is 8.23.1). It goes away when `engine.io-client` updates its `ws` range.
6. **Web shell.** Store, socket client, routes, panels, login/logout, signup with the planet designer (seed, colours, address, dial mode).
   **Done 2026-12-03** (`web/src`; 18 web tests on the pure state logic, tried in the browser against the dev servers).
   - zustand store over pure functions (`lib/state.ts`), socket client, a small History-API router (no router package),
     settings under the old localStorage keys (`volume`, `chatAudio`), the old menu icons and glyph font.
   - The browser remembers which panels and whether the DHD were open, under the live app's keys (`chatOpen`,
     `userListOpen`, `addressBookOpen`, `dhdOpen`), so players keep their layout across the cutover. Everything is open
     on a first visit, as on the live app (owner's request, 2026-12-03).
   - **The production app runs branch `dev`, not `main`.** `dev` has 14 commits `main` never got (image of 2023-10-16):
     the animated iris, the SGC sequence display, "OFFWORLD INCOMING / WORMHOLE" headlines, and an EARTH-mode auto-dial
     (pick the symbols, the gate dials them). `legacy/` is `main`, so it is older than production. The visual target is `dev`.
   - Pulled forward from Phase 7 at the owner's request: the live gate art, copied unchanged from `dev`
     (`web/src/features/gate/art`: gradients, frame, ring, chevrons, lock chevron, wormhole, animated iris), layered as
     its SG1Render and driven by the server's state; the seeded planet landscape (same hills for the same seed, tested
     against the live code); the live page layout and styles. Compared side by side with stargate.tibuntu.fr at 1440x900.
   - The SGC display shows the queued or dialled glyphs (lit once their chevron locks), OFFWORLD, NO LOCK.
   - EARTH auto-dial, as on `dev` (owner's OK, 2026-12-03). On an EARTH-mode planet, DHD presses queue up to 7 distinct
     glyphs and picking an address queues its whole sequence. The red button clears a queue of fewer than 7, starts the
     dial with 7, and aborts a running dial ("ABORTING SEQUENCE": the glyph in progress finishes, then the dial fails).
     The first glyph rolls 1.4 s after the start, each next one 1 s after the previous encode; the gate opens by itself
     once the lock seals, and a failed lock shows NO LOCK. The queue is server state (engine event `queueGlyphs`, intent
     `gate:queue`), so everyone on the planet sees the same one. DHD-mode planets dial one press at a time, as before.
     Tried in the browser: Earth to Abydos dials all 7 chevrons and opens by itself.
   - Signup colours: the live app uses `react-best-gradient-color-picker` (not in the stack). Instead, a basic picker with
     no dependency (`features/GradientPicker.tsx`, model in `lib/gradient.ts`): per layer, a top and a bottom colour
     (native colour inputs) and where the blend starts and ends, with a live preview of the real landscape. The CSS stays
     editable for anything else (more stops, transparency); the server's colour rules are unchanged. The owner chose to keep
     this basic picker (2026-12-03) rather than add the live package. The gate art ships as JSX as in the live app (830 kB JS, 149 kB gzipped);
     shrinking it needs SVGO, a new dependency.
7. **Gate visuals and audio.** The art, ring, chevrons, wormhole, iris, backgrounds and the EARTH auto-dial are in since Phase 6.
   **Audio done 2026-12-03** (`web/src/lib/audio.ts`, `web/src/lib/sounds.ts`, `web/src/features/useSounds.ts`; 4 web tests).
   - One AudioManager on the Web Audio API: each file fetched and decoded once, one master gain for the volume slider.
     Browsers only allow sound after an interaction, so it starts on the first click or key; until then one-off sounds
     are dropped and the loops wait, then start.
   - What plays when is pure code (`sounds.ts`), mapped from the live `audio.js` and the components that called it:
     every server cue (DHD presses, chevrons, locks, open/close, dial fail, iris, travel, death, start of the auto-dial),
     the ring roll for as long as the ring turns (the reset roll has its own sound), the wormhole hum while it shows,
     and the chat notification when an unread count goes up (if the player left it on). Cues come with the server's
     delay, so every player on a planet hears them at the same moment.
   - SGC alarms on planets with the `alarm` flag (Earth): the dialling alarm while the SGC dials out (until the gate is
     idle again), the offworld alarm while a gate dials in. The live app also played the offworld alarm on every other
     planet, through a precedence slip (`offworld || (offworldIncoming && earth)`); here it is the SGC's only.
   - Sounds: the 40 files the live app plays, as mp3 (wav converted at 128 kb/s stereo, 96 kb/s mono with ffmpeg, which
     is a local tool, not a dependency; the existing mp3s copied as they are), served from `web/src/assets/sounds` with
     hashed names. 2.3 MB instead of 18 MB; the 10 unused alarms, the test and spare chevron files are dropped. Chrome
     decodes the converted loops at their exact original length, so they loop without a gap.
   - Tried in the browser (sounds logged as they started, since the pane has no speakers): Earth's auto-dial to Abydos
     (start sound, alarm, 7 ring rolls each stopped when the ring stops, 6 chevron locks at the end of each roll, the
     final lock, the DHD sound, the gate opening, the wormhole hum), travel (teleport, alarm stops, hum continues on
     Abydos), closing (gate close, loops stop), the volume slider. Not tried in the browser: the iris and DHD-mode dialling
     sounds (covered by the cue map tests), Safari and phones.
   The screenshot comparison was started (idle matched: gate, ring, SGC panel, headline, menu) and then dropped as not
   needed (owner, 2026-12-03). Left, optional: SVGO (a new dependency, needs the owner's OK).
8. **Parity pass.** Go through the checklist below on a staging CapRover app, running on an imported copy of the data,
   with two browsers dialling each other.
   **Under way 2026-12-03** on `stargate-app-rebuild.dev.tibuntu.fr` (CapRover app `stargate-app-rebuild`, branch `rebuild`,
   deploy key "CapRover stargate-app-rebuild" (read-only), persistent volume `stargate-app-rebuild-data` at `/app/data`,
   no environment variables). The database is the import of the live phpMyAdmin export of 2026-12-03 (235 planets).
   Since 2026-12-08 it follows the branch `rebuild-image` and builds nothing (the owner's request: a build froze the VPS): GitHub builds the image,
   the VPS downloads it (`.github/workflows/ci.yml`).
   - Checked there: health, HTTPS redirect, CSP and HSTS headers, the websocket through CapRover's nginx (held 30 s),
     no console errors. Two guests: Earth auto-dials Abydos (shared queue on the SGC panel, chevrons, auto-open, both
     Earth players see the wormhole), one walks through (OFFWORLD WORMHOLE on Abydos, Abydos's own glyph on its DHD,
     not Earth's), closes it from the far side, dials Earth back in DHD mode (Earth: OFFWORLD INCOMING, OFFWRLD on the
     SGC panel, dark "offworld" red button), opens it; the inbound side can't travel, the dialler can. Planet chat
     notices for all of it. Tutorial lines on the first planet. Phone layout.
   - Fixed: on a phone, a remembered layout with several panels open stacked them; only one opens now (the chat, else
     the address book, else the user list).
   - Left for the owner (needs a real account): login and starting where you last were, signup on the test app, the
     iris. Sounds on a phone and in Safari.
   - Rebuilt there with the planet work (biomes, bedrock, seeded worlds, weather, clouds, wet ground), checked
     2026-12-03: migration 2 on the imported data (235 planets, all with valid derived environments and computed
     skies; Abydos desert with its gate sunk in the sand, Tollan rocky and airless), CSP / HSTS / HTTPS redirect
     unchanged, the weather's data-URI masks allowed by the CSP, Earth auto-dials Abydos, travel, the Abydos night
     scene lit by the open wormhole, phone layout, no console errors. Not checked there: a weather other than clear
     (the gate page can't force one), the planet editor (needs an account), a real phone, Safari.
9. **Cutover.** Short maintenance window, final import into the volume, deploy the new image under the live domain (downloaded as the test app's is, never
   built on the VPS: `main` then needs its own image branch in `ci.yml`).
   **Rollback** = point the domain back at the old app, which is untouched along with its database. Remove MySQL once the new version has run cleanly for a while.

### Parity checklist

- [ ] Guests get a random name and start on Earth; logged-in users start where they last were.
- [ ] Signup: name, email, password, planet name, seed, three gradient colours with a live preview, address + point of origin, dial mode (now inside the planet designer, with the environment).
- [ ] Address book: alphabetical, one-way / unreachable filters with their colours, address count, clicking an address highlights its sequence on the DHD (since 2026-12-07 it is part of the open DHD's drawer: docs/DHD_PLAN.md). Added at the owner's request: a search box (planet names without case or accents, addresses glyph for glyph), and the planet's local time (since 2026-12-08 in the window's corner with the planet's name: docs/DHD_PLAN.md). Redrawn at the owner's request (2026-12-04), same features and information: a header with the count ("6 addresses", "2 of 6 addresses" while searching), the search (Esc clears it) and the filters as two toggles in their colours (tips kept), the current planet pinned as "You are here" with its address and point of origin, then one row per planet (a keyboard-usable button): its name, a One-way or Unreachable tag (not colour alone), its glyphs, its kind's colour along its edge; the one lit on the DHD in the menus' orange (`addressBookView`, tested). A planet details panel (button under the address book's, in its place on the left; `lib/planetDetails.ts`): biome, bedrock, mean temperature, weather now, local time, day length, latitude, moons; pressure and the gases most first, dust, haze, clouds; the star's class, temperature and light; how the gate dials, its iris, how it stands. Gas giants (the owner's request, `packages/shared/src/giant.ts`, drawn by `web/src/features/GasGiant.tsx`): about one planet in five is a moon of one, rolled from the seed in its own random stream (nothing else about a planet changes, nothing is stored): banded (Jupiter), ringed (Saturn), pale ice (Uranus, often with thin tilted rings) or deep blue (Neptune, a dark storm). How it moves depends on its orbit (`motion`, the owner's request; drawn last from its random stream, so every giant keeps its kind, size, bands and place): a moon close to its giant is tidally locked (always when very close, mostly when close), so the giant hangs in the sky, swaying a few degrees each day in a small loop (libration, from an orbit 1 to 5 % oval); far out, half the moons turn on their own, and the giant rises and sets like a moon, back a little later each day (once a day less once an orbit of 4 to 20 days; the details panel gives the cycle), passing in front of the sun now and then (an eclipse). `giantNow` places it at a moment, the same for every player. In an eclipse the part of the sun still showing stays bright (its glare dims only gently with the share covered), and with the sun near the giant's edge or just behind it, the haze round its limb scatters the light forward: a bright rim on the sun's side in the colour of its atmosphere (its bands' average), strongest with the sun right at the edge (one stroked ring with a gradient). With the sun behind the giant we are in its shadow: its lit crescent goes as the share of the sun it covers grows (none at totality, only the rim), and so does its planetshine. Rings vary too (the owner's request; also drawn last from the stream): their span, one to eight ringlets of their own widths and densities, the gaps between (now and then a wide one, like Saturn's Cassini division), and what they are made of (`RING_MATERIALS`): bright water ice, dark rock and dust, or metal (grey-bronze, glinting on the side facing the sun). Saturns always have a broad system, mostly icy; ice giants often a few narrow rings; about a third of the banded and deep blue giants faint dusty ones, as Jupiter and Neptune have. Its lit side faces the sun, so it shows phases; washed out by day, hidden by overcast, its night side hides the stars. The editor and the details panel name it. It orbits far (a big moon's size), close (a good part of the sky) or very close (it fills much of the sky, rising from behind the hills). The air veils it by the light that gets through (air mass by height, thicker with pressure, haze and dust; none without air): a mask by height fades it into the sky, more near the horizon. Bodies hide one another (`lib/occlusion.ts`): drawn farthest first (sun, giant, moons smallest first), each clipped outside the nearer discs that touch it, so moons eclipse moons, and moons or the giant the sun. The stars are drawn behind the giant and the moons: their discs are cut out of the star field. An eclipse dims the day: the share of the sun's disc the giant and moons cover (`covered`, as drawn) cuts the sunlight on the sky and the land by as much, and counts the day as night by as much (stars, glowing details); at totality a trace stays (2 %, light scattered in from beyond the shadow), deep dusk rather than night. Its light is added to the sky's (a screen-blended layer: by day the bright sky washes it out, as a daytime moon; its dark side is drawn apart, over the sky, to hide the stars at night), with a soft terminator. Planetshine: lit by the sun, it lights the land at night like a few full moons in its own colour (`skyLook`'s `giant`), not the sky. The aurora is drawn in front of it and the moons (it is in the planet's own air). The night sky's own colour comes from its air (`nightGlow`, the owner's choice): green over oxygen (the 557.7 nm line), ruddy over CO₂, orange under haze or methane, yellow over SO₂, blue-violet over bare nitrogen, with starlight; always as dark (same luminance), and the land's darkest light takes the same hue, softened. Planetshine's colour is a little stronger than the giant's own (×1.8 saturation, for the effect).
- [ ] DHD: the current planet's exclusive glyph only shows on that planet; next-symbol highlight; red button lit when ready. (Since 2026-12-07 the show's DHD on the planets that dial with one, the owner's request: docs/DHD_PLAN.md.)
- [ ] EARTH dialling: ring roll with sound, chevron lock animation, lock / fail sounds, red button to open.
- [ ] DHD dialling: a sound for each symbol, instant chevrons.
- [ ] Inbound: the destination's chevrons light up while you dial, offworld banner, gate opens on both sides, SGC alarms on Earth.
- [ ] Wormhole loop sound, click to travel, travel sounds for players on both planets, the vortex closes for everyone.
- [ ] Iris (Earth, logged in): open/close with sound, synced to the planet, travellers hit it.
- [ ] Every timeout from `timings.ts` behaves as today.
- [ ] Chat: Global + planet channels, server notices (joined / left / wormhole), unread counters, notification sound toggle, tutorial messages on first visit.
- [ ] User list with planet filter and role colours; user count on the menu button.
- [ ] Volume slider and notification setting kept in localStorage; mobile layout below 650 px.
- Added at the owner's request (2026-12-04), not in the old app: a legal page at `/legal` (`pages/LegalPage.tsx`),
  linked at the foot of the login, sign-up and planet editor pages (never from the gate), and from a privacy note on
  the sign-up form. It says the site is a free, non-commercial fan project, not affiliated with MGM or Amazon, with no
  licence to the franchise, its code the owner's own; credits the gate drawing (Stargate.svg by Alphathon, after
  RufusLynx and Stefan-Xp, CC BY-SA 3.0; the adapted drawing shared under the same licence), the sounds (Stargate
  Carter Addon Pack, CC BY-NC-SA 4.0; converted to MP3, shared alike) and the glyph font (thescifiworld.net, edited by
  AlexALX, no licence given); lists what is kept about players (account, the session cookie, chat in memory only, IP
  in the rate limiter's memory, settings in the browser) and their rights; and short terms of use. Contact: the
  GitHub page, and the owner's email from the server's `CONTACT_EMAIL` setting (`GET /api/contact`; set in
  CapRover, never in the public repository).

### Planet environments (the owner's request of 2026-12-03, ahead of parity)

The landscape behind the gate, reworked on the owner's request. **Done 2026-12-03** (`npm run check` passes).
- Kept: the seed and the two seeded hill layers of the old app, unchanged (same generator, same clip paths). Earth
  (the `alarm` planet) still shows the gate room, no landscape.
- **The hills and ground take the biome's colours** (`packages/shared/src/palette.ts`, the owner's request): sand,
  snow, basalt, sea, stone, crystal, and for forests, jungles, grassland and swamps the colour plants take under the
  planet's star (green under a Sun, near black under a red dwarf, orange-brown under a hotter star), varied a little
  by the seed. They are no longer picked by hand: the API returns them (`planetView`), saves store them, the editor and
  signup show them as swatches. A planet that never chose an environment keeps the
  biome its old colours suggest, then gets that biome's colours; the old colour columns stay in the database.
  Planets that kept the old signup's untouched default ground and hills (108 of the 235 live ones; they chose nothing)
  get a biome picked by their seed instead, living worlds most often (`hasDefaultColors`, `biomeForColors`); Abydos,
  default colours too, stays a desert. Live planets then: desert 48, grassland 39, forest 20, beach 19, rocky 17,
  volcanic 17, jungle 12, tundra 11, taiga, swamp, Mediterranean and savanna 10 each, ice 8, crystal 3.
  With the alien worlds (below), about one untouched planet in six rolls one instead, on a stream of its own, so every
  other planet keeps its biome: 21 of the 235 live ones (frond forest 10, lantern marsh 6, fungal forest 5). A dark
  violet ground chosen by a player reads as a fungal forest, a dark blue-green one as a lantern marsh (none live).
- Each planet has an **environment** (`packages/shared/src/environment.ts`, validated by zod): biome (desert, forest,
  jungle, grassland, ice, beach, volcanic, rocky, crystal, swamp, savanna, taiga, tundra, Mediterranean scrub, and the
  alien fungal forest, frond forest and lantern marsh; `ocean`, the
  beach's first name, is read as beach), bedrock (optional, see below), detail, sky mode, atmosphere (pressure in bar;
  N₂, O₂, Ar, CO₂, CH₄, H₂O, SO₂ fractions; dust, haze, clouds), star (temperature, light received), day (length in
  real minutes, offset, latitude of the gate) and moons (0 to 3).
- **Only the choices are the player's** (biome, bedrock, mount, detail); everything else comes from the seed,
  realistic for the biome (`seededWorld`, applied by `resolveEnvironment` wherever an environment is read or saved,
  whatever a client sends). Living worlds breathe oxygen-rich air (16 to 28 % O₂, 0.6 to 1.8 bar) as wet as their
  biome; some deserts are thin, dusty, Martian; some ice worlds are Titans of nitrogen and methane at −180 °C;
  volcanic worlds are thick with CO₂ and sulphur; rocky worlds airless, Martian or thin nitrogen; crystal worlds
  argon-rich. The star's colour is drawn from a range that suits the biome, and its light is solved so the air
  brings the surface to a temperature the biome lives at (jungle 24 to 30 °C, taiga −4 to 3 °C...), so no realism
  hint fires. The gate's latitude follows the biome (tropics near the equator, tundra and ice far from it); day
  length and moons by seed. The sky is always computed from the air (the painted sky is gone).
- **Stored** in `planets.environment` (migration 2, JSON, append-only `ALTER TABLE`). NULL means never chosen: the
  server derives one from the seed and colours (biome from the ground colour, the rest from the seed). Every imported
  planet starts that way, so the cutover needs nothing new. Saving in the editor stores it. A stored value that no longer fits the schema reads as
  NULL (derived) instead of breaking the planet.
- **Day and night, from the server:** the planet's hour is `server time / day length + offset`, so all players on a
  planet see the same hour, across restarts. Sun and moons follow the gate's latitude (sun height, day length), moons
  have phases, the stars turn around the pole.
- **Sky** (`web/src/lib/atmosphere.ts`): single scattering in a uniform layer at 680/550/440 nm. Rayleigh by each
  gas (∝ 1/λ⁴, per-gas cross-sections, fewer molecules per bar for heavy air), absorption (CH₄ red, SO₂ violet, ozone
  from O₂), dust (Mars: butterscotch sky, bluish forward glow) and haze (Titan: orange), a multiple-scattering term
  for thick skies, the star as a blackbody white-balanced on the Sun, an eye that adapts to dim worlds and to night.
  Checked: an Earth-like sky is blue with orange sunsets, Mars-like butterscotch, Titan-like orange, Venus-like pale
  and overcast, an airless sky black with stars by day. It is recomputed as often as it visibly changes (it looks 2 s ahead and waits for half a colour step or half a pixel: every 2 s at noon, up to 20 times a second at a fast dusk), with a few hundred exp() calls each time; the star field turns as a CSS rotation of one planet day, so it never jumps.
  **The sky's geometry** (the owner's request: real orbits, `web/src/lib/skyProjection.ts`): the sun's and moons'
  places come from spherical astronomy (hour angle, declination, the gate's latitude), and the sky is projected as
  a wide-angle camera facing the equator would (stereographic, from the point straight behind the view): every
  daily path is a round curve turning about a point below the horizon (not a peaked tent), and what goes behind the
  view (a summer sun far from the equator, setting in the north-west) leaves by the screen's side instead of
  folding back across it (a flat projection drew it going down to the right, then back left); the horizon stays a
  straight line, the zenith at the top. In the north the view faces south and the sun goes left to right; in the south it faces north and the sun
  goes right to left. A lit side (a moon's crescent, the gas giant's) faces the sun along the sky, as the projection draws the arc between them (`litToward`), the same rule for both: pointing straight at where the sun is drawn (far below the horizon at night) turned the moons one way and the giant (lit by its 3D direction) another, the owner saw. The stars
  turn about the celestial pole in front of the view, below the horizon by the latitude (on it at the equator),
  clockwise in the north, the other way in the south. Far features (peaks, mesas, volcano, pyramid) reach below the lowest point of the far hills, which hide their feet.
- **Biome scene** (`web/src/lib/scene.ts`, `features/PlanetScene.tsx`): far features (peaks, mesas, a volcano with
  smoke, a pyramid), details on the far ridge and the ground (conifers, broadleaf trees, palms, dunes, ice spires,
  crystals, rocks, grass, ferns, reeds, puddles, waves, lava cracks), drifting clouds, an aurora on cold or
  high-latitude worlds (green with O₂, violet with N₂), weather (snow, rain, embers, ash, dust, spores, fireflies at
  night). Plants take the star's colour (dark under red dwarfs). The land is lit by the hour, the far
  hills veiled by the air (an SVG colour matrix on each layer, applied before its clip, so edges stay clean). Light on phones: a few merged SVG paths, CSS animations on transform and opacity only, no
  per-frame JavaScript, no animation with `prefers-reduced-motion`.
- **The gate stands on something** (`web/src/lib/mount.ts`, `features/useGateBox.ts`), no longer floating. Both
  ways cut the ring at the same level, the owner's ruler: 58 % of the ring's radius below its centre (`GROUND_LINE`,
  77 % of the gate art's height), which hides the bottom fifth of the ring. `ramp`: a solid stone platform built to
  human measures (`PLATFORM`, in metres, the ring being 6.7 m across), seen in true perspective from a person's eyes
  (`VIEW`: 1.7 m above the ground, 12 m away), so the landing and treads are thin strips: 7.6 m wide,
  1 m high, a 1.6 m landing in front of the event horizon, six 17 × 30 cm steps 4 m wide between cheek walls, a face
  of block courses down to the ground, the top continuing behind the ring (drawn behind the gate); stone to suit the
  biome (sandstone, basalt...). `buried`:
  level ground across the ring, easing down away from it, a rim of darker earth and grass. Both are drawn in front of
  the gate (clicks pass through), on near ground in the ground colour, lit by the hour, around the gate's measured
  position (desktop and phone). `environment.mount`; derived from the seed with a biome bias, environments saved
  before it read as `ramp`.
- **The light on the land and the gate** (`groundLight` in `atmosphere.ts`): the sun's direct light after crossing
  the air, plus the whole sky dome (nine directions towards, across and away from the sun, weighted as irradiance),
  with the light clouds stop coming back as diffuse light. The eye's adaptation compresses brightness but keeps colour,
  so a golden hour is warm, a twilight blue, a Titan noon orange, a red dwarf's afternoon amber; Earth's noon stays
  white. The gate art takes the same light, day and night (`gateShade`, an SVG colour matrix on the stone, with a 12 %
  floor so the glyphs stay readable at night). No filter only under a white light. The wormhole and lit chevrons keep
  their own light. Earth's gate room is unchanged.
- **The gate's own lights** (`web/src/lib/gateLight.ts`): lit chevrons (orange) and the open event horizon
  (blue-white) light the ground and the platform around the gate's foot the way light does: each light is drawn as the
  ground (and the platform's stone) lit by that light only, masked by a falloff in 1 / (1 + (d/d₀)²), flattened by
  perspective, and added on top. So it takes the colour of what it falls on, is brightest at the foot and fades with
  distance. The event horizon's light is measured from the surface itself (`web/src/lib/horizonGlow.ts`: a 48 px copy
  of each frame read back without stalling through WebGL2): its colour is the surface's average hue, half of it shown
  in its own colour at the ground's brightness (so sand under it reads blue, not grey-teal); its strength flickers with
  the surface's light (shimmer, a click's ripple), made larger so it shows. The chevrons' light is steady. Only the low chevrons (3 and 4) reach the ground (7 and 8, below the ground
  line, light nothing: the owner's choice); high chevrons and distant hills are too far. The same light shows far more at night (the eye's
  adaptation). The gate's own stone (glyph ring and frame) is not lit by them (the owner's choice), and the air
  around the gate and the chevrons does not glow in clear air (the halos were removed at the owner's request: only
  the light on the ground stays); in thick air (fog, a dust storm, ash haze) the lit chevrons get a glow of their own wedge shape (blurred twice) and the event
  horizon a faint ring in its own colour, flickering with it (`chevronBloom`, `horizonBloom`), by the air's density; round the part of the surface that shows, flat at its base (the owner's request: no glow below where the platform or the ground hides the gate). The air between the eye and the gate veils it (`gateVeil`, `gateMatrix`: fog, a dust storm,
  ash haze, about as much as the middle distance): the stone and the iris fully, in the stone's own colour matrix;
  the lit chevrons and the event horizon about half (they shine through), the horizon's veil lit by its own light so
  it glows through fog rather than going grey. A lightning flash is caught by the event horizon as by water: its
  ripples light up, most towards the sky and the bolt's side (the scene publishes the flash, the shader reads it).
  Chevron positions were measured from the art (`CHEVRON_CENTERS`).
- **Layers of detail** (`web/src/lib/scene.ts`, shapes in `shapes.ts`): the far ridge, the far hills' slope (a
  middle row, smaller and veiled by the air) and the near ground, drawn far to near; trees, rocks, pebbles, grass,
  flowers, reeds and crystals by biome. No two alike: rocks have 4 to 8 corners, off-centre peaks, slabs or points,
  sometimes in clusters; pebbles are irregular turned blobs in clusters of 1 to 5; grass tufts have 2 to 7 curved
  blades of uneven height, some leaning; each kind is split across two or three tones.
- **The ground the gate stands on** (`mount.ts`) is procedural too: its edge rolls gently from the seed (level under
  the ring or the platform) and it carries the biome's things, bigger as they come nearer, never on the platform or
  its stairs.
- **Biomes from real ones** (Whittaker and WWF biome classes): each draws the species that tell it apart.
  - Forest is temperate mixed woodland (broadleaf crowns, birches and conifers; ferns, bushes, fallen branches).
  - Taiga is boreal: narrow spruce spires shoulder to shoulder, birches, moss, lichen-covered granite, logs.
  - Jungle has emergent giants above the canopy, palms, banana and elephant-ear leaves, ferns.
  - Savanna: flat-topped acacias, the odd baobab, golden grass, red earth, termite mounds, granite kopjes.
  - Mediterranean scrub: cypresses, stone pines, silvery olives, maquis, lavender, limestone.
  - Tundra: no trees; lichen, sedge and cotton grass, russet dwarf shrubs, frost polygons, erratic boulders, old snow.
  - Swamp: snags hung with moss, lily pads, cattails, reeds. Desert: on some seeds column cacti, on others dry shrubs.
  - Volcanic: basalt, cinders, the first ferns on old flows.
  The editor warns when the climate disagrees (a tundra too warm, trees too cold to grow).
- **Alien worlds** (the owner's request: alien, close to realistic, things that could be; no giant mushrooms):
  `web/src/lib/alien.ts`, colours from the seed (`alienPigment`: no chlorophyll green), glow hues from the seed
  (`SceneGeometry.lum`), glowing parts drawn faint by day and bright at night (`.scene-lum`). They do not fade in
  together with the dusk: each plant switches on fully at a moment of its own as the light goes (eight steps, by
  seed, `glowSteps.ts`; a quick flick) and off again at the same point of the dawn.
  - Fungal forest: columns of Prototaxites (the fungus that stood up to 8 m tall on Earth's early land) with bracket
    fungi and specks of foxfire where they rot; mushrooms of their real size (domes, parasols, clusters of glowing
    bell caps), puffballs, glowing threads of mycelium, glowing spores. Damp, foggy, more CO₂; grows under dim stars.
  - Frond forest: fronds like sea pens grown on land (a feather, a whip with a plume, a fan of fronds from one foot),
    their polyps glowing blue; sea fans, barrel sponges, clumps of tubes with glowing mouths. Warm and wet.
  - Lantern marsh: stalks curled like shepherd's crooks hung with glowing fruit, pitcher plants with glowing lips,
    fiddleheads, reeds, black pools glowing blue at their edges where the water moves. Misty, marsh gas.
- **Variety near the gate**: shrubs in four forms (round, cushion, sprawling, twiggy desert brush), picked by biome,
  each of its own size and lobes; the grass along the gate's foot takes its height, unevenness, thickness, clumps, scatter
  and wind from the seed (`grassLine`), thinner on dry ground.
- **Fireflies** (`web/src/lib/fireflies.ts`): only where the air and climate would let animals live (`lifeFor`: oxygen
  to breathe, a sane pressure, warm nights, damp air) and then on some planets only, by biome (`FIREFLY_ODDS`:
  most rainforests and marshes, few dry scrublands). A planet that has them has one to three species, each with its
  own colour, flash and flight: meadow (pulse), J-stroke (flash while climbing), double flasher, amber flickerer,
  blue ghost (steady, low), a synchronous swarm flashing in bursts; on alien worlds teal, violet, red glow-worms and an
  azure synchronous kind too. Each species is a pair of CSS animations (flight and blink), no per-frame JavaScript.
- **Airless worlds** (no air to scatter light, the owner's request): the land, the gate and the stones take the
  sun's whole light, in the star's own colour, while its disc is above the horizon however low (not by the angle,
  as under air), as much as the disc still shows as it sets (`sunAbove`), and night falls the moment it has gone (no
  twilight). Blended in as the air thins below 0.02 bar.
- **The sun's glows** (the aureole round it, the glare and bloom of the disc) fade smoothly with no edge and are
  always centred on it (after sunset the land hides the aureole's lower part: its upper part is the twilight glow). When it is low the aureole spreads along the
  horizon (up to 1.9× wider), the wide bloom a little (1.3×); the close glare stays round.
- **The sun** is a star (the owner's rule): in view, always whole and bright, however low and through however
  thick an air; one even, overexposed face in its star's colour, as the light on the land (peach under a red
  dwarf, white under a Sun, blue-white under a hot star; pale yellow to orange at sunset), its rim melting softly into a
  glare that starts at full strength at the rim, between that white and the colour the air leaves its light (orange,
  deep red in thick air), then fades into the sky: no darker outline (as in a photograph of a sunset). The sun's layer
  is added to the sky's light (screen blending), so its glare never darkens a sky already brighter than it. Only what is in front of it hides it: the land as it sets (it shows longer
  where the hills dip below the mean horizon), an overcast sky, a moon or a gas giant (an eclipse). Below −12° it
  is not drawn; the moons fade below −6°.
- **Bedrock** (`rock` in the environment, optional; `rockOf` gives the biome's usual rock by seed when none is
  chosen; the editor offers it): granite, basalt, sandstone, limestone, slate or quartz. It colours the stone (the
  platform too), shapes the loose stones (granite rounded boulders, basalt faceted blocks, sandstone slabs in layers,
  slate flat plates, quartz shards) and the far land: granite domes and inselbergs, basalt escarpments of columns,
  sandstone mesas showing their beds, limestone karst towers, slate crags. Rocky worlds take the bedrock's colour.
- **Weather** (`packages/shared/src/weather.ts`, drawn by `web/src/lib/weather.ts` and `PlanetScene`): spells of
  clear (cloudless), few clouds, scattered clouds, overcast, rain, thunderstorm, fog, shimmering mist (crystal worlds), snow, blizzard, dust storm or ash fall,
  each about a third of a planet day (4 to 20 minutes), changing gradually over a tenth of a day or so; rain comes in
  gusts. Like the day, a function of the server's time and the seed: everyone on a planet sees the same weather and
  the same lightning, and the server keeps no state.
  - Each biome has its climate (`CLIMATES`: rainforest wet and stormy, swamps foggy, deserts clear with dust storms,
    savannas with wet-season thunderstorms, the Mediterranean dry, tundra and ice snowy). The air decides what can
    happen (`climate`): no weather without air; in a thin Martian air only dust storms and thin cloud; rain freezes to
    snow below 0 °C; methane rain (amber) on a world as cold as Titan; a sky set cloudless stays dry; dust storms more
    often in dusty air.
  - The sky is computed from the air as the weather leaves it (more or less cloud, blown dust), storm clouds darkened
    and the light dimmed under them. Fog is neutral grey (cloud, not the model's orange haze): thickest over the far
    land, then the middle ground, a light veil before the gate, with drifting banks. Rain, snow, dust and ash are
    tiled white masks (data-URI SVG, allowed by the CSP's img-src) moved by CSS, coloured by the light of the hour,
    a fine layer behind the near ground and a coarse one over everything, slanted or blown by the wind. Lightning
    lights the sky and the land with a bolt, at moments every client computes alike. Reduced motion stops the animations.
  - The editor previews each weather, shows the weather now and the biome's usual mix.
- **Wet ground and puddles** (`groundWetness` in `weather.ts`, the puddles' shapes in `web/src/lib/puddles.ts`): the ground's wetness
  and its puddles follow the rain of the last spells, from the server clock (the same for every player): the
  surface darkens within a minute or so of rain, puddles fill only under steady rain, and both dry slowly once it
  stops, faster in heat, wind and on draining sand (desert, beach, savanna: fewer puddles), slower in the cold
  and in swamps; puddles outlast the wet look. Wet ground, stone and bark are darker, with a faint sky sheen;
  puddles reflect part of the sky over a dark bottom (more of it far away: a grazing view), have a wet rim, and
  ripple under the rain; the rain rings show only by the light they reflect (the owner's note): the sky above, a
  lightning flash, the gate's light where it falls (`gateLightAt`, tested), so dark on a dark night.
  - **Their shapes** (redone at the owner's request, 2026-12-04: believable, random, how full they get): the near
    ground has a gentle relief of its own, by seed (smooth hollows of a few sizes and a broad roll, seen from eye
    height: smaller and flatter far away; rising towards its far edge and round the platform, where water does not
    stand). The water fills it from its lowest hollows up: each puddle is the shape of its hollow at the water's
    level (marching squares on a 6 × 2.5 px grid, softened), irregular, changing as it grows, running into its
    neighbours. How much the ground holds varies by planet: full puddles cover 2-14 % of the near ground (by seed),
    half that on sand, more in a swamp or jungle.
  - **Floods** (`flood` in `groundWetness`, rare): once the puddles are nearly full, rain as heavy as a storm's goes
    on to flood the ground, slowly, over spells of it in a row (a short storm does not), up to 88 % of it under
    water, and soaks away within a spell or so. Over the live planets' weather: past 30 % only 0.07-0.5 % of the
    time on wet worlds, never on sand, rock or ice; 32 of 235 planets saw one in 200 spells. A preview of a storm
    never shows one.
  - **The puddle tool** (the scene viewer's Puddles section): how full (of what the ground holds), the flood and
    the rain on them by hand, on any planet, at any hour; kept in share links.
  - **Settled snow** (`snow` in `groundWetness`): builds up while it snows and melts when the gate's local temperature
    (`localTemperature`: the planet's mean, warmer by day, colder by night, a few degrees under moist air, up to
    25 °C in thin dry air) rises above 0 °C, faster the warmer, wetting the ground as it goes; below freezing it
    lasts, slowly wasting away. Drawn as patches spreading into a full cover on the near ground, the front ridge and
    the far hills; it whitens the platform's top, the ground's details (grass pokes through), the far details and the
    lit tops of trees, and hides the puddles.
- **Clouds of real kinds** (`web/src/lib/clouds.ts`; replaced on 2026-12-05 by the cloud decks and the clouds that
  rise from them, docs/WEATHER_PLAN.md phase 3): cumulus (flat shaded bases, lit domes), towering congestus,
  cumulonimbus with anvils on the horizon, stratocumulus rolls, mackerel-sky altocumulus, cirrus wisps, flat stratus,
  the ragged grey nimbostratus of steady rain, lenticular lenses over mountains; amber haze bands on a Titan, faint
  icy cirrus in a thin Martian air, iridescent altocumulus on crystal worlds. Each biome's sky holds its own mix
  (beaches trade-wind cumulus, jungles towers and storms, tundra and taiga stratocumulus and stratus, deserts
  cirrus), seeded; the weather of the moment fades each kind in or out (`cloudWeights`: cumulus on fair days, sheets
  when overcast, anvils with lightning, stratus in fog) by how many of them are in the sky, not by fading them: a
  clear sky has none but a rare thin cirrus. Low clouds are smaller and flatter towards the horizon; cumulus have
  flat bases, their undersides shaded by a soft gradient.
  Each cloud is a body, a shaded underside and a sunlit top clipped to it, coloured by the hour's light; they drift
  across under the overcast deck, sheets stay still.
- **Rendering cost** (measured 2026-12-03 in the editor preview at full 1920 × 1080, desktop Chrome): the browser
  animates only transforms and opacity, on layers it composites, and nothing that animates sits inside a big SVG
  (that repaints the whole SVG every frame).
  - Rain, snow, dust and ash: each tiled layer slides by exactly one tile as a transform (`scene-weather-move`), not
    by animating the mask's position. Rain went from about 22 to about 126 fps, storm 126, snow 117, fog 124, dust
    and ash over 140.
  - The tiles are images painted in the layer's colour (`tinted`, rounded to steps of 4 so the changing light
    makes a new image only now and then), not masks over a colour: Firefox (and Floorp) applied the mask again on
    the processor every frame, so an ash fall's fog banks fell to 11-17 fps at full window; as images, 144 fps,
    the same pixels (at most 10/255 at the soft edges). Measured in Floorp (Firefox 161) and Chromium.
  - Twinkling stars, drifting clouds and other animated shapes get their own SVGs (`Shapes` splits shapes into
    runs by class), each boxed to what it holds; rain rings on puddles are HTML rings scaled by the GPU.
  - The sky updates (sun, light, colours) adapt their rate to what a frame costs (`useSkyTicks`).
  - The gate's stone is darkened by the hour through a filter applied from outside, on its own layer, around the
    unchanged art (GateArt: wormhole and iris, stone, lit chevrons in three stacked layers): changing the filter
    inside the art re-rendered all of it (about 21 ms a change), from outside it costs almost nothing. An hour change
    went from about 35 to about 16 ms. A real phone and Safari are not measured yet.
- **Cheaper on phones** (the owner saw a Note 9 in Firefox slow on planets, 2026-12-03), with the same pixels:
  - The land's light (the hour's colour, the far haze, the gate's lights cast on the ground) tints the layers'
    own colours (`lib/tint.ts`, tested) instead of an SVG colour-matrix filter on each: the same affine change of a
    gradient's stops gives the same gradient, but the filter cost a re-render of layers of millions of pixels at
    every change of light, on the processor in Firefox. Compared at dusk: 99.8 % of pixels within 3/255 (rounding),
    a few edge pixels within 9. The filter stays only for a fill whose colours can't be read.
  - The event horizon draws its fixed per-place phase once into a texture (two of its five noise samples a pixel),
    the same frames to 1/255; and on screens already 2× or denser draws at their own resolution, not above it
    (a Note 9 drew 3× against its 2.6×, 30 % more pixels than it shows).
  - The frame rate is locked (the owner's rule: 60 a second by default, the player's choice in the settings): one
    game clock (`lib/frameClock.ts`) beats at most that often on any screen, keeping its beat on 90 to 144 Hz
    screens, and on each beat moves everything: every CSS animation and transition of the page is held to it (paused
    for the browser, set where it would be at the beat), the event horizon draws, the lightning flashes, the fps
    counter counts. So the page changes, and the browser draws, at most that many times a second (each animation
    stepping at 60 on its own beat still let a 144 Hz screen draw up to 144). With no limit the animations go back to
    the browser. Every new animation must keep to it (CLAUDE.md; `web/test/frameRate.test.ts` fails on a
    `requestAnimationFrame` of its own).
  - The steady animations of two keyframes step as often as they visibly move, at most the limit (`lib/pace.ts`):
    each half pixel for clouds and weather (a slow cloud 6 times a second, rain at the limit), each quarter pixel of
    the outermost stars for the star field (10 a second in an hour-long day). The twinkle, the lava's pulse and the
    water's shimmer keep their ease-in-out (as ten straight stretches, within half a percent) in steps of a fortieth
    of their swing (ten-odd a second).
  - GPU load (the owner saw a lot, 2026-12-04; measured in Floorp, Firefox 161, at 1238 × 928 on a 144 Hz screen:
    the share of the graphics card's 3D engine Windows reports for the browser, each planet at a fixed hour of a
    fixed day so runs compare): the star field, a layer the size of the scene turning 60 times a second, redrew the
    whole scene all night. A night with the gate open in fog went from 59 % to 23-26 %, a clear night from 46 % to
    9-11 %, a forest night from 57 % to 22-24 %, a day with the gate open from 17 % to 8-11 %. Every SVG layer is
    boxed to what it holds (`lib/bounds.ts`: each run of shapes, the sun's glare, the giant, the moons), and so are
    the gate's lights on the ground (`Emitter.box`): what the browser draws again is that box, not the screen. The
    event horizon's flicker on the ground is written only in steps a colour level apart at the brightest pixel it
    lights (by day its tiny changes showed nothing and each redrew the ground under it). Fireflies are not drawn by
    day (they shine by the night only); the aurora is blurred once on a layer moved whole. Not measured after the
    game clock (a later change): Chrome, a phone.
  - Measured on the owner's Note 9 (Mali-G72, 60 Hz), over adb, a storm on a volcanic planet: Chrome 59-60 fps,
    Firefox 160 7-13 fps (45-50 with the weather held still). In Firefox even empty moving layers are slow,
    whatever their size (sized to the screen, see below), timing (linear or stepped), keyframes or content (SVG
    tiles, bitmaps, a plain colour), and hiding the static land or vector shapes barely helps: the cost is in how
    Firefox composites this phone (its graphics report is masked, "Mali-G51, or similar"), not in the scene.
    Chrome-based browsers (Chrome, Samsung Internet, an Android WebView) run it at full speed.
  - The weather layers cover the screen, not the scene's whole box (a turned one, the smallest turned box that
    still covers it): the same pixels, far smaller layers.
- **Beach** (was "ocean"): the gate looks out to sea. The middle layer is flat water from the horizon down (the sky's
  horizon colour reflected near it), glints on the water, islands or a headland on the horizon on some seeds, rocks in
  the shallows; the seeded front ridge is the shore, with wet sand below its edge and two lines of surf; palms along it
  on some seeds. Golden, pale coral or black volcanic sand, with turquoise, blue or dark sea to match. The gate stands on
  dry sand with shells, pebbles, dune grass, driftwood and dried seaweed.
- **Around the gate, on some seeds** (`surroundings` in `mount.ts`, `surroundOf`): a wall of tall trees closing the
  view all round (behind the ring too, well over the gate's height), a dense clearing, a few, or nothing (the gate
  alone in the open), with odds by biome (forests and jungles often enclosed or walled, grassland never walled): trees,
  or dead trees, palms on a beach, boulders, spires or crystals on barren worlds. Behind the gate (smaller and few right
  behind the ring, so the view through it stays open), beside it and in the foreground corners (never in front of the
  ring or on the platform), nearer ones bigger, the nearest running off the screen. Trees big on screen are drawn in
  detail (`near*` in `shapes.ts`): tiered, drooping conifers with jagged needle edges, broadleaf trees with forked
  trunks and crowns of 10 to 16 lobes, palms with ringed trunks and feathery fronds, branching dead trees; in bark,
  foliage in shade and highlights from the upper left. Each kind has variants (spruce, fir, pine, young conifer; oak,
  poplar, birch, bush) and every tree its own lean, width and crown. Trees are drawn far to near and coloured by
  distance (three bands: far ones lighter and greyer through the air, near ones darker) in two tints each, so trees
  overlapping in perspective stay apart. No crown ever reaches in front of the ring. The gate's light falls on them at night.
  Up close they gain detail in three levels by size on screen: the biggest few (about eight in front, six behind,
  those seen through the ring first; fewer on a phone) are drawn leaf by leaf: broadleaf crowns as leafy clumps over
  the crown's dark inside, which shows through the gaps, lit clumps and single glinting leaves on the sunny side;
  conifer tiers as branches with drooping needle sprays over a dark core. Mid-size trees get round scalloped clumps,
  never plain circles; small ones stay silhouettes. Trunks show furrows; birches white bark with dark marks; palms
  ringed trunks, midribs and dry fronds; young conifers are short. Tree counts follow the screen's width in gate
  widths, so a phone draws about a third of a wide screen's trees (a walled jungle: about 0.9 MB of path on a wide
  screen, under 0.3 MB on a phone).
- **Settings** (the owner's request, 2026-12-04): a gear in the right-hand button column opens a window over the game
  (full screen on a phone; Esc or X closes it) with tabs. **Display**: the frame rate limit (30, 45, 60, 90, 120,
  144 fps or none; 60 by default, kept in the browser as `fpsLimit`), see "Rendering cost". **Your planet**: the
  planet editor below (it left the button column for this tab; `/planet` still opens it, for links and for
  admins' `/planet?id=N`). Every planet scene shows its frame rate, small in its top left corner, outlined in
  black, red at 10 fps or less through orange and yellow to white at 60 (`lib/fps.ts`). The log-in button has a
  clearer icon (an arrow into a doorway). The tabs and every dropdown of the game are in the menus' style (the
  buttons' grey and dark edge, orange arrow and active edge; the scene viewer keeps its own), and so is every
  scrollbar, in every browser (the live panels' ::-webkit-scrollbar style made global; in Firefox, which has no
  such parts, the same colours on a thin bar: it can't colour the thumb under the pointer or round it;
  `web/test/scrollbars.test.ts`). The site's text is set in Exo 2 (the owner's choice; SIL Open Font License 1.1,
  credited on the legal page, its licence beside its two files, 17 KB each, served by the site itself); addresses
  and the DHD keep the glyph font.
- **Planet editor** (the settings' "Your planet" tab, or `/planet`; admins `/planet?id=N`): seed, biome, bedrock,
  mount, detail; the world the seed rolls shown, not set (air, sky, star, day, moons); hill and ground colours as
  swatches; live preview with an hour slider and a weather preview; a rough surface temperature (grey greenhouse). `PUT /api/planets/:id` (owner or admin,
  20 per minute; name and address can't change), then every client refetches the planets. Signup uses the same designer.
- Tried in the browser: every biome at several hours in the preview, a full-screen planet on desktop and phone,
  signup with an environment, saving in the editor, an old planet's painted sky by day and computed sky at dusk.
  Not measured: frame rate on a real phone (the emulated pane throttles), Safari.

### The open event horizon, as in the show (the owner's request of 2026-12-07)

"Rework the calm/open gate event horizon to be more inline with the tv show and the rest of our effect": no longer a threshold on a
noise but water (`FRAGMENT_SHADER`): how it tilts at each place (`sloped`: the noise's own slope, three sizes of waves), and the light
behind its middle, caught where the tilt is just so. So its glints are big and merged in the middle, thinner further out; solid (too
steep, they still glint), a little stretched round the middle (`stretch`), small, close and faint along the ring, where it curves
away (`curve`). Calm, it hardly has rings (`rings`): a click, a step through or the vortex sinking back tilt it themselves (the owner:
the bottle's ripples in the clip are not the calm surface). Its blues were measured in the clips between the glints, less electric than
before, the same as the flakes' and the kawoosh's; the closing's paling follows. Its sliders are in the tool, "The calm surface".

### The gate's light on what is round it (done 2026-12-08, for the owner to look at)

The owner, with a clip of the show (the light on a wall and on the people facing the gate, gone as the iris shuts) and two pictures of the kawoosh in the gate room: "a shader that lits up the
environment accurately when the gate is open: chevrons, kawoosh and event horizon"; the event horizon "should basically project its waves in front and behind it, in an unfocused way".
- One light for all of it, in metres (`web/src/lib/gateSpill.ts`): the disc, shining both ways; the kawoosh, a bright mass that comes out and goes back; each lit chevron. On the ground, snow, plants, trees and hills near by, the platform,
  the DHD, the characters, the ring's stone (at night); on Earth the wall behind the gate, which dims a little meanwhile, and the ramp. Only where the graphics card draws; the browser's drawing keeps the pools of light on the ground.
- Its shimmer is the surface's own waves (their noise and their clock), drawn small and thrown out, broader the farther: patches that drift. Measured in a hidden browser: opening, the whole view gets brighter once and darker once; open, it stays within
  5 % or so; no place on the ground goes back and forth more than once a second.
- It lights what is already drawn, so the two lit copies of the ground are gone. A calm night with the gate open (RTX 4060 Ti, 2560 × 1310): 2.6 ms a frame, 1.6 with it shut (2.9 and 1.3 before the rain's and the ground's work of the same night).
- Not done: shadows from its light; the sea and the rain in it.

## The wormhole opening and closing (the owner's request of 2026-12-07)

"Let's improve the stargate opening/closing animation, here are some references": as in the show, from the owner's pictures
and clips (references only: nothing taken from them, none in the repo).
- **When** (`web/src/lib/vortex.ts` `WHEN`, `SHUTS`): the game's gateOpen and gateClose are the show's own sounds, found to the
  sample in the owner's clips, so each thing happens when it does there. Opening, as the owner set it by hand along the sound
  (seconds from its start; it booms at 0.55 and 1.25, swells from 2.55): the first flecks before it (-0.23), closing in on the
  middle; the white after them (0.44), all white (0.95); the vortex comes out (1.23), all out (1.82), sucked back (2.40), back in
  (3.19), the last flakes gone (5.53), at rest (6.71; people may step through from 3.59); the last of the wave dies away by 8.2. All of it 0.15 s after the red
  button, for every page to have the sound ready. Closing (all set by the owner too): as in the owner's clip (`whitenAt`), its glints gather in the
  middle from the start (0.01), in broken arcs round it; the light there overexposes and its white runs out, faster and faster, to the ring, uneven,
  its light spilling over the blue ahead of it, which pales and crinkles; all white (2.14), tears with pale blue edges (2.16), its last sparks (2.61), gone (2.92). The server's `opening` lasts 4 s (`TIMINGS.open` + `TIMINGS.kawoosh`).
- **The kawoosh** (`lib/glVortex.ts`): the owner's rules: no splash, no turning, and a
  flux: bubbles that come up between one another all over its front, swell over the others, are passed by the next and carried
  out to its side (`placePuffs`: some 70 at a time of 212, each a swollen cap of the same small mesh), over a plain body that
  fills the gaps. Merged into one mass (`merge`, the owner's request: each stood out as it moved): one pattern
  runs over them all, shaded as the whole dome is, only the outline bumpy. Its skin is the open event horizon's own fine water (the owner's request): small
  waves of three sizes (`SLOPED`) that catch the light inside it where they tilt just so, over steel-blue folds (`detail`,
  `sparkle`, `fineness`). Four flat tones, fine streaks the way it flows on its sides (over its front they all ran to its tip: clumps there), tufted edges. A light as
  the event horizon is (the owner's rule): solid, nothing shows through it; white where it is deep, bluer at its edges, never lit
  from above; as much of it blooms (`HORIZON_BLOOM`). Behind it the
  disc is never still (the owner's request, `stirAt`): its flakes churn, its fabric trembles in broad waves, and the flecks it began
  with are back, the tops of the surface's own waves, more of them towards the ring, from the moment it is all white. In the ground's perspective, in metres; under the sea it comes less far, and bubbles rise.
- **From one to the next** (the owner's third clip and notes): the flecks, in clusters, close in from the ring to the
  middle, as the white does after them (the owner's rule, `flecksAt`); a soft white glow closes in over them. From the white on, the disc is
  the event horizon's own shader, deep in `froth`: its wave crests so high that they fill it with flakes. The white fades from
  the rim to the middle, and what is left of it there is what comes out: the vortex is the event horizon stretching out, never
  something that appears on it (the owner's voice note), as white as the disc at first, its edges lost in it, its own shades
  coming with the way it goes (`joinedAt`). It dissolves into the flakes as it goes back in (`meltAt`), the blue comes in from the rim, and the last flakes are the surface's glints; a
  few broad rings run from the middle to the rim as it sinks, and back from it, lit as water is (`swellAt`). At rest its look is
  as it was. All along, the disc is a cloth held by the ring, drawn to the middle as the vortex grows: hardly at the rim, more and
  more towards the middle, its flakes stretched on their way; it slides back as the vortex is sucked in (`pullAt`; how elastic, the tool's Fabric slider). The way back is no film run backwards (the owner's note):
  its puffs swing a little, its skin churns (`turbulentAt`); it keeps its smooth form, never spiky. It looks reversed (the owner's
  request): its flux runs back, faster and faster, its puffs sucked to its middle, each at its own pace and by its own way.
- **The owner's settings** (2026-12-07, `VORTEX_DEFAULTS`): nearly as big as in the show, patched, crisp, a supple fabric, small soft flakes that boil.
- **Its blur** (`web/src/lib/glBlur.ts`, the owner's request): the vortex's outline softened, its inside as crisp as ever; a motion blur
  and a plain softness can be turned on in the tool (0 by default). How the disc forms has sliders of its own there ("Flare and
  white": how white, how torn, from which side, its glow...), and the agitated surface behind the vortex ("Agitated surface": its flakes, its boil, its waves,
  how it calms down); the closing has its own, in three phases (turns white, tears, last sparks).
- **No two alike** (the owner's request): each opening and closing has its own look (`ownOf`), drawn from the server's moment
  it began, so every player sees the same one.
- **Its rules** (the owner's OK): a character it catches dies (`gate:enter` `vortex`; only one who has a character there, only
  while the gate opens, never through a shut iris); nobody steps through before it is back in. All that is left are the boots
  (docs/CHARACTER_PLAN.md). An iris shut or moving lets nothing through (`clearOf`).
- **Safe for photosensitive players**: one rise of light and one fall each, never more than a quarter of it in a frame or two
  (tested). With reduced motion, neither the foam nor the vortex: the surface fades in and out.
- **In step with its sound** (the owner's request): a sound still to come carries when it is due by the server's clock (`CueMessage.due`),
  the picture's own, however late the page reads the message; and starts sooner by what the speakers add (`web/src/lib/soundDelay.ts`).
- **Its tool**: /tools/horizon: Open, Close, play and pause (the space bar too; a pause puts the playbar back where it was last put),
  a replay speed for the picture and the sound together (`tuner/gateSound.ts`: played from memory, drawn out at its own pitch), a
  frame at a time; a timeline across its foot (the owner's request), the spectrum of
  the sound and how loud it is, each moment of `WHEN` and `SHUTS` a key to drag along it (`tuner/SoundTimeline.tsx`, `timeline.ts`:
  `moveMoments`, never the game's); its sliders folded by phase, flecks to settling, each as it looks and as it behaves, each phase played alone in a loop (the owner:
  forty-five were confusing), copied out to become the defaults.
- **Cost** (RTX 4060 Ti, 1920 x 1080, alone): 0.9 ms of the card a frame at its biggest (1.9 at most), 0.1 ms of the page's,
  for under two seconds; its programs 0.25 s to compile the first time, aside. In Firefox the scene holds still while programs
  compile, 1.2 s for these together in Floorp as the page loaded: they are made ready one at a time, from 8 s after the scene is
  made, 1.5 s or more between two, or at once as the gate stirs (lib/glProgram.ts `Ahead`); each noise written in a shader costs it
  30 to 60 ms there (the surface's: one in a loop for six, 520 ms down to 320, the picture the same); the bubbles' only under the sea. Then drawn with once, unseen: on Windows a shader of
  two colours is compiled again at its first draw, which froze the first vortex of a page for 0.3 s as it burst out (Edge, Floorp).
  A phone draws fewer pixels of it
  (`MOST_ON_A_PHONE`).
- **Tests**: `web/test/vortex.test.ts`, `web/test/timeline.test.ts`, `web/test/boots.test.ts`, packages/shared `gate.test.ts`, server `realtime.test.ts`.
- **Not verified**: a real phone, Firefox.

### Event horizon (the owner's request of 2026-12-03)

The live app's wormhole is a flat radial gradient. The owner asked for the look of the show's "puddle", first from a
video close-up ("Stargate Puddle Close-Up Loop" by David Gian-Cursio), then from a still of two rendered gates the owner
sent as the target (references only: nothing taken from them):
- `web/src/lib/eventHorizon.ts`: a WebGL fragment shader. A deep, even navy, darker at the rim, with a soft pale glow
  in the middle; faint ripples over all of it; in the middle a loose cluster of white glints where the little waves
  crest (crescents and squiggles: one warped wave field, two layers drifting against each other), thinning out
  towards the rim along a wandering edge, with no circular pattern (the owner's note). It shimmers in place: nothing
  flows (drifting the layers gave a net motion the owner saw, up and a little left: measured 1 px left and 2 px up
  every quarter second, now 0), and nothing beats in step (stepping all the surface through the noise's time axis
  at once made it sharpen and soften together, a breathing): every place changes through the noise's third axis at
  its own fixed phase, which varies over the surface. The glow is steady. The noise is gradient noise (as Perlin's):
  the value noise used first left square glints along its grid (the owner's screenshot); gradient noise has no
  flat cells, so the shapes cut from it are round and wavy, spread as before (sd 0.19 against 0.20, so the
  thresholds keep their meaning). Layers are turned to different angles, so no lattice lines up. Drawn at twice the screen's pixels (up to 3×) and
  scaled down, which smooths the fine glints. Fades in over 0.4 s, out over the last 0.5 s of closing
  (`horizonAlpha`, tested).
- The look's settings, `HORIZON_DEFAULTS` (one shader uniform each, read every frame), are the look the owner
  tuned on the tuning page (2026-12-03): the four colours; glow (strength, tightness); glints (scale, small ones,
  brightness, softness, halo); the cluster (glints in the middle, size, centre concentration, thinning outward);
  ripples; speed. The settings the owner left at nothing (squiggle, edge wander, position, rim shadow) were removed,
  and those the owner was done with are fixed in the shader (crescents, halo width, dimming outward, ripple size,
  thinning from 40 % of the cluster's size): 17 settings instead of 28, the same pixels (at most 1/255 apart),
  fewer noise samples per pixel (5 instead of 8).
- Click ripples (the owner's request): a press on the wormhole (or on the tuner's disc) sends a ring of small waves
  out from where it landed, longer behind its front than ahead, gone in about two seconds; at most 4 at once
  (`waveUniforms`, tested; the shader's `u_waves`). Not drawn on its own (the owner's note): it moves the surface's
  own waves, lifting and lowering them as it passes (glints flare where it meets a crest and go out in its
  troughs; the ripples on the blue swell with it) and bending them a little. Not a perfect circle (the owner's
  note): each has its own turbulence, from where it landed, growing as it spreads: a front that wobbles round the
  ring in broad lumps, small eddies, and arcs running stronger or weaker. Settings: strength, speed, wavelength,
  turbulence. None with reduced motion. The click still steps through the gate.
- `web/horizon.html` (`src/tuner/main.tsx` + `HorizonTuner.tsx`, development only, not in the build): the gate with the live
  surface and a slider for each setting (each colour has a picker and hue, saturation and lightness sliders, its hue held to cyan through deep blue), a
  size, a resolution and a background; kept in the browser, "Copy settings" gives the code for `HORIZON_DEFAULTS`.
- `web/src/features/gate/EventHorizon.tsx`: its canvas sits exactly over the art's disc, between the wormhole path (still
  the click target, and the fallback when WebGL is missing or its context is lost) and the iris, which now has its own
  SVG layer above it (only its blades catch clicks, as before). At most 60 frames a second; one still frame with
  reduced motion; each mount makes its own canvas and releases its context.
- Cost: none measurable on the gate page (140 fps with it, 138 without, desktop Chromium). Not tried yet: Firefox /
  Floorp, a phone, Safari.

### Android app (the owner's request of 2026-12-04)

Firefox for Android ran the scenes at 7-13 fps on the owner's Note 9 where Chrome ran them at 56-60 (see "Cheaper on
phones"). An APK wrapping the site in Android's WebView (Capacitor, tried first) reached only 14-33 fps on the same
phone (WebView draws through the app's own view, a slower path than Chrome's), so the app is a **Trusted Web
Activity**: Chrome itself shows the site, full screen.
- `mobile/`: a small Gradle project (no npm): `LauncherActivity` from Google's androidbrowserhelper 2.8.0 opens the
  site in `site.json` (the rebuild's test app until cutover; `-PstargateUrl=...` for another), with a Custom Tab
  as the fallback on a phone without a browser that supports TWAs. Its own side of the Digital Asset Links (it trusts
  the site), a gate icon (adaptive, drawn), minimum Android 8.
- The server serves `/.well-known/assetlinks.json` (the site's side: it names the app and its signing keys) from
  `ANDROID_PACKAGE` and `ANDROID_CERT_SHA256` (comma-separated SHA-256 fingerprints, checked at startup); none
  set: 404. Until it is set, Chrome shows a thin address bar over the app. Tested.
- Debug builds are signed with the machine's debug key; a release for the Play Store needs a signing key the owner
  creates and keeps (never in the repo: `*.jks` and `*.keystore` are ignored), its fingerprint added to
  `ANDROID_CERT_SHA256`.
- Tried on the Note 9: installs, opens the test app in Chrome (Chrome's CustomTabActivity, so Chrome's speed).

### Password recovery (the owner's request of 2026-12-04)

A player who forgot their password (a friend of the owner's, whose account has an email on file) gets a link by email.
The old app had nothing for it.
- "Forgot your password?" on the login page (shown only when the server can send emails) leads to `/forgot`; the
  emailed link opens `/reset#<token>`, where the new password is chosen (checked like signup's), and the player is
  logged in. The token travels after the `#`, so it never reaches a server log or a Referer; the page takes it out of
  the address bar at once.
- `POST /api/auth/forgot`: the same 202 for any address (nobody learns who plays here), the email leaving after the
  answer; at most 3 links an hour per account and 5 requests an hour per IP. A link is 32 random bytes, kept as a
  SHA-256 (migration 3, `password_resets`), valid for an hour, once. `POST /api/auth/reset`: the new password ends
  every session and every other link of the account, and realtime cuts its sockets (the pages reconnect as guests).
  Its failures count against the login limit.
- Emails leave by SMTP through a small client of our own (`server/src/mail/smtp.ts`, Node's net and tls: no package):
  STARTTLS on 587 or TLS on 465, the certificate checked, AUTH PLAIN or LOGIN, nothing sent in clear except to this
  machine. Settings in CapRover: `PUBLIC_URL` (the links start with it, never with the request's Host), `SMTP_HOST`,
  `SMTP_PORT`, `SMTP_SECURE`, `SMTP_USER`, `SMTP_PASS`, `MAIL_FROM`; a half-set one stops the server. Without
  `SMTP_HOST`: in development the emails are printed on the server's console, in production there is no recovery.
- The privacy notice says it (the email is used for recovery links; a request keeps a fingerprint for an hour; the
  email leaves through the site's email provider). When the provider is chosen, name it there.
- Tested: routes (supertest, a recording mailer), the SMTP client against a local fake server (STARTTLS, TLS, both
  AUTHs, a refused certificate, refusals, hang-ups, timeouts), the sockets cut; tried in the browser on a throwaway
  database (login link, /forgot, the console email, /reset, the other tab reconnected, the link refused a second time).
  Not tried: a real provider's SMTP server.
- Until the rebuild is live, a locked-out player of the old app gets a password set by hand: `npm run hash-password
  -w @stargate/server -- --id <account id>` asks for it twice at a hidden prompt and prints its argon2id hash and the
  `UPDATE user SET password = ...` statement for the old app's MySQL (which verifies any argon2id hash). Tested: the
  statement and its checks (only an account id and an argon2id hash get in), the password rules.

### Admins, the super admin and unique seeds (the owner's requests of 2026-12-04)

For a friend of the owner's (planet froid-3): a full planet editor, a name that can change, an iris of his own; and
a way for the owner to give the same to others later.
- **Roles** (`server/src/access.ts`). A player edits their planet's look; its world (air, sky, star, day, moons) is
  rolled by the seed. An **admin** (role `admin`) gets, on their own planet: the **full editor**, everything the scene
  viewer sets that is the planet's (sky computed or painted, air presets, pressure, gases, dust, haze, clouds, star,
  light, day length, latitude, moons, the local time now, and the gas giant part by part: model, size and so orbit,
  colour, tilt, storm, rings of a material, width and openness; or none), its **name** (the address stays), and an
  **iris** if they want one, which only they and the super admin work (Earth's stays anyone logged in's). The
  **super admin** (`SUPER_ADMIN`, an account id set in CapRover: the owner's) can do whatever is
  possible: edit every planet in the editor (a planet picker), every iris, and make accounts admins or not in
  Settings > Accounts (usernames, ids and planets; no emails). Set in the server's settings, so nothing done in the
  game takes it away; shown as an admin to the others.
- **The cycles keep running.** The weather, the puddles, snow and floods, the hour and the days are not set by hand:
  they follow the world the admin made, through the shared rules (`climate`, `allowed`: no weather without air, snow
  below freezing, methane rain on cold Titans), so the water stays coherent. The local time only shifts the day's
  offset; a chosen giant keeps its seed's path in the sky (it rises, sets or sways).
- A world set by hand is marked `world: 'chosen'` in the stored environment and kept wherever it is read; a save by
  someone without the full editor keeps it (their biome, bedrock, mount and detail only).
- **Seeds are unique and fixed.** A planet's seed is its own from its creation: signup refuses one another planet
  has, the editor shows it but can't change it; only the super admin moves one, to a free seed. Migration 4 adds a
  unique index; where two planets already shared a seed (2 pairs in production), the newer gets a new one, at import
  too (drawn from its id, the same at every import, reported as `planet_seed_shared_rerolled`).
- Tested: the rules, every route (admins, the super admin, players), the import's re-roll, the migration on a
  database with a shared seed, the iris in realtime (owner, super admin, others; one added or taken away while
  closed), roles shown at once; tried in the browser on a throwaway database (Accounts tab, the planet picker, an
  admin's editor with its giant, name, iris and fixed seed, the DHD's iris on his planet).

### Performance log (the owner's requests of 2026-12-04)

The night slowdown on a friend's planet shows in the owner's everyday browser but in no bench run in a clean profile,
so the game itself records how it runs, for any player who turns it on.
- **Off by default** (Settings > Display, "Record a performance log"). Every second: frames the browser drew and
  their gaps, what each frame cost on the page's thread (a message posted in the frame runs after its style, layout
  and painting), the game clock's beats and work (holding the animations; each beat subscriber by name, such as the
  event horizon), the scene's redraws and the sky's update cost, animations, elements and layers, inputs (counts
  only), the game's state (planet number, hour, sun, weather, gate, panels, connection, logged in and role, sound),
  and the window (size, position, pixel ratio, focus). Changes become events, with stalls (a frame 150 ms late),
  slow inputs, errors and console errors, CPU pressure, battery and network changes, and the player's marks
  ("it's slow now", with a note); snapshots of the scene's layers (size, shapes, filters, blends, masks,
  animations), canvases, the clock and the sound, every minute and at each change. A header: the app's build, the
  browser and its features, the timer's step, the device (cores, memory, network, battery, storage), the screen,
  media preferences, the graphics card (WebGL, whether it runs in hardware, WebGPU), how the page loaded, and what
  else is in the page (browser extensions' scripts, styles and elements; React DevTools).
- **Kept in the browser, the last five sessions** (the owner's rule), each its last two hours (about 6 MB at most),
  written a small piece every 10 s; a session is kept from its first piece, so a page closed sooner takes no place.
  Never sent; each saved as a JSON file or deleted from the settings. /legal's privacy says so.
- **The overlay** (off by default, offered while the log records): the last second's figures and a minute's graph
  in the frame rate counter's corner, instead of the counter. The counter got its own toggle (on by default).
- Tested: the pure parts (rings, a second of frames, changes, the game's state without personal data, the planet's
  moment, the five sessions and two hours kept, pieces put back together, the saved log), the settings; tried in the
  browser on the built site (on/off, readout, overlay over a scene, marks, saving this and a past session, reloads
  keeping the five newest, the counter's toggle).

### What the first logs found (2026-12-04)

The owner's and a friend's session logs and a Floorp profile, on the friend's planet (Mentula volcanica: a 30-minute
day, a ringed giant, ash): the game made 38 to 45 beats a second instead of 60, each frame 8 to 12 ms of the page's
work; Firefox restyled the page some 1,860 times a second and rasterized SVG shapes 3,500 times a second (37 s of
processor time in 50 s). The bench reproduced it once given the live planet (36 to 57 beats, the graphics card at
44 to 73 %, 2 to 3 processor cores) and found, part by part:
- **The frame clock restyled the page once per animation per beat**: it read each animation's state (which makes
  Firefox bring the style up to date) after moving the one before. It now reads them all, then moves them all, and
  asks each one's end only once (frameClock.ts, tested).
- **The turning star field**: Firefox drew the inline SVG's dim stars again at every step of the turn, most of the
  graphics card's load at night (73 % with them, 26 % still). The star field's two layers are now the same SVG drawn
  once as an image (lib/svgImage.ts), turned whole: 25 %.
- The stepped opacity animations (twinkle, lava pulse, water shimmer) are on layers of their own (`will-change`).
- After: 60 beats in every case measured (scene and game page, ash and few clouds, night and day), the graphics card
  at 16 to 27 %, the processor at about 2 cores.
- **Left: the gas giant's masks** (its blurred terminator and the air's veil), redrawn on the processor at every sky
  update: about one core, day and night (106 % without them, 177 % with). Not changed yet.
- **The friend's second log and profile** (after the fixes; a slower 6-core processor): the clock's own work gone
  (0.3 s in 28 s), but each paint of the page about 10 ms (display list and WebRender's), and Firefox paints the
  whole page whenever an animation moved from code changes: the particles at every beat (about 51 paints a second),
  the lava pulses about 10 times a second each. Chrome paints only the layers that changed and moves `will-change`
  layers without painting, which is why none of this shows there.
- **The owner's choice: a setting**, "Let the browser run the animations" (Settings > Display, off by default):
  the game clock then lets go of the CSS animations, which Firefox runs on its compositor without painting the page;
  what moves on the beat keeps the limit. Floorp, Mentula, game page: 2.6 to 0.7 ms of the page's work a frame by
  day, 3.1 to 1.7 at night (the star field still costs some), the graphics card from about 17 to 33 %.
- Not done yet (proposed): the particles drawn on a canvas on the beat (no paint of the page, the limit kept), and
  the gas giant drawn once as an image.

### The land behind the gate, redone (the owner's requests of 2026-12-04)

**Done 2026-12-04** (`npm run check` passes).

"Redo completely the background layers for more realistic, varied results (in line with the current foreground),
while maintaining decent perfs." The owner's choices: everything between the sky and the near ground is redone (the
far features, both old hill layers, the trees and details on them), and **the old seeded hills and their colours
go**: terrain and colours come new from the biome, bedrock, star and climate. The sky, its bodies, the clouds, the
weather and the foreground (the ground the gate stands on, its platform, plants, stones and puddles) stay as they are.
- **Ranges in depth** (`web/src/lib/terrain.ts`, pure, tested): two to four ranges, each at a distance (a few
  hundred metres for the near hills, a few kilometres, tens of kilometres for the far land), its feet hidden by the one
  in front. Skylines from seeded noise, shaped by a landform: alpine peaks, slate crags, sandstone mesas and buttes with
  their beds and talus, granite domes, limestone towers, volcanoes, basalt escarpments, dune seas, rolling hills and
  downs, plateaus, ice caps with rock peaks through them, islands on a beach's sea, a cliffed headland, stone pillars,
  crystal spires, an airless world's craters. Which ones a planet has comes from its biome and bedrock, and
  their size, roughness and number from its seed.
- **Zones by height, from the climate**: a range's height in metres follows from its distance; the snow line and the
  tree line follow from the planet's temperature (6.5 °C a kilometre, warmer summers far from the equator), so a
  temperate world's far peaks are white above the forests, a desert's never, an ice world's everywhere, and none on a
  world with no water in its air. Forests show as a band up the slopes, and on the skyline as crowns (round, pointed,
  or the alien worlds' own) where they are near enough to see.
- **Light**: each range has faces turned left and right (split by spurs from its peaks and gullies from its cols),
  lit by where the sun is (the view faces the equator, so the sun is mostly ahead: slopes facing us get less than flat
  ground, the side towards the sun more); the far ranges veiled by the air by their distance (the old far and hill
  veils at the ends), mist in the valleys on humid worlds, settled snow whitening them.
- **Colours** (`landCover` in `packages/shared/src/palette.ts`): rock weathered from the bedrock, soil or sand,
  grass, forest canopy and snow, each from the biome and the plants under the star; `biomeColors` (the swatches and
  the stored colours) follows. The near ground keeps its colour (the foreground's).
- **The near ground's edge** is a new gentle line, level under the gate; the trees, stones and the rest the biomes
  drew along the old hills now stand on the near ranges, nearer ones bigger.
- **Performance**: still SVG shapes painted from the scene's colour variables (one layer for the far ranges, one for
  the near hills, each only as big as what it holds), so the light changes them without rebuilding anything, and
  nothing in them moves; textures are SVG patterns (a tile drawn once, repeated). Floorp bench (2518×1298, a day in
  30 s, the hardest case: the light changes all the time), old land against new: 57 to 59 fps by day and 60 at night
  either way, the graphics card 8 to 16 % against 10 to 20 %, the slowest frames a little slower (p95 up to 22 ms
  against 15).
- **Variants** (the owner's requests of 2026-12-04, `VARIANTS` in `packages/shared/src/environment.ts`): every biome
  has two looks or more; a planet may choose one in the editor ("Look"), stored as `environment.variant`, and one
  that hasn't gets one by its seed (`variantOf`, the classic look a little more often). Sand sea or canyon country;
  lowland rainforest or cloud forest; grassland or wildflower meadow; glaciers or a frozen sea; tropical shore or
  cliffed coast; ash and cinders or **a lava world** (volcanoes, rivers of lava down every slope and across the
  ground, glowing at night and still bright by day); barren hills or stone pillars; crystal shards or a glass plain;
  cypress swamp or mangroves; maquis or stone pine woods; fungal columns or lichen barrens (no giant mushrooms:
  the owner's rule); fronds or giant fans; lantern marsh or lantern trees.
- **Seasons** (the owner's rule: a biome shown in one season is shown in all of its seasons): forests, the taiga
  and the tundra in spring, summer, autumn and winter (blossom, autumn colours, golden larches, red tundra; winter
  colder by 16 °C, snow lying all season, the snow line down to the valleys); the savanna in its dry and rainy
  seasons. The weather follows the season (`seasonalTemperature`: winter snows where summer rains).
- **New biomes**: heath (moorland, or a blanket bog), salt flat (its crust, or flooded: the sky and the mountains in
  it), geothermal basin (hot springs, or a geyser field), and two alien ones: floater groves (gas bladders hanging
  in thick air, tied to the ground or drifting free, glowing softly at night) and spire reefs (banded towers their
  builders raise, their tips lit at night). Each with its air, star, climate, clouds, colours and plants. They are
  only chosen: planets that never chose a biome keep theirs.
- **Variety within a biome**: each planet's seed adds two kinds of things to its ground from its biome's own (boulders,
  fallen wood, flowers, mushrooms, lilies, reed mace, termite mounds, hoodoos, shards, steam vents, shells, drifts).
- **The volcano**: smoke rising and leaning with the wind, the crater's light glowing in the air and under the
  smoke, its rim lit from inside, lava thrown up, fresh flows glowing down the flanks over old dark ones.
- **Ice** under white and blue-white stars (snow under a red dwarf read as sand: the owner), fewer orange-haze
  Titans, bluer snow, and the sky's light in every range's shade (blue shadows on snow).
- **Nothing built**: no pyramids, terraces or groves in rows; buildings and ruins will be a layer of their own
  (the owner, 2026-12-04: "civilization/ruins", later).
- A dev page to look at it all: `web/land.html` (src/tuner/Land.tsx, not built): every biome on a few seeds or
  every variant, at an hour, with or without the gate, any part of the scene.

### Lava channels and lakes (the owner's request of 2026-12-05)

**Done 2026-12-05** (`npm run check` passes). The lava world's rivers were straight orange bands with a lighter
edge, and stones lay across them; it had no lava lakes. Now (`web/src/lib/lava.ts`):

- **Laid out on the ground in metres, seen from eye height**: channels wind in bends some ten widths long, narrow
  and flatten with distance, and mostly come towards the viewer (beside the gate, away from its middle). The near
  ground under the gate has its own (in the platform's perspective, `mount.ts` VIEW), the ground beyond has its own
  (in the land's: `terrain.ts` horizonOf, LAND_FOCAL).
- **A channel**: dark levees along its banks, their inner walls lit red, the molten surface cooler and darker at its
  edges, its hot core swinging to the outside of each bend (pulsing), plates of crust riding it (Voronoi cells, more
  of them near the banks and downstream).
- **Lakes** (most lava worlds have one or two beyond the gate, about half one beside it): black crust broken into
  plates with glowing seams, a ragged incandescent margin, a dark ledge round them, a fountain or two spattering,
  their light in the air; some feed a channel from their near shore.
- **At night** their light on the ground round them, in faint steps.
- **Nothing stands in the lava**: stones, pebbles, cracks, the boulders beside and behind the gate and the stones
  along a buried ring's crest all keep off it (`onLava`, with the size of what stands there); none of it crosses the
  way from the gate.
- **The hills' lava**: rivers down the slopes wind gently between banks of dark crust, their core bright on the near
  hills, each spreading into a lobe at the foot.
- Other worlds draw exactly as before (checked against the previous commit: all biomes and variants, three seeds,
  both mounts). The graphics card draws the ground's lava as the SVG does (mean difference 1.6 to 2.9 levels out of
  255 on the near ground, day and night). Tests: `web/test/lava.test.ts`.

### The land on the graphics card (WebGL2; the owner's requests of 2026-12-04 and 2026-12-05)

**On in the game by default** (PlanetScene's `gl` prop: GatePage passes the player's setting, Settings > Display, "Draw
the landscape with the graphics card", on unless turned off; the previews, the sign-up's, the editor's and the
viewer's, keep SVG, so a page never holds two scenes' contexts; the bench's `?gl`; `web/land.html`'s `&gl`, or
`&compare` for each scene drawn both ways). The owner: "make it run to the maximum, most optimized framerate
possible", everything in our own code, the looks untouched; then "if the webgl conversion works fine just do it for
the whole render, where appropriate". The gate's art stays SVG (it must stay the live app's).
- **The same shapes** (lib/scene.ts `Shape`, nothing redrawn by hand), cut once into triangles: each path flattened
  so that it strays at most 0.2 px from its curves and arcs (`web/src/lib/glPath.ts`), its subpaths cut by ear
  clipping (`web/src/lib/triangulate.ts`: concave rings, holes joined by a bridge, rings that cross themselves; pure,
  tested). Strokes as quads with round caps, and round joins where a line bends.
- **A frame is two draws** (`web/src/lib/glLand.ts`): every triangle of a layer in one buffer that never changes, each
  fill or stroke a "paint" in a table the shaders read (its colour slot, fade, glow, texture tile, clip, opacity and
  what that follows). What is opaque is drawn front first (the depth test skips the land hidden behind nearer land
  before it is shaded), the rest back first; each paint covers a pixel once (its own depth), which is SVG's nonzero
  rule over its subpaths. Antialiased by multisampling (4 samples), resolved onto a canvas boxed to the layer.
- **A change of light is one small upload**: the palette (each colour slot's colour now). The night's own light, a
  glowing plant's step (with app.css's 0.7 s ease) and the glow layer are numbers a frame, as are the lava's pulse
  and the water's shimmer (an opacity and an offset). A layer is drawn again only when one of those changes.
- **Done once, when the scene is built**: clips, and shapes whose subpaths turn both ways and overlap (SVG leaves
  their overlap empty), drawn exactly with the stencil into masks; the glowing plants' and the glow layer's
  drop-shadows (app.css) blurred into textures (a glow path's under its path only, faded with it, as CSS does);
  texture tiles drawn once by a 2D canvas.
- **Particles** (embers, ash, dust, spores, fireflies, snow, rain) on a canvas of their own, where the SVG page has
  them, moved in the vertex shader as app.css moves them (`web/src/lib/glParticles.ts` is the same in JavaScript,
  tested): one instanced draw a frame, nothing uploaded.
- Three land canvases (the far land, the near hills, the near ground's details and glows), so the sea, the fog and
  the near ground's own fill stay between them as before; all on the game clock's beat.
- **The aurora** (`web/src/lib/glAurora.ts`): app.css's two gradients (the curtains, a repeating one at 100 degrees,
  and the glow under them), swayed and skewed as `scene-aurora-sway` does (18 s, ease-in-out, back and forth),
  worked out per pixel in one draw on a canvas boxed to its band of sky. Its CSS version made the browser draw a
  screen-wide gradient again at every step.
- **The clouds** (`web/src/lib/glClouds.ts`, since replaced: docs/WEATHER_PLAN.md phase 3): each cloud's three masks (its body, the shade under it, its sunlit top)
  drawn once, exactly, with the stencil, then blurred as its CSS `filter: blur()` and packed into one texture; each
  frame is then one instanced draw of every cloud at its place in its drift (app.css `scene-drift`, `cloudX`), its
  colours (--cloud, its tint, --cloud-shade, --cloud-lit) and the weather's opacity as numbers. Its CSS version moved
  blurred, masked layers the browser rasterised again as they went.
- **The gas giant's light** (`web/src/lib/glGiant.ts`): its rings behind and in front, the black disc, its bands and
  storm, limb darkening, soft terminator, the air it shines through, the moons in front (an even-odd clip, as the
  SVG's) and the rim, in one fragment shader on a canvas boxed to it, screen-blended as the SVG layer was; drawn
  only after a change. The terminator's blur (a Gaussian of 0.07 of the radius) is done once per change of phase in
  a 149-texel texture. Its dark side is a plain disc: a CSS one, under the same air mask and moon holes. The scene
  redraws its sky at each tick (`nextWait`: as soon as half a pixel or half a colour step has changed, at most 20 a
  second; a planet's day is 12 to 60 real minutes, so the sun moves a few pixels a second): Firefox rasterised the
  SVG's blurred mask and clips again on the processor at each one. Shown as a picture of itself instead (an SVG
  image, made again at each tick) it was worse: Firefox parses a new SVG document each time. Pixel by pixel
  (`compareGiant`): 0.4 to 1.1 levels in 255 on average, by day and night, rings icy, rocky and metallic, with the
  rim; only edges differ.
- **Left as it was: the gate's light on the ground** (CSS layers in boxes whose opacity follows the event horizon's
  flicker, at night nearly every frame). Measured on the volcanic night (Floorp, 144 fps limit, parts off one by one:
  the bench's `gate light: ...` parts): 30 to 90 % of a processor from one run to the next (that share varies that
  much between identical runs), 2 fps at most. Nearly all of it is the flicker (held still, it costs as little as no
  light at all): each step makes Firefox draw again what is in the box, the platform's shapes in its light first, then
  the pool's mask and the ground's clip. Asking Firefox to keep that inside as a layer of its own (`will-change`) made
  it worse (82 fps). Drawing it on the card means drawing the near ground's own fill, which a player may write as any
  CSS, and another context in the front layer: not worth it for that gain, for now.
- **When the card can't** (`web/src/features/useGlCanvas.ts`): no WebGL2 in the browser, or a context it takes back
  (more than it keeps on a page, a driver reset): the scene draws everything with SVG and CSS again, as before, for
  as long as it is shown. The bench's and land.html's pages that show many scenes at once go past the browser's
  limit (16 contexts in Chrome) on purpose only.
- **Looks, measured**: `web/src/tuner/glCompare.ts` (from land.html's console) draws each biome and variant with the
  page's own SVG (colours and drop-shadows resolved) and with the card, and compares them pixel by pixel. Every
  biome and variant, by day and by night: the far land and the hills within 0.2 to 3 levels in 255 on average (what
  differs is the antialiasing of edges: the browser covers a pixel exactly, the card with four samples), the near
  ground's grass and leaves (thin, so mostly edges) 3 to 16; nothing missing or miscoloured. Side by side at full
  size, no difference shows.
- **Measured, 2026-12-05** (the day/night bench: desert, forest, volcanic, a day in 30 s, maximized; the bench no
  longer rebuilt the whole scene at every change of light, which it had done since it was written: that had made
  dusk and dawn slow for both, and the first spike look far worse than it was). Floorp with no frame rate limit
  (frames as fast as it can, `daynight.ps1 -Uncapped`), by day: SVG 70 / 105 / 57 fps, WebGL2 123 / 114 / 101, no
  land at all 124 / 113 / 102. At the 60 fps limit, WebGL2 holds 57 to 60 everywhere (SVG falls to 48 on the volcanic
  world), the graphics card as busy as with SVG. Edge, its main thread's beats a second: WebGL2 as with no land for
  desert and forest, the volcanic world (its pulsing lava redraws two layers a frame) 1,720 against 850 with SVG and
  2,700 with none. The land is no longer what limits the frame rate: the rest of the page is.
- **Measured again, 2026-12-05 night, with the aurora, the clouds and the giant on the card too** (same bench:
  desert, forest, volcanic, a day in 30 s each, day / dusk-dawn / night fps). Floorp at the 144 fps limit: SVG 127 /
  119 / 124, 110 / 96 / 120, 94 / 75 / 114; WebGL2 139 / 139 / 141, 134 / 127 / 139, 127 / 119 / 140. Floorp with
  no limit, WebGL2: 147 / 139 / 138, 136 / 123 / 135, 114 / 103 / 132 (the morning's land-only run: 120 / 117 /
  119, 118 / 113 / 118, 109 / 89 / 115). At the 60 fps limit: 59 to 60 everywhere. Edge with no limit (its main
  thread's beats a second, as it draws no faster than the screen): WebGL2 2,193 / 3,099 / 1,641 by day against SVG's
  1,892 / 2,863 / 792. Firefox's ceiling of about 120 with a canvas drawn every frame (each one is a paint of the
  page) is gone where the giant and the clouds made it. What stays under the limit shows only in the bench's day in
  30 s, whose light changes 24 to 120 times faster than a planet's (each step redraws the sky and the land's colours):
  held at an hour (the volcanic world at 9 h and at midnight, every part off in turn), the whole scene stays at 144.
- The first spike (2026-12-04: still parts cached in textures drawn again at each change of light, 800 to 2,200
  calls, 150 to 250 MB) is gone: it was slower in Firefox.

### The weather engine, rebuilt (the owner's request of 2026-12-05)

**Under way** (the owner's decisions of 2026-12-05; phase 0, the boxed clouds, and phase 1, the calendar, done): the
plan is its own document, `docs/WEATHER_PLAN.md` (a year and its
seasons per planet, the seasonal biomes going through their looks, a gas giant's moons' eclipses and seasons,
weather systems with fronts instead of independent spells, clouds in layers at real heights (an overcast greying the
whole sky), clouds among the ranges, the boxed-cloud bug first).

### The sea (the owner's request of 2026-12-06: "fix and improve the ocean water")

**Done 2026-12-06.** A beach's sea was flat streaks over a mirrored sky: no waves, no surf, grey at a vivid dawn. Now:
- **Its waves are the soundscape's** (`web/src/lib/ambience/ground.ts` `surfWave`): one each swell's period (7 to 14 s by
  seed), the same for every player by the server's time, each breaking at the moment its sound does. Their height is the
  world's own swell and what the wind raises, more under a low gravity (`lib/sea.ts` `waveHeight`, at most 5 m). Each runs
  in as fast as the depth lets it, steepens, breaks where it is over 0.78 of the depth, first where it is highest, goes
  on as a bore of foam, runs up the sand in lobes and drains back, the sand dark where it was.
- **Seen from a low eye, in metres** (3 m up; the still water's edge some 20 m off): near waves stand up, far ones close
  into lines. The shore is a shallow bay or a point by seed, lower than the land's edge elsewhere (`terrain.ts`
  `groundEdge`), and on a tall window the horizon and the shore stay with the gate (`seaHeight`: lower down, the sand in
  front of the gate hid them). Nothing stands where the waves come (`SEA_REACH`); a buried gate stands on a narrower rise, the
  sea on both sides of it; the small palms that lined the water are gone (the big ones stand up the sand).
- **Its colours are the sky's and its own.** It mirrors the sky as drawn, its clouds, aurora and giant; the islands and the
  headlands on its horizon too, upside down under them (copied off the frame as drawn, with their smoke and fog): whole
  in a light air, in dashes in a breeze, gone in a strong wind (the owner: "is the ocean reflecting the island btw?").
  What comes back up from the water is lit from overhead, not by the low sun (a teal sea turned olive at dawn); a wave's
  face takes more of the sky under a low sun (it stood out blue in a red evening). The sun, a second one and, once it is dark,
  the moons lay paths of glints on it, as wide as the wind makes them (Cox and Munk). A mirror only in a dead calm.
- **The weather on it**: ripples in strokes, in groups with calm lanes, closer in the wind; whitecaps from a fresh breeze up
  (Monahan); the rain's pocks; fog and haze by distance; a storm's water piled up the sand; floes as it freezes (-8 to
  -16 °C), and then no wave is drawn or heard.
- **Drawn by one shader** (`lib/glSea.ts`; WebGL alone, the owner's rule: the browser's drawing keeps its old strokes), over
  the band from the horizon to the waves' reach. Where each wave is in a column is worked out once a column, in the vertex
  shader; noises and strokes four at a time. Into a picture of its own, drawn again every 40 ms (its waves move less than a px
  between two) and laid in the frames between. On an RTX 4060 Ti at 1080p: 0.29 ms a draw, 18 to 20 a second (the old one:
  0.15 ms, 20 a second in a calm, 60 in a storm); compiled in some 0.6 s, aside, a plain fill in its place until then.
- Judged on real worlds at their own hours and weather: `web/seas.html` (`src/tuner/Seas.tsx`, not built).
- Not done, ideas: tides from the moons, surf that glows at night on some worlds, foam round the rocks, a line of weed on
  the sand.

### Hidden worlds (the owner's request of 2026-12-06)

**Done 2026-12-06** (the ways to find their addresses aside: docs/BACKLOG.md). The Milky Way has **21,376** stargates that can be
reached, a number the owner had drawn between 20,000 and 25,000 (not every world that could have a gate: that isn't the show's);
the canon worlds that answer are among them, the players' planets on top.
- **Each server draws its own, once** (`server/src/db/hidden.ts`, at startup, into `hidden_gates`): the repository is public, so
  neither a list nor a rule that gives them is in the code. Any seed but those of the sign-up's dice; people can live on nine in
  ten, as on any seed's world; Earth can be dialled back from every one. Put right and filled up at each start.
- **Dialled, not guessed**: the gate says nothing of them until the point of origin is in (`matchDestinations` skips them,
  `checkLock` asks `findHidden`): recognised earlier, as the other planets are, they could be found a few glyphs at a time. One IP
  address gets 60 wrong addresses at once, then one each 6 s (faster than by hand); over that they don't answer it.
- **A planet once dialled** (`planets.hidden`, a designation such as P3X-421), in the address book of the accounts that have been
  there, once each (`discoveries`), whoever dialled; nobody else's, the super admin's too. A guest's finds last as long as the page
  (the owner: intended). Others may see its name in the player list or a notice (no big deal, the owner).
- A hidden world's data comes with the snapshot (`Snapshot.planet`; protocol 2). The address book's "Found" filter.

### The hub (the owner's request of 2026-12-07)

Done. The site's home page, `/`, is the hub: every tool made so far, and whatever tool comes next (the owner's rule). The game is at
`/play`; the other addresses are unchanged.

- **Admins and the super admin only**: the server sends anyone else asking for `/`, `/viewer`, `/galaxyexplorer` or `/tools/...` to
  `/play`, and the tools' code (`/assets/tools`) is a 404 for them, however its address is written (server `guardTools`).
- **After a link on another site** the browser holds back the session's cookie, so the server can't tell who it is yet: it gives the
  page, which holds no tool; the page asks for the tool's code, with the cookie this time, and goes to the game if refused.
- **The build** (`web/toolsApart.ts`) keeps what the game starts with in one file and the tools' code in `assets/tools`, and
  fails if a tool's module would end up with the game.
- The tuners and benches, until then development pages, are built too, at `/tools/<name>`. They need nothing the site's CSP refuses.
- Admins have a "Tools" link in the settings window. In development nothing is guarded.
- **The planet editor up to the viewer's standards** (the owner, the same day): one stage and one set of controls for both
  (`web/src/features/world/`): the time bar, the soundscape and its volume, the character, the weather by hand and the puddles for
  admins, the search, what isn't saved in blue, Save and Undo always in sight. Sign-up has the stage and its time bar, silent.
- **The biome explorer**, in place of the lands' sheet: every biome and look on real worlds found by trying seeds, one at a time
  or all at once. **Seas** shows one beach filling the window, the others at a click.
- **The address book** keeps its filters in the browser; the current planet can be a favourite.

### The puddles' reflections, the rain's band, the cooling worlds (the owner, 2026-12-07)

- **The puddles as the sea** (`glCover.ts` FS_WATER): a breeze cut what they mirror into square blocks and bands. Now a dead calm is a
  mirror, a light air sways it, and from a breeze up each ripple is a flat pointed stroke in the colour it would send back (what is
  higher up, leaning towards the eye; lower, leaning away), coming, drifting and going; the gate shows in dashes, then not at all.
  A dim sky's shades no longer band (a grain under one step of colour).
- **The rain's band**: a gust turned the whole sheet of rain about the view's middle, so a band there stood still while the rest
  swung. What falls now falls at set slants 6° apart, the drops of one going as those of the next come (`slantsOf`); the ash is not
  turned by the gusts at all. About 15 % more of the rain's own cost.
- **The worlds that froze when edited** (shared `limits.ts` `dampest`): "Possible" held a world's vapour to its mean warmth, and each bit
  taken away cooled it further: one wet world in four cooled at the first slider moved. Vapour is now held by the world's warmest
  part, worked out once; a seed's own world is always possible; a sun dimmed then brightened gives the vapour back.

### Out of scope until parity ships

Other gate types (Atlantis/Universe fonts already exist), chat saved in the database, an admin page.
The engine and the glyph/planet data should leave room for these without a rewrite.

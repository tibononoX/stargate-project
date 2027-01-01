# The rebuild's layout: server/, the socket protocol, mobile/, desktop/, Docker and CI

A part of [LAYOUT.md](../LAYOUT.md), its index. Moved out of CLAUDE.md (the owner's request, 2026-12-10).

```
server/               @stargate/server: Express 5 + helmet (strict CSP), /api, serves web/dist; tests in server/test (supertest)
                      tsconfig.json = typecheck (development condition), tsconfig.build.json = emit to dist (dist .d.ts of shared)
                      src/db: migrations.ts (append-only; 2 = planets.environment JSON, NULL = derived; 3 = password_resets;
                      4 = unique seeds, shared ones re-rolled on the newer planet; 5 = every planet but the built-in
                      ones given its seed's gate address: a migration may `run` code after its SQL), database.ts
                      (openDatabase: WAL, FKs, migrate), repositories.ts
                      src/db/hidden.ts: the hidden worlds (the owner's request, 2026-12-06; REBUILD_PLAN "Hidden worlds"): 21,376 gates
                      in the Milky Way, canon's among them; each server draws its own at startup into `hidden_gates` (migration 7), never
                      from the code (the repo is public); dialled, one becomes a planet (`planets.hidden`), listed only for the
                      accounts in `discoveries`; silent until the 7th glyph (gate.ts `findHidden`), wrong addresses limited by IP;
                      any route that gives out a planet goes through `listKnown` / `knownPlanet`
                      src/db/lore.ts: ensureLorePlanets, the canon worlds added at startup (and by seed-dev) once the
                      built-in planets exist (migration 6: planets.lore, planets.gone; a gone gate can't be dialled)
                      src/import: mysqlDump.ts (reads a mysqldump file), legacy.ts (importer + report, ids only)
                      src/cli: import-legacy, verify-password, hash-password (a new password at a hidden prompt -> its
                      hash, and with --id the old live app's MySQL UPDATE), seed-dev (npm run <name> -w @stargate/server)
                      src/api: router.ts (REST under /api, rate limits, same-origin writes; PUT /planets/:id = planet
                      editor; GET /accounts, PUT /accounts/:id/role = the super admin's), schemas.ts (zod), views.ts
                      (planet views carry the resolved environment)
                      src/friends.ts: the friends' page, /progress (docs/FRIENDS_PAGE.md)
                      src/releases.ts: the 3D game's releases, /galaxy, taken signed and given to the page and the launcher
                      src/download.ts: the game's download page and its privacy page, /galaxy, for whoever has the address
                      src/lore.ts: the lore's page, /lore: docs/lore/, the timeline and the worlds read into entries, facts and links
                      src/runs.ts: the players' runs, sent by their launcher if they said yes, 30 days (docs/rust-plan/17-in-the-browser/07-players-runs.md)
                      (docs/RELEASES.md); test/releaseMade.ts makes small ones
                      src/access.ts: who may do what. Players: their planet's name; its seed, rolled at sign-up, is final,
                      and with it its world (the pyramid) and its gate address (shared address.ts seededAddress, drawn by
                      the server, never sent by the client). Admins
                      (role 'admin', made in the game by the super admin: Settings > Accounts): on their own planet the
                      full editor, its name, an iris only they work. The super admin (SUPER_ADMIN, an account id set in
                      CapRover, not in the database): everything on every planet, every iris, making admins. A planet's
                      seed is unique and its own for good: only the super admin moves one
                      src/auth: passwords.ts (argon2id, rehash of old hashes), sessions.ts (cookie sg_session, sha256 in DB),
                      recovery.ts (password recovery: POST /api/auth/forgot emails a one-hour, single-use link
                      PUBLIC_URL/reset#<token>, sha256 in DB, same answer for any address, 3 links an hour per account;
                      POST /api/auth/reset sets the password, ends every session and link of the account, logs in)
                      src/mail: smtp.ts (a small SMTP client on node:net/tls, no package: STARTTLS or TLS, AUTH PLAIN/LOGIN,
                      certificate checked, nothing in clear except to this machine), mailer.ts (SMTP, or the console in
                      development without SMTP_HOST); SMTP_* / MAIL_FROM / PUBLIC_URL set in CapRover (.env.example)
                      createApp(config, { repos, now?, limits?, onPlanetsChanged?, onSignedOut?, mailer? }); tests build it with
                      test/helpers.ts testApp() (its emails in `mails`); test/fakeSmtp.ts is a local mail server for smtp.ts
                      (test-only certificate in test/fixtures/smtp-localhost.*)
                      src/realtime: server.ts (attachRealtime: socket.io, players, rooms `planet:<id>`, travel, chat
                      notices; signOut(userId) cuts an account's sockets after a new password), gateRuntime.ts (engine +
                      one timer), chat.ts, rateLimit.ts (token bucket)
                      test/realtime.test.ts: real server on port 0 + socket.io-client, timings scaled 1/100
packages/shared/src/protocol.ts  socket events: zod schemas for client intents, types for server messages
                      DATA_DIR/stargate.db is the database; the server opens (and migrates) it at startup
                      The production dump (personal data) is never copied into the repo or a test fixture
mobile/               the Android app: a Trusted Web Activity (androidbrowserhelper 2.8.0, Gradle 9.8.2, AGP 9.4.1, SDK 37,
                      min Android 8): the launcher opens the site (site.json, or -PstargateUrl=...) in Chrome, full screen
                      once the site's /.well-known/assetlinks.json (server: ANDROID_PACKAGE, ANDROID_CERT_SHA256) lists the
                      signing key. Not a workspace, not in CI or Docker. Build: mobile\gradlew.bat assembleDebug
desktop/              Play in 3D in windows of their own (the owner's requests, 2026-12-11): Electron 46 beta (Chromium 160, ahead of Edge's 159: the owner's choice, 2026-12-14), two
                      builds of one code, main.js picking by the build's name (or --dev). site.js, "Stargate 3D": the site's
                      /tools/camera (STARGATE_SITE, the test site by default), nothing of the game inside, so a push is
                      in it at its next start or F5; signed out, the site sends it to /play, and the session's cookie
                      appearing brings it back to the 3D. dev.js, "Stargate 3D Dev": every Stargate page served on this
                      machine (node listening locally, netstat + tasklist, every 4 s), whose it is (the main folder or a
                      .claude/worktrees one: Vite gives /@fs/<folder>/web/package.json only for its own; its git branch),
                      a Servers menu and an F2 list to switch (its pages' user agent ends in `StargateDev`: Play in 3D's pause menu then has Server list, which goes to `/__stargate-dev/servers`, caught there: the same list), the page kept, each server its own profile
                      (persist:dev-<port>); a Graphics menu (options.json, at a restart): Vulkan instead of Direct3D 11,
                      and the shader cache cleared. Both builds keep 64 MB of compiled programs (main.js; Chromium's 6 MB
                      held not the 3D's biggest: 6.3 s at every start, 2.2 s once kept). F11 full screen, F5 reload, F12
                      dev tools; other sites open in the player's browser. `npm run probe` / `probe:dev`: what a throwaway profile got. `npm run drive -- --who="<session>"` (dev.js
                      --drive, --vulkan, --at=<origin>): a copy of its own beside the owner's for a session to try things in
                      over Chromium's remote debugging (port 9334), a throwaway profile, never slowed behind other windows. Own package-lock, not a
                      workspace, not in CI. Build (Windows): cd desktop; npm.cmd install; npm.cmd run pack (pack:dev) ->
                      (hid.js: the list of sticks and throttles for "Read a device directly", which Electron lacks, what was picked kept in the profile's
                      devices.json; a driven copy picks --hid=<maker>:<product>)
                      each app both ways (pack.mjs, electron-builder: the owner's choice, 2026-12-14): one portable file,
                      desktop\dist\Stargate 3D.exe (Stargate 3D Dev.exe), unpacked into a temporary folder at each start, and the
                      folder as before, desktop\dist\Stargate 3D-win32-x64\Stargate 3D.exe (Stargate 3D Dev-win32-x64\...), starting
                      at once; the profile stays in %APPDATA%\<its name>. The Dev one looks for the repository above where the .exe is
                      (the portable one: PORTABLE_EXECUTABLE_DIR), so keep it in it. The portable Stargate 3D.exe is on GitHub's
                      releases (alpha dev build 1.0, 2026-12-14)
Dockerfile            node:22 multi-stage, non-root via docker-entrypoint.sh, DATA_DIR=/app/data volume, port 8000; the server's packages a layer of their own
.github/workflows/ci.yml  npm ci, check, build, plus docker build + health check; on `rebuild`, the types and the shared rules' and the server's tests alone (the full check runs before each push), the image published and the test site told to download it
```

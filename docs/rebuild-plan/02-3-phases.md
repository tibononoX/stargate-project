# Stargate rebuild plan: 3. Phases

A part of [REBUILD_PLAN.md](../REBUILD_PLAN.md), its index.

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
   From 2026-12-08 to 2026-12-30 it followed the branch `rebuild-image` and built nothing (the owner's request: a build froze the old VPS): GitHub built the image,
   the VPS downloaded it. **Since 2026-12-30 it follows `rebuild` again and is built on the new VPS at each push** (the owner, GitHub's machines not coming for over an hour).
   Tried first beside the site, held to 4 GB and three cores: 133 s, never under 5.1 GB of memory free, Questline's page in 0.1 s at most all along. GitHub's notice of a push is sent as
   JSON: as a form, one of 1,000 commits (the most it lists) is 2.3 MB, and CapRover takes 2 MB at most and answered 500, building nothing; as JSON it is 1.7. If a push builds nothing, look at
   the notice's answer in the repository's settings, Webhooks.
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
9. **Cutover.** Short maintenance window, final import into the volume, deploy it under the live domain, built on the new VPS as the test app is.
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


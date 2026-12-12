# Stargate rebuild plan: The open event horizon, as in the show (the owner's request of 2026-12-07)

A part of [REBUILD_PLAN.md](../REBUILD_PLAN.md), its index.

**What holds now is in [LOOK_RULES.md](../LOOK_RULES.md)**; this is how it was made. Since 2026-12-09 the disc behind the kawoosh is deep water, in the 2D game too: what is said below of
flakes, flecks and a fabric behind it is the look before. The owner has moved some of the moments since: `web/src/defaults/horizon.ts` has them.

## 3. Phases (continued)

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


# Backlog

Work planned but not started, or put off by the owner: each item with what it is, where it was planned, why it
waits, and what is already there. Gathered from the plans on 2026-12-06 (CLAUDE.md, docs/*.md); an item leaves this
list when its work starts (its plan then says how it went).

## Before the cutover

### Safety (REBUILD_PLAN phase 0, partly done)
Rotate the admin password (its old hash and the owner's email were public in the old `database.sql`); change the old
app's MySQL root password and its JWT secret (both were shared in a chat; a new JWT secret logs everyone out); tag
the old code `legacy-v1`; take a fresh dump at cutover. Waits on: the owner (the live app's secrets are his).

### The parity pass's last checks (REBUILD_PLAN phase 8, under way)
On the staging app (`stargate-app-rebuild.dev.tibuntu.fr`): logging in and starting where one last was, signing up,
the iris (they need a real account); the sounds on a phone and in Safari; a weather other than clear, the planet
editor, a real phone. The parity checklist's boxes are still unticked. Waits on: the owner's accounts and devices.

### The cutover (REBUILD_PLAN phase 9)
A short maintenance window, the final import into the volume, the new image under the live domain; rollback by
pointing the domain back at the old app (untouched, with its database); MySQL removed once the new one has run
cleanly a while. Waits on: the parity pass. Never pushed to `main` unasked: a push there deploys production.

### The Android app's release (REBUILD_PLAN, "Android app")
A Play Store release needs a signing key the owner makes and keeps (never in the repo), its fingerprint in
`ANDROID_CERT_SHA256` with `ANDROID_PACKAGE` set in CapRover (until then Chrome shows a thin address bar over the
app), and `mobile/site.json` pointed at the live domain after the cutover. Debug builds work today.

## The game

### Other gate types (REBUILD_PLAN, "Out of scope until parity ships")
Atlantis's and Destiny's gates (the old app has their fonts; the rebuild ships only the SG-1 glyphs,
`sg1-glyphs.ttf`). The engine and the glyph and planet data were meant to leave room for them without a rewrite.
Waits on: the parity shipping. Goes with the other galaxies' canon worlds (below).

### Chat kept in the database (REBUILD_PLAN, "Out of scope until parity ships")
Today the last 1,500 messages live in the server's memory, lost at a restart. Keeping them changes what the site
keeps about players: /legal's privacy section in the same change (the owner's rule). Waits on: the parity shipping.

### An admin page (REBUILD_PLAN, "Out of scope until parity ships")
Moderation and the like. What exists: the super admin's Settings > Accounts (making admins), the admins' full
planet editor. Waits on: the parity shipping, and what the owner wants in it.

### The gate art made lighter: SVGO (REBUILD_PLAN phase 7)
The gate ships as JSX (830 kB of JavaScript, 149 kB gzipped); SVGO would shrink it. A new dependency: needs the
owner's OK.

## The scene

### The SVG removed (GL_PLAN phase 4)
The landscape drawn only by the graphics card: the setting "the graphics card draws the landscape" goes (Settings >
Display, `lib/settings.ts`, its line on /legal, the performance log's field), with PlanetScene's `gl` prop, its SVG
and CSS branches and what only they use (`Shapes`, `BoxedSvg`, `lib/svgImage.ts`, the SVG sides of GasGiant,
LimbGlow and BlackHole, the scene's CSS layers), and `src/tuner/glCompare.ts`. Without WebGL2: a still backdrop in
CSS and a short notice; the gate, the DHD and the chat working as ever. Waits on: the owner's OK for the phase.

### The civilisation layer (the owner, 2026-12-04: "civilization/ruins", later)
Buildings and ruins as a layer of their own (the land has none, by the owner's rule). Canon's are listed, not drawn:
`LORE_BUILT` in `packages/shared/src/loreWorlds.ts` (16 cities and towns, 19 villages, 30 bases, fortresses, mines
and outposts, 5 temples and palaces, 23 ruins; docs/LORE_PLANETS.md). Waits on: a plan of its own.

### The sky's last parts (PLANET_PLAN phase 3, "still to come")
A close pair's two suns casting two shadows apart; one sun eclipsing the other; a near neighbour planet's bands; the
aurora by the strongest of the stars' winds.

### What is seen, matched to what is heard (SOUND_PLAN, left for the scene)
The thunder already knows each flash's distance and whether it struck the ground (shared weather.ts
`flashDistance`, `flashGrounds`); the scene doesn't: a far flash could be dimmer and without a bolt, one that stays in
its cloud without a bolt. The sound's wind has gusts (`windAt`, `gustFactor`); the rain's slant, the grass and the
clouds could sway with them.

### The gate as a lightning rod (the owner, 2026-12-05: not now)
A 6.7 m ring of metal drawing the ground strikes that would land within some 30 m of it: now and then a strike on
the gate, seen and heard.

## The weather (WEATHER_PLAN)

### Clouds among the ranges (phase 4)
Each cloud and fog bank at its distance, so a low cloud passes in front of the far mountains and behind the near
hills; cap clouds on summits, valley fog and fog banks between the ranges (thicker and lower in the morning), a
stratus deck hiding the slopes below a summit; rain shafts and virga under distant clouds, a passing shower's
curtain, snow showers as grey veils; cloud shadows crossing the land on sunny broken days. None of it is there (the
lenses over the mountains are). Waits on: the owner's OK for the phase.

### What falls, and the ground (phase 5)
Hail as it falls (it is heard, not drawn); the seasonal looks crossfading as the season turns (today the look
switches at once). Already there: rain, snow, sleet slanted by the wind, the snow cover and wet ground from the
weather's history, autumn's fallen leaves. Waits on: phase 4.

### Phase 3's leftovers
Mammatus under storm anvils as sprites (the rain deck's ragged base stands for the scud already); a hydrogen air's
pink sky; the aurora's light reflected in water and puddles (its light on the land is there).

### The bench and the figures (phase 6)
Every biome's year in a minute on the day/night bench (a `?year` mode); the frame rate held at the limit in Floorp
and Edge, measured; CLAUDE.md and the plan's figures.

## The sound (SOUND_PLAN)

### The cost and the docs (phase 6)
The worst cases measured in Chrome and Firefox, the performance log's figures, CLAUDE.md and the plan. And the
owner's listening pass: phases 2 to 5 were tuned by measurement, nobody has heard phase 5 yet (the levels of the
wings, the calls and the kawoosh's gust against the gate's own sounds are first guesses).

## The worlds

### The other galaxies' canon worlds (LORE_PLANETS, "the other galaxies later")
The game has the Milky Way's 182 canon worlds; Pegasus's (Atlantis) and Destiny's wait. Goes with the other gate types.

### The coolest red dwarfs as they really are (put off by the owner, 2026-12-06)

**What is wrong.** The main sequence's own law in `packages/shared/src/stars.ts` (`mainSequence`: T ∝ M^0.505, L ∝ M^4
above 0.43 Suns, 0.23 M^2.3 below, the radius from L and T) fits the stars from the hottest down to about 3,300 K, but
makes the coolest red dwarfs far too big and bright: a 3,000 K one 0.40 Suns' radius and 0.012 Suns' light (real M5
dwarfs: 0.20 and 0.003), a 2,400 K one 0.37 and 0.004 (real M9 dwarfs: 0.10 and 0.0003, fourteen times dimmer).
Every other kind of star follows its physics since 2026-12-06 (docs/PLANET_PLAN.md, the pyramid).

**The fix.** Below 3,900 K, a red dwarf's mass and radius from the measured main sequence (Pecaut and Mamajek's table:
M0V 3,850 K 0.57 Suns' mass and 0.59 radius, M1V 3,660 K 0.50 and 0.50, M2V 3,560 K 0.44 and 0.45, M3V 3,430 K 0.37 and
0.36, M4V 3,210 K 0.23 and 0.27, M5V 3,060 K 0.16 and 0.20, M6V 2,810 K 0.10 and 0.14, M7V 2,680 K 0.09 and 0.12,
M8V 2,570 K 0.085 and 0.11, M9V 2,380 K 0.079 and 0.10), read between its rows (log mass and log radius against the
temperature), the light from them (Stefan-Boltzmann); blended into the power law above it so nothing jumps at 3,900 K
(the law gives 0.46 Suns there, the table 0.59). A test: `pyramid.test.ts`, every red dwarf within some 10 % of the
table.

**Why it waits.** It changes many players' worlds. A trial on 100,000 seeds (2026-12-06) changed 16,717 worlds'
environments: 3,954 become tidally locked (dimmer red dwarfs bring their worlds nearer, where their tides stop the
spin: the sun stands still over them), and 12,698 change their biome, look or light, mostly close pairs whose red dwarf
companion, dimmer, weighs less in the light's colour. Some 31,000 orbits move. To decide with the owner: whether that
change is worth it, and whether to keep some of what the players have (the light's colour of a close pair, say).

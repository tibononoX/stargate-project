# Flying it from planet to planet: the plan (2026-12-14)

The owner: "make the jumper work seamlessly with the new system, so we can use it to travel from planet to planet (it currently has a cap on how fast it
can go)". The new system is the other planets' phases 6 to 8 ([real-sky-plan/10](../real-sky-plan/10-going-to-the-other-planets.md)), done for the free
camera alone:
- the eye out in the system, kept from the body whose pull holds it (space.ts);
- Supercruise;
- each planet's page made ahead, unseen, and the ship handed to it (voyage.ts `approach`, `follow`; since 2026-12-15 one page and one scene for the
  whole system, nothing handed: [ONE_SYSTEM_PLAN](../ONE_SYSTEM_PLAN.md)).

This is that plan's phase 9, "Only by ship", for the jumper. How it flies today is [11-flown.md](11-flown.md).

Then, on this plan: "Supercruise needs to happen automatically, not with a binding, depending on how far you get from gravitational bodies", and "put in
basic newtonian mechanics, if the ship is powered off mid flight, it should become ballistic or stay in orbit if its speed and vectors were good". And:
"rename supercruise to be a 3rd mode "space mode" basically. Transitions between modes should be smooth and only hover to flight mode is manual, the
flight to space modes are automatic".

So it has three modes: hover (its pods in), flight (its pods out) and space. Hover to flight and back is the player's (X, as now); flight to space and back
goes by itself, by how far the bodies are. Each goes into the next smoothly: its limits blended from one to the other, never a step in its speed.

## What holds it to its planet now

- **A cap on its speed.** In flight mode, each way's speed is held under the world's orbital speed, √(g·R) (jumperFly.ts `orbitOf`; some 7.9 km/s on an
  Earth). It is also held under what the air there lets it go (airSpeed.ts `airLimit`).
- **The chart.** It is a body on the chart: metres from the gate's land, flat as one walks it, moved along as one goes (`carried`). Some 100 km up the
  chart no longer holds a place true: the free camera leaves it there for its own frame from the planet's middle (flight.ts `craft`). At 10 km/s the
  chart moved six times a second and the frame rate halved.
- **Its drawing.** It is drawn and seen from in the chart's metres, on the graphics card's 32-bit numbers. Far up, its height alone is millions of metres,
  and it would shake.
- **Its gravity is flat.** It is pulled straight down the chart, as hard everywhere. Powered off, it falls as it was going, but never round the planet:
  nothing keeps it in orbit.
- **Only one page has it.** It is parked by the gate, on the gate's world alone (CameraTrial.tsx `GATED`).

## What it does, phase by phase

Each phase waits for the owner's word before the next.

1. **Out of the air, under real gravity.** Done (2026-12-14), as below; how it was done after the list.
   - Gravity pulls it towards the planet's middle, weaker as the square of how far it is (Newton's), the same anywhere on the planet and above it. Near
     the ground it is the world's gravity, as now.
   - Powered, its flight computer meets that pull as it meets today's: nothing changes in how it is flown.
   - Powered off, in flight too, it is ballistic: it falls as it was going, or goes round the planet if it was going fast enough and the right way. An
     orbit is kept for good, its height and its speed as Kepler has them, whatever the frame rate (its steps small enough, in doubles).
   - Its orbital cap goes. In flight mode its speeds go on growing with its altitude (`wellAt`, as now), held only by the air (`airLimit`, as now). The
     air's limit fades as the air thins, and is gone in space.
   - From where space begins over its world, it is kept from the planet's middle instead, in true metres. Not a fixed 100 km (the owner, 2026-12-14:
     "make it dynamic depending on planets sizes and how thick their atmo is"): the top of its air, where its pressure falls to a hundredth of a hPa
     (an Earth's some 98 km, a Mars's some 70, a Venus's some 250), never under a least height over its highest land by its gravity and its mass, as far as
     its orbital speed goes in 10 s (the owner, 2026-12-15; the Moon's some 25 km: airSpeed.ts `spaceFrom`, globe.ts `highestLand`). Back on the chart a
     tenth of that lower, not back and forth across it. Its place, its speed, its turn and its turning are carried
     over as it crosses, and back as it comes down.
   - It and its eye are drawn from each other (the jumper the scene's middle), so nothing shakes however far it goes.
   - Its HUD says where it is in space: its height, its speed, no air; and, out of the air, how high its orbit goes and how low (its apoapsis and its
     periapsis, the latter under the ground when it would fall).
   - The map's "you" mark follows it (CameraTrial.tsx `eyeNow`, maps/you.ts), as it follows the free camera's eye.
   - Seen: from the gate straight up in flight mode, out of the air to some 30 of the planet's radii, and back down to land; powered off at orbital speed,
     going round; powered off slower, falling back.

   How (jumperFly.ts, CameraTrial.tsx; test/jumperSpace.test.ts):
   - On the chart, its pull is the planet's as the square of how far it is, with what the chart's flatness adds (its arcs at the radius, so an orbit
     on it holds its height), and the planet turning under it, as the land's frame does (Coriolis and the outward throw, by its world's own day, as many
     hours as the game's lasts minutes, none while the clock is held: CameraTrial `spinOf`, fixed after phase 3): `chartField`, `spun`. Powered, the flight computer meets that pull, whatever it is.
   - Out in space, `flownAloft`: the same step in a level frame where it is, each beat, kept in the land's frame from the planet's middle (`Aloft`,
     `aloftOf`, `chartOf`). An orbit goes round once and comes back where it was within a few km.
   - Its eye from 1 km over the land is drawn as the free camera's is from so high (the land and the sky from above, the sky from where it is out of
     the air), the jumper near it still drawn, its cockpit lit by the sky only as much as there is air over it, the eye's meter in its cabin by its
     walls whatever its height (glTrial.ts, glSky360.ts).
   - The HUD's ORB row: its apoapsis and periapsis over the sea, km, out of the air (`apsesOf`, the land's turning added).
   - `&aloft=300` (km) with `?jumper&pilot` starts it so high, unpowered, at orbital speed its nose's way; `&orbit=0.8` a share of it.
   - Seen in the browser (world 3000): at 300 and 2,000 km powered off, going round, its orbit steady; at 101 km at 0.3 of an orbit's speed, falling
     back, its orbit's figures the same across where it goes back onto the chart (some 88 km there); powered on at 16 km, held in hover; flight mode at
     60 km past its world's orbital speed (10.5 km/s), holding its height; the cockpit and the outside view from space; the star system map's mark on
     it. Not flown: from the gate straight up to 30 radii and back down to land (it needs a long flight by hand).
2. **Space mode, by itself.** Done (2026-12-14), as below; how it was done, and where it differs, after the list.
   - Past `FAR_FROM` (30 radii) it is kept in the space frames, as the free camera's eye is (`FarEye`, `farFrom`, `craftFrom`): still among the stars,
     the planet turning under it. Its gravity there the pull of the body whose sphere holds it (the sun's out between the planets).
   - No key: in flight mode, getting away from the bodies, it goes into space mode by itself, and back into flight mode as it nears one. Its drive then
     carries it faster than its own speed by as much as the bodies round it allow there, growing as it gets away from them and falling as it nears one.
     The most at each place is the free camera's Supercruise's (space.ts `mostAt`: each body's distance over its surface, its mass, whether one heads at
     it; 2,001 c at most in open space), and it grows towards it as Supercruise does (`cruised`).
   - One speed is where they meet (the owner, 2026-12-15: "The space mode lowest speed should be the flight mode highest speed, that's when the transition
     happen"): what it can stop from in the height where space begins (`handsAt`: an Earth's 3 km/s, the Moon's 1.5). No step either way, and no dip.
   - Its throttle is a share of the most it may go, in both, as flight mode's is now.
   - Its own speed stays a real one, the one gravity pulls on. What the drive adds past it is the drive's alone: powered off out there, it drops out of
     that at once, keeps its own speed and way, and coasts as gravity has it.
   - Its HUD says SPACE for its mode, how fast it goes, the most it may go there and which body holds that back. The hints and the "?" texts say it.
   - The free camera's own Supercruise (J, a key of its own) could go the same way, by itself: for the owner to say.

   How (jumperSpace.ts, jumperFly.ts World `top`, CameraTrial.tsx, glTrial.ts; test/jumperSpace.test.ts):
   - Its own speed's limits out there stop growing at the top of its air (`top`, `ownMost`): an Earth's some 25 km/s ahead, more than its escape speed. The
     drive's part fills what that lacks of its throttle's share of the most (`driveTo`, `drivenOn`), along its nose; gravity does not pull on it.
   - Space mode's most (`spaceMost`) grows from `handsAt` where space begins to what the bodies allow (space.ts `allowedBy`) from twice as high
     (`spaceShare`, SPACE_BLEND 1), not over a few radii: spread over 3, it held the drive back for minutes. Coming in, the drive hands its speed on to its
     own engines (`handedOver`). Before 2026-12-15 it let go at its engines' most (an Earth's 25 km/s), which they never had coming in: some hundreds of
     km up its speed fell to 2 km/s and rose again. Seen: onto planet II (seed 3000) from two million km, 14 km/s at 160 km, 3.3 from 116, its ground in 145 s.
   - Past 30 radii (`farOf`, `aloftOfFar`), kept from the body whose pull holds it, in the system's axes, its pull alone (`pullOf`); a sphere crossed,
     its speed carried over as it is (`rebased`: the bodies' own motion round the sun not added, their years in the game being hours).
   - The renderer draws it past HOME_DISC too, where nothing near the eye was drawn. Out of its air it is lit as space lights it, not as the land under
     it is (the owner: "The sun should light anything, anywhere in the system as long as it has direct line of sight with it"): the sun's light as
     strong as it is there, as much as it sees of the sun past every body in the way (`sunShown`: its planet, the moons, the other planets), no sky's,
     the planet's light from below as much as it fills its view. Before, far out it went dark wherever the land under it had its night.
   - Its HUD: SPACE, its speed with its drive's part (as the land sees it below 30 radii, as the stars see it from what holds it beyond), MAX the most
     there and what holds it back, ORB its orbit round that body. `&pitch=-90` with `&aloft=` starts it pointed at the planet.
   - Fixed after (the owner: "Fix all three"), jumperFly.ts:
     - What its flight computer asks of its drive is held to `bear` (12 g, Options > Debug, The jumper's flight: Pushes at most), past turning its way
       with its nose (as tuned near the ground: it barely drifts) and meeting the pull; clearing the land ahead, as hard as it must. Before: up to 340 G
       speeding up past the air, hundreds braking from an orbit's speed powered up in hover or into flight mode at no throttle. Now some 80 s.
     - It never closes on the ground, nor on another body, faster than it could stop from braking at GUARD (0.4) of that (`closingAt`), as it will be
       once its flight computer has caught up: straight down at full throttle from 150,000 km, it slows from the planet's well into the air at some 6 g
       and comes to rest 7 m over the land. Before, it came into the air at 33 km/s and reached the ground.
     - The other bodies about it (moons, planets, suns) are felt as the ground is, by how fast each goes there; one it comes into (unpowered, carried
       there) puts it back on its surface (jumperSpace.ts `keptOut`). Held off a moon at full throttle, it slides along it.
     - `&aim=moon&near=` (km) with `&aloft=` starts it so far from its planet's first moon, facing it.
     - Not done: close to a moon, its sunlit face fills the view white (the moon a disc of the sky, its own look out of this plan).
3. **To another planet, and back.** Done (2026-12-14), as below; how it was done after the list.
   - Heading for a rocky planet in the jumper, that planet's page is made ahead and the jumper handed to it each beat, as the free camera is now.
   - What is handed:
     - the jumper's place, speed, turn and turning;
     - its power and its mode (hover, flight or space), its pods, its throttle;
     - its lamps and its ramp;
     - who sits in it and where;
     - the view, from the cockpit or outside, and the outside view's angle.
   - It goes over while the planet is a disc on both pages. No fade and no cover (the owner's standing rule).
   - The jumper is on any planet it was flown to: `GATED` no longer keeps it to the gate's world. On a world it has come to, none is parked by the gate
     there, since it is the same jumper.
   - Landed there, it takes off again and flies back to the gate's world the same way.
   - Seen: from the gate's world to another planet in the jumper, landed there, stood up and walked out, back in, and back to the gate's world.

   How (CameraTrial.tsx, voyage.ts; test/jumperSpace.test.ts):
   - The free camera's way of nearing a planet is one helper (`nearing`) both use. Seated in the jumper out of the air, its page left makes the planet's
     page ahead within 3000 of its radii, heading for it, and hands it each beat the ship and the jumper (`JumperHanded`, voyage.ts `Following.jumper`):
     where it is from that planet's middle as the stars see it, its speed, turn and turning, its drive's part, power, mode, pods, throttle, headlight,
     lamps, ramp and door, the seat and the view, the outside view's angle.
   - The page ahead (`SHIP_CAME`) takes it as handed every beat, seated as one was from its first, and flies it on its own once it goes over (voyage.ts
     `swap`, within 240 radii, both pages drawing the same). No gate is stepped out of; none is parked by the gate on a world come to so (`GATED` no
     longer what keeps it: the gate's world's own is the one flown back).
   - Its own speed's guard counts what its drive's part closes on another body (jumperFly.ts World `drift`): its own kept from closing too. On the world
     it comes in to, it closes at what flight mode is asked where that takes over, no more (World `closes`): alone, as at first, it came down past what it
     could stop from on a world whose air begins low, and hit the ground.
   - `?jumper&pilot&aloft=` may start it on any world now, `&aim=planetN&near=` (km) by that planet of its system, facing it: the trial's way back. The
     next world's address keeps none of those.
   - Seen in the browser, seed 10: from the gate's world to planet 7 at full throttle, taken over by its page at 0.9 c with no step in its numbers (its
     orbit's low point 115,983 km before, 118,741 after, going on as it was), seated in the cockpit there, the desert planet filling the view, coming
     down; and back from planet 7's page to the gate's world, taken over, down to 7 m over its land. Not seen: setting it down, standing up and
     walking out there (the browser pane was hidden: a frame a second, and no mouse to level its nose from the trial's start pointing down).
   - The ground's turning (fixed after, the owner: "Make sure the HUD notifies you when that happens"): its physics turned the land as fast as the
     game's day goes, minutes long (sixty times its world's own, shared EARTH_PACE), so its ground went round faster than an orbit goes: near the gate,
     with the clock running, the jumper was flung up at some 18 g once powered off, and coming down from space it had tens of km/s to match. Turned
     now by its world's own day: some 600 m/s at an equator, the sky turning as fast as ever. Far out it is held against the stars, against the ground
     within 3 radii (jumperSpace.ts `starsWay`, `movedBy`), its drive taking off what goes aside of its nose (`squared`, 1 s): held against the ground
     from 30 radii, it had 14 km/s to lose, two minutes at 12 g, and landed going aside (the owner, 2026-12-15). While it matches more than 150 m/s of
     it, its drive pushing hard that way, its HUD says MATCHING GROUND SPIN, how much is left and how long (jumperHud.ts `matchingOf`, JumperHud.tsx); under 20 km only from 1,500 m/s (`MATCHING_LOW`).
     Seen: still among the stars at 300 km, powered up, "258 m/s · 3 s", gone once matched; powered off by the gate,
     it falls back. `&still` with `&aloft=` starts it so.

## Coming to a moon (after phase 3)

The owner: "I tried to go on one of the moon, and the jumper didn't automatically match the moon's orbit speed relative to its parent planet. It should
happen on its own just like the ground matching". Seen in their video: by its moon 2, 802 km/s and pushing at 27 g.

- Why: the game's sky turns sixty times as fast as its worlds' own day (shared EARTH_PACE), and the jumper is flown in a frame that turns with its
  world's own (since the ground's turning was fixed). So a moon sweeps by it at hundreds of km/s (562 on world 3000 by its moon 2), on a curve no drive
  could follow (some hundreds of g). As the planets' motions round the sun are not added when another's sphere holds it (`rebased`), near a moon it goes
  with the moon instead (jumperSpace.ts `carryOf`): carried as far as the moon moved each beat, before it is flown, the more the nearer, wholly within
  its sphere of influence round its planet (`moonReach`, Laplace's a (m/M)^(2/5): our Moon's some 66,000 km; at least 6 of its radii), none from twice
  that. Its own speed is then the moon's way of seeing it; the other bodies' too (`seenCarried`). Its planet's pull fades as the moon's grows
  (jumperFly.ts flownAloft `own`, `pulls`).
- Carried at least half, the moon is the world it flies by (CameraTrial `flownByMoon`): level over it, its radio altimeter over its ground (hover and
  flight mode's 7 m floor held over the moon), space mode from its own space edge (by its size, no air), its HUD's ALT, RAD and ORB the moon's.
  Powered off it falls to the moon and rests on it, kept 3 m out of its sphere (`keptOut`).
- Its HUD, while it is not yet carried wholly: MATCHING and the moon's name, how much of its speed is not taken on yet and, as it closes on it, how
  long (`moonMatching`; the ground's turning now MATCHING GROUND SPIN by the same line, jumperHud.ts `Matching`).
- Found doing it: how fast each body goes was read beat by beat, but the sky is worked out again only every so often (skyEvery: some 150 ms), its
  bodies standing still in between; so most beats they were still and on some they went at thousands of km/s. Now over the while between two workings,
  weighed by how long it measures (CameraTrial `moving`). And far off, every body goes round with the game's sky at up to some light-speeds: the guard
  braked for them for ever (the 27 g). How fast a body comes at it is counted within 50 of its radii only (jumperFly.ts `MOVING_NEAR`).
- Seen in the browser, world 3000, its moon 2: from 42,000 km, carried 0.64, "MATCHING ITS MOON 2 · 199 km/s"; flown at it, 0.90 and "58.7 km/s · 2 s";
  within its reach, still by it at 8,000 km, 0.06 g of its pull, its orbit straight down into it; flown down on it from 60 km, space mode to flight mode
  at its own edge, at rest on the 7 m floor over its ground; powered off, on it.
- Every body where it is each beat, out in space (the owner: "the planets/moons orbits aren't smooth, they constantly jump to their next position"):
  the sky is worked out again only every skyEvery, so the bodies hopped; their places are now worked out at each beat's own moment (heavens.ts, a few
  hundredths of a ms) for its flight, the free camera, the sun and planets high up (`skyFrom`) and the moons and giant drawn from the eye (world.ts
  `placedAt`); the sky's colours and light still as before. Seen: a moon moved on every beat, none of 200 still.
- Not in it: its ground's turning. A moon's face is drawn the same side always to the eye (glSky360.ts, `carried` by the way to it from the eye), not
  to its planet: near it, it turns with the eye, so there is no turning of its ground to match yet. Its face drawn kept to its planet, it would be
  carried turning too.
- The cabin's flicker in the owner's video (145 to 166 s) was not this: its sun's shadow in the cabin, its map redrawn every beat in flight, on the
  windscreen's frame grazed by the sun (glShip.ts `prepare`, `sunny`): told to the jumper's own session.

**Far from the page's origin** (2026-12-15; the owner: "the character basically bugged out (coordinates issue probably)", then "switch the reference to
the ship itself so it becomes 0,0,0"): past 100 km from it, what is near the eye is drawn from the eye's place, the pilot and the jumper whole 7 AU out
(farOrigin.ts; docs/render-tricks/05). The HUD and the nav drawn past 200 radii too, the planet a disc (glTrial.ts).

## Not in it

- Its own look in space mode (the streaks, the sound, the cockpit's light).
- Gravity of more than one body at once (it is the pull of the one whose sphere holds it, near a moon shared with that moon's), tides, and the air's
  drag on it unpowered.
- A moon as a world one stands on (no page of its own, its ground not drawn near): the jumper rests on its sphere.
- Docking, other ships, and heat or air on its hull coming down.
- Flying it through the gate, as on the show: the gate's own plan.
**The way up, even** (2026-12-15; the owner's video: "Flight mode reaches its max speed and stops accellerating", then "sudden violent accelleration"). Flight mode
was held at `handsAt`, 3 km/s, as soon as its air let it, 37 km up, till space began at 98. It now goes as fast as it could stop from its height, from half of that
a quarter of the way up (`climbMost`): one push all the way, some 4.7 g. And space mode's drive grows from nothing there (`DRIVE_IN`). Seen at 84 % throttle:
1.4 km/s at 30 km, 2.0 at 57, 2.7 at 100, then 2.9, 3.8, 6, 12.6 and 30 km/s, 1.5 s apart.

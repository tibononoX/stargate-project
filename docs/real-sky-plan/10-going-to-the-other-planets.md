# Going to the other planets

Phases 6 to 9 of [the other planets](08-the-other-planets.md) (its phases 1 to 5 there: each a world of our own generation, in the sky where it is, its
ground, its air, their light): the eye out in the star system, everything drawn from where it is, Supercruise, and landing on another planet by ship.
Asked for by the owner on 2026-12-14. Part of [the real sky](../REAL_SKY_PLAN.md). One phase at a time, each with the owner's OK before the next.

## Phases

The owner's choice for going there, 2026-12-14: "Fly there through space, no gates, only accessible with ships through space travel. Make it efficient
(only load a planet that's big enough to show details, else just keep a colors dot representing the planet from afar)". So a planet is never loaded for
being in the system: a dot of its colour while it is a dot (phase 1), its disc with its ground and its air once it shows a few pixels across (phases 2 and 3),
a finer ball near it (phase 7), the whole world only to land on it (phase 8). Each stage made only when it shows, and let go once it no longer does.

6. **Space as it is, in the system's frame** (REAL_SKY_PLAN item 7). The camera (the free camera's now, the ship's once it flies) out of the home planet's
   sphere into the system's: where it is kept on the processor in metres from the system's middle (doubles), and everything drawn from where the eye is
   (each body by its way and distance from the eye: the card's single floats never meet an astronomical unit); the stars still, the planet turning under
   it; the home planet drawn from space as now while it is big, a disc and then a dot as it falls behind (the same stages as its neighbours'); its moons,
   its giant, its suns where they are from there. Phase 2's ground then asked for only once a planet's disc is drawn a few pixels across (its dot's colour
   and light its estimate till then), from the home planet as from space: most worlds bake nothing for their neighbours. Nothing else loaded.
   **Done, 2026-12-14** ("Start phase 6"), with Supercruise for the free camera (below). Past 30 of the planet's radii (space.ts FAR_FROM, back under 29)
   the free camera is kept from the middle of the body whose pull holds it, in the system's axes, in doubles: the planet's own Hill sphere (heavens.ts
   `hillOf`, `home.sphere`; an Earth's some 1.5 million km), a neighbour's, the giant's, else the sun's (`frameOf`, as Kerbal Space Program's spheres of
   influence: the smallest sphere it is in); the planet's frame made from it each beat as the sky has the planet turned (`craftFrom`, `farFrom`), so it
   keeps still among the stars and the planet turns under it, and one stays by a neighbour as it goes round its sun. Never out past twice the farthest
   body's distance from the sun (`reachOf`). From 100 km up (world.ts `skyFrom`) the sun is where it is from the eye, as big, its disc as bright and its
   light at the eye by its distance (`sunFrom`: halfway to it, four times the light); its other suns the same (`sunsFrom`); its other planets by their
   ways, sizes and phases from the eye, the planet's light on them as from anywhere (neighbours.ts `neighbourLightsOf`'s `eye`); its moons and its giant
   already were. Past 200 of its radii (`HOME_DISC`: the card's floats no longer hold its ball's edge) the planet itself is drawn as they are, its baked
   ground (from its 512's level of 128) under its air and its clouds' veil (neighbours.ts `homeAsDrawn`, glSky360.ts PLANETS 11, its ground in the last
   place), and nothing of its land nor its terrain is made or drawn (glTrial.ts `discOnly`); out there the light from beyond the air is no longer taken
   by an air the eye is not in (every way under the eye was counted as into the ground, black), and the eye is metered by the brightest disc in view as
   much as it is big enough to look at (from 0.1 to 1.5 degrees) and by the sun's light there (glSky360.ts `see`: by the planet as if it filled the view,
   a neighbour near was blown white). A planet's ground is baked only once its disc is drawn 4 pixels across (world.ts `askShownGrounds`), the planet's
   own for its disc far out: most worlds bake nothing for their neighbours. `?planet=3` starts the free camera six radii from the fourth planet, its lit
   side ahead. Seen in the browser pane: seed 3000 from 1.4 million km (185 radii) its globe, from 1.6 million (211) its disc, its continents and its sea
   under a paler veil than the globe's clouds (the jump at 200 radii shows through a telescope, 0.6° across; at 60° wide it is 8 pixels); its planet 1
   from six radii, its ground baked within 8 s of showing; into Supercruise there, out of it at its edge (three radii) some 10 s later; from the ground,
   the gate's land as it was; no console error. The work it adds a beat some 0.03 ms (measured in the page). Not seen: the stars kept still and the
   planet turning under the eye (a still picture cannot show it; tested in node); a long trip in the browser (in node: below); the frame time out there
   (the pane was hidden: 29 to 51 a second while a neighbour's ground was baking). Left: from 30 to 200 radii, stars under the eye's local horizon are
   still drawn black round the planet (the same table, the globe drawn over them).
7. **A neighbour near**. As one comes up to it its disc grows: its ground of 128 a face carries it to some 250 pixels across; past that a finer one baked
   from the same map (512 a face, as the gate's world's for the system map, some 2 s in workers, made as it nears and let go as it falls behind), and it is
   drawn as a ball in the scene as the home planet is from space (globeGlsl.ts: its air over it, its night side, its clouds' veil; its moons round it), its
   land's levels not yet. Still no world loaded: a map and a picture.
   **Done, 2026-12-14** ("Start phase 7", then "Finish phase 7"). Once a neighbour's disc is some 250 pixels across (world.ts `FINE_FROM`), its ground as fine as the
   gate's world's (512 a face, maps/ground.ts `fineGroundOf`) is made next, its six faces shared among up to six workers each making its map (4.4 s on 16
   threads; 12.7 s in one), drawn from a picture of its own (glSky360.ts `nearGround`, unit 25), one planet at a time; let go under 150 pixels with the
   card's copy (`letGoFine`). Its moons as the system map has them (heavens.ts `planets[].moons`) round the planet whose pull holds the eye, up to six
   (glSky360.ts `NEAR_MOONS`), the biggest-looking first: airless, as bright full as their ground (heavens.ts `albedoOf`), darkening by its law, its light
   on their dark sides (planetshine, by what it reflects); Supercruise drops out at them too (space.ts `bodiesOf`). The farthest drawn first, the nearer
   over it: a moon crossing its planet. Grounds' places (11) apart from the bodies drawn (17). Seen in the browser pane: seed 10's planet 6 (a desert world
   of 7,300 km radius) from six of its radii, 30° wide, its finer ground on it some 375 pixels across; at 90° wide its 1,850 km moon 33° off, grey and lit,
   the planet back on its small ground (100 pixels); no console error. The sky's program some 461 uniform vectors (437 before) of the card's 1,024 here.
   Finished: the home planet's land from space is drawn by the planet terrain renderer, for the one world a page holds (planet.ts, worldBlock.ts: a
   second world in it is phase 8's own page); so the planet whose pull holds the eye has what that drawing has, in the sky's ball (glSky360.ts `u_near`,
   world.ts `SkyClose`). Its relief, as steep as it is (TERRAIN_RULES section 9): each texel's height in its finer ground's alpha, a share of its highest
   land (maps/groundWorker.ts `relief`; surfaceTexture.ts `bakeFace` gives the heights out, `mipsOf` keeps the alpha's mean), its slopes from its heights a
   texel apart at the pixel's own scale, lit by its sun as Lambert's over what level ground has. Its moons' shadows on it (how much of the sun each hides
   from a place on it: heavens.ts `covered` on the card, `discCover`), and the planet's on them (as much as it hides their sun, their light with it). Its
   night side lit by its moons from where each is (their light on it as they are lit from there) and its air's own glow (airglow, as bright straight up as
   the Earth's, world.ts `glowOf`), on its face and along its limb. Its air stays phase 3's: its single scattering in a flat layer and its limb out to nine
   scale heights already are what a march through it gives. No weather's clouds: the home planet has none in Play in 3D either (the owner, 2026-12-11).
   Fixed on the way: its finer ground was read at its small one's level. `?planet=6&phase=80` looks at it across its terminator. Seen in the browser
   pane, seed 10's planet 6: its big moon's shadow on it (day 131, 21:15, from near its sun, a black ellipse a quarter of its radius, its half-shadow
   some 3 pixels: its sun 0.07° from there); its relief, faint on this low desert world (its land up to 4.6 km), shown by its slopes lit from its sun's
   side with 20 and 30 times the heights (taken back); in node, the big moon in its planet's shadow (day 132, 03:00) giving it no light and not drawn,
   three hours either side lighting its night side at 3.6e-5 of its sun's light (some 15 times the Earth's full Moon). Not seen: its moonlit night side and
   its airglow on the screen (the eye, set by its sunlit side, shows them black, as a camera would). A moon in the shadow of a planet with air keeps
   its sunsets' copper all round it, as the home planet's own moons do (world.ts `UMBRA`, `UMBRA_SHARE`, the owner's ask): checked in node, seed 10's big
   moon 1e-9 of its sun's light, red three times its green; beside its planet's lit crescent too dim to show, as a camera would see it. Left: a giant's
   other moons (REAL_SKY_PLAN item 6).
8. **Down to it: loaded as the world**. Within a few of its radii (where the home planet's own land's levels begin to show from space), its own page made
   under cover as the wormhole hides the next world (voyage.ts: a frame inside this one; here its air's glow as one comes into it, or a fade over an
   airless one): planet.ts takes its world from the gate's world's seed and its place in the system (neighbours.ts: its Environment, its body, its seed;
   its map with what it reads of its system), its map off the page, its levels, its land; its sky the system seen from it, the gate's world among its
   planets (heavens.ts from any planet of the system); the ship handed over where it is and as it moves. No gate on it: one lands where the ship sets down,
   its ground made under it as one comes. Leaving: up out of its sphere, the same the other way, the home planet's page made again as one nears it.

   **Done, 2026-12-14** ("then phase 8"; a cover over the change was refused, the owner: "No no no, that transition is bad, make it SEAMLESS"). A page's
   world is any rocky planet of the system (`?body=6`, its place in the system's planets; `&land=lat,lon` where one comes down; planet.ts `SYSTEM_SEED`,
   `INDEX`, `GATED`): otherWorld.ts its world as its ground is painted from (cut from neighbours.ts, which a page must not load before its world: an import
   loop through light.ts), worldMap.ts its map and its place (place.ts `placeAt`, told as a gate's is), heavens.ts its sky from there (`From`: its place's
   meridian so far east of its prime one, its hour by where its sun is, its own moons where the system map has them, the gate's world among its planets
   with its moons where its own sky has them), world.ts its other planets and their grounds by the system's seed. No gate, DHD, jumper nor their light,
   sound or clearing there (globe.ts `gateHere`). The page holds the whole system already and keeps the eye from the body whose pull holds it (phase 6);
   what it holds of one world alone is its land, made once (some twenty modules). (Since 2026-12-15 no page is made for it: the system's worlds are one
   scene, [ONE_SYSTEM_PLAN](../ONE_SYSTEM_PLAN.md) phases 4 to 6; what follows is how it was first.) So the next planet's page is made in a frame of this one, unseen, once
   the ship heads for it within 3,000 of its radii (CameraTrial.tsx `PREPARE_FROM`; some 20 s at full Supercruise), the ship handed to it each beat
   (voyage.ts `approach`, `follow`: where it is from that planet's middle, its ways, its speed, its Supercruise, its view's width); once it says it is there
   (its land and its own ground on its disc), within 240 of its radii (`SWAP_AT`, past `HOME_DISC`: both pages draw it as a disc there, with the same
   numbers, neighbours.ts `planetAsSeen`) it shows over the page left in 0.4 s, which is taken down; the ship flies on in it, Supercruise and all. Given
   up past 4,000 radii. Seen in the browser pane, seed 10: from the gate's world 900 radii from its seventh planet, into Supercruise, its page made unseen,
   gone over to it mid-flight with nothing seen but its name, out of Supercruise at its edge, drawn by its own page; from there back to the gate's world
   the same; on it at 2 and 30 km its dusty land, its sky from there (its noon, the gate's world 3.1 AU off, its two moons). Not seen: a landing all the
   way to the ground after a crossing (each half seen alone); a locked gate's world's ground from another planet turned as its own page turns it (the
   system made from its seed's world, not from its gate's place's); keys held as it goes over (the page ahead hears them anew).
9. **Only by ship**. In play the free camera stays within its planet's sphere (out past it only as a tool, an address's word); the other planets reached by
   flying a ship there (the puddle jumper's flight, jumper-plan/09, its own phases in another branch), what is seen and heard handed with it. The
   jumper's part, its own plan: [jumper-plan/12](../jumper-plan/12-between-planets.md) (2026-12-14).
   **Done, 2026-12-14** ("Start phase 9"). In play the free camera is kept within the sphere its own world's pull holds (space.ts `withinSphere`, heavens.ts
   `home.sphere`: the gate's world's some 1.5 million km for an Earth, Moon b's 28,500 km) and no other world's page is made for it (CameraTrial.tsx `ROAM`);
   out past it and handed over as before only as a tool, by a word of its address (`&roam`, or `&planet=` for a picture by another planet). The ship goes
   on as phase 8 and jumper-plan/12 made it: the other worlds by ship alone.

**How a ship goes fast between them** (the owner, 2026-12-14: "We'll have the ships go fast in a similar way Supercruise does in Elite Dangerous"). Elite
Dangerous's Supercruise, as its wiki has it: at most 2,001 c, out of reach of any body, some 57 minutes to get there; how fast one may go set by how near the
bodies are and whether one heads towards or away from them (towards, slower; away, faster). Ours the same in kind, its numbers ours, set to our systems on
the owner's word:
- **Into it** clear of a planet's pull (some radii out, over its air), from the ship's own flight; never near the ground.
- **Its speed** grows on its own as one keeps going, faster the faster one goes, up to its most in open space; at each place a most it may go, by its distance
  from every body of the system and their masses (a planet's, a moon's, a giant's, a sun's), lower heading towards one: so one slows of oneself coming up to
  a planet, and goes on fast past it or away from it. In a tight red dwarf system its neighbours half a minute to a minute and a half apart, a wide
  system's planets a minute and a half to four and a half minutes (measured: below).
- **Out of it** near the one aimed for, slow enough there: one drops out at its edge, on the ship's own flight, whence phase 8 lands it; too fast, one goes
  past and comes round. Where it is drawn: phase 6's frame (each body from where the eye is), the stars among which one goes still, each planet by its
  stage (its dot, its disc, its ball) as it comes.
- In phase 6 the free camera goes by it out in space (to try it before the ship flies); in phase 9 the ship alone.
- **Done for the free camera, 2026-12-14** (phase 6; space.ts): J, or X, clear of every body's edge (3 of its radii from its middle, a star's 2: `EDGE`,
  `withinEdge`; else "Too near the planet for Supercruise"), in at its speed or 30 km/s (`CRUISE_LEAST`) and three quarters throttle; straight where it
  looks, turning as before; the wheel, the triggers, W and S its throttle, a share of the most it may go where it is (`mostAt`: each body allows its
  distance over its surface in WELL_TIME, 7 s, times its mass over the Earth's to the sixth power, `MASS_HOLD`, heading at it; across it 3 times that,
  away 5, `AWAY`; the least of all, never past 2,001 c); its speed growing by half of itself a second (`GROW`), at least 30 km/s a second, falling to the
  most in about a second when over it (`FALL`, `cruised`); out at the edge of the body it comes to, put at it (never into it), or by J again. In the
  panel: the most where it is and what holds it. At full throttle on a straight line (test/space.test.ts, the planets where they are at one moment): seed
  741's nearest neighbour (0.004 AU, a red dwarf's) 29 s, 410's (0.007 AU) 66 s, 8's (0.09 AU) 73 s; 3000's nearest (1.2 AU) 231 s, 18's (1.5 AU) 88 s,
  3000's farthest (61 AU, 1,300 c at most on the way) 243 s, 18's (10.6 AU) 266 s. With the mass's fourth power the sun held one twice as long (seed 42's
  red dwarf's near neighbour three minutes). A world that goes round a giant close in starts within the giant's edge: out past it by flying first.

## For the owner to choose

- Going there: settled, 2026-12-14 (the owner): flown there through space, by ship only, no gates; each planet loaded only once it is big enough to show
  its detail. Where one lands: where the ship sets down.
- How long a trip takes: settled, 2026-12-14 (the owner): as Elite Dangerous's Supercruise ("How a ship goes fast between them", above); its numbers to
  set by trying them.
- Phase 6 before the jumper flies: settled, 2026-12-14 (the owner: "Start phase 6"): the free camera carries the eye out there till the ship can (phase
  9 then shuts that to play).

## Sources

- The Elite Dangerous Wiki, Supercruise (https://elite-dangerous.fandom.com/wiki/Supercruise, as a search quoted it, 2026-12-14; the page itself refused us):
  its most 2,001 c, some 57 minutes to reach it, how fast one may go set by how near the bodies are and one's heading.

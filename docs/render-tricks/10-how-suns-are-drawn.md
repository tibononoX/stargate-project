# 18. How suns are drawn: games, films, papers, and what fits a jumper's window

Part of [RENDER_TRICKS](../RENDER_TRICKS.md), its index. Researched on 2026-12-23 for the Rust game's phase "The suns"
([rust-plan 19](../rust-plan/19-the-suns.md)). What a sun truly looks like: [section 17](09-what-a-sun-looks-like.md), whose marks are used
here too: **[R]** opened and read, **[S]** a search's summary only, **[M]** from memory, **my sum**.

**Little is published.** No studio's own account of how it draws its stars was found: not Frontier's, not Cloud Imperium's, not Mobius's. Three
pages that might have told more refused to be read by a program (an IndieDB tutorial, AWN's article on Sunshine, the Max Planck page of "Temporal
Glare"); they were left at that. What follows says each time how it is known.

## 18.1 What each does

| Who | How its suns are drawn | Known how |
|---|---|---|
| **Elite Dangerous** | A ball with a moving mottled face, glows on cards facing the eye, arcs of fire near; one flies within its corona to scoop fuel, and the ship heats: the sun is a place with a rule. Its players ask for newer star graphics | [M] for the drawing; the players' wish [S] |
| **Space Engine** | Cells and spots made by rule on the ball. Their contrast was **lowered** in 0.991, "less visually interesting" and "much more representative" of real stars. Black holes: discs with depth and jets; bent light traced along true paths in the slow renderer, the quick one an approximation that looks alike | Its change lists [S] |
| **Star Citizen** | The sun stays where it is and the planet turns under it: the light comes from where one stands. Shafts hidden by land at a planet's scale, clouds' shade in the air. Nothing found on its disc | Chris Roberts quoted by Gamers Nexus [S] |
| **Outer Wilds** | A sun of plain moving colours that swells and reddens for 22 minutes and then bursts: the sky is the game's clock. No account of its drawing found | [M], [S] |
| **A tutorial on a star for a game** (IndieDB) | Cells from noise on the card; the corona a noise on a card facing the eye, three times the star's width; colour from its warmth | [S]; the page refused |
| **Sunshine** (2007) | More than 750 shots of the Sun, of three kinds: far, near, and into it. Many layers of soft meshes under a shader of flowing noise; drawn after NASA's and SOHO's pictures **in ultraviolet and X-rays**; flares, glows and a lens's faults laid over each | MPC's page and AWN [S] |
| **Interstellar** (2014) | A thin disc painted by artists at one warmth; the hole's spin slowed from near 1 to 0.6, the brighter-and-bluer side evened out, a lens's flare added. An IMAX frame of 23 million pixels took 30 minutes to several hours on ten processor cores | James et al. 2015 [R in part] |

Three things to take from them:

1. **The famous look of a sun's face is not what an eye sees.** The boiling orange ball with bright loops is the Sun in ultraviolet, in false
   colours. In visible light from near, a sun is white, its cells faint, its loops a pink fringe at its edge, and all of it under a glare
   (17.4). Space Engine went back towards the truth and said it looked less interesting. **This is the first of the owner's choices**
   ([rust-plan 19](../rust-plan/19-the-suns.md)).
2. **A sun is worth most as a clock and a place**: Outer Wilds' whole game is read off its sun, Elite's players fly into theirs for fuel. The show
   does both ([the lore](../rust-plan/19-the-suns/03-the-lore.md)).
3. **Nobody shows the cost.** Ours has to be measured (18.4).

## 18.2 A black hole in a frame's time

Bruneton 2020, "Real-time high-quality rendering of non-rotating black holes" [R in part: the method verbatim, the table of costs through a summary].

- **Nothing is marched.** Two small tables made once (how far a ray is bent, 512 × 512; where along it it stands, 64 × 32; two 32-bit floats
  each, 11 s to make on one core) give each pixel its ray's way out and its crossings of the disc, two at most. A third (64 × 32 × 64) gives the
  colour of a warmth moved by speed and by the hole's pull.
- **The disc**: thin, from three of the hole's radii out, its warmth by the usual law, its streaks from points going round; brighter and bluer on
  the side that comes at the eye. "A basic, infinitely thin disc"; a true one is "not a goal".
- **Cost**: about 150 frames a second at 1,920 × 1,080 on a GeForce GTX 960 (a card of 2015). Of a frame: the stars bent round the hole 2.6 to
  4.1 ms, the disc 0.7 to 1.9 ms, the bloom 1.1 ms (the paper's table, through a summary: to be read again before it is quoted further).
  Marching instead needs up to 1,000 steps and falls to 45 frames a second.
- **Limits**: a hole that does not spin (one that does would need tables of four dimensions); not from inside it; a few stars flicker as the
  eye moves.
- Its code is published (github.com/ebruneton/black_hole_shader; its licence was not checked). **The idea is what we take, written anew**: a table
  of how far light is bent by how near it passes.

## 18.3 The glare of an eye, and of a lens

- **An eye's glare** has three parts (Spencer, Shirley, Zimmerman and Greenberg 1995 [S]): the **bloom**, a veil from the light scattered in the
  eye; fine **streaks** going out from the light (the lens's fibres); a faint **ring of colours** round it. Ritschel et al. 2009 make it move as
  an eye's does, in a frame's time, and found people judge the light brighter with it [S]. The game has the veil already, by Stiles and Holladay's
  law (`glareAt`: 10 / θ³ + 0.6 / θ², θ in degrees), and the new light adds a bloom for every light alike
  ([15.5](07-light-in-true-amounts.md)).
- **A lens's glare** (its ghosts in a row, its star of blades, the long blue streak of a film lens) is a camera's, not an eye's. The show has them;
  an eye in a jumper has none. Not for us, unless the owner wants a film's look.
- **What is left to take**: the streaks. They are what makes a point read as blinding, and they cost one read of a small picture, or a sum over
  angles in the pass that already lays the glare. They turn with nothing and never wave: no pattern of lines across the sky
  ([LOOK_RULES](../LOOK_RULES.md), no marbling).

## 18.4 What fits us

The frame has no room left ([the new light](../rust-plan/15-the-new-light.md), "What was found", 6). A sun's face fits all the same, for a reason
of its own: **it costs by the pixels it covers, and it covers many only where little else is drawn.**

| Where the eye is | The sun's disc at 1,080 lines, 60° up and down (my sum) | What is worth drawing | Cost |
|---|---|---|---|
| On a world like the Earth | 10 pixels across | Its colour, its edge, its glare. A spot would be under a pixel | Today's: a few lines for the pixels within it |
| Under a red dwarf, a giant | 20 to 60 pixels | Its great spots, a giant's few cells, a flare's patch | A few sums more, on some 3,000 pixels at most |
| Under a brown dwarf | 200 pixels | Its bands, as a giant planet's | As a moon's disc today |
| At an eclipse, or with the disc behind a planet's edge in space | A ring round a hidden disc | The corona, the pink edge | One sum of angle and distance round the disc: no picture read |
| In space, far | Under a pixel to a few | A point with its glare and its streaks | Today's |
| From a few radii | The whole view | Cells, spots, the edge's fringe, arches, the corona | A whole screen of it: but no land, no plants, no air are drawn there. To be measured |

How to draw the face without breaking the owner's rule on marbled patterns ([LOOK_RULES](../LOOK_RULES.md)): **cells are cells**, each a bright
middle and a dark thin rim (the nearest two points of a scatter on the ball, never a noise's level lines); spots are discs with a paler ring, a few
of them, placed by rule in two belts; a brown dwarf's bands are straight along its turning. Nothing is warped by a second noise, and nothing flows
as smoke: a sun's cells are born and die where they are (some ten minutes each on the Sun [M], months on a supergiant [M]).

What must be measured before a choice, since nobody publishes it: the sky's pass with a face over the whole view; a second sun's shadows
([the steps](../rust-plan/19-the-suns/04-the-steps.md), "To measure first").

## Sources

Bruneton 2020, arXiv 2010.08735 · James, von Tunzelmann, Franklin and Thorne 2015, arXiv 1502.03808 · Spencer, Shirley, Zimmerman and Greenberg
1995, SIGGRAPH [S] · Ritschel, Ihrke, Frisvad, Coppens, Myszkowski and Seidel 2009, Computer Graphics Forum 28 [S] · Space Engine's change lists
for 0.990 and 0.991 [S] · MPC's page and AWN's article on Sunshine [S] · Gamers Nexus, Chris Roberts on Star Citizen's sun [S] · not read, refused:
indiedb.com "Procedural star rendering", awn.com "Sunshine: 2057, a VFX odyssey", resources.mpi-inf.mpg.de "Temporal Glare".

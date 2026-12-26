# 16, part 1: what was found

Part of [16. Flying better](../16-flying-better.md). Read and worked out on 2026-12-23. **Worked out** means from the code's own numbers, not timed in the game.

## How it flies today

- **Hover**: 12 m/s ahead at most, more as it climbs. **Flight**: 1,000 m/s ahead by its engines, held by the air (Mach 1.5 in an air as dense as ours) and by what it can stop from before the ground.
- **Space**: by itself, past the air. What each body allows, heading at it, is its distance over 7 s; 5 times that heading away; heavier bodies longer (the sun some 58 s). The least of them all, 2,001 c
  at most (`sim/src/space.rs`, `WELL_TIME`, `AWAY`, `MASS_HOLD`). It grows by half of itself a second; above what is allowed it falls in about 1 s.

**Straight down at full throttle, over an Earth** (worked out; the ground's height left aside):

| Height | Speed | Its own height passed in |
|---|---|---|
| 98 km (space's edge) | 3,040 m/s | 32 s |
| 20 km | 1,370 m/s | 15 s |
| 5 km | 690 m/s | 7 s |
| 1 km | 310 m/s | 3 s |
| 100 m | 97 m/s | 1 s |

From space's edge to 50 m: 63 s.

**From one Earth to another at full throttle** (worked out; the sun and the moons left out, which slow a real trip by where they are):

| Apart | In all | Top speed, at | The last tenth of the way | The last hundredth |
|---|---|---|---|---|
| 0.3 AU | 95 s | 17 c, 25 s | 58 s | 45 s |
| 1 AU | 104 s | 55 c, 27 s | 65 s | 52 s |
| 5 AU | 117 s | 277 c, 30 s | 74 s | 61 s |

**Since phase 3** (2026-12-24, gone through beat by beat in `rust/sim/tests/`, from standing still to a stop, the sun there): 1 AU, over the other world, 162 s at full throttle, 203 s at three quarters (`arrive.rs`); brought in by itself from 2 km up, 164 s; from orbit, a third of the way round,
to beside a gate behind a ridge, 141 s (`bring.rs`).

So a planet sixteen times farther takes a quarter longer, and **more than half of any trip is its end**: distance and speed fall together, tenfold every 16 s, the same all the way, at full throttle, with
nothing to do. That is what feels flat, not the speeds.

- **The view from the seat** hardly moves: 1.2° behind a turn, 3 cm back at most (`sim/src/views.rs`, `COCKPIT`). Its width never changes; the search found nothing that shakes, streaks or glows by speed.
- **The view from outside** (`desk/src/chased.rs`): round a point 2.4 m over it, always 22 m off, up to 6° behind its turns and 10° behind its rolls, pushed 3 m at most; back behind by itself 1 s after
  one looked round. It knows the ground's height under it (1 m over at least), nothing else: not trees, not the gate, not a hill between. Two things the web game has are missing: the wheel for nearer and farther
  ([webgl-features/02](../../webgl-features/02-jumper.md)), and any speed or height (`hud.rs`: no HUD from the chase view).
- **The displays** come one at a time on H, in turn, by the mode: a quarter of a second for the rail, half a second for the spine, then the rows.

## Elite's supercruise, measured by Canonn

**Optimal supercruise flight paths**, CMDR Heisenberg6626, Canonn Institute for Galactic Research, 27.02.3305 in the game's years (2019): the page
https://canonn.science/codex/optimal-supercruise-flight-paths/ (its site did not answer that day; the page read at the Internet Archive, the paper given by the owner). Measured in a Cobra Mk III in a system of one star.

- The most a ship may go at full throttle depends **only on how far the nearest star is**: not on the ship, its drive, nor the star's mass. Ships differ in how fast they reach it and slow from it.
  Coming in faster than it can slow, a ship goes past the limit, and is told SLOW DOWN.
- With r in light-seconds and v in c, R the star's radius in suns:

| Where | The most |
|---|---|
| Close in, to r1 = 2.81 R + 0.65 | 0.33 |
| To about 4 R | rising straight, 2/3 of (r - r1), from 1/3 |
| To 76.5 ls | **r / 5** |
| Beyond | 351.5 x ln(r / 16,826 + 1.04) |
| From some 5 million ls | 2,001 |

- The quickest way is seldom straight: leave a star straight out, then give it a wide berth; within 76.5 ls the quickest way round it is a circle.
- It leaves planets, and coming in to one, for "a future article": none was found.

**What it tells us** (our reading, not the paper's):

- r / 5 means the thing ahead is always 5 s away at full throttle. At three quarters of the throttle, 6.7 s: that is players' well-known "7 seconds, 75 %". Ours is 7 s at full throttle: Elite's
  careful pace, with no faster one.
- Beside it, ours at the same distance from the sun:

| From the sun | Elite | Ours: towards it, across, away |
|---|---|---|
| 76.5 ls | 15 c | 1, 4, 6 c |
| 499 ls (1 AU) | 24 c | 9, 26, 43 c |
| 2,595 ls (5.2 AU) | 62 c | 44, 133, 222 c |
| 15,000 ls | 231 c | 257, 772, 1,287 c |

Slower close to the sun, the same about the Earth, faster far out. Ours also depends on where the nose points, which the paper's does not.

**Changed on 2026-12-26** (the owner: "right now going to a star gets very slow very early"): towards a star ours is the paper's now, to within 2 % at all four distances (`sim/src/space.rs`, `OPEN`; `a_star_allows_what_elites_does`), its mass
nothing to it. By our sums, 1 AU to within a million km of a sun took 224 s and takes 56; 5 AU 293 and 107; 30 AU 369 and 201. A giant planet holds one 1.6 times as long as an Earth, where it was 2.6.

**The hidden sensor**, a Canonn note (https://canonn.science/codex/research-notes/the-hidden-sensor/, at the Internet Archive): speed falls heading at a body, grows heading away, and neither at about 90° to it,
whether or not it is the target.

## The rest of Elite

- **Approach** (players: https://forums.frontier.co.uk/goto/post?id=8773486, found by search, the page itself refused): 75 % throttle as the time left reads 6 to 7 s, and one cannot overshoot; above it one can.
- **Down to a planet** (Frontier's own guide, https://community.elitedangerous.com/node/348, by search): two marks on the height's scale, where orbital cruise begins and where it ends; a glide between it and
  normal flight. 2.5 km/s for the glide is a player's figure. Ours has no such step, which is better: the marks are the part to take.
- **How fast by a planet** (looked for again on 2026-12-26; a search's summary of players' posts, the posts themselves not read, so the figures are only a hint): the farther from it, the faster, and its gravity well slows one further;
  no more than some 200 km/s where orbital cruise begins, 5 km/s where one drops out of it. No rule was found written down. Its flight model by the players' wiki: Newton's, a fly-by-wire laid over it
  (https://elite-dangerous.fandom.com/wiki/Flight_Model, by search).
- **Supercruise overcharge** (2024, https://community.elitedangerous.com/galnet/03-MAY-3310, by search): a push past the limit, paid in heat, fuel and a ship hard to hold. Liked and disliked.
- **Its panels** ([14-hud/01](../../jumper-plan/14-hud/01-the-show-and-games.md), and its designer, https://www.uxmatters.com/mt/archives/2015/09/an-interview-with-louise-mclennan-designer-of-elite-dangerous.php):
  each has one place round the pilot that never changes, called by looking there or by one key; it had to work the same by keyboard, pad, stick and VR, which kept it simple; the galaxy map's motion was tried
  in a throwaway before it was built. How long its panels take to open was not found.

## Marks laid on the world, tested on pilots (NASA Langley)

Two kinds: **on the world** (it lies on what it speaks of) and **on the display** (it stays put).

- Marks on the world: the path held 30 % better than with marks that stay put. Figures on the glass slowed the answer to the unexpected, most of all those that stay put (Wickens and Long, 1995, told in [NASA/TP-2005-213782](https://ntrs.nasa.gov/api/citations/20050206398/downloads/20050206398.pdf)).
- A way drawn through the air (a "tunnel") did not make pilots fly much truer; it made them **know better where they were, with less effort**. The best was one that changes as one leaves it, with a small
  **aircraft flying the way 30 s ahead** to follow ([the same](https://ntrs.nasa.gov/api/citations/20050206398/downloads/20050206398.pdf), [SPIE 2004](https://ntrs.nasa.gov/api/citations/20040056017/downloads/20040056017.pdf)). Full boxes were thought too cluttered for a glass, and not tried on it.
- **The danger is staring at it.** In an older test told there, events were missed 35.6 % of the time with figures on the glass, 26 % with them on the dashboard. NASA's cure: the land's drawing and the way go by themselves 200 ft
  over the field. One pilot of nine then landed in spite of an aircraft on the runway.
- Adding both to the glass raised no one's effort and helped them know where they were ([SPIE 2006](https://ntrs.nasa.gov/api/citations/20060012301/downloads/20060012301.pdf)).
- Land drawn as one colour with a net over it told pilots less than land shaded by its height ([DASC 2004](https://ntrs.nasa.gov/api/citations/20040034179/downloads/20040034179.pdf), on a dashboard's screen).

## The feel of speed, and cameras

- **A wider view** makes one feel faster; a strong blur makes one feel **slower**; at great speed a camera higher up feels faster (Holm, Skovhus and Kraus, 2017, a racing game seen from behind:
  https://doi.org/10.1007/978-3-319-55834-9_14, its abstract). Blur did not make a racing game better liked either (Sharan and others, 2013, https://people.csail.mit.edu/lavanya/motionblur.html).
- **Formula Fusion** pulls the camera one way and widens it the other, so the craft keeps its size while the land stretches (https://www.unrealengine.com/developer-interviews/how-formula-fusion-nailed-the-feeling-of-fast, by search).
- **John Nesky's camera mistakes** (GDC 2014, half of it, https://habr.com/en/post/272401): turn towards where one **really goes**, not where one points; change distance and width together or the hero swells; feel for
  obstacles with several rays so as to start moving before they are met; go **over** a hill, not round it; let thin things pass before the view; the player's hand wins.
- **Leaves before the camera** are a common complaint; The Witcher 3 thins them near it. A camera that wobbles is what sickens (https://www.gamedeveloper.com/design/third-person-camera-view-in-games-a-record-of-the-most-common-problems-in-modern-games-solutions-taken-from-new-and-retro-games).
- **Damped springs**, not hard stops, near things (Haigh-Hutchinson, https://gamedeveloper.com/design/real-time-cameras---navigation-and-occlusion).
- **Star Citizen**: distance, offset, and views saved on nine keys (https://starcitizen.tools/Guide:Controls, by search). **Elite** has no real chase view, on purpose, and players have asked for one for years
  (https://steamcommunity.com/app/359320/discussions/0/611702631216092906, by search).

**Not read**: Elite's wiki and Frontier's forum (they refuse automated reading), Nesky's second half, anything measured on Elite's way in to a planet, No Man's Sky's camera.

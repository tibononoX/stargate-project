# Craters, on every world that keeps them

The owner, 2026-12-14: "Do we have a plan for craters?", then, of the small moons' craters made by the planets' session (docs/real-sky-plan/11
phase 3): "have a look into it and see if it can be improved and if we can reuse that for planets too?", and "write the plan". Play in 3D draws no
impact crater yet: the only craters on its land are volcanoes' (volcanoes.ts). This plan makes them, one shared rule read by everything that shows
one: the small moons, the planets' land from orbit to the ground, the sky's far moons. One phase at a time, each with the owner's OK.

## What there is to start from

- **The rule**: [terrain/2-geology.md](terrain/2-geology.md) 2.9, with its figures and sources ([S12] to [S15]): how many by the surface's age (the
  Moon's chronology, Neukum's `N1(T)`), the equilibrium where each new one erases an old one (`0.08 / D²` a km²), the system's own rate (stream 2010,
  0.3 to 3), a giant's moons 2 to 4 times more, air stopping the small ones (`D_min` by the air's column), wear by water, ice and wind (`τ(D)`), their
  shapes by size (simple bowls; complex above `D_sc ≈ 3 km / g`; peak rings, basins); 2.11, fresh craters and their rays bright on an airless world for
  some billion years; 3.11, round lakes in craters where there is water. The owner's decision 8 ([terrain/10-13](terrain/10-13-progress.md)): craters by
  each world's conditions, a moon more, an Earth-like world few but never none.
- **Where things at a place come from** ([terrain/8-9](terrain/8-9-seeds-3d.md) section 8): a hash of the seed, a salt and the place's cell, never a
  running sequence; bigger first, each finer level reading what the coarser one put.
- **The small moons' craters** (the planets' session, `rock.ts`, `glRock.ts`, uncommitted on 2026-12-14): 36 big ones carved into each rock's mesh, the
  ones it lands on; four finer sizes in the light alone, each five times smaller, a crater a cell of a 3D lattice at most, placed by the cell's hash,
  each gone as its cells come under a few pixels; old ones shallow, fresh ones brighter. The way is the rule's; its numbers are not (below).
- **The land's layers** ([PLANET_TERRAIN_PLAN](PLANET_TERRAIN_PLAN.md) phase 2): its heights a stack read in the same order by the processor
  (land.ts `heightAt`) and the card (terrainGlsl.ts `landAt`), "a layer added (craters, dunes, ruins) is one more line in landAt, and in land.ts
  heightAt", the patches made again when it changes. Its own relief in lattices in space on the planet's sphere, each read from a point whose cells the
  processor works out in doubles (relief.ts `cellsOf`, `u_cell`, `u_in`): small numbers on the card, the same land on both. The frost's cracks
  (relief.ts `frostOf`) are already a layer of jittered cells, where conditions say.

## What the small moons' craters lack (sent to the planets' session, 2026-12-14)

1. **Half as deep as the rule.** The rule's "as deep as a fifth of their width" is taken of the bowl's radius: a fresh one comes out a tenth of its
   width deep, its rim half too low (fresh simple craters some 0.2 of their width deep, their rims some 0.036 of it [S14]).
2. **One count for every rock**: 36 whatever its size and age, the finer ones in 60 % of their cells. The rule counts them by its surface's age and
   its system's rate, capped at the equilibrium.
3. **A gap in sizes**: from some 0.02 to 0.06 of its radius, between the finest of its mesh and the largest in its light.
4. **No rays**: a fresh one brighter only round its bowl.
5. Its cells laid on a sphere, not its long shape: its craters drawn out along its long axis.

## Phases

0. **The rule as code, pure** (`craters.ts`, its GLSL twin `CRATERS_GLSL`, test/craters.test.ts). One crater's height at any distance from its middle,
   for every size: a simple bowl, its rim, its ejecta thinning outward to about one width; a complex one's flat floor, terraced wall and central peak
   above `D_sc`, a ring of peaks past some ten times it, a basin's rings past thirty (2.9 [S14]); ice's softer and flatter, its oldest ghosts. Its age
   wears it: shallower, its rim rounded. How many there are in each size, a world and a place: `N1(T)` and its slopes (`D⁻²`, `D⁻³` under some km),
   capped at the equilibrium, times the system's rate (stream 2010, its first use), a giant's moon's factor and its leading side, none under
   `D_min` by its air, none older than `τ(D)` by its wear. From that, for each level of a lattice (each some four times smaller than the last), the
   share of its cells holding one and how its ages spread: a world's numbers in the block every shader reads (worldGlsl.ts) or uniforms, never in a
   shader's text. Tested: the counts against 2.9's figures (1, 3.5 and 4 Gyr; the equilibrium; Venus none under 2 km; an Io none), the profile
   continuous at every edge, the processor's and the card's the same at random places.
   **Done, 2026-12-14** (the owner: "start with the plan and do all phases"). craters.ts: the planets' session's numbers for the rocks (`craters1km`,
   `cratersOver`, `youngShare`, `crater`), and a world's own (`craterWorld`, kept on its map, `GlobeMap.craters`, and in the world block): its
   ground's ages by its regime (plates 1 Gyr, sea floors 0.1; an episodic lid one age, 0.3 to 0.8; a still lid's old crust to 3.8, its plains half;
   a dead world's its age, its lava seas 0.8 of it; ice half its age; a heat-pipe none), its bombardment (stream 2010, 0.3 to 3; a giant's moon 2 to 4
   times, stream 78), the air's cut by its column (Mars 5 m, the Earth 100 m, Titan some 2 km, Venus 10 km: none under half of it), its wear (water 50
   km of a crater's width a Gyr, methane rain 5, a thick dry air 0.5, a thin one 0.05: estimates past the rule's Earth and Mars), complex past 3 km over
   g. Its shape seen by a coarse piece fades to a dip that holds as much (`craterSeen`), a lattice all too small for it to their mean (`levelMean`): no
   pumping. Tests: test/craters.test.ts (the rule's figures, Venus, the Earth, the Moon, Io, a giant's moon; the shape; the mean however coarse).
1. **The small moons read it** (with the planets' session, whose files `rock.ts` and `glRock.ts` are). Their own copies replaced: the depths the rule's,
   the count by the rock's age and its system, no gap in sizes, rays on the young ones (thin bright streaks from its middle, several to tens of its
   widths long, fading over a billion years: 2.11), its cells on its own long shape. Seen: a Phobos from 150 km and from 5 km, a young icy moon with few.
   **Done by the planets' session** (2026-12-14, uncommitted there when this was written): the fixes sent it, the rule's counts, depths and rays on its
   own rocks, with the same numbers as craters.ts; rock.ts to read craters.ts once both are on rebuild.
2. **Craters in the land's heights, an airless world first** (seeds 531 and 771: "craters to saturation"). The levels whose craters are wider than a
   patch's spacing go into `landAt` and `heightAt`, one line each, faded by spacing as the relief is (`GEOMETRY`), their cells by relief.ts's way
   (exact in doubles round the eye, small numbers on the card); the levels finer than the land's mesh in the ground's light and its parallax (the
   owner's rule: relief by parallax, never by displacing the mesh). Nothing within the gate's apron (land.ts `APRON`): the gate stands on its own
   ground. Walked on as drawn (heightAt is what the character and the jumper stand on). Its patches' version raised; the stored terrains made again
   (`terrainStored.test.ts`: the land moves, free during development). Seen: world 531 from orbit, from 3 km and on foot at its gate; the maker's time a
   beat and the frame's measured against before.
   **Done, 2026-12-14.** relief.ts: seven lattices more (craters.ts CRATER_CELLS, 102.4 km to 25 m cells: craters 20 km to 5 m), `cratersAt` and its
   twin `cratersOf2`, in land.ts heightAt and terrainGlsl.ts landAt (none within the gate's apron), lit pixel by pixel where finer than the land's pieces
   (glTrial.ts, with the hills; a lattice the pixel and its piece see alike left out). A world without water's high ground and plains told by its ground
   under its craters (cover.ts `crater`, land.ts craterHeight, from its three widest lattices): a crater's floor in the highlands is no lava plain. Seen
   in a headless Chrome on world 531 from 2 km: craters of every size, their floors in their ground's colours; the finest pieces within 0.3 mm of
   heightAt (`compareTerrain`). Its cost not measured on the owner's card in view (the browser pane hidden): headless, the land's median 9.3 ms with
   them against 10.7 without, 52 frames a second against 60. Tests: craters.test.ts; the related run (757 of 767: the rest the HUD's, the jumper's nav
   and terrainCoasts' texts, as on rebuild, and four timed out under load that pass alone).
3. **The big ones on the map, with each place's age.** Craters wider than the map's finer cells (some 0.5 km at its finest, lod.ts) placed with its
   levels, the largest with its first: basins hundreds of km across, so that its rivers, lakes, seas and climate read them (globeMap.ts, its tiles on
   the card too: tileGlsl.ts, A CHANGE TO ONE IS A CHANGE TO THE OTHER). Each place's surface age, which the count needs, from its regime and its
   provinces (2.9): plates' sea floors 0 to 0.2 Gyr, their continents patchy, an episodic lid one age, a stagnant lid's old crust and its younger lava
   plains; an airless world once molten its pale old highlands and its dark seas of lava filling the biggest basins (2.5). Shown in the planet viewer
   ("Its craters") as its other layers are.
4. **Their look up close.** Fresh against old ground (2.11): a young crater's bowl, ejecta and rays bright, darkening and reddening with age to its
   ground's; its ejecta rougher, strewn with the blocks it threw (the rocks of [land 14](land-up-close-plan/14-the-rocks.md), more the fresher), culled as
   they are; its old ones soft-rimmed in regolith. The airless worlds' painted craters of [biomes-plan/04](biomes-plan/04-places-worlds-and-alien-life.md)
   replaced by these.
5. **Every other world by its conditions** (decision 8). A Mars's: many, old ones filled with dust, worn little; a thin air's fewer small ones. An
   Earth-like world's few and worn: rings, arcs of hills, round lakes in the old ones (3.11, lakes in its map's hollows), none on its young sea floors.
   A Titan's few, filtered by its thick air; a Venus's none under some 2 km; an Io's none; an icy moon's soft and flat. Seen: one world of each.
6. **From afar.** The planet from orbit and the sky's far moons (glSky360.ts `u_moons`: today a faint pattern or their ground's colours, no craters of
   their own) by the same rule: the big ones as they lie on its map, the smaller as how they darken, brighten and roughen its ground on the whole; the
   big moons' own pages (docs/real-sky-plan/11 phase 5) read the land of phases 2 to 5 as any planet's.

## What it costs, and what is unknown until built

- A level of a lattice reads 27 cells a point (its own and those round it): some four levels in the patches' maker, made at most 16 a beat; four in
  the ground's light, only on worlds with craters (a world with none skips them by its uniform). Measured at phase 2, before going on.
- The same crater must lie where the processor and the card both put it, at every level: phase 0's test, and `compareTerrain()` from the console.
- The rule's numbers are the Moon's; other systems' are unknown (its rate a seeded factor). Whether the counts look right on hundreds of worlds is for
  the atlas (TERRAIN_RULES step 3) or the planet viewer to judge.

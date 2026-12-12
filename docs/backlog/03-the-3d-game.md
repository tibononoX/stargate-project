# Backlog: The 3D game

A part of [BACKLOG.md](../BACKLOG.md), its index.

## The 3D game

What the 3D game's plans left unfinished, gathered on 2026-12-11. Play in 3D's land, sky, trees and clouds are in the parts before: "The scene"
(the ground, the terrain plan's phase 9, render tricks) and "The worlds" (the terrain on the card, walking anywhere, the real sky, the land up close).

### Going to the world dialled, in Play in 3D (docs/DHD_PLAN.md, "Used by hand in Play in 3D")
Put off by the owner on 2026-12-12 ("don't try to make the travel work just yet"): the gate is dialled by hand to the canon worlds, and whoever steps in
comes back out of it. Already there: which world it opens to, with its seed, address and point of origin (useDialling.ts, gates.ts `canonGates`: a page
opened on a canon world's seed is already that world to its address book and its DHD); any world opens by its seed (`?seed=`), the page loaded again:
25 to 45 s for a world never opened in that browser, its programs compiled, 7 s for one opened before (the same day, in Edge, the machine busy). To settle: another world without a new page
(its land, its sky and its colours are worked out once as it opens), coming out of its gate where one went in, the far gate's own DHD to dial back, players'
gates too, and playing together (the server's gates in place of the page's). Waits on: the owner.

### Play in 3D heard from where things are (docs/sound-plan/06-the-spatial-sound-engine.md, "Next")
The spatial sound engine's phase 1 is done (2026-12-11): the gate heard from where it stands, the land's echo, the air's thickness. To build on it:
- every sound of the place from where it is: the DHD and the keyboard, the characters' steps (still heard from the 2D game's ear), each thunder from
  where its bolt struck and its roll off the slopes that answer, a waterfall, the surf, a geyser;
- the soundscape's beds from their side: the wind round the ear, the sea, the woods (beds turned with the head);
- the land's answers to the thunder taken again as the ear moves (kept today from where the place was first heard);
- a cave's and a room's walls from their own geometry, once there is 3D geometry for them.
Waits on: the owner's listening to phase 1.

### The planet's missing biomes (docs/BIOMES_PLAN.md; the owner, 2026-12-12: "start work on biomes")
Play in 3D paints ten covers; 24 are missing (the list checked the same day: the plan's part 07), and what goes with them: worlds that are not Earths (a Mars is all snow, a lava or crystal world a
meadow, an alien world Earth in other colours), water and salt near the player, the climate's finer biomes, wet ground, lava and hot springs, each
biome's own trees and plants, and the trees' year. Twelve phases, 0 to 11, a family of biomes each, finished before the next (the owner's choice).
It takes in the terrain plan's phase 9 for what the map already has ("The scene" in part 01), what the land up close's phase 4 left of zones, ribbons
and unnamed covers, and the names, niches and colours of the item below. With them: plants turning by each place's own year, as in the planet viewer's
slider (Play in 3D turns a whole half of the planet at once), and its planet from space in its season (it keeps its summer). Before its phases 3 and 5: a
dry season that is dry (its part 07).
Waits on: the owner's OK (their decisions taken, 2026-12-12: nothing to start yet).

### The terrain rules not yet carried out (docs/terrain/14-code-status.md, "Not started"; docs/terrain/10-13-progress.md)
What the land of every world is to become and the 3D world doesn't do yet:
- **the atlas**: a page on the hub showing many worlds' facts and maps at once, to judge the model on hundreds of seeds (step 3);
- **the names**: section 6's looks and biomes in the shared lists (step 4): planned, docs/BIOMES_PLAN.md phase 0;
- **the land**: craters (2.9), flood basalts, small vents, maars, tuyas, geysers, mud volcanoes, ash (2.12), the supercontinent phase (2.6), the rock
  of each province (2.10, also the land up close's phase 8), regolith and weathering (2.11), dunes (3.4), karst (3.5), caves by their province (3.6),
  frost polygons (3.3), fold belts and stretched crust (3.8);
- **the climate**: a locked world's rings (4.5), the day's swing (4.7 pass 3), the ice line's jump to a frozen world, the clouds for the 3D sky;
- **biomes and colours**: 5.3's alien niches; section 7's colours by rock, weathering and oxygen (step 10): planned, docs/BIOMES_PLAN.md phases 1 and 10;
- **the game's own worlds made the same way** (section 0, step 7): `seededPlanet` still draws the biome first, `yearOf` still raises a seasonal
  biome's tilt to 12°, `weather.ts` takes its averages from the biome, not the gate's cell; the rare gates, the hand-set and canon worlds placed on a
  map; the lore seeds searched again; the share tests.
Waits on: the owner, step by step (the 2D game's worlds change with the last item).

### Our 3D gate's loose ends (docs/GATE_PLAN.md, "Not settled, not verified")
- Someone standing in the gate's shadow is still lit by the sun.
- Not tried in the game: the shut iris stopping a click, and the kawoosh catching someone at its new height.
- A real phone and a weaker graphics card.
- The production's drawing of the DHD differs from the font on a few signs (Corona Australis, Orion, Andromeda); ours follow the font, as the keys
  do. To settle with the owner, if it matters.
Waits on: its turn (the shadow), the owner (the rest).

### The character's left-outs (docs/character-plan/02-phase-4-better-people-done-2026-12-07-fo.md, "Left out for now")
Touch controls; bumping into one another; suits for airless worlds and under the sea; bumping into plants and stones (once they are redone,
docs/GROUND_PLAN.md); climbing the gate itself and its posts. And a DHD on Earth, if the owner wants one (docs/DHD_PLAN.md, "Later"; his hand on its
keys is in "The game"). Not verified yet: a real controller's presses, a real phone, Firefox's smoothness, many real players on one planet.
Waits on: the owner.

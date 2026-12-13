# Backlog: The 3D game

A part of [BACKLOG.md](../BACKLOG.md), its index.

## The 3D game

What the 3D game's plans left unfinished, gathered on 2026-12-11. Play in 3D's land, sky, trees and clouds are in the parts before: "The scene"
(the ground, the terrain plan's phase 9, render tricks) and "The worlds" (the terrain on the card, walking anywhere, the real sky, the land up close).

### Travelling through the wormhole: what is left (docs/WORMHOLE_PLAN.md, section 10)
One travels to the canon world dialled since 2026-12-12. Left out of it:
- **Firefox (Floorp)**: a trip takes over a minute there, each world's page compiling its shader programs again (Firefox keeps none between pages; Edge
  takes 12 s). The programs are the same for every world now, so the next world could be drawn on the same canvas, its programs kept;
- **players' gates, and travelling together**: the server's gates in place of the page's.
Waits on: the owner.

### Play in 3D heard from where things are (docs/sound-plan/06-the-spatial-sound-engine.md, "Next")
The spatial sound engine's phase 1 is done (2026-12-11): the gate heard from where it stands, the land's echo, the air's thickness. To build on it:
- every sound of the place from where it is: the DHD and the keyboard, the characters' steps (still heard from the 2D game's ear), each thunder from
  where its bolt struck and its roll off the slopes that answer, a waterfall, the surf, a geyser;
- the soundscape's beds from their side: the wind round the ear, the sea, the woods (beds turned with the head);
- the land's answers to the thunder taken again as the ear moves (kept today from where the place was first heard);
- a cave's and a room's walls from their own geometry, once there is 3D geometry for them.
Waits on: the owner's listening to phase 1.

### The planet's missing biomes (docs/BIOMES_PLAN.md; the owner, 2026-12-12: "start work on biomes")
Under way since 2026-12-13 (phases 0 to 3, 5 to 7 and 6b done: the bare worlds, one rule on foot, on the maps and from space; the woods', taiga's and
mountains' plants the flora's; the savanna's and the deserts', sand seas among them; jungles, cloud forests and beaches; polar and cold deserts,
tussock moors; how each biome stands; the evergreen forest, the mediterranean, heath and moor, the temperate rainforest; phases 4, 8 and 9 next, the
owner: "continue your work up to phase 9"). Left by phase 7: the far trees' pictures 472 MB on world 3000, 491 at most, to cut or not (part 05's
ways, the owner's choice); the mediterranean's and the heath's years from afar; the rainforest's nurse logs and hanging moss. Before them Play in 3D painted ten covers, 24 missing (the plan's part 07), and what goes with them: worlds that are not Earths
(a Mars all snow, a lava or crystal world a meadow, an alien world Earth in other colours), water and salt near the player, the climate's finer
biomes, wet ground, lava and hot springs, each biome's own trees and plants, and the trees' year. Twelve phases, 0 to 11, a family of biomes each,
finished before the next (the owner's choice). It takes in the terrain plan's phase 9 for what the map already has ("The scene" in part 01), what the
land up close's phase 4 left of zones, ribbons and unnamed covers, and the names, niches and colours of the item below. With them: plants turning by
each place's own year, as in the planet viewer's slider (Play in 3D turns a whole half of the planet at once, its planet seen from afar too since
2026-12-13).
Waits on: nothing; phases 10 and 11 on the owner's OK.

### Procedural flora and fauna, with things to discover (the owner, 2026-12-13: "like No Man's Sky", "keep it realistic but with stuff to discover too")
Look into making each world's plants and animals by its seed, as No Man's Sky does, so that whoever goes through a gate finds kinds no other world has:
plants made of parts (trunks, crowns, leaves, flowers) within what its light, air, gravity and climate allow, and animals at last (Play in 3D shows none;
they are only heard, lib/ambience life.ts). Kept plausible (the owner's rule: things that could exist, life only where it can live, the Earth a
blueprint for rules, never a copy), on what is there: the flora's makers and three ages (docs/FLORA.md), a world's own forms (the biomes plan's B12),
the alien families (its phase 10). To find out: how No Man's Sky, Spore and others do it and where it fails (worlds alike, creatures that could not
live); what our makers can vary and what it costs; what discovering gives the player (kinds seen and named, a record). Waits on: the owner's OK,
after the biomes plan's phases 2 and 3.

### An airless world unlit in Play in 3D (seen 2026-12-13, during the biomes' phase 1)
World 126 (airless) is black on foot and 1 km up at every hour tried (9, 12, 15) and a white disc from space, before the biomes' changes as after; the
planet viewer paints it (its pale highlands, its dark seas). Its light, or its exposure without air, wants looking at. Waits on: nothing.

### The sky and the sun through the leaves (the owner, 2026-12-13)
In Play in 3D's woods with the sun low behind the trees, the sky and the sun want to be better, above all where they come through the leaves: the sun's
disc and its glare broken by the crowns, the light through their gaps and round their edges, the sky between them. Their science is in docs/REAL_SKY_PLAN.md;
the owner's picture (world 3000 in autumn, the sun low past the gate) shows where it falls short. Waits on: the owner.

### The sun glowing through the land and what stands on it (the owner, 2026-12-13)
With the sun low behind the gate (a savanna world at sunset), its glow is drawn over the gate's stone as if the stone were not there: a bright
halo on the ring where the sun is behind it. The same through the land and anything else in front of it. The sun's glare must be held back by what hides
the sun (its disc's share left visible, read from the depth), not added over everything. Waits on: the owner.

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

### Play in 3D's map: the other bodies' own ground (the owner's choice, 2026-12-13)
The star system map in Play in 3D (web/src/tuner/camera/maps/) shows the gate's world's real ground, baked from its seed as the 3D world makes it
(maps/ground.ts). The other planets and the moons keep the map's own looks: none of them has a ground of its own yet (gas and ice giants have none at
all). Giving every rocky planet and moon a real ground means a generator for worlds without a gate, a phase of its own. Also left: the planet level's
ground is baked from the map's cells alone (some 15 km a texel), not its finer tiles; more places to mark than the gate (`POIS`); a ship to open the
star system level from (mapLevels.ts `situationOf`, `inShip`).
Waits on: the owner.

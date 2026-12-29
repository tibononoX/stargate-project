# Backlog: The 3D game

A part of [BACKLOG.md](../BACKLOG.md), its index.

## The 3D game

What the 3D game's plans left unfinished, gathered on 2026-12-11. Play in 3D's land, sky, trees and clouds are in the parts before: "The scene"
(the ground, the terrain plan's phase 9, render tricks) and "The worlds" (the terrain on the card, walking anywhere, the real sky, the land up close).

### Travelling through the wormhole: what is left (docs/WORMHOLE_PLAN.md, section 10)
One travels to the canon world dialled since 2026-12-12. Left out of it:
- **Firefox (Floorp)**: a trip takes over a minute there, each world's page compiling its shader programs again (Firefox keeps none between pages; Edge
  takes 12 s). The programs are the same for every world now, so the next world could be drawn on the same canvas, its programs kept;
- **players' gates, and travelling together**: the server's gates in place of the page's;
- **the wormhole's look** (the owner, 2026-12-23: "Wormhole visual and sound itself will need some more improvements but that's for later"; its sound was
  asked for and made on 2026-12-24).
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
Under way since 2026-12-13 (phases 0 to 7 and 6b done: the bare worlds, one rule on foot, on the maps and from space; the woods', taiga's and
mountains' plants the flora's; the savanna's and the deserts', sand seas among them; jungles, cloud forests and beaches; polar and cold deserts,
tussock moors; how each biome stands; the evergreen forest, the mediterranean, heath and moor, the temperate rainforest; lakes, rivers and salt flats near the
player, 2026-12-15; phases 8 and 9 next, the owner: "continue your work up to phase 9"). Left by phase 7: the mediterranean's and the heath's years from afar; the rainforest's nurse logs and
hanging moss. Before them Play in 3D painted ten covers, 24 missing (the plan's part 07), and what goes with them: worlds that are not Earths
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
after the biomes plan's phases 2 and 3. Its trees and plants are in the Rust game since 2026-12-23 ([SEEDED_TREES_PLAN](../SEEDED_TREES_PLAN.md), [PLANT_MAKER_PLAN](../PLANT_MAKER_PLAN.md)); left: the animals, and what discovering gives the player.

### Scanning what lives (the owner, 2026-12-16: "for a later scanning/exploration feature")
Aim at a tree or a plant in Play in 3D and scan it: its species' name, scientific and plain, its height, its age, and why it is as it is on this world ("low and corky: this air burns
often"), each true, from the generator's own numbers ([seeded trees, 02 and 03](../seeded-trees-plan/03-colours-glow-and-names.md)). Then a record of the species each player has found, world by
world, who found one first, perhaps naming it. To settle: the key and the look (a panel on its own key, the camera left alone: the owner's rule on 3D interactions); what the server keeps
(/legal, if it shows who found what); names players give (a filter). What it needs of the generator, to hold from its first day: a species is told by its world's seed, its number and
the generator's version, so that what was found stays what it was. Waits on: the plan's phase 4 (its species standing in Play in 3D).
The owner, 2026-12-28, of the person's camera: "could be used to scan plants etc, or used as a full blown scanner actually, we'll have to dig into that". To be researched by Doc - Research and plans before the kit is built
([the person made anew](../rust-plan/30-the-person.md), PE7): one thing or two, what it can scan (plants, stones, stars, ruins), what it tells, what is kept.
The owner, 2026-12-29: "Scanning gameplay will also give the player the ability to scan each individual plants and trees, get their names and comp and statistics etc, info coming from the generation framed in a scientific way you know? We'll need a place to list the discovered ones too".
The place that lists them, what the game knows of a plant already, and what is left for the scanning's plan: [the maps, 11](../rust-plan/31-the-maps/11-the-catalogue.md).

### Being hurt, and surviving (the owner, 2026-12-28: "full player damage/survival will be a thing for later")
Falls, cold, no air, clothes against them, dying and coming back, going limp and getting up: left out of [the person made anew](../rust-plan/30-the-person.md), which keeps the room for them. What was worked out is there:
[part 5](../rust-plan/30-the-person/05-carried-and-surroundings.md) and steps PE8 and PE9 of [part 7](../rust-plan/30-the-person/07-the-steps.md). A plan of its own first. Waits on: the owner.

### From space to the ground, the owner's video (P3W-451, 2026-12-14)
The owner flew from 1,000 km down to the ground on an airless world ("atmosphere issues, LOD transitions quircks, terrain shadow square bug, bad
transitions and even pattern textures just before looking at the close ground"). Seen in it, by height:
- **From space (1,000 to 700 km)**: ~~a blue rim of air along its limb and terminator~~ (mended 2026-12-14: the far land's daylight lasted to 9° under
  the horizon and brightened its colour at a low sun, an air's twilight; with none it ends as the sun's disc sets; since docs/real-sky-plan/05 phase 3 the star's disc itself and no sky's light without air). ~~A disc round
  the point under one in other colours than the planet round it: the near land teal by day, dark at times, lit on the night side past the terminator, where the
  globe beyond is grey and unlit; its edge plain to see: where the land's pixels pass some 300 m it takes the globe's colours and light (litGround), nearer
  the 2D's light at the gate's hour (docs/land-up-close-plan/10, "Not done"); to mend with the land lit by its own sun everywhere, the atmosphere's rework.~~
  Mended 2026-12-14 (docs/real-sky-plan/05 phase 3): one light near and far, each place its own; seen from 1000 km, no disc.
- **At 220 km**: the land's finer relief ends at a line, the land past it smooth; a black square at the view's edge; the seas pitch black.
- **100 to 20 km**: the relief's finer forms worm-like ridges of one size all over, a pattern rather than land (docs/LOOK_RULES.md: no marbled patterns);
  shadows pitch black, as blurred blobs apart from what casts them, hatched with dark stripes (the land's shadow map too coarse, its acne).
- **5 km to 500 m**: pale patches with hard edges over the darker ground; the land's shade ending at a straight edge ("terrain shadow square bug").
  Seen at 134 m, 60.48° N 134.53° E, the gate's hour 10 (a low sun there), none at 7. Mended in part (2026-12-14): the light's two steps and the bare
  rock of steep slopes were a pixel wide, each a straight line down a broad slope (glTrial.ts SLOPE_EDGE). Left: one crisp line in the light alone (none
  with its colour alone, ?show=albedo); each turned off, it stays: the sun's three maps, the land's own shadow (?nolandshadow), the covers' field,
  the bands' steps, its big forms' slope. The rocks' shadows seem to fall two ways across it: two suns? The owner: old terrain shadow code. Likely
  the planet's own light (litGround) laid over the land's: gone with the light's rework (the owner, 2026-12-14: "Light should come from the star(s) and
  planetshine from moons/giants/other bodies only. No fake light on the planet or simplified version of it"). Since phase 3 (2026-12-14), at that place:
  nothing left with the land's own shadow off; with it on, its ridges' shadows at the low sun, real. For the owner to confirm.
- **600 to 100 m**: ~~the ground's textures a camouflage of cells~~ (mended 2026-12-14: its bare ground's patches of humus, gravel and crust, 6.5 to
  9.5 m, were drawn whole till each was 2.5 px, then cut off; now faded into their mean as the textures are, groundPaint.ts PATCHES).
- **Everywhere**: 34 to 45 frames a second from 100 km down to 600 m (the longest frame 100 ms).
Left (the light's rework done for the disc and the square, 2026-12-14): the relief's line, its worm-like ridges, the black blurred shadows, the
  frame rate.

### The owner's night flight over the rivers (the owner's video and its log, 2026-12-16)
World 3000 by night, from the gate to the rivers by jumper, 4 min 25. Times are the video's; the log is logs/play3d/2026-12-16T15-06-03-2r3g.log (this machine's alone). The owner's
seven first, then what the video and the log showed besides. Causes are read in the code; "likely" where not proven.

Mended 2026-12-16 (docs/jumper-plan/11-flown/02-then.md, the end): the cabin's lamps that dazzled then dimmed (1:01), the power showing the outside (1:11), the dark while
hovering (4:05), the sky's bands (1:35), the pilot seen only close up (2:06), MATCHING GROUND SPIN over the ground (2:25, 3:11).

**The light**
- **3:25, faint straight rays in the sky, right of the moon**: likely the sky's table, too coarse so near the moon. To be seen again without the video's compression.

**Detail that changes in sight** (2:18 the rivers, 3:09 the tree line, 4:02 the cliffs): [DETAIL_PLAN](../DETAIL_PLAN.md), their causes in it. The cliffs were tears in the land, the rivers now look the same at every distance, and the ground keeps its colour from the boots to space: 2026-12-16 (its phases 1 to 3).

**Speed, and the rest**
- **In flight 40 frames a second on average, 20 at the worst** (2:05 to 2:11, 2:22 to 2:35, 3:52 to 4:00), 57 on the ground; the limit is 60. Both are too slow: at 2:10 the
  processor takes some 34 ms a frame (14 getting the scene ready, 14 drawing it), the card 23 (14 of them the land, seen from 360 m). The recording takes its part of it.
- **0:03 to 0:45, 40 s of "Preparing the 3D view" with the bar full**: the bar says done long before it is. (Its programs were new that time, the code having changed.)
- **0:46 and 0:59, grass by the gate as flat pale triangles** under the moon, near the eye.
- **2:31, some trees pale and bright on black ground**, in the open as in the headlight: to be looked at, whether the moon or the lamp.

Waits on: the owner's choice of what goes first.

### An airless world from above and from space in Play in 3D (seen 2026-12-13; on foot mended the same day)
On foot an airless world is lit now (its air had made NaN of the whole view: air.ts EMPTY_AIR_HEIGHT), its sky black, its shade the ground's bounce
alone. Still wrong: from 10 km up its land a flat colour without relief (world 126); from space (P3W-451, the owner's picture) a blue rim of air round a
planet that has none, a teal disc of light over its night side, its terminator a straight edge. Part of the atmosphere's rework the owner asked for
("to take into account airless worlds and all types of atmosphere compositions"). Waits on: that rework's plan.

### The terrain rules not yet carried out (docs/terrain/14-code-status.md, "Not started"; docs/terrain/10-13-progress.md)
What the land of every world is to become and the 3D world doesn't do yet:
- **the atlas**: a page on the hub showing many worlds' facts and maps at once, to judge the model on hundreds of seeds (step 3);
- **the names**: section 6's looks and biomes in the shared lists (step 4): planned, docs/BIOMES_PLAN.md phase 0;
- **the land**: craters' leftovers (2.9: docs/CRATER_PLAN.md, each phase's "Not done"), flood basalts, small vents, maars, tuyas, mud volcanoes (2.12; ash and geysers drawn since 2026-12-16), the supercontinent phase (2.6), the rock
  of each province (2.10, also the land up close's phase 8), regolith and weathering (2.11), dunes (3.4), karst (3.5), caves by their province (3.6),
  frost polygons (3.3), fold belts and stretched crust (3.8);
- **the climate**: the day's swing (4.7 pass 3), the ice line's jump to a frozen world, the clouds for the 3D sky;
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

### A broken DHD (the owner, 2026-12-25: "the broken DHD model could get in too, for later")
A DHD whose dial is blown open, as on the photograph they sent (kept with the show's references, the tag `Broken DHD`): a ragged hole where the dome and most of the keys were, the hollow head
under it, some keys left at its edge; its rim, its arms and its legs whole. In the Rust game: a second head of `rust/forms/src/dhd/` (`head.rs`, `mesh.rs`), its stand and its bronze as they are
(`rust/draw/shaders/metal.wgsl`). To settle with the owner: on which worlds it stands, and how one leaves a world whose DHD is broken (dialled by hand, by the jumper's own DHD, or not at all).
Waits on: the owner (later).

### The gate's light set by hand (the owner, 2026-12-14: "give me sliders to edit the gate's light and color, but later")
Sliders for Play in 3D's gate light: how bright the event horizon is (camera/lamps.ts HORIZON_CD, 10,000 cd/m²), the kawoosh (KAWOOSH_CD, as the
horizon) and a lit chevron (CHEVRON_CD, 150 cd), and their colours (now the horizon's own picture's, lib/horizonGlow.ts glowColor; the kawoosh's
lib/gateSpill.ts PLUME_COLOR; the chevrons' lib/gateLight.ts CHEVRON_LIGHT), with "Save as new defaults" as every editor of the game's numbers
(CLAUDE.md). What is there: the gate's light Play in 3D's own, its numbers in one block every program reads (docs/real-sky-plan/09).
Waits on: the owner (later).

### The character's left-outs (docs/character-plan/02-phase-4-better-people-done-2026-12-07-fo.md, "Left out for now")
Touch controls; bumping into one another; suits for airless worlds and under the sea; bumping into plants and stones (once they are redone,
docs/GROUND_PLAN.md); climbing the gate itself and its posts. And a DHD on Earth, if the owner wants one (docs/DHD_PLAN.md, "Later"; his hand on its
keys is in "The game"). Not verified yet: a real controller's presses, a real phone, Firefox's smoothness, many real players on one planet.
Waits on: the owner.

### Play in 3D's map: the other bodies' own ground (the owner's choice, 2026-12-13)
The star system map in Play in 3D (web/src/tuner/camera/maps/) shows the gate's world's real ground, baked from its seed as the 3D world makes it
(maps/ground.ts), and since 2026-12-14 its other rocky planets' (each a world of our generation: docs/real-sky-plan/08 phase 2). The moons keep the
map's own looks: none has a ground of its own yet (gas and ice giants have none at all). Also left: the planet level's
ground is baked from the map's cells alone (some 15 km a texel), not its finer tiles; more places to mark than the gate (`POIS`); a ship to open the
star system level from (mapLevels.ts `situationOf`, `inShip`).
Waits on: the owner.

### Gas giants with volumetric clouds (the owner, 2026-12-14)
Gas giants drawn with proper volumetric clouds. Till then they keep their look: the giant a world goes round its face (bands, storm, rings, its air:
docs/real-sky-plan/05 phase 4), a system's other giants plain discs of their kind's colour in Play in 3D's sky (docs/real-sky-plan/08, its phase 4 put
off for this: "that's for later, so let them keep their current visual for now").
Waits on: its turn.

### Walking out on a small moon (docs/real-sky-plan/11 phase 4; the owner, 2026-12-14: "Walking out on small moon is postponed for now")
Stepping out of the jumper onto a small moon (under 300 km, drawn as the rock it is: camera/rock.ts, glRock.ts) and walking on it: down towards its
middle, changing as one walks round it; its pull a thousandth of a g and less, so walking is bounding and a hard jump sends one off it, into orbit round
it or away (Phobos's escape speed 11 m/s, Deimos's 5.6); the jumper's frame one's own inside it (jumperFly.ts tiltOf); no air, one's steps heard through
one's boots alone (lib/ambience/engine.ts). What is there: the rock's ground from its middle any way (rock.ts `rockRadius`), its pull, the jumper landed
on it and carried with its turning (phases 2 and 3). Waits on: the owner.

### Woods that keep their height past the last tree (the owner, 2026-12-21: "Put this one in the backlog instead")

In the Rust game (docs/rust-plan/11-planets-from-space.md, C4's rest): past the last tree drawn, the land raised by the crowns' height, with their colour and shade, so a wooded ridge's outline holds as one goes away from it. Done when five ridges move under a pixel from Low to Ultra. With it, phase 9b's e, the five ridges' measure, and d's tree line on far ridges (the owner, 2026-12-22: to the backlog with this; today's drop to be written here when measured). Waits on: the owner.

### Water one is truly in (the owner, 2026-12-23: "have the player walk through the water for now")

The Rust game lets one walk through any water, onto its bed, and shows the bed from under it (rust-plan/13, what was built). "For now": left are swimming and its movements, drag and breath;
sounds and steps under water; the surface seen from below with its waves; light playing on the bed; what grows and lives there; the legs seen through the surface from over it; a floor below 250 m.

### Dialling from the jumper, by its own DHD (the owner, 2026-12-23)

"Dialing will be manual with the DHD inside the jumper, and work the same as the current DHD basically (the 3d model isn't right yet, for later)". So: no display dials
([the displays](../rust-plan/16-flying-better/06-the-displays.md)); the DHD between the front seats is pressed key by key as the gate's own is (`desk/src/dhd_hand.rs`, `sim/src/dhd_use.rs`), and dials the gate near by the same rules
(`desk/src/dialling.rs`). In the show it stands on the console between the pilots ([the show](../jumper-plan/14-hud/01-the-show-and-games.md)).

Waits on: its 3D model put right.

### Jumpers through the stargate (the owner, 2026-12-24: "later on")

"Jumper will be able to go through the stargate later on so it won't be only one per world". In no plan before that day; a thing of the game alone first. It needs: **the ship to fit the ring**,
its pods drawn in (ours held against our gate's opening: never measured); **its path in**, lined up and slow, by hand or held by the ship, and what a touch of the ring does; the vortex and the
gate's back to end a ship as they end a walker (`desk/src/ending.rs`); **who is aboard to go too**, sat or standing; **the ride** seen from a seat (`desk/src/tripping.rs`); **the arrival in
flight**, out of the far gate at speed, that world made ahead as for a walker; **the kawoosh and the ramp**: a jumper parked before a gate that opens, the gate's own steps under a ship flying in.
It ends "one's jumper is found by the gate one walks through". Waits on: the owner; dialling from the jumper, above, goes with it. After it, all aboard cross together:
[playing together](../rust-plan/23-playing-together/12-space-and-the-rest.md), TG23.

## Reflections in wet ground, water and metal

The owner, 2026-12-25: "look into how we could add in reflection that'd be cheap [...] right now the wet ground reflects a bit the sky but ignores completely the trees, making it look weird". Researched the same day:
[render tricks, 15](../render-tricks/15-reflections.md). The first step, the woods' own colour in wet ground, was asked for and begun the same day (`World - New light`; [the sea seen](../../rust/docs/systems/the-sea-seen.md)). What waits:

1. **What stands behind, in its place** (trunks, the open gate's light, the jumper): a short walk over the screen's depth, wet ground alone, the frame before read (`Res::History`); 0.2 to 0.5 ms guessed, timed before it is kept.
2. **The same for puddles, rivers and lakes.** No second drawing of the world upside down.

Waits on: the owner's word.

## Biomes that melt into one another, and better tones

The owner, 2026-12-29, on one of our worlds from space beside the Earth: "A better transition between biomes is needed, as well as better textures tones, note it in plan for later". Its steps: [the ground, 42](../rust-plan/20-the-ground/42-biomes-from-space.md).

Waits on: the owner's word.

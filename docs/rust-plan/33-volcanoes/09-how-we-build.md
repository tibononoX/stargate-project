# Volcanoes, 9: how it is built

Part of [volcanoes](../33-volcanoes.md). Marks as there. Files are from `rust/`; new ones are proposed names. **Every number of ours is a first one to try, every cost a guess** [M] until timed in a turn of its own.

## 1. The eruption in time: one record, asked by all

`world/src/map/eruptions.rs`, new, pure: from a live volcano (`LiveFire`), its world's pull and air, and a moment in the weather's whole hours (`weather/clock.rs` `Hours`). Integer hashes and `base::sums`, as the lows are told: **the same for every player, nothing stored.**

- **Whose hours**: life's. Live, the game's moment is the real date, and the weather's `Hours` are hours of the player's own life; every hour, day and year of the record is one of those, 8,766 hours to the year on every world. A world's own year, its seasons, is another thing ([part 13](13-as-it-happens.md), 1).
- **A character** for each live volcano, drawn once from its number and its kind: a **lake** (shields, paterae: flows, a lake, fountains in episodes), **bursts** (small cones, some steep cones: every few minutes, for years), **blasts** (steep cones: shots hours apart, a dome), and whether it may throw a **great column** (steep cones and calderas). With it, how it rests: dead quiet, a wisp, a steady plume.
- **A calendar**: its time is cut into spells of 4 years, set off by its number. A hash for each spell says whether an eruption is born in it, at which hour, how strong (the index's odds of [part 3](03-eruptions.md), shared out by character so that a world's count a year is the Earth's for as many volcanoes), how long (hours for a great column, weeks for most, years for a few; 32 years at the most). At a moment one asks the spell it is in and the eight before.
- **Strong ones from the top down**: eruptions of index 3 and more are first told by the world's own calendar, from its seed and what `rules` knows of it with no map made; the map then says which volcano takes each. So the address book can ask every world it lists ([part 13](13-as-it-happens.md), 3).
- **Inside one**: its phases by its age (unrest, opening, main spell, waning), its episodes and each burst or blast by their own hashes: burst number n has its moment, its strength, and its clots their ways. So a clot in the air is the same clot for two players.
- **What it answers**: `now(volcano, hours)`: its phase; what comes out a second; a fountain's height; the beat of its bursts; its column's top **by the world's air and pull** ([part 4](04-the-column-and-other-airs.md)), and whether it stands or falls back; how bright its vent is. And `past(volcano, hours)`: its last eruptions, each with its date and size, for the land.
- **The land** reads `past` where it reads `flow_of`'s drawn years today (`world/src/map/fire.rs`): a flow's age is its eruption's. So the land round a volcano changes with its eruptions, **slowly and never in one go**: a flow's reach, an ash fall's depth and a dome's height are rules of the hours since they began; what of that is a number read at the moment and what is made again in hidden steps is [part 13](13-as-it-happens.md), 2.
- **In a development copy**, an order puts an eruption in by hand, for that copy alone.

## 2. Three ways of drawing

| | For | How | Cost when in view, a guess |
|---|---|---|---|
| **Billows** | What is thick: a column and its umbrella, a blast's cloud, the dark cloud over a fountain, hot ash running down | A mesh. Rings round a middle line, a disc for the umbrella, round heads. The line and the widths come from the record and the wind by a closed rule: a body that left the vent at a moment is so high now, so wide (0.12 of its height each side), blown so far. **Its lumps are round cells, 0.35 of the width, that travel up with it and turn over**, each eased in and out: never a smooth noise cut at a level. Lit as a thick thing: the sun on its side, its own shade by six steps through its plain shape toward the sun, the sky, the vent's red from below, a flash from within; its rim broken by the same cells | Under 80,000 triangles. 0.2 to 0.6 ms filling a third of the view |
| **Wisps** | What is thin: a crater's gas, steam over springs and vents, a geyser, a column's ragged tail, ash falling in streaks, a blast's ring, an airless world's dome of spray | Soft round puffs summed into a picture of their own at half size, with its own depth, then laid over the frame: **as the gate's splash is drawn today** [C: `draw/src/kawoosh.rs`, `draw/shaders/pass/lay.wgsl`]. Each puff is a rule of the time: born at its vent on a beat, rising, widening, carried by the wind, thinning, gone. One light a puff: sun, sky, the vent's red | 400 puffs at the most. 0.2 to 0.5 ms |
| **Sparks** | Clots, bombs, blocks | Short lines, one draw for all: where it left, how fast, less the pull's fall. Red at first, dark in seconds by its size; where it lands, a red point that fades | 3,000 at the most. Under 0.1 ms |

- **A fourth, for molten lava alone**: a layer drawn each frame over the kept ground, on molten ground and a flow's front (VO3, VO4): the stream in lanes, the front as a thing of its own, after [the lava plain](../20-the-ground/21-lava-plain.md), 8.
- **New files**: `world/src/patch/plumes.rs` (what erupts near a place, on the gate's frame, beside `fires.rs`), `draw/src/plumes.rs` with its shaders, `desk/src/erupting.rs` (each beat: which are near, eased in). The pull, the air and every height reach the shaders in their blocks, **never in a program's text**.
- **Their light on the rest**: a fountain or a burst is one or two of the lava's lamps (`patch/fires.rs` `Molten`, eight today); the eye's meter takes them in. A thick column's shade on the land is one more factor where the land works out what the sun gives, asked only by the pieces its shadow may reach (a bit a piece, as `fireMask_`): 0.05 to 0.15 ms there.
- **What is not seen is not drawn**: each has a box; behind the horizon, out of the view, under a cloud deck seen from above, it costs one test. Nothing in view, nothing spent.
- **By distance**: rings and puffs fewer the farther; from 300 km the umbrella's disc and the column's trunk alone; from orbit the disc and its shadow.
- **The browser's version**: meshes, lines and a small picture, nothing it lacks.

## 3. Why billows and not a march

A thick column lets no light through, so a march through it would spend its samples to find a surface. A mesh gives that surface for next to nothing, crisp, **as the game looks now**, and before weather 5 exists. What it cannot do is thin out softly: that is the wisps' part, and later the march's.

**What would prove it wrong**, to be judged in VO8's first day: its lumps read as rubber, or as a heap of balls; its rim against the sky is a hard line however broken; where it thins into its tail a seam shows. Then the column waits for weather 5 and goes into its march as a cloud of its own kind, dark and thick, by the same rule of bodies.

## 4. The gate, and finding one

- **A gate stays safe to come out of.** Today no gate stands on lava, ash or springs (`world/src/map/lava.rs` `off_fires`). Added: none within the reach of a volcano's blocks (2.5 km of its vent, more as one weighs less), in a valley that hot ash may run down within 15 km of a steep cone, nor in a flow's sector. By the volcano's character, not by the date. Ash may fall on a gate: it greys it and harms nothing.
- **Harm to the player is for later**: the record can say what is deadly where (heat, blocks, hot ash, gas). Nothing reads it yet.
- **Finding one**: an erupting volcano is already a sight on the jumper's glass (`Kind::Burning`). The sight then tells what it does now, from the record: "erupting: a column 12 km high", "smoking", "erupted 40 years ago"; the map's volcanoes too ([the maps](../31-the-maps.md)). And the eruption is its own beacon: a column by day, a glow under cloud by night. No line on the land. From another world: an icon in the address book and on the maps ([part 13](13-as-it-happens.md), 3).

## 5. What must hold, each checked by a test

The same for two players at a moment, to the bit on the processor; nothing stored; a world's count of eruptions a year within a third of the rule's; no gate in a reach; no world's number in a program's text; nothing drawn out of view; no pattern that follows a smooth noise's level.

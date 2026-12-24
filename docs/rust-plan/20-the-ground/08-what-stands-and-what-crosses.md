# 20, part 8: what stands on the ground, and what crosses it

Part of [the ground](../20-the-ground.md). The owner, 2026-12-23: "include how the ground affects the objects on it too, so trees at their roots, footsteps,
the gate etc, same for each climate weather condition etc, maybe a muddy windy dirt ground with wind would make the gate dirtier at its base, if so what are
good technics to make it visually good". The techniques are in [render tricks 21](../../render-tricks/13-where-things-meet-the-ground.md). Marks: [R] read on
2026-12-23 (Wikipedia's page of that name); [M] from memory, unchecked. Costs are guesses: nothing was timed, and the game was not opened.

## What there is

Read in the shaders (`draw/shaders/made/flora.wgsl`, `strewn.wgsl`, `bulges.wgsl`; `world/src/moment/gate_foot.rs`):

| Thing | Takes its ground at its foot | What its years laid on it | The ground raised round it | Wet, dust or snow from the weather |
|---|---|---|---|---|
| **The gate** | Yes: one colour, its ground's at the gate, whole at the base and ragged up to some 45 cm, flecks to 60; darker where thickest | Grime in its hollows, dust on what faces up, moss low and up its corners, lichens, a desert's dark skin: by its cover | Yes | None |
| **The DHD** | Yes, to some 25 cm, the same colour as the gate's | The same | Yes | None |
| **Rocks** | Yes, to a quarter of their size, 45 cm at most: the kind of ground guessed from the cover | Moss by how it faces and how shaded, lichens, varnish | Yes, by the look rule (its Rust code was not read) | Snow by the season; nothing else |
| **Trees, bushes, plants** | **No** | What climbs them, in their models | No | None |
| **The jumper, the walker** | No | | No | None |

Since 2026-12-24 one rule does the gate, the DHD, rocks, trunks and what grows, each its patch's own colour (`rust/draw/shaders/foot.wgsl`, G14, on its way in); the table is before it.

So the look rule "what stands on the ground takes its ground at its foot" holds for three kinds of thing by three pieces of code, and for nothing else.
Nothing has a side (the wind's, the shaded one), nothing changes with the weather, and the foot is one colour whatever patch of ground it stands in.

## What really happens

| Cause | What it leaves | How high, how far | Comes in | Goes with |
|---|---|---|---|---|
| **Rain's splash** | Specks of soil thrown up from bare ground, thickest at the base | To 0.6 m up and 1.5 m aside at the most, in still air [R, "Soil erosion"]; none from ground under litter, grass or stones | Each shower on bare fine ground | Stays when dry, as a pale band; the next rain washes the top and adds below |
| **Wind's dust** | A pale film on what faces up and in every hollow | Everywhere, thinner with height | Dry days | The first rain, which leaves streaks down from ledges [M] |
| **Blown sand and snow** | A tail in the lee; round a solid thing a hollow scoured on the windward side and beside it [M]. Through a thing with gaps (a bush, a fence) it drops inside and behind [R, "Snow fence", "Saltation"] | A mound round a plant from 10 cm tall, to metres where sand is plenty [R, "Nabkha"] | Hours of wind over loose dry ground | The next wind from elsewhere |
| **Damp climbing** | A darker band up porous stone and bark; a white line of salt at its top | Seldom over 1.5 m on a wall, 5 m seen [R, "Rising damp"]; on a boulder some decimetres [M] | Days of wet ground | Dries from the top down; the salt line stays, and brushes off [R, "Efflorescence"] |
| **Moss** | Green, low, on the damper and shaded side | The side away from the sun: north in the north, south in the south; a tendency, not a law [R, "Moss"] | Years | Drought browns it; wet darkens and greens it within minutes [M] |
| **Lichens** | Round pale crusts on open faces that have not moved | 0.3 to 0.9 mm a year, after a delay on a fresh face [R, "Lichenometry"] | Centuries | Nothing in a game's time |
| **Water down a trunk** | A dark wet streak to the foot, and wetter ground there | In tropical rain it cuts small gullies at the base [R, "Stemflow"] | Each rain | Dries last |
| **Snow at a foot** | Less under a crown, loose and hollow round the trunk; melted back from dark trunks and stones in the sun | Wells to 6 m in deep snow country [R, "Tree well"] | Each fall | The thaw, from the trunk outward |
| **Leaves and litter** | Gathered against the windward foot of whatever stops them [M] | A hand deep | Autumn, wind | Rot, the next wind |
| **A flood** | A line of silt and drift at the highest water, on everything alike | The flood's height | A flood | Rain, over months [M] |
| **Rust and green** | Iron rusts orange to red and stains what is below it; copper and bronze go green; a steel made to rust settles in about six months and still stains the ground under it [R, "Patina", "Weathering steel"] | Streaks straight down | Months to years | Never |

**The gate's metal.** In the show the gates are of naquadah and are found after thousands of years buried in sand, frozen in ice or sunk in water, unrusted
and unpitted, dusty at most [M: the page read gave only the props, steel and fibreglass, 6.7 m across]. So the lore and the approved look agree: **dirt lies
on the gate and never eats it.** No rust, no green, no stain run from it onto its ground.

**Trees**: a trunk widens into its roots and the ground rises a little to meet it; under a dense crown the ground is bare or littered; moss sits at the
foot on the damp side; the trunk's lowest half metre is the dirtiest thing in a wood, splashed by every rain [M].

## Prints, and what a crossing leaves

| Ground and state | A boot's print | It fills or fades | A jumper landed |
|---|---|---|---|
| **Mud** | Deep, to a boot's sole and more, with a raised rim; shining | Fills with water when soaked; sets as it dries; kept until the next long rain | Its feet pressed in; mud thrown out |
| **Damp sand** | Sharp, a centimetre | Hours: the wind, the next tide | Sharp marks |
| **Dry sand, dust** | A soft dent whose edges slump; in dust a faint sharp one | Hours of wind; the first rain | Dust blown out in a ring, the ground swept bare under it |
| **Snow** | As deep as the snow, to the boot's height; blue in its shade | The next fall; within hours in a wind that drifts | Snow blown out, a melted patch |
| **Frost** | A dark print where the white is crushed | Until the sun takes all of it | The same |
| **Grass** | Pressed, paler | Minutes to hours (the one mark the game means to keep already) | Flattened |
| **Litter, humus** | Faint | Days | Blown clear |
| **Rock, gravel, scree, ice** | None; a wet boot leaves a dark print on dry rock for a minute | | None |

All [M]: no page read gave depths or times. **On the walker and the ship**: mud to the ankle in mud, dust to the knee in dust, wet to where the grass
reached; it dries pale and wears off in a few hundred steps on clean ground. **At a step**: a puff on dry dust and sand, a splash in standing water, a spray
of snow; nothing on firm damp ground.

## The design: one rule for every thing

**A thing says what it is. The ground and the weather say what lies on it.** The same piece of rule draws the gate's foot, a rock's, a trunk's, the
jumper's feet and a boot, in place of three pieces today.

**What a thing says**, a card of its surface as short as a kind of ground's ([part 4](04-the-design.md), section 1):

| Surface | Takes damp (climbs, darkens) | Holds dust and splash | Life grows on it | Stains what is below |
|---|---|---|---|---|
| Stone | Yes | Much | Moss, lichens | No |
| Bark | Yes | Much | Moss, lichens | No |
| The gate's metal, the DHD's | No | Some, most in its hollows | As today: moss low, lichens, by its cover | **No** |
| The jumper's hull | No | Little | None: it moves | No |
| Cloth and skin (the walker) | Yes | Much, low down | None | No |
| Glass | No | A film; streaks when rained on | None | No |

with, where its model keeps them, how open each point is and how much of an edge; else only its height over its own foot.

**What lies on it**, each a share by height over the ground, by how the surface faces, by its hollows and by a side:

| Layer | From the ground and the place (always there) | From the weather (comes and goes) |
|---|---|---|
| **Its ground at its foot** | The ground's own colour **read under the thing**, from the rings, in place of one colour a thing: its kinds, its patches | Its wet, its snow, its frost, as the ground has them there |
| **Splash** | A band whose height follows the ground's kind (most over bare earth, mud and crust; none over litter, grass, gravel, rock) and the climate's rain | Fresh and dark after rain, drying pale |
| **Dust** | On what faces up and in hollows, by how dry and windy the climate is | Builds over dry days, gone with the first rain |
| **Damp, and its salt line** | Where the ground stays wet (a marsh, a seep); white at its top where the place is salt | Follows the water in the body of the ground |
| **Moss and lichens** | By the cover, as today, **and on the damp side**: away from the sun, by the place's half of the planet, and under what shades it | Moss darker and greener wet, browner in a drought |
| **What the wind heaps** | Sand, snow and litter gathered at the foot on the lee, in the ground's own paint (a thing is a small rise to [part 4](04-the-design.md), section 3's rule) | The side follows the wind of the last days; snow's follows each fall |

**On what moves**: the same layers, from the ground and its state where the thing is now, eased over a minute: boots muddy in mud, pale with dust in a
desert, the jumper's feet the colour of where it stands. Every player sees the same, with nothing kept.

**What can be worked out, and what cannot.** Everything above comes from the place, its climate and the shared weather: the same for every player, nothing
saved. **A print cannot**: it is where one player walked. It needs the picture of marks round each player that the owner placed with "things that last"
([better land, 12](../08-better-land.md)), and to be seen by a player who comes later it must be saved with the world. This plan gives that work what it
needs and builds none of it: each kind's card says how deep it takes a print dry and wet and how fast it heals; the ground's relief takes a dent from that
picture; and the dent cannot be deeper than the relief reaches (a decimetre), so knee-deep snow shows prints, never a trench.

## What it costs

| Piece | In a frame (a guess) | Memory | Dropped |
|---|---|---|---|
| One rule in place of three; a trunk's foot | Nothing more for the gate, the DHD and rocks; a read and a few sums on the lowest half metre of trunks near | None | |
| The ground read under the thing | One read on those same pixels: under 0.05 ms | None | |
| Sides, splash, damp, salt | Sums | None | |
| The weather's part | Within the ground's own wet (0.1 to 0.3 ms where wet): the amounts are read once for the ground and its things | None | |
| What the wind heaps at a foot | In the rings' paint: none in a frame | None | **First** |
| Puffs and splashes at a step | A few specks near the feet: under 0.05 ms | None | **Second** |
| Dirt on the walker and the ship | Sums on few pixels | None | **Third** |

## The owner's choice: how dirty the gate may get

Its approved look is the reference: the dirt is a layer over it, and its model and its colours are not changed.

- **As today**: its ground at its foot, moss, lichens, dust, by its cover, the same in every weather.
- **Recommended: as today, and alive, under a ceiling.** After rain its lowest half metre is dark and splashed, drying pale; after dry windy weeks it is
  dustier; snow lies against its lee foot and on its top; its foot is the colour of the patch it stands in. **Nothing from the ground above one metre**, but
  dust in its grooves and snow on its top; its chevrons, its glyphs' lights and the inside of its ring never dimmed.
- **More**: half buried in sand or snow on worlds that have them, as some of the show's were found. Not recommended as a rule: it hides the approved gate, and
  a wide mound at its foot is what the owner refused ("it shouldn't be that wide").

Two more, in [part 7](07-risks-measures-choices.md): whether sand and snow may lie in a low tail at a thing's lee foot, and that nothing of the Ancients' rusts.

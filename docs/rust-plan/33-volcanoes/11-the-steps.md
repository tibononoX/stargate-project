# Volcanoes, 11: the steps

Part of [volcanoes](../33-volcanoes.md). Marks as there. **A proposal: none is agreed, every one is not begun.** Hours and card costs are guesses [M]; a cost is "when it is in view", and nothing when it is not. Each step is looked at in an open copy before the next, and timed in a turn of its own where a figure is told.

**The order**: what a live volcano lacks most today is that nothing moves, so the record, smoke and moving lava come first: the first look after 20 to 30 hours, and the record needs nothing. The mountain's shape comes next, before the great column: every volcano has a shape and few a column.

| Step | What one sees | Hours | Card, a frame | Needs |
|---|---|---|---|---|
| **VO1** | **Eruptions in time**, and the news of them | 10 to 14 | Nothing | Nothing. It is weather 11b's AC2 |
| **VO2** | **Smoke, steam and glow** | 10 to 16 | 0.2 to 0.5 ms | VO1; the wind as it is |
| **VO3** | **Lava that moves** | 12 to 18 | 0.1 to 0.4 ms | VO1; VO2 for its fume |
| **VO4** | **A flow that comes** | 10 to 16 | The land's own making, a few pieces a minute | VO3 |
| **VO5** | **Fountains and bursts** | 10 to 16 | Under 0.3 ms | VO2 |
| **VO6** | **The mountain's own shape** | 12 to 20 | Nothing: made with the land | Nothing |
| **VO7** | **Its colours** | 6 to 10 | Next to nothing: paint where fire's is | VO6 |
| **VO8** | **The column and its umbrella** | 20 to 32 | 0.3 to 0.8 ms | VO2 |
| **VO9** | **Ash that falls and lies** | 10 to 16 | 0.1 to 0.3 ms | VO8; the wind of a past hour |
| **VO10** | **Lightning and the blast's ring** | 4 to 8 | Under 0.1 ms | VO8; weather 10 for the bolt itself |
| **VO11** | **Hot ash down the slopes, domes** | 8 to 14 | As VO8's | VO8 |
| **VO12** | **After** | 8 to 12 | Nothing | VO1, VO4, VO9; the rivers' RW7 |
| **VO13** | **Other airs, ice and sea** | 10 to 16 | As VO2 to VO8 | VO8 |
| **VO14** | **What is heard** | 6 to 10 | None | VO5; the sound's own steps. May go beside VO8 on |
| **VO15** | **What the weather takes** | 3 to 6 | None | VO1; 11b's AC3 to be read by it |
| **VO16** | **A world's past, by its seed** | 10 to 16 | Nothing | Nothing: may go at any time |
| **VO17** | **A world that is dying now** | 12 to 20 | As VO4, VO5 and VO9 | VO1, VO4, VO5, VO9, VO16; 11b's AC3 for its air |

**161 to 260 hours** [sum]. The first two, 20 to 30 hours, give every live volcano its smoke, its glow and its time; the first five, 52 to 80, all that the common eruptions show.

## VO1. Eruptions in time, and the news of them

[Part 9](09-how-we-build.md), 1; [part 13](13-as-it-happens.md), 1 and 3. `world/src/map/eruptions.rs` new; `world/src/map/fire.rs` (`flow_of`, `Drawn::erupts` read it); `world/src/tiles/sights.rs` and `desk/src/hud_sights.rs` (a sight says what it does now); `desk/src/booked.rs` (the book's icon); an order to set one off in a driven copy.

- **Its first act**: the count over the address book's 183 worlds (which have live volcanoes, how many, strong eruptions a year), written into part 13 in the place of its guess.
- **Done when**: its tests pass (the same answer twice and by two machines' sums; a world's eruptions a year within a third of the rule's; strong ones as rare as the table's; every world whose calendar gives one has a volcano to take it); on world 3000 one finds by the glass a volcano that erupts today and was quiet a month ago; the address book marks the worlds where a column stands now; a lake of lava comes and goes with its eruption.

## VO2. Smoke, steam and glow

[Part 9](09-how-we-build.md), 2, the wisps. `world/src/patch/plumes.rs`, `draw/src/plumes.rs`, `desk/src/erupting.rs`, new.

- A white plume over every live crater that smokes, bent by the wind and thinning; wisps from vents on its walls; steam over each hot pool; a geyser's column on its beat (one field of springs in two); steam where rain falls on rock still hot. By night the plume red from below over a lake or an open vent. None under 0.03 bar; less, and whiter, in dry air.
- **Done when**: looked at from the rim, 1 km and 30 km, at noon, dusk and night; the plume leans the way the grass does; two copies show the same puffs; timed at a springs' field with the view full of steam.

## VO3. Lava that moves

It rests on [the lava plain](../20-the-ground/21-lava-plain.md), its parts 1 and 8 ("Lanes, not shear"), and says none of it again. The channel, its banks and the cold forms are built ([part 1](01-what-we-have.md)); what lies still stays where it is painted. `world/rules/made/fire.wgsl` (`fireAt`'s `along` and `off`, `lavaChannel_`), `made/firePaint.wgsl` (`platesAt`, `crustAt_`, `meltGlows_`), `world/src/patch/fires.rs` (each flow's speed and age in its numbers), `desk/src/lava_light.rs`; new, `draw/src/molten.rs` and its shader: **a layer drawn each frame over the kept ground, on molten ground alone**.

- The channel's stream rides down by the time a parcel left the vent, with no reset: its middle one raft, two or three lanes a side, torn bright lines between; plates that part and join; less crust the faster it goes; the glow by the heat's one table, so that day shows little red and night much. Its level pulses and spills a thin sheet on its banks. A lake: its skin drifts one way, tears at one edge and founders at the other. A skylight alight on a tube's line. Toes along a smooth flow's edge, in clusters that drift: out, bright, silver, grey within a minute or two. Red in the gaps of a rough front, at dusk and by night. Fume over the open channel, by VO2.
- **For its builder to read first**: whether molten ground is painted into the near ground's kept tiles today, and so what must come out of them into the layer. I read the pages' text, not that code.
- **Done when**: from a bank 20 m off, by day, at dusk and by night, the stream goes down at the rule's speed; crust rides with the glow under it; nothing pulses, resets, curls or marbles; the lake's skin drifts and founders; two copies show the same plates at the same moment; timed with a channel filling the view.

## VO4. A flow that comes

[Part 13](13-as-it-happens.md), 2. `eruptions.rs` (`reach`), `fire.rs` (`Flow`), `fire.wgsl` (`fireAt` cut at its reach), VO3's layer (the front as a thing), the land's lists (`Scene::land`'s `making`, within `desk/src/allowed.rs`), the walker's and a parked ship's ground.

- A new flow lengthens by the hours from its eruption's start: its front a wall of clinker with blocks rolling down it, or a fringe of toes; the land made again under it in steps of 20 m; trees burning as it reaches them; from afar and from orbit a tongue that grows.
- **Done when**: a rough front watched ten minutes from 50 m, and a day of it at 300 times the pace: no jump in the land, its paint or its trees; a walker left in its way ends standing on the flow, a parked ship too; two copies show the front at the same place.

## VO5. Fountains and bursts

[Part 3](03-eruptions.md); [part 9](09-how-we-build.md), the sparks.

- A fountain in episodes, 50 to 600 m, its clots falling in a curtain downwind, its dark cloud over it; bursts every few minutes throwing clots tens to hundreds of metres; a red scatter where they land; their light on the land and on one's ship; heights by the world's pull.
- **Done when**: by night from 1 km every clot draws its arc and lands where the next player sees it land; the fountain's height and a clot's time in the air are the rule's; timed with a fountain filling the view.

## VO6. The mountain's own shape

[Part 2](02-the-mountain.md). In `world/src/map/volcanoes.rs` (`Volcano`: what it draws of itself from its number; `rise`, `rough`) and the land's rules that read them (`world/rules/tile*.wgsl`, `craters.wgsl`), with the rivers' `world/src/tiles/cones.rs` told the same.

- A steep cone: a rim higher on one side and notched; in one of four, a horseshoe scar with hummocks below; in one of three, a younger cone inside an older ruin. A shield: its pit with stepped sides, one to three rows of small cones down it. A caldera: cliffs, and a cone or a dome on its floor in half. A cinder cone: straight sides at 30 to 33 degrees, broken open by its flow in one of three. A dome in some craters. Fissures as rows of low cones.
- **Done when**: from 30 km no two cones of a world look turned copies (a sheet of twelve); from the rim one sees a floor, an inner crater or dome and stepped walls; rivers still run down them with no wall or pit (the tests of ticket 214); every world's land moves, its stored copies made again and the commit says so.

## VO7. Its colours

[Part 2](02-the-mountain.md), "Its colours". In `world/rules/made/firePaint.wgsl`, by how near a vent a place is and how old the rock.

- Red-brown on a cinder cone's top; bleached and rust ground with yellow at the vents of a live crater; level beds of dark lava and paler ash in a crater's walls; ash grey on the upper slopes of one that erupted lately; snow dirtied by ash.
- **Done when**: a live crater, a cinder cone and a caldera's wall each looked at from the rim and from 1 km, in sun; no band follows a noise's level; none of it on a world with no air or no water, where rust and bleaching need them.

## VO8. The column and its umbrella

[Parts 4](04-the-column-and-other-airs.md), [5](05-what-is-seen.md), [9](09-how-we-build.md). **Begins with a day's trial**: one column 12 km high on world 3000, set off by order, looked at from 30 km; part 9 says what stops it.

- A blast's cloud that boils up and drifts; a standing column to its height by its strength and the air, leaning in the wind; its umbrella spreading as the time to the power two thirds; a white cap on its top in damp air; grey-black thinning to cream; lit by the sun, in its own shade, pink-topped at dusk, red-footed by night; its shadow across the land; from orbit a disc with a boiling middle.
- **Done when**: looked at from the rim, 1 km, 30 km, 200 km in the air and from orbit, by day, dusk and night; its top is the rule's height; flying round it shows no flat card and no seam where it thins; timed from 30 km and from under it.

## VO9. Ash that falls and lies

[Part 6](06-after.md); [part 13](13-as-it-happens.md), 2. `world/src/map/lava.rs` and `fire.wgsl` (the ash's field, in place of `PLUME`'s one drawn wind), the wisps (streaks).

- Slanting grey streaks under the plume; the day dimmed beneath; ash on the land in a lobe down the wind each eruption had, deepening by the hour, thinning by distance, with its far swell; grey grass, buried low plants and dead standing trees by its thickness; grey on snow.
- **Done when**: the lobe lies where that week's wind blew, for two eruptions of one volcano with different winds; thickness at 16, 100 and 500 km within a factor of three of 1980's for a like eruption; standing under a fall for an hour shows no jump; two players see the same field.

## VO10. Lightning and the blast's ring

- Flashes inside a column over 4 km, more with its height and above where it freezes, by the weather's own turns (`world/src/weather/flashes.rs`); the column lit from within; sparks at the vent in a fast blast. A ring of mist racing out from a blast in damp air.
- **Done when**: by night from 30 km the column shows whole in each flash; no part of the view flashes more than the weather's own frame test allows; the ring reaches one as its boom does (with VO14).

## VO11. Hot ash down the slopes, domes

- A dome growing in a crater by its days; from a column that falls back or a dome that breaks, a cloud running down a valley at 30 to 100 m a second for some kilometres, boiling at its front, a second cloud rising along its way, red inside by night; a pale fan left in the valley, the trees there flat or dead.
- **Done when**: watched from a ridge 5 km off by day and by night; it keeps to the valley the land gives it; no gate stands in any such valley (a test).

## VO12. After

Years here are life's own ([part 13](13-as-it-happens.md), 1): they are met from place to place, and watched only in a development copy.

- A new flow's rock cooling by its true age, steaming in rain for years; the crater's lake back within months of the end, sour-coloured, clear in ten years (RW7's lake by the record); plants back by `returnYears` from each eruption's own date; rivers grey below fresh ash, told to [the water's plan](../28-water.md).
- **Done when**: one volcano looked at one day, one year, ten and a hundred years after an eruption set by order: each differs as part 6 says.

## VO13. Other airs, ice and sea

- Thick air: low wide columns, most falling back; flat domes. Thin air: tall thin ones. Next to none: a dome of spray with its ring on the ground, and a plume where a flow's front meets frost. Under ice: a sunken bowl, then steam and black jets through it. In shallow sea: black cock's-tail jets through white steam, stained water, rafts of pumice.
- **Done when**: one world of each kind looked at from 30 km and from orbit; heights by part 4's rule.

## VO14. What is heard

[Part 8](08-the-sound.md), with Game - Sound.

- **Done when**: a burst is heard late by its distance; none without air but through the body; levels by part 8's figures.

## VO15. What the weather takes

[Part 10](10-the-line-with-the-weather.md): `eruptions::given`, the list of glows, the ash's field as loose dust.

- **Done when**: 11b's AC3 can be built from that list with nothing else asked of this plan.

## VO16. A world's past, by its seed

[Part 14](14-worlds-that-die.md), "How it is seeded". Asked for by the owner. `rules/src/environment/past.rs` new (`past_of`); read by `seeded_planet`'s callers, `limits::livable`, the climate's map and the plants' kinds; the plateaus of lava steps in `world/src/map` (stream 2008).

- **Its first act**: the shares counted over 100,000 seeds and over the 183 worlds, written into part 14 in the place of its guess.
- **Done when**: a healing, a broken and a long dead world, each walked and seen from orbit, tell what happened with no word said; no world without a past has changed by a bit, but for its old plateaus; Tollan's air keeps its oxygen.

## VO17. A world that is dying now

[Part 14](14-worlds-that-die.md), "A world that is dying now".

- **Done when**: a spell set by order is watched from its first fountains to its first dark day; the poison's edge is found by the hand scanner where the rule puts it; one goes in by the gate and out again; two copies at the same moment tell the same.

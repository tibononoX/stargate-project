# The suns: the steps, the risks, what to measure first

Part of [19, the suns](../19-the-suns.md). The design each step builds: [part 02](02-the-design.md). Steps 1 to 3 are done; the others are in hand, one after the other. The hours are
guesses of mine, marked so; the plan's pace so far says how to read them ([below](#the-hours)).

## The cut

The overview has five step names: from a planet; in space; from close; each kind of star, and two suns; before and after, for the owner's yes.
**They are kept, with one added before them and two changed in order**:

- **Added first: one description of a sun.** Every later step draws from it, and it mends the star map's second look by itself. It changes
  nothing a player sees but the map's colours.
- **"Each kind of star, and two suns" before "from close".** From close is the dearest step and the one fewest players will see: most suns are
  met from the ground. Last before the owner's look, it is the one to put off if the time is short, and nothing waits on it.

## To measure first

**Measured on 2026-12-24** by World - Suns, before step 2 as this page asked; what each decides is beside it. The counts are over the first 6,000 seeds' gate worlds, from the
rules alone; the card is the owner's.

| What | Found | What it decides |
|---|---|---|
| **How wide the suns are** | Over 1°: 31 % of worlds; over 2°: 10 %; over 3°: 3 %; over 10°: 1.3 %, all brown dwarfs (their middle 9.6°, the widest 30°). Red dwarfs' middle 1.7°, K 0.8°, G 0.54°, giants 0.9°. Over 16 pixels wide: 36 % on a screen of 1,080 lines, 52 % on 1,440. Under one pixel: 3.6 % | The 16 pixels are kept: **a face is worth drawing, half the worlds have a sun wide enough to show one**. Under a pixel a sun is a point with all its light, for O, B, Wolf-Rayet and neutron stars |
| **Gate worlds with a dark sun, and the light they are told** | **3.8 %**: brown dwarfs 2.7 %, pulsars 0.9 %, magnetars 0.2 %. All are told daylight, 0.2 to 1.7 of the Earth's. An eye would get some 3 lux under a brown dwarf (dusk; the warmest of them 8,000 lux), 20 under a pulsar (a lit street at night), 0.03 under a magnetar (a tenth of the full Moon's). A neutron star or a hole with no disc never lights a gate's world: the rules put the planet round its other sun | Choice 3's dusk is for one world in 26, and is the pulsars' too. It is **one number a star** (`eye_share`), no drawing. Told apart from it, not dark but dimmer: Wolf-Rayet stars' worlds (1 % of our light), O stars' (6 %), red dwarfs' (22 %), which the eye opens to |
| **The disc's brightness against the floats' ceiling** (60,000), at noon, the eye open for it | The Sun's twin **44,000: just under**. Under it: K 28,000, giants 11,000, a hole's disc 14,000, red dwarfs 3,800, brown dwarfs 270. Over it: F 110,000, white dwarfs 93,000 (the hot small ones 2 million), A 250,000, B 1.4 million, **O 1.7 million**, neutron stars and Wolf-Rayet 1.3 to 2.4 million. With each star's own share for the eye the figures stay within 3 %: the eye opens as much as the light falls | **Suns cooler than ours sit in the picture whole; from F up a disc keeps its own glare.** The bloom sees a red dwarf's true amount, and a tenth or less of a hot star's: `glareAt` stays theirs |
| **Two suns** (counted with the rest) | Two light the days of 19 % of worlds. The lesser gives over a hundredth of the light in half of them, over a tenth in a third: **6 % of all worlds**; over a third of it in 2.5 % | The second shadow, asked for past a tenth, is for 6 % of worlds |
| **Flares** (counted with the rest, over a year of life) | A red dwarf's world sees ten that add a tenth to its light, five that double it, two of ten times, each over in under an hour; under suns like ours one or two, nearly all of a small cool companion. They are the aurora's own storms, which the rules draw one at most in a week of life | **A player would hardly ever meet one: a moment in two thousand, under a red dwarf.** So, in step 2, red dwarfs have their small ones too, by the day as they truly do, from a stream of their own and with no storm after them (the owner's yes, 2026-12-24; [the rule](05-flares-and-ovals.md)). Needed there in any case: an order that shows a great one in a driven copy |
| **A second sun's shadow picture**: what the first one's costs the card each time it is drawn, near and far, in ms (world 3000 by day, 2,560 by 1,440, alone on the card) | Dunes 0.02 and 0.01; a snowy valley 0.03 and 0.01; a thin snowy wood 2.1 and 0.4 on foot, 1.4 and 0.4 from 90 m over it; the wood by the gate 4.6 and 1.4; **the jungle 9.9 and 1.7**. In play the near one is drawn again only every 3 m or so on foot, 9 m in flight, or as the light has turned 1/12,000 of a turn. Not measured: what reading a second one adds to each pixel | **A second sun can have its own** (choice of step 4): nothing in the open, and in the woods paid now and then. Two rules with it: never drawn in the frame that draws the first's, and none in the jungle, where a frame is over its time already (47 a second) and little of a second sun reaches the ground |
| **The sky's pass with a face over the whole view** (2,560 by 1,440; looking up by the gate of world 3000, the sky half of the view; a trial's face, not a look: spots, rings, edge, a flare, cells of two sizes, each with two lives) | 0.44 ms as it is. With the face **2.67**; without its cells 0.71. So over a whole view some 4.6 ms, 0.55 without cells | **From a planet a face costs nothing that counts**: a disc 10° wide is a hundredth of the view, 0.05 ms. From close (step 5) the cells are the whole of the cost: one size at a time by how far one is, and eight neighbours looked at in place of 27 |
| **Whether a jumper can reach or pass through a sun today** (flown once, from world 3000's gate, in an open copy) | **It gets to it, and never through it.** Some five minutes after leaving the air it is one radius from the surface, 29° of the view each side of the middle; it comes no nearer than its drive allows, which falls with the distance, so touching it takes ten minutes more (reckoned, not flown); there the rules stop it 3 m over it, as at a planet (`sim::drive::kept_out`). Seen: a flat white disc with a hard edge, the view round it grey with glare | Step 5 has its approach already, slow enough to look. Inside a sun need never be drawn. The flat disc and the grey veil are what steps 3 and 5 replace; heat and harm stay out |

## The steps

Each is behind the new light's switch; each ends with the tests held to today's answers still passing with the switch off.

| Step | What is built | Done when | A player sees | Hours (a guess) |
|---|---|---|---|---|
| **1. One description of a sun**. **Done**, 2026-12-24 | The face in `rules`: colour by the table, the eye's share of the light, the edge, spots, cells, bands, corona, a flare at a moment, a dead star's; the star map reads it | The tables of 17.1 and 17.2 are met within a few percent in tests; a flare's light and the aurora's storm come from one clock; the map draws from it; the galaxy's map as true (the owner, 2026-12-24) | The star map's stars in their true colours, and the galaxy's | 3 to 5 |
| **2. From a planet**. **Done**, 2026-12-25 | The disc by its face: its own edge, its colour and amount; the face on wide discs; the corona and the pink edge when the disc is hidden; streaks in the glare, with their slider; `falls` looping over the suns with each one's amount for the eye; the eye's white; red dwarfs' daily flares | An eclipse shows a corona; a red dwarf's world shows spots on its sun at dusk and is a little dimmer than ours; nothing changes on a world like the Earth but the streaks; a flare is seen in the light and on the disc; dawn and dusk hold on six worlds pictured | Suns that differ from world to world | 7 to 12 |
| **3. In space**. **Done**, 2026-12-25 | The point that becomes a disc with no step; the corona behind a planet's edge; the streaks out there; the metering kept | A flight from a world to its sun's side shows no jump in the sun's size or light; the corona rises before the disc at an orbit's dawn | A sun that reads as blinding without washing the view | 3 to 5 |
| **4. Each kind of star, and two suns**. **Done**, 2026-12-25 | The kinds' own looks from far and from their worlds: the hot stars' point and edge, their oval on the star map and in space, giants' cells, a brown dwarf's ember and bands, a white dwarf, a neutron star's point, **a black hole's disc** edge on and face on; the dusk of dark suns; a second sun's shadows if the measure allows, coloured by themselves | One world of each kind pictured at noon and at dusk beside today's; Chulak and P9Q-281 with two shadows or the reason they have one; P3W-451 as the owner chose | Every kind of sun its own sight; the show's worlds theirs | 8 to 14 |
| **5. From close**. **Done**, 2026-12-25 (its frame's time from close still to be measured) | The ball within some tens of radii: cells, spots, the fringe, arches, a flare's flash; a black hole's shadow and bent stars from near, by a table of our own making | A flight to within three radii of a G star, a red dwarf, a giant and a hole, each pictured; the frame's time there under the budget | A sun one can fly to and look at | 8 to 14 |
| **6. Before and after, for the owner's yes** | Pairs of pictures, switch off and on: six worlds at noon and dusk, an eclipse, two suns, each kind, space, from close; the two or three numbers left to the owner's eye set with them (the eye's white, the streaks, the glass) | The owner has looked and said yes, or what to change | The switch turned on | 2 to 3 |

**In all 31 to 53 hours**, where the overview has 8 to 20 for the phase. Without "from close": 23 to 39.

### Step 2, done

**Begun on 2026-12-25** (the owner: "Start step 2"), the new light's L2a to L3a being in the game. Its pieces: each sun's light and face told to the sky; the disc by its own edge,
colour and spots; the corona and the pink edge at an eclipse; the glare's rays and their slider; the eye's white; the daily flares and the great ones' figure, with an order that
shows one in a driven copy. **Last, each of two suns lighting the land from its own side**, once the new light's files had settled. The dark suns' worlds (brown dwarfs, neutron stars, black holes) keep today's day till step 4, by one named line.

**Built, and seen** (2026-12-25, in seventeen views of eleven worlds, `rust/tools/today/suns.views`, and in an open copy): all of it. How it is made:
[the suns in a sky](../../../rust/docs/systems/the-suns-in-a-sky.md). **Found by looking**, each now a rule of that page:

- **A wide red sun drowned in the air's glow**: its red taken for white, the air round it was as white as the disc, and there was no edge and no spot. The dark glass holds the glow and the
  sunbeams too, not the disc and its glare alone.
- **An eclipse had a black land under a dusky sky**, a glow round a sun that was hidden, a white sun shining through the moon, a grey moon. What is left of its light is now one figure, the same
  for the sky and the land, from all round; the glare is the corona's alone.
- **A giant's crescent blazed** once the sun was behind it, the eye being open for the dusk: it is held, each colour by itself.
- **The rays cost 0.017 ms** on a world like the Earth at 2560 × 1440, 0.026 under a wide red sun: far under the 0.1 they were to be cut at, so they stay.
- **Our air lifts a sun, and did not lift what stands before it**: low in the sky a hidden sun showed over its moon. The sun is hidden where it is, not where it is seen.

**The suns' own switch** (agreed with the new light's session, 2026-12-25): they are told in a block of their own, `suns_`; all noughts, they are drawn as they were. The new light being the only one
since that day, they are off till the owner's own yes to them: `--new-suns`, or the key Insert in a development build, shows them.

**How each sun lights the land from its side** (built on 2026-12-25): what a second sun gives stays in the sky's light, as it falls on level ground (`land_light`), and a place that faces `n` is given
the difference, `light × (max(dot(n, to), 0) × open − max(to.y, 0))`: no sum is made twice, and nothing changes under one sun (`draw/shaders/falls/suns.wgsl`, told by `suns_`). Under a tenth of the light it casts no
shadow, under three thousandths it is not told apart at all, nearer than 3° the two are one light. **Its shadows** are a third map of what stands, drawn at a beat neither of the first's is, and none where the trees
round the eye are too many (`Forest::crowded`), as measured. Seen on world 182: the gate, the DHD and the walker each with two shadows, darker where they cross. **Chulak's second sun gives 0.2 % of the light: it is seen in the
sky and casts nothing**, which is its reason. *Found by building*: the far strewn things had thirteen blocks of numbers in a program where a card promises twelve a stage, and the game stopped as it opened; two
blocks are now given to the one stage that reads them, and a test counts them for every program (`a_program_has_room_for_its_blocks`).

### Step 3, done

**Built, and seen** (2026-12-25, in open copies: worlds 3000 and 182 from 1,000 km, and a flight from 3000 to within 5,000,000 km of its sun): the planet hides its own sun from an eye in orbit, by degrees from 100 km
to 200 km up (`Hour::hides`), so its glow and its corona rise first and its disc after; nearer the sun its disc widens with no step, is held by the dark glass, and its glare widens with no grey veil. **Found by looking**:

- **A sun flown away from grew brighter by half as it became a point**: its soft edge and its dark rim gave more light than it has. All its light is kept at every width, within a hundredth (`desk/tests/suns.rs` asks the card).
- **Its disc stood a sun's width above its glare from orbit**: the air's bending was told the same at every height, and lifted the disc alone. It goes with the air left over the eye, and lifts both.
- **A dark gap in the planet's glow over a sun still hidden**, and **a red spot under a half-risen one**: a hidden sun leaves nothing out of the glow, and the glare's middle and colour are those of the part that is seen.

### Step 4, done

**Built, and seen** (2026-12-25, in open copies, some twenty worlds): each kind of star has its own face in the sky, by two tones of its own light (`world/src/sky/looks.rs`, `draw/shaders/kinds.wgsl`), and the star map's is the same one:
a giant's great cells (world 254), a brown dwarf's bands (397, 410), the oval of a fast hot star (253, on the map; its world is too far to see it), a black hole's disc by its face (271) and by its edge (1043). P3W-451 has the
show's hole, 26 degrees wide over a black sky. **The dark suns' dusk**: under a cool brown dwarf the noon is a deep red dusk with the stars out; under a magnetar a grey one, by one piercing point; under the coldest dwarfs (Y) there is
no light at all, and it is night always. The warmest brown dwarfs (147, 410) give as much light as a cloudy day here, so their day is bright, all in orange. **Found by looking, or by the card's test**:

- **A hole's disc by its edge was a round red ball**: its swollen middle reached past its rim. It ends at 0.15 of its radius.
- **A tone with none of a colour gave no number** on the card (a cool star has no blue at all).
- **At midnight the sun's glare shone red through the ground**: its colour was told by the part of it over the edge, and none was over.

**What step 5 starts from**: `SunTold` has a place for a fourth thing a sun is told from close; `onSun_` meets its ball or its oval at any distance; a hole's true size is its mass (2.95 km a solar mass), and its disc's is the rules'
(`h.sun_radius × h.sun_far`), some tens of thousands of times as wide.

### Step 5, done

**Built, and seen** (2026-12-25, in open copies: a G star, a red dwarf, a giant, an oval star, a cool brown dwarf, two holes, each flown to): `draw/shaders/close.wgsl`, told by `SunTold::close` (`world/src/sky/faces.rs`). A sun's ground boils, its edge is pink, arches
stand over its spots, a flare lights one of its own; a black hole's disc is seen over and under it, and the stars run round its shadow. A driven copy goes there by `near 3` (so many of the sun's radii from its middle). **Not by a table, as planned**: a look's path is
followed on the card (below). **Found by looking**:

- **Cells laid on the ball itself stood in rows, with seams**: the ball is cut out of a room of cells instead. The eight cells about a point in place of twenty-seven, tried for the time, were a part of that; the twenty-seven are back.
- **A hole's disc was yellow, then green, between its white middle and its orange rim**: a coal's light has no blue at all by the sums, and a colour gone through evenly toward none loses its blue first. It goes by one over its warmth now.
- **A sun held under the white by the eye's habit had no face from near**: its glass is darker there, and the eye takes a third of the white it does on a world.
- **A hole's line seen from its world was a round point** at 1,600 pixels a view: it is a point only once under some three pixels wide.

**The hole's light, better and at no more cost** (asked for by the owner while this step was in hand, 2026-12-25: "Have the black hole bend light in a better, more realistic way (with out costing too much resources)"): one path for every hole, `draw/shaders/bent.wgsl`, near one, in
P3W-451's sky and on the star map. Light past a hole stays in one plane, so its path is one number by its angle round the hole: a pendulum's swing, exact in one turn, the hole's pull laid on between the turns. Sixteen turns take it half round, a fifth of the sums the 80 steps took, and it is off by less
than a thousandth where that was off by up to four hundredths. What one gains: the disc's far side seen over the hole and once more under it, on P3W-451 and on the map too; the ring in which light went round, whole, no longer in dashes; the stars bent from as far as it shows (four million of the hole's radii),
not from four thousand; the side that comes bluer, the side that goes redder, not brighter and dimmer alone.

### Step 5b, P3W-451 as in the episode (done, 2026-12-25)

The owner, 2026-12-25, with a clip of the opening of "A Matter of Time" (kept: `clips/p3w-451-opening.mkv` and eight frames, tag "P3W-451: the black hole"): "P3W-451's black hole isn't the main star, refer to this video (not super realistic and old CGI)"; "read the transcript of that
episode to understand more about the blackhole and make it more lore accurate in the game"; "It's one of the stars from the binary system that collapsed into a black hole"; "you can find a new seed for P3W-451 to make it lore accurate if needed".

- **What the episode tells** (its transcript, read whole, and the clip): a binary; one of its two suns has just collapsed. The other still shines, yellow, and is the world's day; its gas is drawn off one side in a cone, then in a long thin stream, orange, then pink, then violet, clumped, into the hole, a small
  tilted knot of violet-white threads; broken rocks drift between them. The world has air (a blue rim, long white clouds) and sand, one moon or planet over it, the hole's spiral wide in its hazy day sky (the probe's picture). Its life has just died out. It is being drawn in, time runs slow there.
- **What was wrong**: the hole was the world's sun; the world an airless rock.
- **What is built**: a new seed, 1700597646 (a yellow sun of 5,830 K with a dead companion, a breathable desert of dunes, one moon; the 2D game keeps its own); nothing alive there; the companion near, going round with the world, so that it always stands 64 degrees east of the sun: with it by day, alone in the evening sky; its disc's long side toward the sun, the
  stream between them across the sky; a violet light of its own by night. Out of the air both are drawn six times as bright, the eye being held to the sun beside them (`SHOWN_OUT`, a liberty). On the star map the same. The gate's pull and the slowed time stay the scenario's (docs/backlog/01-before-the-cutover.md).
- **Its gate strands whoever comes** (the owner, 2026-12-25: "once you reach the planet, the gate force closes instantly and whenever you try to dial it again, it opens and closes almost instantly too (like 1.5sec stays open then the gate closes) ... make it not actually dial any other
  gate, it should basically let you stranded on the planet"): one fact of a planet, `PlanetInfo::leads_nowhere` (`rules/src/address.rs`), which the gate's engine keeps to (`rules/src/gate/run.rs`): it locks on any address there is, the gate there never hears of it, it opens for
  `TIMINGS.nowhere_max` and shuts, and takes nobody. The wormhole one came by shuts as soon as one has stepped out of it (`Dialled::shuts_behind`). The way out is a ship.

**What step 6 starts from**: the pairs are taken in one open copy, the key Insert between the two looks (it changes them at once); the numbers left to the owner's eye are `WHITENS`, `RAYS`, `HELD` (`world/src/sky/faces.rs`).

### What step 1 left, and what step 2 needs

**Built** (2026-12-24; [a sun's face](../../../rust/docs/systems/a-suns-face.md)): `rules::face`: `face_of(star, seed, now)` gives a `Face`; `Flares::of(system, seed)`, `at(now)`, `with_flare`;
`rules::light::star_light`: `eye_share`, `surface`, the two colours. The map's `star_look` reads it. **Not in it**: the hot fast stars' oval, step 4's. **The galaxy's map
too** (the owner, 2026-12-24: "Make sure the colors are accurate in the galaxy map too"): each system's mark is all its suns' light together, no longer white in its middle; the 42,000
stars, the next ones and the far stars behind a system have the colour their heat gives; the glow is old stars' light in the middle (4,300 K) and up to 7,000 K along the arms, whose blue was
one no star has; its dust is brown; young clusters are pink by hydrogen's own light ([the galaxy's own colour](../../render-tricks/09-what-a-sun-looks-like.md#177-the-galaxys-own-colour)). **Settled while building**: a black hole's disc is 1,800 K at its rim (3,000 K made it a grey one); only the star whose wind the planet feels the most flares, since the
rules time no other's storms; a flash comes before its storm begins by the time its wind takes, a day of life an AU for the strongest, some two for the least; a flare lasts minutes of life, over
within an hour and a half (the rules' clock runs its worlds sixty times as fast: what is of life is written so). On the map alone, a giant is redder and a little darker between its cells, or they would not
show on its true pale colour; the edge's darkening is shown by less than half, or a white star is a grey ball; a brown dwarf is darker the cooler it is, never under a half.

**Step 2, place by place** (the lines as they were on 2026-12-24):

| What | Where | What changes |
|---|---|---|
| Each sun's face at an hour | `world/src/sky/mod.rs` `Sky::new` (186 to 190: `star`, `star_color`); `sky/hour.rs` `Sun`, `SunOther`, `sun_tint` (161), `discs`, `seen_from_space` | The `Star` itself kept beside its light, its `Face` made again now and then, `Flares` made once and asked each beat |
| Its light for an eye | The same `star`, times `eye_share`; `rules/src/light/atmosphere.rs` `sky_exposure` through `noon_sky`, which must be told the same light or the eye opens for another; `sky/eye.rs` `metered` follows by itself | Behind the switch: every number held to today's (`sky_hours`, `skies`) is this one's |
| The disc | `draw/shaders/made/pass_sky.wgsl` 297 to 330: the Sun's edge is written in it twice (0.397, 0.503, 0.652) | Read from the block: a new number a sun beside `u_sunsLight` (`world/rules/made/blocks.wgsl`, written by `given.rs` `give_suns`): its edge's three powers and how soft |
| The face on it | The same lines, past 16 pixels | A function of its own, the ball's place from `off` and the way round; its spots and cells from `Face::own`, by a scatter, never a noise |
| The corona | The same pass: `beyond` before `glareAt`; what hides the disc is told as one share only (`Hour::eclipsed`, `Glare`'s way) | The hiding body's way and width told too (`hour.rs` `discs` has them in `covers` and drops them), so that the corona is cut by the true edge |
| The glare's streaks | `world/rules/made/sky.wgsl` `glareAt`, and `draw/shaders/pass/shafts.wgsl` | In `tone`, once the new light has it (L2a) |
| Each sun from its side | `sky/light.rs` `land_light` keeps one way and spreads the rest over the sky | `falls` (L3a) loops; `LandLight` holds one light a sun |
| The eye's white | The new light's three numbers before the curve (L2a) | Set from the light's colour, part of the way (choice 2) |
| The daily flares, and the great ones' figure | `rules/src/face.rs`: a `SmallFlares` beside `Flares`; `ADDS`, 1.83 to 1.4; the metering told the steady light (`sky/eye.rs` `metered`) | [Part 05](05-flares-and-ovals.md): the rule, its table, its tests |

**It waited on the new light's L2a** (the floats and `tone`: the streaks, the eye's white), **L2d** (the ceiling) **and L3a** (`falls`: each sun from its side), all in the game since 2026-12-24.
The new light has no switch any more (`fr.u_light.x` is free); what the suns are told has a block of its own, `suns_`.

**Three pieces need nothing of it, and wait for it all the same** (the owner, 2026-12-24: "Wait for the light"): built before, each would be judged a second time once the new
light changes the tones. The first goes in with step 2, the two others with step 4:

- **The corona at an eclipse**: one sum in the sky's pass, drawn only while a sun is hidden, and the hiding body's way told to it. The sight of the plan's that a player gains most by.
- **The dark suns' dusk** (choice 3): one number a star, for one world in 26. The eye opens for it as at night, by what it does already.
- **A black hole's disc as a disc** in the sky, in place of a yellow sun: one world in 150, P3W-451 among them, with the show's hole for that one alone (choice 4).

### The hours

The first Rust plan's phases of look and feel took 92 % of the middle of their guess, its phases of rules 21 %
([the weather's check](../../rust-weather-plan/18-the-check-of-2026-12-23.md), 5). Read so, step 1 will be quicker than said and steps 2, 4 and 5
about as said. The overview's 8 to 20 hours fit "from a planet" and "in space" alone.

## The risks

| Risk | How likely | What then |
|---|---|---|
| **No room in a frame**: the plan's own budget is spent ([the new light](../15-the-new-light.md), "What was found", 6) | Sure, on the ground | Nothing of this plan may cost on a world like the Earth but the streaks (measured in step 2, cut if over 0.1 ms). A face is drawn on wide discs only; the second shadows wait for "Speed" if dear |
| **The face reads as marbled or noisy** | Middle | Cells from a scatter, discs, straight bands only; each look shown to the owner small first (step 6's pictures are taken as each step ends) |
| **Two looks of one star come back** | Middle | Step 1 first; a test that the map and the sky read the same face |
| **A red dwarf's flare is a flash that tires** | Middle | It lasts minutes, not frames; its strength under the comfort slider |
| **Dark suns' worlds are unplayable in their dusk** | Low: the eye opens as at night | Choice 3 has its other answer ready: one number |
| **A second sun's shadows double the shadows' cost** | High | Measured first; only past a share of the light; else put off |
| **The black hole from near costs a frame's worth** | Low: published at 1 to 6 ms on a card of 2015 ([18.2](../../render-tricks/10-how-suns-are-drawn.md)), and nothing else is drawn there | Step 5; the tables are small |
| **The new light is not done when this begins** | It is the phase before | Step 1 needs nothing of it and can start early; steps 2 on need `falls` and the floats |
| **The show's look differs from the true one** where the owner holds the show dear | Low: its frames were looked at on 2026-12-25 | What the show shows of each is kept beside ours ([the lore](03-the-lore.md), "How they looked on screen") |

## What this plan leaves out, on purpose

- **Heat, harm and shields near a sun**: a rule of the game's dangers, with the show's ships as its lore.
- **Pairs that pour into each other**, a disc fed by a mate, jets: a new kind of system in the rules. Backlog.
- **Stories that move a sun** (K'Tau, a flare's time travel): the design keeps their place; the scenarios build them.
- **A lens's flare** (ghosts, a star of blades): a camera's, not an eye's.
- **The night sky's far stars**: [the real sky's](../../real-sky-plan/12-every-body-in-the-sky.md).
- **Clouds before the sun**: [the weather](../../RUST_WEATHER_PLAN.md), which begins after this.

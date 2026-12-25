# The suns from close: steps 5 to 5e

Part of [the suns](../19-the-suns.md); the steps themselves are in [04-the-steps.md](04-the-steps.md).

## Step 5, done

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

## Step 5b, P3W-451 as in the episode (done, 2026-12-25)

The owner, 2026-12-25, with a clip of the opening of "A Matter of Time" (kept: `clips/p3w-451-opening.mkv` and eight frames, tag "P3W-451: the black hole"): "P3W-451's black hole isn't the main star, refer to this video (not super realistic and old CGI)"; "read the transcript of that
episode to understand more about the blackhole and make it more lore accurate in the game"; "It's one of the stars from the binary system that collapsed into a black hole"; "you can find a new seed for P3W-451 to make it lore accurate if needed".

- **What the episode tells** (its transcript, read whole, and the clip): a binary; one of its two suns has just collapsed. The other still shines, yellow, and is the world's day; its gas is drawn off one side in a cone, then in a long thin stream, orange, then pink, then violet, clumped, into the hole, a small
  tilted knot of violet-white threads; broken rocks drift between them. The world has air (a blue rim, long white clouds) and sand, one moon or planet over it, the hole's spiral wide in its hazy day sky (the probe's picture). Its life has just died out. It is being drawn in, time runs slow there.
- **What was wrong**: the hole was the world's sun; the world an airless rock.
- **What is built**: a new seed, 1700597646 (a yellow sun of 5,830 K with a dead companion, a breathable desert of dunes, one moon; the 2D game keeps its own); nothing alive there; the companion near, going round with the world, so that it always stands 64 degrees east of the sun: with it by day, alone in the evening sky; its disc's long side toward the sun, the
  stream between them across the sky; a violet light of its own by night. Out of the air both are drawn six times as bright, the eye being held to the sun beside them (`SHOWN_OUT`, a liberty). On the star map the same. The gate's pull and the slowed time stay the scenario's (docs/backlog/01-before-the-cutover.md).
- **Its gate strands whoever comes** (the owner, 2026-12-25: "once you reach the planet, the gate force closes instantly and whenever you try to dial it again, it opens and closes almost instantly too (like 1.5sec stays open then the gate closes) ... make it not actually dial any other
  gate, it should basically let you stranded on the planet"): one fact of a planet, `PlanetInfo::leads_nowhere` (`rules/src/address.rs`), which the gate's engine keeps to (`rules/src/gate/run.rs`): it locks on any address there is, the gate there never hears of it, it opens for
  `TIMINGS.nowhere_max` and shuts, and takes nobody. The wormhole one came by shuts as soon as one has stepped out of it (`Dialled::shuts_behind`). The way out is a ship. Since the same evening it stays open 0.2 s (the owner: "make it close itself on dial after 0.2s instead of 1.5s"; `nowhere_max`, rules/src/timings.rs).

## Step 5c, gas thrown into space (done, 2026-12-25)

The owner, 2026-12-25: "Are you gonna add visual solar flares?"; "Gas ejected into space is the missing piece"; "would be cool to see it happening on the star itself you know, when relevant". Till then a flare was a bright patch and an arch that lit.
- **It is the storm's own cloud** (`Flares::thrown`, `rules/src/face.rs`): it leaves where the flare stands, breaks loose at the flash and goes at the speed its wind crosses at, so what one sees go is what lights the aurora 24 to 72 minutes of play later (for a planet as far as ours). Round a sun as ours it
  gains a radius of the star in 7 to 20 seconds, off a red dwarf one in a second or so; it is seen till 12 radii out.
- **When relevant**: the stars that send storms, those that boil (F to M). A star too hot to boil, a dead one, a giant throw none; a red dwarf's small daily flares neither, having no storm.
- **What is drawn** (`sunThrown_`, `close.wgsl`): an arch of twisted threads on two feet, pink, paler as it thins; a faint front before it; a dark red shade over the disc. From close alone, out of any air.
- **Put right with it**: a flare stood on the side of its star the eye was on, and went round with it; it stands where its world sees it.

## Step 5e, loops that rain (2026-12-25)

The owner, 2026-12-25, with NASA's film of the flare of 19 July 2012 (kept: `clips/coronal-rain…` and six moments of it, tag "Coronal rain"): "We also need this kind of effect".

- **What it shows**: a flare leaves a row of loops standing on two lines of feet, white hot and full at first; new ones form over the old, so the whole grows; as each cools its gas gathers in drops and falls down both its legs, brighter and brighter near the ground, for most of a day.
- **What is built**: a storm's flare leaves them where it stood (`Flares::rained`, `rules/src/face.rs`), ten hours of life, ten minutes of play: two dozen loops, turned and leaning each a little, each a bundle of threads that cross; down every thread fall drops of its own, a hot head, a tail that cools to a deep red, the whole way in some twenty seconds of play; a flare where they land. Among them fall clots of three sizes, the greatest wider than a bundle, torn and stranded, white at the core; the fine drops come in swarms, with gaps (`sunRain_`, `sunThreads_`, `sunClots_`, `sunEmber_`, `close.wgsl`). The threads were three plain strands at first, the drops beads: "too blunt and boring" (the owner, the same day; "the shape and trajectory is great"), then all of a size ("some chunks etc and bigger aglomerations should show"). The small
  arches a stormy sun always has rain a little too.
- **Liberties**: they are seen with the eye alone (in truth in one far ultraviolet color; to the eye the drops are the pink of hydrogen), warm white to orange-pink rather than the film's false red; and some twice as high as the greatest, a third of the star's radius for a great storm's, or one would have to be very near to see them.
- **Small ones, with no flare** (the owner, the same day: "Can it have multiple and smaller rains like this, without having it tied to actual solar flares?"), as on the Sun, over any restless ground: up to ten places all round a star that boils, each with its clock, six hours of life at a time (six minutes of play), some four at once all round a quiet star, seven on a stormy red dwarf (`rules/src/showers.rs`, `SunTold::showers`).
- **Of five kinds** (the owner, the same day: "Add more variations to the rains, some really wider ones, that travels further on their sun, some thicker, some denser, some less dense"), each number drawn anew in its kind's bounds (`KINDS`), after the film: arches as a small flare's; a long row of them; wide low ones whose feet are up to 0.85 of the star's radius apart, bent round it; a few tall thin strands; dense knots. One in five is lit near its feet alone. A great flare's own loops now differ in thickness and in light, one leg from the other too.
- **One fire with its star** (the owner, the same day: "look at how the rains looks out of place compared to the star itself, needs to find a way to 'homogenize' the tones and colors when close the the stars"): the ball was cream, its rim and its gas pink, the rain orange. From close a star is now seen in its own colour deepened (`DEEP`, faces.rs), **each kind in its own** (the owner, on seeing it: "make sure different star types have different tones alright? Still keeping it coherent enough"): crimson orange on a red dwarf, orange, gold on a sun as ours, pale gold, white, then blue on the hot ones; the ground of one that boils mottled from ember to gold at every size (`sunGround_`), its edge going to ember (`sunLimb_`), its rim and its gas of that hue (`sunPink_`); the rain cools from the star's own light. It comes by degrees with the nearness, so that from a world, at an eclipse and on the star map its colours are the true ones. Hot stars, which do not boil, keep a smooth ground and have no rain.
- **Its ground moves** (the owner, the same day: "Can you add a 'heatblur' effect on all suns so that their surface is animated and not fully static?"): from close it is seen through its own heat, wavering like the air over a road (`sunHaze_`, spots and cells with it); its hot patches churn, the small ones the faster (`sunMottled_`); its rim licks like flame; a star too hot to boil has a faint grain that drifts. It goes by the worlds' clock, so a clock held (`near`, in a driven copy, holds it) stills it: `hour` the same as `here` tells lets it go again.
- **What it costs**, timed alone, twice (2026-12-25, world 3000's sun from 3 and from 1.75 of its radii, 2560 × 1440): 1.1 ms in the sky's pass, of a frame of 2 ms. The same with a flare told 11 and 150 minutes before; that its gas and loops were in the timed view was not looked at.
- **When relevant**: the great ones as the gas, on the stars that send storms alone; for ten minutes of play after a flash.

## Step 5d, dead stars from close (planned)

The owner, 2026-12-25: "And do we have neutron star visuals and pulsars? If not add it to the plan". **What there is**: from its world a piercing blue-white point and a dusk at noon (step 4); on the star map a pulsar's two beams that sweep, a magnetar's field arched from pole to pole. **What there is not**: anything
from close. In space it is a point however near one is, and nothing tells the three apart.

| What | True | What would be drawn |
|---|---|---|
| **The ball** | 12 km in radius: half a degree wide from 2,700 km. Its own pull bends its light, so that well over half of its ground is seen at once | From some thousand km in: a smooth blue-white ball, hotter caps at its two magnetic poles, seen a little round its edge (one line of sums, no path to follow). None of the cells, spots or edge of a living star |
| **A pulsar's beams** | Radio and gamma rays: nothing to see in empty space. What one sees is the gas they stir, as round the pulsar in the Crab: a bright ring about its waist, two thin jets from its poles | The ring and the jets, faint and blue, close in (they are light years wide in truth: a liberty); the beams as two thin cones in that gas, sweeping as on the map |
| **Its turning** | 33 to 625 times a second in the game's rules: a steady light to an eye | Slowed as the map does, one turn in 2.4 to 9 seconds. Its light swells and falls softly as a beam goes by, less with the comfort slider that dims flares; never a strobe |
| **A magnetar** | The strongest field there is; now and then its crust breaks, and it outshines a galaxy for a tenth of a second | Its field's arches, faint violet, as on the map; a soft flash along them now and then, by the seed's clock |

- **Where**: `kinds.wgsl` (the ball), a function of its own beside `sunThrown_` for the beams, the ring and the field; told by `SunTold::close`, `Star::spin` and the star's axis (`world/src/sky/faces.rs`). Drawn only within some thousand of its radii: nothing on any other world's frame.
- **To choose, for the owner**: beams seen in space, as on the map and in every film (recommended: without them a pulsar from close is a small white ball), or the ball, the ring and the jets alone, nearer to the truth.
- **Not in it**: that one dies there. Radiation, the magnetar's pull on a hull: the game's dangers (docs/backlog/01-before-the-cutover.md, "Dangerous stars").

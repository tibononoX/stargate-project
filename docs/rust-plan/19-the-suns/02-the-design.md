# The suns: the design

Part of [19, the suns](../19-the-suns.md). It adds to [the new light's design](../15-the-new-light/02-the-design.md) and changes nothing of
it: the suns are more of what `falls` already does, drawn into the same floats, toned by the same curve. The science it stands on:
[17](../../render-tricks/09-what-a-sun-looks-like.md); the ways of drawing: [18](../../render-tricks/10-how-suns-are-drawn.md). Written for the
level of truth recommended to the owner ([the index](../19-the-suns.md), choice 1): where another level would change a line, the line says so.

## The rules it keeps

1. **As true as it can be, then the lore, then some liberty**, in that order; each liberty has a name and a line in
   [the list of liberties](#the-liberties-each-named).
2. **One star, one face**: the sky, the star map and the cards read one description. Nothing about a star is decided in a shader.
3. **A sun is a light first** (the owner's rule): whatever is drawn of it is where its light comes from, in the amount it gives.
4. **Nothing costs where it is not seen**: a face is drawn only on a disc wide enough to show it; the corona only with the disc hidden or near.
5. **No world's own number in a shader's text**: all of a sun goes in the block every shader reads.
6. **No marbled pattern**: cells, discs, straight bands. Never a noise warped by another, never level lines.
7. **Behind the new light's switch** until the owner's yes; today's look is kept meanwhile, and one number brings it back.

## 1. One description of a sun (`rules`, pure, no drawing)

A new small thing the rules give for each star of a system, from its `Star` and the seed, at a moment: **its face**. It holds only what a
drawing needs, in true units:

| What | From | Truth it follows |
|---|---|---|
| Its colour as light | Its warmth: a table for O to M dwarfs (17.2), a black body's elsewhere; the Sun's stays white | Red dwarfs orange, hot stars one blue |
| **How much of its light an eye gets** | Its warmth (17.1's last column, as a rule) | 22 % for a red dwarf, 80 % for an A star, almost none for a brown dwarf |
| Its edge | Its warmth: how much darker, by colour; how soft (a supergiant's, a Wolf-Rayet's) | 17.3 |
| Its shape | Round. Oval with brighter poles for hot stars that spin fast (the owner's yes, 2026-12-24; [the rule](05-flares-and-ovals.md#the-ovals-the-rule); a new seeded number, on a stream of its own: no world moves) | Altair |
| Its spots | How much of it they cover, how dark, in which belts: from `activity` and where it is in its cycle (`cycle_hours`, `cycle_offset`), cooler stars more | 17.4 |
| Its cells | How many across it: none to be seen on dwarfs from far, a few great ones on giants and supergiants | 17.4 |
| Its bands | A brown dwarf's | As a giant planet's |
| Its corona | How far, how bright, round or in streamers by its cycle; none for A, B and O stars | 17.4 |
| **Its flare, now** | From the storms the rules already time (`SpaceWeather::at`): where on the face, how much light it adds, how blue; a red dwarf's small daily ones from a stream of their own ([part 05](05-flares-and-ovals.md)) | 17.4: a red dwarf's light doubled and more for minutes |
| A dead star's | A neutron star: a point, blue-white. A black hole: its disc's size, tilt, inner and outer warmth; none without a disc | 17.5 |

The star map's `star_look` is rewritten to read it, and loses its own colours: the map and the sky then show the same star. The flare and the aurora come from one
clock, so a player sees the flash on the sun and, later, the aurora it brings (how much later is the rules' to say: one to three days for the
Sun [M]).

## 2. From a planet

- **The disc** stays where it is drawn (the sky's pass), with its own edge law in place of the Sun's, its colour and its amount from its
  face. Past the floats' ceiling it keeps its own glare, as the new light says.
- **Its face is drawn only on a disc over some 16 pixels wide** (a number to set by eye): spots as a few dark discs with a paler ring, a giant's
  cells as a scatter's cells, a brown dwarf's bands, a flare's patch. Under that width nothing is added: today's cost.
- **The corona and the pink edge appear as the disc is hidden**: at an eclipse by a moon or the giant, the game's own (`h.eclipsed`), and in
  space behind a planet's edge. One sum of the angle from the disc and the way round it; no picture read. This is the cheapest great sight of the
  whole phase.
- **Dawn and dusk**: unchanged in kind. The air already reddens each sun by its own way through it (`sun_left`) and flattens it. What changes
  is the disc's own colour and width under it: a red dwarf's dusk is a wide orange disc that the eye can bear, with its spots; a hot star's is a
  point that stays white lower down.
- **The glare** keeps its law. Fine streaks out from the brightest suns are added to it ([18.3](../../render-tricks/10-how-suns-are-drawn.md)),
  by their brightness, so a hot star's point cuts and a red dwarf's disc does not. How strong: a slider of 0 to 100 % in the comfort settings.
- **Its light on the land**: `falls` loops over the suns that light the days, each with its colour, its amount for the eye and its place.
  **Each lights from its own side**, which today only the strongest does. **Shadows**: the strongest sun's as today. A second sun casts its own only when it gives more than a share of the day's light (a tenth is my guess),
  and from the near picture alone; under that it lights without shadows of things, as today. Then shadows are coloured by themselves: each sun's
  shade holds the other's light. What a second picture costs is to be measured first; if it is too dear, the second sun's shadows wait for "Speed".
- **The eye's own white**: the three numbers the new light kept. The eye takes its sun's light part of the way to white: under a red dwarf the
  land is warm, not orange and not white. How far is the owner's (choice 2), set by eye in the before and after.
- **The eye's opening** already follows the light. With each sun's true amount for the eye, a red dwarf's day is a little dimmer than ours and
  the gate's pool and the lamps a little stronger in it; a brown dwarf's or a neutron star's world is in dusk at noon, its sky's stars out
  (choice 3).

## 3. In space

- **A point becomes a disc** with no step: under a pixel it is a point holding all its light (today's 0.7 of a pixel), then a disc.
- **The glare is metered where one looks** (today's rule, the owner's of 2026-12-15): looking at the sun the eye closes, the disc is crisp
  with a small glow. Kept. The streaks and the new light's bloom are what change.
- **The corona** shows with the disc behind a planet, a moon or the giant, and from within some twenty radii at the rim of the eye's closing.
- **Its light on the ship and on worlds** is `falls`'s: nothing new.

## 4. From close

The dearest step and the least seen: it comes last and may be put off ([the steps](04-the-steps.md)).

- **The surface** from a few tens of radii in: the disc becomes a ball whose face is the same description, finer: cells everywhere (a scatter on
  the ball, each cell born and dying in its place), spots with their rings, brighter patches near the edge.
- **The edge**: a thin pink fringe, and a few arches standing on it, placed by the star's seed, more with its storms. A flare is a patch that
  flashes and an arch that brightens; a storm's throws its gas into space ([step 5c](06-from-close.md#step-5c-gas-thrown-into-space-done-2026-12-25)).
- **How bright**: the eye closes on it, as on any light. At the level of truth recommended the face is shown as through a dark glass: its
  contrast is true (cells faint, spots dark), the glare held down so that it reads. This is a liberty, named below.
- **Heat and harm are not in this plan.** Today nothing harms a jumper there. The show has ships fly in stars ([the lore](03-the-lore.md)); a rule for it
  (a shield that drains, a hull that heats) belongs with the game's dangers, not with the drawing. Until then the flight's own slowing keeps a
  jumper out of the surface. Asked of the owner in the report, not settled here.

## 5. Each kind of star, and two suns

| Kind | From its world | From near | What is new |
|---|---|---|---|
| O, B, A | A small white-blue disc or a point, a hard glare, streaks; no corona | A clean white ball, edge nearly as bright as the middle; oval if it spins fast | The edge, the streaks |
| F, G, K | The Sun's kind: a disc, a corona at an eclipse | Cells, a few spots by its cycle | The corona, the spots |
| M (red dwarf) | A wide orange disc one can look at when low; dark spots; **flares**: the day brightens and whitens for minutes | Great spots, arches | Flares in the light itself |
| Brown dwarf | An ember ten degrees wide, banded; dusk at noon | Bands, as a giant planet | The dusk (choice 3) |
| White dwarf | A hot star's small disc; an old one pale orange | A smooth ball, no cells, no spots | Its colour when old |
| Giant | An orange disc twice the Sun's, mottled by a few great cells | Great slow cells, a soft edge | The cells |
| Supergiant | The same, redder or blue-white; its edge soft | A ball of a few cells with no sharp edge | The soft edge |
| Wolf-Rayet | A blue-white point in a soft glow | A ball lost in its own wind: no edge | The soft glow |
| Neutron star, pulsar, magnetar | A piercing blue-white point; steady. Dusk at noon | A point still (12 km). A pulsar's beams are not drawn in space; on the map they stay, as a diagram. **To change with [step 5d](06-from-close.md#step-5d-dead-stars-from-close-planned)**, asked for by the owner on 2026-12-25 | The point's colour; the dusk |
| Black hole with a disc | **A thin bright disc**, edge on (a line with a swollen middle) or face on (a ring of light, white within, orange without), about 1.6 times the Sun's width | From some thousands of its radii: the shadow, the far side's arch, the bright side, by a table of bent light ([18.2](../../render-tricks/10-how-suns-are-drawn.md)) | All of it (choice 4) |
| Black hole without | Nothing: a dark world, lit by its other sun if it has one | The stars bent round a small dark disc, by the same table | The bending, from near only |

**Two suns**: each its disc, its face, its glare, its light and (by the rule above) its shadow; one passing before the other as today. A close
pair is drawn as two round stars: the rules keep them apart. **Pairs that pour into each other** (a teardrop, a stream, a disc) are not in the
rules and not in this plan: a new kind of system, for the backlog.

**The show's own suns** ([the lore](03-the-lore.md)) need no drawing of their own, but one thing from the rules: **a sun's state set by a story**
(K'Tau's light turning red, a sun that is gone), a warmth and an amount that a world's keeper may move over days. The description above takes it
as it takes a flare: one more input. Building the stories is not this plan's.

## The liberties, each named

| Liberty | Truth | Why taken | Level |
|---|---|---|---|
| **The dark glass**: a sun's face reads on a wide disc and from near | Under its glare an eye sees no face on any sun but the dimmest | The owner asked for suns from close; a white glare alone is nothing to look at | Recommended |
| **The streaks** are an eye's, and steady | A true eye's streaks shimmer | Shimmer over the sky is restless | Recommended |
| **A black hole's disc is as wide as a sun from its world** | True only if it has a mate that feeds it; the rules give it none | The rules' holes are lone; a disc needs its light from somewhere | Kept from today |
| **P3W-451's hole shows its shadow from the planet** | A hole one could see so would tear the planet | The show: the hole is that world's story, the dead one of its two suns (step 5b) | For that world alone |
| **A pulsar's beams on the star map** | Not seen in empty space | The map is a diagram | Kept from today |
| Colours pushed, loops and corona by day, shadows of holes on every hole's world | None of it is seen | A science-fiction look | Only at the third level (choice 1) |

## Where it sits in the code (for whoever builds)

- `rules`: the face, beside `stars.rs`; the eye's share of a star's light, beside `star_color`. Tests: the table of 17.1 and 17.2 within a few
  percent; a flare's light equal to the storm's the aurora reads.
- `world/src/sky`: `give_suns` writes each sun's face to the block; `land_light` and the metering take each sun's amount for the eye.
- `draw`: the sky's pass draws the disc by its face; `falls` loops; the corona and the streaks in the pass that lays the glare (`tone`, after the
  new light). The ball from close is a draw of its own, begun only within some tens of radii.
- `ui/src/map/looks.rs`: reads the same face.
- Each step leaves the tests held to today's answers as they are, behind the switch.

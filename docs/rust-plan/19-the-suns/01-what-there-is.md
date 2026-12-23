# The suns: what there is today

Part of [19, the suns](../19-the-suns.md). Read in the code of `rust-conversion` on 2026-12-23 (after 4a1872f4); nothing was run. Each line
says where it is.

## In short

The rules know every star well: its kind, its warmth, its size, its age, how it storms. **The scene reads almost none of it.** Every sun in
the sky is one thing: a round disc of the right width, in a black body's colour, with the Sun's own darker edge and a glare. A pulsar is a point, a
black hole with a disc is a plain round sun, a brown dwarf's world is as bright as day. The star map, drawn by another rule, already gives each kind
a face of its own: the two do not agree. Near a sun nothing happens.

## What the rules give (`rules/src/stars.rs`, [star systems](../../../rust/docs/systems/star-systems.md))

- **Ten kinds** (`StellarKind`): main sequence (O to M), brown dwarf (L, T, Y), white dwarf, giant, supergiant, Wolf-Rayet, neutron star,
  pulsar, magnetar, black hole. How often, on 2,500 seeds ([the planet plan](../../planet-plan/02-phases.md), 2): K 26 %, M 23 %, G 23 %, F 11 %,
  A 4 %, B and O 1 %; giants 4 %, white dwarfs 3 %, brown dwarfs 2 %, pulsars and black holes 1 % each, the rest under 0.5 % each.
- **Each star** (`Star`): its warmth (K), mass, light and radius in the Sun's, its age, how often it storms (`activity`, the Sun's 1) and how
  often its storms are great (`violence`), its storms' cycle in hours and where in it it is, a black hole's disc and how it is seen (`view`: edge
  on, 65 %; face on, 35 %), a pulsar's or a magnetar's turn in seconds.
- **How many light the days** (`StarLayout`, `Stars::lit`): one (62 %), a close pair the planet goes round (13 %), a far second sun (18 %), three
  (6 %). A close pair never pours into its mate (`detached`).
- **Its storms by the clock** (`rules/src/system.rs` `SpaceWeather::at`): how strongly its star storms at a moment, the same for every player.
  The aurora reads it.
- **The planet's light** (`StarLight`): a warmth held between 2,000 and 15,000 K (`LIGHT_RANGE`) and an amount. A neutron star's world gets
  0.0005 to 0.005 of the Sun's light; a black hole's disc 0.3 to 20, at 8,000 to 14,000 K; one without a disc, none.

## What the scene draws

| What | How, today | Where |
|---|---|---|
| **Its colour** | A black body's at three wavelengths (680, 550, 440 nm), the Sun's made white, **as bright as 1 whatever its warmth**. Within a tenth of a true black body's colour ([17.2](../../render-tricks/09-what-a-sun-looks-like.md)) | `rules/src/light/atmosphere.rs` `star_color` |
| **Its disc** | Round, of its true width (its radius over its distance), its edge soft over a pixel; darker to its rim by the Sun's own law, more in blue; as bright as all its light spread over it; lifted and flattened near the horizon by the air; hidden by moons and planets | `draw/shaders/made/pass_sky.wgsl`, 297 to 330; `world/src/sky/given.rs` `give_suns` |
| **Its width by kind** | A neutron star, a pulsar, a magnetar: none (drawn 0.7 of a pixel wide). A black hole with a disc: 1.6 times the Sun's width from the Earth, whatever its distance; without: none. All others: radius over distance | `rules/src/sky.rs` `star_size` |
| **Other suns** | Two more at most (`SUNS`), each a disc or a point in its own light, one passing before the other | The same lines |
| **Its glare** | 10 / θ³ + 0.6 / θ² (θ in degrees from it, 0.3 at least) in its colour, by how wide the eye is open; less by what hides the disc, by mist, by cloud, by an eclipse; in space only when it is within some 60° of where one looks | `world/rules/made/sky.wgsl` `glareAt`; `draw/shaders/pass/shafts.wgsl` |
| **Its light on the land** | Its colour through the air, times the lie of the ground; the other suns, the moons and the giant added each from its place (six bodies). **One light alone falls from a side and casts shadows: the strongest at that moment** (two within 3° of each other count as one). A weaker sun's is spread as if it came from the whole sky: it lights a slope turned away from it as well (read in the code by Doc - Research and plans, 2026-12-23) | `world/src/sky/light.rs` `land_light`; [the air's light](../../../rust/docs/systems/the-airs-light.md) |
| **From space** | The same disc, as wide and as bright as from where the eye is: it grows to fill the view. The eye meters it and closes | `world/src/sky/hour.rs` `seen_from_space` |
| **Its kind** | **Not read at all**: no file of `world`, `draw`, `desk` or `sim` names `StellarKind` | A search of the four crates |

## What the star map draws, by another rule (`ui/src/map/looks.rs` `star_look`)

The map of a system gives each star a face: a middle and an edge colour (from `heat_colour`, not `star_color`), a glow and its reach; **spots**
on stars cooler than 6,700 K, more with their storms and on red dwarfs; **cells** on giants and supergiants; **bands** on brown dwarfs; a **black
hole's disc** in three colours, edge on or face on; a **pulsar's two beams** turning, a **magnetar's field** arched from pole to pole. So a star
has two looks today, by two rules and two colours.

## What was there and is not in Rust

The 2D game and Play in 3D ([the planet plan](../../planet-plan/02-phases.md), 3) drew a black hole's sun as its disc (edge on with the arch of
its far side, or face on as a vortex "after the series") and made a pulsar flicker. The journal of 2026-12-13 says Play in 3D drew the black hole
as a plain sun, "still open". **In Rust it is a plain sun too**, and no pulsar flickers.

## Near a sun (`sim/src/space.rs`)

- A sun is a body like another to the flight: the nearer, the slower (`allowed_by`: what is left to its surface, over 7 s times its mass to the
  power 1/6; for the Sun's mass that is some 58 s: my sum). Read so, the jumper slows for ever and never reaches it. Its "edge" is at two radii
  (`STAR_EDGE`).
- **Nothing else**: no heat, no harm, no shield, no sound, no face. Whether one can pass through the disc was not tried ([to measure
  first](04-the-steps.md#to-measure-first)).

## What the new light holds ready ([15, part 02](../15-the-new-light/02-the-design.md))

- `falls(at, n)`, the one function for the light that comes in, written so "that phase 8's suns are more of the same": **it loops over them**.
- **A place for the eye's own white**: three numbers before the curve, all 1 now.
- **A ceiling** of 60,000 on what a program writes; a disc brighter than that **keeps its own glare**, summed as today.
- A bloom for every light alike; the metering "takes each" sun.
- The light and the suns "stay behind a switch until the owner's yes, today's look kept meanwhile" ([14](../14-finishing-the-game.md)).

## What is wrong, by what was found

| Fault | Truth ([17](../../render-tricks/09-what-a-sun-looks-like.md)) | Weight |
|---|---|---|
| Every sun wears the Sun's edge | A hot star's edge is nearly as bright as its middle, a red dwarf's darker, a supergiant's soft | Small: seen on wide discs only |
| No face | Red dwarfs' spots and flares, giants' great cells, brown dwarfs' bands are seen from their worlds | Middle: the wide suns are the cool ones, half of all seeds |
| No corona at an eclipse | The game has true eclipses; the sight of one is its corona | Middle, and cheap |
| A star's light is as bright to the eye whatever its warmth | A red dwarf's world gets a fifth of the daylight; a brown dwarf's or a neutron star's lives in dusk | Small for most; great for the 3 to 5 % of dark suns |
| Red dwarfs a little too red | Orange, and all of one orange | Small |
| A black hole with a disc is a round sun | A thin bright disc, edge on or face on | Great for those worlds (1 % of seeds, and P3W-451) |
| A pulsar is a faint point as any | A piercing blue-white point; steady to an eye | Small |
| Only the strongest sun lights from its side and casts shadows; as the other grows the stronger, the shadows change over at once | Each sun lights from where it is, with its shadow, coloured by the other | Middle, for a fifth of seeds; its cost unknown |
| The map and the sky disagree | One star, one face | Middle: a mending, not a look |
| Nothing near a sun | A surface, an edge, heat | The owner's "from close"; least seen by players |

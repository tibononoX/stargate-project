# 15, part 12. Sunrises and sunsets from the ground

A part of [15, the new light](../15-the-new-light.md): what [the sunrise from orbit](11-the-sunrise-from-orbit.md) found, brought to the sky as it is seen from the ground while the sun is low. **Planned on 2026-12-29**; it is next:
part 11 has the owner's yes since 2026-12-30.

## The owner's words

- 2026-12-29: "Would ground sunrises/sunsets benefit from such features?", and, told what follows: "Yes, add ground sunrises and sunsets to the plan".
- 2026-12-30, shown the dusk worked out: "Yes build it, but just make sure the actual colors you see are tied to atmosphere composition and density".
- 2026-12-30, on a picture of a white blue star with a violet halo over a sea world, its glint orange, the air its usual blue: "Work with World - Suns to make sure the atmosphere and planet properly adapts/reflects the new star visuals".
- 2026-12-30, asked whether a ship in space should redden at a sunrise: "Yes, if the light that reaches the ship is scattered by an atmosphere (with compotion, density etc ofc), it only recieve what it should recieve and have proper
  coloration"; then: "That shouldbe the case for ANYTHING in space", "Light should be unified and behaving realisticallyat all scales".
- 2026-12-30, shown it before and after on worlds 3000, 45, 77 and 6, with the light a planet sends back, asked whether it goes into the first release: "Yes, put them in".

## What it would bring

Judged from the code and from real skies; nothing tried on the ground yet.

| What | On the ground now | Gain |
|---|---|---|
| True colours, by four wavelengths | Three, taken for the screen's red, green and blue: most of what ozone takes is missed. It is a large part of why the sky overhead goes deep blue after sunset; ours is thought to lean violet | The most |
| The light scattered many times, its columns closer together round the level | A column each 3.7 degrees of the sun's height (`pass_many`, 32 by 32) | Good: the glow gathered where the sun went down, fading evenly |
| Haze sending some light nearly straight on | One lobe alone (`phaseCS`) | Good, with care: a warm bright patch round a low sun, by each world's own haze |
| The sun's light bent on its way into the air | Straight | Small: the last light a few minutes longer |
| The sun itself: raised, pressed flat, reddened | The same as from space, by one rule: done in part 11 (the owner, 2026-12-29) | Done there |

## How far ours is off (G1, worked out off the game, 2026-12-30)

The sky from the ground by twelve wavelengths, by our three as the game sums them, and by the rim's four, for the airs of worlds 3000, 5 and 45 and the Earth's, the sun from 20 degrees up to 9 under.

- **By day nothing is wrong**: with the sun 20 degrees up ours is within 1 or 2 (CIELAB's a and b) of the true one everywhere; at 10 degrees, 2 to 4. So the new sum comes in between some 15 and 5 degrees, unseen.
- **At dusk ours is lilac**: overhead on world 3000, red to blue is 0.65 to 1.95 where it should be 0.48 to 1.95 with the sun 2 degrees up, 0.59 to 2.8 for 0.29 to 2.7 with it 2 under: 6, then 14 apart, some 20 at 6 under. It is our three
  wavelengths: finer columns alone mend none of it. Near the sun ours is too red, by 12 to 17.
- **After sunset it is too bright, by jumps**: our columns of the light scattered many times, 3.7 degrees apart, leave the sky away from the sun 3 times too bright with the sun 4 under on world 3000, 6 times with it 9 under. That is why the glow does
  not gather where the sun went down.
- **The light on the land goes the same way**: 6 apart at 2 up, 13 at 2 under, 18 at 6 under.
- **The rim's four give the true sky** within 1 to 5 of colour and 5 % of brightness, at every height of the sun tried: no new numbers are needed.

Left out: clouds, the haze's part that goes straight on (G4), and how the eye opens. The airs were the whole ones, world 3000's haze 0.18 at 550 nm: the game's sky holds a quarter of it
(`Sky::air_now`), so there the dusk is clearer than G1's pictures, nearer to world 5's and the Earth's. What the rest of the haze would do by place: [part 13](13-sunsets-by-place.md), proposed, not begun.

## The steps

| Step | What | State |
|---|---|---|
| G1 | A dusk off the game by twelve wavelengths beside our three, from the ground, for world 3000's air and the Earth's: how far ours is off, overhead and round the sun, by the sun's height. If it is little, stop there and say so | Done, 2026-12-30: much, once the sun is low (below). Worth building |
| G2 | The sky by the four wavelengths while the sun is low, by the rim's table (`rules/src/light/rim.rs`), which has the bent light and the closer columns already | Built on 2026-12-30 |
| G3 | With it, by the same rule and at the same time: the far land's air, the sky's light on the land, the sun's own colour on it, and the eye's metering, or the hills no longer go with their sky | Built with it |
| G4 | Haze round a low sun, held so that it stays gentle | Built with it: the rim's own (a fifth of what haze scatters goes nearly straight on) |
| G5a | A world's air, sea and land take each star's new look, with World - Suns ([the glare in space](../19-the-suns/11-the-glare-in-space.md)): the light a star casts and its halo from one colour | Looked into on 2026-12-30: the air, land and sea take a star's colour by its warmth, right as they are ("Each star's own light", below) |
| G5b | All that is in space lit by what truly comes to it, through the air it came by: ships, moons in their world's shadow, a second sun's light | Being built since 2026-12-30, on the owner's word ("The light in space", below); done that day |
| G5c | Planetshine: the light a world's lit side sends back out to space, on ships, moons and other worlds | Being built since 2026-12-30, on the owner's word ("Planetshine", below); done that day |
| G5 | Sunsets and sunrises before and after on several worlds: clear, hazy, dusty, thin; the cost, timed alone; the owner's yes on the look | The yes given on 2026-12-30. Handed over that day, for the first release. In the shared game since (`21195f6c7`). Timed that evening, alone, once, held to 60 frames a second as it is played: 60 by day and at dusk on world 3000's dunes and with the jumper by night, 59.5 with it 170 km up, one frame of 51 ms there, its cause not looked for. What each part costs by itself was not measured |

## How it is built (G2 to G4, 2026-12-30)

- **One sum for all that has air before it**: `airLight` (`world/rules/made/airFar.wgsl`), which the sky's picture, the far hills, the sea, clouds, dots of trees, other planets' faces and the sky's light on the land all ask. With the sun
  low over the point of the way nearest the ground it goes to `airLow_`, by the four of `world/rules/lowSun.wgsl`: the module the rim from orbit reads too, so that ground and space are one sky. All of it under 5 degrees, none from 15.
- **The land's light and the eye** by the same: `rules/src/light/low_sun.rs` (`Turns::left`, `on_land`, `table`); the card's `u_through` is that table. The many-times table has 64 columns, closer together round the level (`pass_many`, `manyTimes`).
- **Tried first and not enough**: the true colours in those two tables alone, each sum still by three. The light reddens twice, on its way in and on its way to the eye, which no sum by three can tell: in the clear air the game draws,
  the sky low by the sun came out 11 to 14 apart, short of red, olive to look at.
- **The colours are each air's own** (the owner's condition): every number comes from the world's gases, pressure, dust, haze and ozone (`atmosphere.rs` `optics`). `low_sun.rs`'s test holds it: a thin air's sun sets near white, a thick one's red and
  dim; no oxygen, no ozone, and the dusk overhead is paler and redder; methane takes red, sulphur dioxide blue; dust and haze redden. By day it holds the sun's light to the old one to the last bit.

## Each star's own light (G5a)

- **What there is**: the air, the land, the sea and its glint are lit by the star's colour by its temperature alone (`light_of`, `world/src/sky/faces.rs`). The halos the owner chose for each kind (violet, plum, amber: `halo.rs`, on World -
  Suns' branch) are told to the glare alone, so what one sees of a star and what it casts can part.
- **Not the sum of the air**: it is made for the Sun's white and tinted by the star at its end. Worked out by the whole spectrum for stars of 2600 to a million degrees, through thin, middling and thick air: within 0.02 or so of red and
  green everywhere, 0.1 of blue for the hottest through the thickest. No spectrum of a star's own is needed on the card.
- **A low sun's glint stays warm under a hot star**: through much air a star of 20 000 degrees comes out (1, 0.74, 0.23) where the Sun does (1, 0.50, 0.06); through little, white where the Sun is orange.

## The light in space (G5b)

One sum for all, `Turns` (`rules/src/light/low_sun.rs`, `rim.rs`), the sky's and the sun's disc's own:

| What | Before | Now |
|---|---|---|
| A ship out of the air | The bare star's light, white, cut by the world's ball as if it had no air | `Sky::sun_out_there` (`world/src/sky/edge.rs`): what the rim lets by, in the air's own colour, bent as the disc is |
| A ship flying in the air | The light of the ground under it: dark as soon as the land's sun had set | `Sky::ship_light`: the light at its own height, from under it if the sun is there; the land keeps its own |
| A second sun's light on what is in space | The bare star's | The same as the first's |
| A moon in its world's shadow | One copper for every world with air | `Turns::in_shadow`: what that world's air bends into its shadow so far off |
| The land, sea, clouds and air seen from space | The one sum since G2 and G3 | |

Left as it is: other planets seen from afar keep a simpler air, and one copper for their moons, till one comes near enough for the game to be on that world. The light a sunlit air sends to a ship beside it (its blue) is told by the land's alone.

## Planetshine (G5c)

The owner, 2026-12-30: "have a look at the "planetshine", the light reflected back to space by planets lit side / I think we have a rough implementation but it's old and clanky, not smoothed".

**What there was**: a ship took the light of the one place straight under it, lessened by how much of its view the world fills. So it went out as that place met its night with half the lit side still in view, took the colour of whatever lay
there, came from straight "down" in the ship's own ways however it was turned, and changed rule at the top of the air. A moon's dark side was lit from where the eye is, as if that were the planet.

**Now, one sum** from the ground to deep space, `Sky::shine` (`world/src/sky/shine.rs`, over `rules/src/heavens/shine.rs`):

- All of its world's face in view, 448 places of it: each lit by its own sun's height there, twilight and its reds with it (`by_height`: the land's own light), and sending back what its own sea, ice or land does under that world's air and
  clouds (`ByPlace`, `world/src/sky/colors.rs`). Near the ground it is the land's light as it was, by degrees over some 8 km.
- Told as a colour, the way it comes from and how wide it is (`ShineTold`, `u_groundTo`): a hull is lit from the lit side, all round near the ground, nearly a beam from far off (`broad_`, `draw/shaders/falls/ship.wgsl`), and mirrors that
  side alone (`groundSeen_`).
- Its moons, the giant it goes round and other planets add theirs to a ship that comes near.
- A moon's, or another planet's, dark side is lit from where its planet is (`SkyPlanet::shone`, `pass_sky`).
- The sky's light on a ship comes from the sky's own up, not from its roof, however it banks.

**Seen in flight, 2026-12-30** (world 3000, some 170 km up, the game before beside it): at noon the hull's underside has its greys and its camouflage by what comes up from the planet, where it was one flat dark green; faint in the late
afternoon, black at sunrise. It showed the eye open too far as the sun comes up: past 100 km it took off twice what the world's edge hides of it (`Sky::metered`, `world/src/sky/eye.rs`). The eye now goes by the very light that comes to
the ship, `sun_out_there`; held by `world:eye_in_space`. Left as it is, older than this: green specks on the hull's underside where the sun grazes it.

**The jumper's engines, and a round glow** (the owner, 2026-12-30: "The jumper's thrusters have a weird squary "bloom", I saw it on the sun as well sometimes", "a little bit of cyan (very faintly it's mostly white)", "some faint
yellow/orange tint too"). The square: a small
light's glow is held to twelve whites (`glowFrom`, `POINT_`), but a lamp that filled one point of the glow's first picture whole, four pixels by four, was not held at all, and shone there with a thousand: a box on one strip, none on the
next. Held now by what is seven pixels round it too. The spreading was squarish as well, 7 to 11 in a hundred wider from corner to corner than across: read round a ring, 2 to 4 (`glowDown`, `glowUp`, `glowAt_` in `tone`). The engines' own
glow, a card behind each strip (`made/pass_ship.wgsl`, pass 4): blue to cyan, by how far the strip is, no brighter in the dark than twice by day; the strips (material 7) white, dimmer and faintly orange at their edges, as in SGA 1x01 at
1:21:50 (the owner's references, "Jumper, Back, Engine Pods"). Its glow had never been
drawn: the card's corners all stand at one place, and `indexed` left it out as having no area (the headlight's still is). First seen it was far too strong; then "too wide" (the owner, the same day): it ends some one and a half widths of a strip off it now.
"What about the orange/yellow from the reference picture? Doesn't seem to show at all": on the strip's own edge it is thinner than a pixel from behind the ship; laid round the strip too, 5 cm wide, inside the blue.

**The rim of a planet seen from afar** (found by World - Suns, 2026-12-30): its air was lit as from without end, far round into its night; now where a way from the eye touches it (`pass_sky`, at `planetLimb`), the short thin arc it has from
close by (`desk:ball`, 0.7 of 255 apart at 155 degrees, under the old wide glare). A little paler and less blue than from close by still: the balls' simpler air. The owner, once told it was
for World - Suns' halos, whose small glare shows the fault: put in now, by itself, ahead of the rest (`246ecd8c5`, handed over 2026-12-30).

## Where to begin (what part 11 leaves)

- One sum already for the sun at every height: `rules/src/light/rim.rs` (`Turns`, the table), `draw/shaders/rim.wgsl` (`rimOver_`, `rimTurn_`, `rimLeaves_`), `world/src/sky/edge.rs` (`Sky::comes`, `lift`, `bent_down`).
- Two small things left for it, from World - Suns' review and our looks: a sun half behind a hill has its glare's hard middle still round (`glareFrom_`, `shafts.wgsl`, is soft at the world's edge alone); and the rays of a sun that touches
  the ground's horizon through thick air.

## What must hold

- One sky, from the ground to space, as the sun is one: the rim's sum and the ground's become the same, with no blend of two left as one climbs.
- Full daylight stays exactly as it is: the new sum comes by degrees as the sun gets low, with no step in it.
- The colours come from each world's own air, none painted. No marbled pattern, no bands.
- A night with no moon stays black.
- The sky, the far hills and the light on the land change together.
- Nothing of it goes into the shared game before the owner has seen it before and after.

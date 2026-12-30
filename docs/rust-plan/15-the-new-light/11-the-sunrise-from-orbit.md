# 15, part 11. The sunrise and the sunset from orbit

A part of [15, the new light](../15-the-new-light.md): the rim of a world's air as its sun comes up behind it, or goes down. **Begun on 2026-12-29**, World - New light with World - Suns.

## The owner's words

- 2026-12-29: "The sunrise/set from space needs to be much more improved. Here's a video showing it (focus really on before the sun shows up, the moment it starts to show up, colors by atmo comp etc, and don't do the lens
  flare /camera glare)"; "See with World - Suns about this actually".
- 2026-12-29, with four stills of the video, from the bare arc to the full sun: "Also focus on the sun itself precisely".
- 2026-12-29: "sun should be the same as in space, there shouldn't be a ground sun effect and a space sun effect, both should be the same effect that gradually and realistically shifts as you go higher in the atmosphere until
  eventually you end up in space".

## What the video shows

ESA's, a sunrise filmed from the space station (https://www.youtube.com/watch?v=2PVtJNvNpbM), kept with the owner's references: `clips/sunrise-from-orbit_space.mp4`, tagged Space. Its first seven seconds count.

1. Long before: a hair-thin, faint arc, deep blue, brightest over where the sun will come and gone some way to each side.
2. Nearer: the arc's base turns pale, a steel white rather than a blue; blue over it, a dark blue-grey at its top; a thin brown-orange edge under the white.
3. Just before: a red-orange sliver, a few degrees long, at the ground's very edge under the white, only round where the sun is. It brightens and grows shorter.
4. The sun breaks inside that sliver: a small deep red point, orange, then white within some two seconds. The arc is then white below and a clean blue above.

The sun itself, measured at full size (2560 wide; it breaks at 1508, 290):

| Second | Its shape, px | Its colours |
|---|---|---|
| 3.5 to 4 | A sliver, 16 wide by 3 high at 4 s, in the orange layer under the pale band | Dark red at its ends, salmon in its middle (255, 160, 127) |
| 4.4 to 4.6 | A flat lens, 42 by 7, its ends long and pointed along the edge, its under side a little ragged (clouds) | Red ends, orange, a pale yellow middle (255, 254, 189) |
| 4.8 to 5 | 48 by 10, then 58 by 19: the camera spreads it from here on | Its middle white; what is round it red, then orange |
| 5.2 to 5.7 | Lost in its own light | Amber, warm white, white; the arc a clean strong blue as the camera closes |

Six times as wide as high: that is the air's bend, and nothing need be drawn for it. A way that grazes the ground is turned by some 1.1 degrees, less with height by the gas's scale: from 400 km that squeezes the disc about seven
times, by a rough sum.

What is the camera's, and is left out: the star of rays, the streak down, the discs of light.

## What ours was

From 400 km over world 3000: one band of saturated periwinkle blue, as strong all along what is in view; a thin orange line under all of it; no white layer; no sliver round the sun; the sun straight in orange. (The eye shut
to black right after: mended in [part 10](10-the-range-of-light.md).)

The owner, 2026-12-29, of the first picture with the mended colours: "The shape isn't right, it shouldn't be round as only the top of the sun is above the horizon". It was its
glare's flat middle, not its disc, which was not drawn at all as it rose: the glare's middle is soft while but a part of a sun is over the edge (`glareFrom_`, `shafts.wgsl`).

## Why (S1, worked out off the game for world 3000's air and the Earth's)

- **Three wavelengths taken for the screen's red, green and blue** (680, 550 and 440 nm). By twelve, turned into colours as the eye takes them, the band is a clean blue, not violet: ozone takes the orange light
  (its band's top lies at 600 nm, between two of our three), and thin air's blue is less pure than ours. Four well-chosen wavelengths give the twelve's colours within 1 % on the whole: 448, 518, 600 and 646 nm.
- **The sun's light went straight.** Air bends it, by up to a degree or so where it grazes the ground and goes on: red light then reaches the low air while the sun is still under the edge. No bend, no sliver.
- **The light scattered many times** is kept by the sun's height in columns 3.7 degrees apart, a spread that made the glow as strong all along the arc. Closer together round the level, it falls off on each side.
- **Haze sends some light nearly straight on**, more than ours did: the short bright stretch just over where the sun comes.

## The steps

| Step | What | State |
|---|---|---|
| S1 | The video read; ours beside it; the true colours of this world's air worked out off the game, by many wavelengths, to tell what of ours is wrong | Done, 2026-12-29 (above) |
| S2 | The rim's own sum (`globeOver`, `world/rules/made/globe.wgsl`): its colours, its layers, the red sliver | Written: `rules/src/light/rim.rs` (its table, a world's own) and `draw/shaders/rim.wgsl` (`rimOver_`), in the sky's pass alone; none on foot, none where the sun stands high over the edge. Looked at from 400 km, 2026-12-29: the violet is gone, a clean blue, under it pale green, yellow and a thin dark orange, as the video's |
| S3 | **The sun itself**, built with the rim, not after it (the owner, 2026-12-29): its disc looked for along the way bent by the air, so that it comes as a thin lens and grows; deep red, orange, white by the air it is seen through; its glare and what covers it move with it. Its corona and its glare's strength against it: World - Suns | Written, 2026-12-29, World - Suns agreeing (they review `Hour::hides`, and keep the corona and the glare's strength): `rim.rs` `Turns`, `Sky::bent_down`, `seen_past_rim`, `rim.wgsl` `rimTurn_`, `rimLeaves_`, `rimLooks_`, and one rule at every height, from the ground out to space. Looked at, and mended since: its glare was coloured by the older sum, pink before white, and covered the lens (`Sky::comes`, what is left of its disc's own light, tells it now); its beams (`Sky::shafts`) were always told at their brightest, a pink cloud over the rim before the sun was there: they go by how much of it is seen and how much of its light comes through. The first light of a sun after a night has a red, then an orange glow of its own (`glares_by`), no round spot in its glare and no star of rays while but a part of it is over the edge; seen so, 2026-12-29 |
| S4 | On other airs: thin, thick with haze, dusty, of methane; the ground's sunsets unchanged; its cost; before and after for the owner | Seen, 2026-12-29, on worlds 5, 12, 45, 77 and 120: each its own, the thinner the air the sooner white, world 5 a deep orange, 120 (its ozone in a thin layer) a blue white. Mended by them: a dark smudge in the bright rim just before the glow came, for the light the eye scatters round what is bright left out all within a degree of a sun (`glowFrom.wgsl` `besideSuns_`). The ground at 600 m with the sun low, and at noon: as before. The smudge is gone, and two small faults the closer looks showed: a grey half disc under a thin air's rim (the glare's hole for a moon, open for the world's own edge: `rest.w`, `give_faces`), a small box of light under the first sliver (`SLIVER_`). Its cost, alone, 1920x1080 on the owner's card, 2026-12-29: the sky's pass 1.5 ms where it was 0.8 with the sun at the edge from orbit (174 frames a second for 207), 0.1 more by day from orbit, 0.4 more with a low sun near the ground, nothing at the gate. Then the sun was found seen through the land's own haze, not the air its sky is drawn with (its glare by day a quarter weaker on the ground, its first light redder from orbit): mended, `a_high_sun_is_left_as_much_as_the_land_is_lit`; with the clouds of `927af821e` merged in, and a bright star's glow no more a square (`POINT_`). All tests of it pass (2026-12-29, late). World - Suns' review: a black hole's disc rises with its glare, and an eclipse of a low sun keeps its hole in the glare (this one by its sum, not seen in a picture). Shown to the owner, before and after. Done: the owner's yes, 2026-12-30 |

## What must hold

- The colours come from each world's own air: its gases, dust, haze and ozone. No colour painted.
- **One sun, from the ground to space** (the owner): how it is raised, pressed flat, reddened, hidden by the world's edge and how strong its glare is come from one table of the light's own way through the air to an eye so high. No
  two effects faded into one another. So the sun low over the ground changes a little too: Bennett's formula is out of the game.
- The air's own glow is still summed two ways, by the ground's picture of the sky and by the rim's sum, one giving way to the other as one climbs out of the air: one alone once [part 12](12-sunrises-from-the-ground.md) is built. Till then
  the ground's sky stays as it is.
- No lens flare, no streak, no camera's glare.

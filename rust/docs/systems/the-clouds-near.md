# The clouds near

## Job

A world's clouds with a thickness: seen from under them, beside them, from over them and from inside, out to 240 km and up to some 40 km high, where [the flat ones](clouds-from-high-up.md) take their place by 80. Weather 5 of [the weather's plan](../../../docs/rust-weather-plan/12-phases.md), begun on 2026-12-31.
**Not its job**: what the weather is ([weather and wet ground](weather-and-ground.md)); the clouds from higher up and farther off, and their shade ([clouds from high up](clouds-from-high-up.md)); rain, flashes and fog (weather 7, 10 and 11).

## Owns

- `draw/shaders/cloud_field.wgsl`, `draw/shaders/cloud_lit.wgsl`
- `draw/shaders/pass/cloudColumns.wgsl`, `draw/shaders/pass/cloudMarch.wgsl`, `draw/shaders/pass/cloudKept.wgsl`

Their windows are worked out by `draw/src/clouds/columns.rs`, [the clouds' own](clouds-from-high-up.md).

Door sum: `4fd0bfc1`

## In and out

In: the weather's map and its showers, the four shapes of the flat clouds, the wind aloft at the eye, the frame's depth. Out: a picture at half the window's size (each point's light, and what it lets through; how far off its clouds are), laid by the pass that lays the flat ones.

## How it is built

**What stands over each place is worked out ahead** (`pass/cloudColumns.wgsl`): three windows round the eye, 24, 96 and 384 km to each side, 768 points each way, a strip a frame. Told of a place: how deep in a low cloud, a middle one and a tower it is (under nought: out of it), how much ice hangs over it, its low clouds' base and thickness, how heaped they are and how much they cover. It is cut by the shapes the flat ones are cut by, so that both stand in the same place. Two pictures of each window, one read while the other is made; again once the eye has gone an eighth of it, or its clouds a tenth of a point.

**A cloud is a distance to its outside, km** (`fieldOf_`, `cloudIn_`), not a noise asked at each step: a ray strides over clear air by it. Two of the shapes, 3.1 and 0.57 km wide, heap and fray that outside, a third, 17.67 km, swells the towers. So what is told must be a true distance: a tower told by its height over each place had no bulge on its sides.

- **Low**: heaps, or a deck with a rolling top; level, frayed bases.
- **Middle**: small heaps with sky between them where it is thin, a whole sheet the deeper in it, up to near the ice where it is deepest. Deep low ones under deep middle ones are one grey sheet, rain's, let down out of the middle one little by little as both deepen: filled at once from the one to the other, its edge was a cliff some km high.
- **Towers**: a foot, a waist, a round head; a weak one ends lower. Round the eye each is a shower's own, by how far a place is from that one's middle (the fourth number of the showers' picture, `pass/weather_showers.wgsl`), never by how much sky it covers: that is whole over half of it and gone at its end, and gave slabs with walls. A strong one has ice round its head, and in it its anvil, level on top, its underside rising to the rim.
- **The ice** is not marched: a layer a km and a half deep, asked once a ray, drawn out into strands along its wind; the ray takes it bit by bit as it goes, so that a storm that stands in it has as much before it as there is; none within a storm's own cap, as that thickens (a weak shower has none, and keeps the ice over it).

**The march** (`pass/cloudMarch.wgsl`) is at a quarter of the window's size, one ray of each four a frame, at most 96 steps: as far as the nearest cloud is, back by halves to where it was met, then by steps that grow as less is left to see. Outside them its least step is a third of a fine one at first and grows with how many it has taken: by whole fine ones, a thin plate some km off (a storm's cap, a small cloud's edge) lay between two steps of one ray and not of the next, always the same, and stood as a comb of fine lines. That least step goes by the ray's dice too, as its start does: one that nears a cloud by ever shorter steps has lost where it began.

**Its light**: how deep a place is towards the sun, in seven steps to 18 km (near by with the heaps, then the masses, then storms alone, whose shadows lie far over a deck at a low sun); then what comes straight, what was sent round once, and what went deep, which loses its hue. The ice dims the sun on what is under it, less the lower the sun: that light went through it hundreds of km off.

**Put together** (`pass/cloudKept.wgsl`) at half the size: this frame's ray, and the three others where they were a frame ago, moved by how far off those clouds are and held within what the rays round them show. So however edges are smoothed (`Smooth::step` tells where the last eye stood in every mode, `ray_of_four` gives each ray its turn): with a ray for sixteen pixels and no past, their edges were stairs of squares with "Edge smoothing" Off. The first frame after a jump alone has no past, and a still of `--views` taken with edges off. Each frame is told its ray as it is drawn (`clouds_turned`), not with the moment: a still, many frames of one moment, sent the same ray in each.

## What is modular

A kind of cloud is one more field in `fieldOf_`: how far in it a place is, how thick it is, how it swells, heaps and frays. What it needs told of a place is a number of a column.

## What must hold

- The drift comes round where all three shapes do, `the_window_that_needs_it_most_is_made`.

## Why so

They stand where the flat ones lie: a shape changed in `cloudColumns.wgsl` is changed in `clouded.wgsl` too.

No ray's dice choose what it meets (which window, where the ice lies) nor where its light is asked (`towardsSun_`): each showed as rows of dots. And a cloud met after a long step is sought back to the pixel, or its wall stands in shelves round the eye.

What hides the sun wholly is 1 in `AtEye::sun`, never nearly 1: the glare that was left shone through a cyclone.

Columns read from point to point by a straight line, never by a curve that rests at each: that ribbed the far towers. The bulges stand out of a tower by less than half of what they cut in, or it has balls of cloud over it.

## Cost

With the clouds and with `--no-weather`, world 3000 at 2560 x 1440, RTX 4060 Ti, as they went out with the release (4139383bf, the evening of 2027-01-01; its passes: `cloudMarch`, `cloudKept`, `cloudCast`, `clouds`):

| View | Its passes, ms | Of which `cloudMarch`, `clouds` | Frames a second, with and without |
|---|---|---|---|
| on foot at the gate | 3.5 | 0.6, 2.6 | 64, 81 |
| in its wood | 2.8 | 1.7, 0.9 | 74, 93 |
| 60 m up, looking at the sky | 3.0 | 2.0, 0.8 | 92, 131 |
| 12 km | 3.5 | 2.1, 0.9 | 60, 80 |
| small scattered clouds by day, 13 km | 1.8 | 0.9, 0.8 | 60, 69 |
| among storms' tops by day, 6 km (4N 130W) | 3.6 | 2.4, 0.8 | 84, 124 |
| the same (12N 130W) | 3.5 | 2.3, 0.8 | 85, 122 |
| under their deck, 200 m (4N 130W) | 4.1 | 3.1, 0.8 | 109, 196 |

**Two views are at 60 with nothing to spare.** Before that day's last mends (a ray's least steps shorter, its past used in every mode) the sky took 2.0, 12 km 2.6, the wood 2.5, the gate 3.3, the small clouds from 13 km 2.2: up to 1 ms more now, in `cloudMarch`. Without the clouds four of the five were 4 or 5 frames a second slower than that morning too, not by them. Not timed again since the morning: 2.5 km up 1.9; the small clouds from 200 m and 3.5 km 1.8; the flat ones alone, 900 km 2.1, 2,500 km 4.9 (61 frames a second, 93 without).

The shade is taken from beside a pixel within 60 m too, no more asked again at each leaf's edge: on foot `clouds` went from 2.7 to 2.5. **Why it costs 2.5 on foot at the gate and 0.9 in the wood is not known**: not the shade, which asked at every pixel would be some 0.6. What a lower quality could leave out: the last four of the seven steps towards the sun, the finest shape, the widest window.

## State

Built, and looked at on world 3000 from 2 m to 900 km, noon to midnight, among storms, with edge smoothing Off, in fast flight, in both cockpits and over snow, and on world 47 over a cyclone (2026-12-31 and 2027-01-01). Not looked at: beside photographs from the ground, in the browser (it compiles for a page). Still wrong: from 14 km over 2.67N 79.16W of world 3000, a storm's front stands as one smooth pale sheet beside its lumpy cloud (seen since 2026-12-31, its cause not looked for). Not there: rows of small heaps along the wind, clouds mirrored in water, the eye opening under a deck, a cyclone's open eye (the map is read over some 60 km, wider than it: seen from orbit alone). From 200 km the flat ones have dark grains in places.

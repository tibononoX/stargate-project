# The ground, 15: ice

Part of [the ground](../20-the-ground.md). **Asked for and begun on 2026-12-24**, by Game - Rust conversion. The owner, on the pictures of every ground and of a glacier from 3 km up: "Ice can get some improvements".
It brings G7's ice forward. Marks: [C] read in the code; [M] from memory, a guess.

## What there is today

- **One white everywhere**: a glacier, an ice sheet and the snow on a peak are all `u_snow`, flat, from a boot's height to space [C: `made/ground` `nearGround`, `made/globe` `groundAt`, `farLand`]. A lake's ice alone is blue-grey.
- **No ground of its own**: under one's feet, ice is painted as snow [C: `gSnow`].
- **A glacier's tongue is known**: how far inside its edge a place is, how far up its tongue [C: `rules/glaciers.wgsl`]. None of it reaches its colour.
- **Its tongue has snow on it all year**: it is held at -8 °C so that nothing grows there, so summer never bares it [C: `glacierKeeps`].

## What real ice has [M]

| Seen from | What tells it is ice |
|---|---|
| **The air** | White above its snow line, **bare and blue-grey below it** in summer. **Dark bands of stones along it**, that follow its bends; stones heaped down both its sides and over its snout. **Crevasses across it**, in sets, where it steepens. Dust in long streaks |
| **A walk** | A pale crumbling crust, small dark holes where dust has melted in, old cracks healed as straight blue bands flush with the ice. Where the wind has swept it: clear, deep blue, white cracks standing in it, clouds of bubbles |

## How

- **How bare it is, and how far across**, told with the land's points in the place of the water that is not there: its ice's water is said 60 to 64 m under it (60 as today, up to 64 at its snout), and its salt's number says how far across its
  tongue a place is, from side to side. No number more is kept, nothing more read [C: `waterPacked`].
- **One rule of its colour, `iceSeen_`** (`world/rules/ice.wgsl`), asked wherever ice was `u_snow`: its snow, its bare ice, its bands of stones, its crevasses, its dust. Each part fades to its mean as it gets
  smaller than a pixel, so near and far agree, and what the globe is painted by from space is that mean.
- **Crevasses run across the way the ice falls**, by its slope, their pieces held to the ground and never drawn as one long curve. **They are blue and flush, healed**: a dark hole painted flat would be seen for what it is under one's feet.
  Up close (2026-12-24) their lips are broken, a stride's pieces and a hand's, and they narrow to nothing where they end: faded, they had been half seen through, two sets crossing.
- **Its sides meet the ground gently**, under what its valley shed on them: with a sharp fold there the mesh rose and fell by half a metre from a point to the next, seen as teeth all along its edge. The frozen ground's net of cracks stays under it.
- **A tongue bares in summer**: its snow is asked of the warmth its place would have without it. In winter it is white again.
- **A ground of its own in the Texture Viewer**, "Ice", four propositions, all to be kept: **A**, weathered, a white crust and blue holes; **B**, clear, a glacier's; **C**, dusty and windswept; **D**, a frozen lake's, in plates. In the game (T4) it is a kind of its
  own, two layers more (1.4 MB each) for each kept.
- **Clear ice is seen into** (`draw/shaders/ground/clear.wgsl`): its sheet has only what lies on its top (frost, bubbles, scratches). Under it, two depths of cloud and the faces of its cracks, found by the way one looks:
  they hang like curtains and move under the ice as one walks. The owner, on the first draft, 2026-12-24: "the cracks parts I highligted are going down in the ground and should have some kind or parallax effect to them":
  long smooth cracks, their walls 0.5 to 2 m deep in straight streaks, in place of short ones with corners. Then "It's great, but can be improved" and "the crack lines themselves needs to look like cracks, not just curved lines":
  straight runs with sudden kinks, forks, strands that part and meet, a flat facet of wall to each run; the lake's frost heaped, its walls lit by the sun, its bed of silt, weed and stones. It shines as wet ground does. **This cannot be painted once in the rings**: in the game it is worked out each frame, for clear ice near the eye alone (I4).
- **How it goes in the game** (I4): the owner, on the pictures of the four, 2026-12-24: "Yes, it's good". Three kinds of ground more, two layers each. **Weathered** is a tongue's own; **clear**, in the bluest of its streaks,
  swept, short of its sides; **dusty**, where its dust, its bands of stones and its snout are, and in long patches of a dry cold land's ice sheets (under some 0.45 m of rain a year). Which lies where is said by `iceSeen_`, so that what
  is blue from the air is clear under one's feet. Near, a colour goes through its ice's scale about that ice's mean: the same from any distance. Clear ice's depth: worked out each frame in the tiles that hold some within some 100 m, by a program of their own; nothing where no glacier is.
- **No wavy bands** (the look rules): the real ones' curved stripes across a tongue are left out.

## The owner's pictures, 2026-12-24

"Inspiration for some ice variations": three pictures of another game's ice, then a fourth, a frozen lake; never to be copied (kept in F:/Stargate/shows-refs, tags `Ground, Ice`). What each says, and where it goes:

| Picture | What is in it | Goes to |
|---|---|---|
| Clear ice under a rover | Deep turquoise, plates parted by cracks, white curtains hanging from them into the ice, a lamp's light on it | B |
| A plain under a cliff | White packed ice with grey-brown grit in its hollows, small broken bits; **spires and leaning blades** some 5 to 40 m high; **an ice cliff** at a plateau's end; **an open crack** across the ground | C; I5, I6, I7 |
| A frozen lake, a man on it | A slab of **plates that all touch**; every seam white with frost and going down as a **cloudy wall, all to one depth**; under them clear turquoise water, what stands in it; the shore mirrored on it, the sun's sparkle | D; I8 |
| A bay of broken ice | Turquoise blocks lit from inside, rubble and rock dust in streaks over blue ice | A tongue's look (I2); I5 |

## What could carry the standing ice [C, read on 2026-12-24]

- **Where**: cover 0 has no solid stones today (`world/src/numbers/grounds.rs` `all` leaves ice out). Icy moons are there (`MoonSurface::Ice`), hills and craters painted as ice, no crack nor ridge of their own.
- **Spires and blocks**: a new family of the solid stones (`forms/src/rocks/families.rs`, `kinds.rs`, `ways.rs`), a colour of its own. Up to some 10 m as things are; taller asks for more room round each, a wider reach of what one
  walks against (6.5 m today) and a sharper picture from afar. Light through it: things' light can (`litBy_things`), stones do not ask for it yet.
- **A cliff**: a step in the land's own heights (`glacierOn`), two or three of the mesh's cells wide (2 m near, 8 m at 1 km), gone with distance as `ledgesOf` is, or it is drawn as a row of dashes. An ice sheet has no thickness yet.
- **An open crack**: some 5 m wide at least to be cut in the land and walked into, by the cells the frost's cracks have (`made/relief` `frostOf`). Narrower ones stay paint.

## The steps

| Step | What it brings | State |
|---|---|---|
| **I1. Its ground** | "Ice" in the Texture Viewer: A, C, and B and D seen into | **Done**, 2026-12-24: "Yes, it's good" |
| **I2. From the air** | A tongue bare in summer, its bands, its crevasses, its dust; an ice sheet's snow with soft drifts | Done, 2026-12-24: a tongue seen from 700 m, from 60 m and from its foot; an ice sheet's drifts written, not looked at |
| **I3. Pictures** | A glacier from the air, before and after; the four grounds at a boot and standing | **Done**, 2026-12-24: "Yes, it's good" |
| **I4. In the game** | A, B and C on glaciers and ice sheets; grit on it as stones laid on ice (part 10) with T4 | Done, 2026-12-24, but for the grit laid as stones: A, B and C written, built, their tests passed; read by a fresh helper, seven points mended (the clear ice's glint and shine ended on lines; wet ground beside a glacier shone as clear ice; a tongue was paler from afar); built again, its tests passed. **Timed, 2026-12-24** (RTX 4060 Ti, 1920 by 1080, all the picture ice worked out anew, ms over today's 5.4 to 6.3): weathered 0.6, dusty 0.7, a frozen lake's 4.2 to 5.5, **clear 22.7 to 27: too dear**; its far cracks let go first, 9.6 to 14.7; its sums made fewer, 4.8 at a boot and 10.7 standing, still too dear; its cracks found in two passes, first which of them a point can meet, 6.3 at a boot and 11.2 standing; its cracks painted once for a world (`ground/cracked.wgsl`), no longer worked out at each point: **3.6 at a boot, 6.0 standing, 5.6 at 10 m** (a frozen lake's 2.8 to 4.0, weathered and dusty 0.5). **Looked at in the game**, and mended: half of each tongue was white and the rest as its sides, how far across it being kept where a river's number is (`pieces.wgsl` `waterOfPiece_`; whole since); its streaks broken in squares and lozenges some 13 m wide, by a noise whose cells are square (crumbs of 3 m now, `iceSeen_`); its edge on the rock toothed (its cold as steep inside it as outside, `glacierKeeps`, then ragged by lumps wider than a cell of the mesh, `iceEdge_`); the star in clear ice a disc ten degrees wide in a mist (`iceGlint_`: a small one, broken by what is uneven of its top). **On a first start clear ice lies flat, no cracks in it**, until its drawing program is compiled behind (some 25 s, once a machine): a driven copy's `wait settled` does not wait for it |
| **I5. Ice standing** | Spires, leaning blades, broken blocks and their rubble: solid, walked against, on ice sheets, tongues' snouts and icy moons; made in the Nature Viewer with World - Plant generator | The owner's yes, 2026-12-25, its rubble's too, drawn again to match its ground (below); **in hand**: built, looked at from the air and on foot, its tests passed; **being improved** (below), then its time, and the owner's look |
| **I6. Ice cliffs** | A glacier's snout and an ice sheet's end as a wall of blue ice, 10 to 60 m, its rubble at its foot | The owner's yes, 2026-12-25; **in hand**, **being improved** (below): only in icy land since; on world 3000, 26 m high at 41.7423 S 15.0614 E, 31 m at 41.7397 S 15.0649 E, found by `ends_found`, outside the repository (a wall is told from a cold hillside, white over bare rock, by the 2.5 °C and more its ice keeps its land colder); a sheet's end, its slope over 45° painted so too, not looked for yet |
| **I7. Open cracks** | Crevasses one can fall into, 5 m and wider, on tongues, ice sheets and icy moons; long ridges and cracks on the moons | The owner's yes, 2026-12-25; **in hand**: built and looked at; its walls' white teeth and panels mended, then **improved** (below), looked at (clean lips, near and from 25 m) and timed; left: the owner's look |
| **I8. Frozen lakes** | D on the lakes that freeze, over the lake's own bed as its water shows it, the sky mirrored as in its water; stood on. Pale blue and flat till then | The owner's yes, 2026-12-25; **in hand**, written and built the same day, its small tests passed; looked at once (15 pictures): the plates good; its snow from 60 m, its snow's light and its water up a steep shore mended, and looked at again: right; timed; left: the owner's look |

**I5 to I8 drawn as ideas** (2026-12-25: each a scene told by a shader alone, outside the game, none of it built): towers broken by a glacier's fall and blades on an airless moon; a wall 31 m high
with its blocks at its foot; a crack 5.6 m wide and 30 m deep, a bridge of snow over it; a lake in plates. The owner, shown them the same day: "All are amazing, but this on the picture looks off, it doesn't match the ground well visually", of the rubble on the moon.

**What fell belongs to the ground it lies on.** That rubble was turquoise and lit from inside even in the shade of a tower, clean, set on a near black ground it had nothing of. So: more than half of its ground's colour in it,
the more the smaller; its foot in the ground, raggedly; the ground's dust or snow on its flat tops; most of it small, few large; ice lets light through only where the sun reaches it. The same for the cliff's. Drawn again so, the moon's rubble has the owner's yes (2026-12-25: "Yes, it does", asked whether it belongs to its ground now).

## "Improve them first" (the owner, 2026-12-25)

Asked, on eight pictures of the five as built (cliffs, cracks, towers and blades, lakes, small sticks), whether they go in the game: **"Improve them first"**. None is handed over before the owner's yes. Laid beside the drawings that had their yes:
**The yes, the same evening**, shown the lakes again ("All are much much better now", but for the lakes' far cracks, since mended): asked whether all five go in the game once they hold 60 frames a second at 2560 by 1440: "Yes, all five".

| Of | What was wrong | What is done |
|---|---|---|
| **Cracks** | A lip in saw teeth, walls in flat stripes | Its outline is told once (`rules/iceCracks.wgsl`) to the land and to the pixel: each pixel near one follows its own way in, over the true lip and down to its wall or its floor, whatever the mesh's triangles do. White at its lip, deep blue, then dark; the lip's own shadow down its wall |
| **Cliffs** | Flat blue striped panels, no depth | Blocks some 5 by 8 m set in and out by up to a metre, smaller ones broken off them, dark gaps between: met by the pixel's own way (`rules/iceWalls.wgsl`), lit and shaded by themselves; paler |
| **Towers, blades** | Thin, sharp, all alike: crystals | Broad slabs side by side, each in one mass, a third of them of two set into one another, the highest broken off aslant (`forms/src/rocks/ways.rs` `slab`); twice the blocks round them |
| **A cliff's foot** | Straight on gravel, in a row of teeth | Some ten metres of snow and broken ice before it, on any slope, as far out along its sides (`glaciers.wgsl` `APRON_`, `shed`); what broke off the wall lies there in heaps, all along it, by a rule of its own (`stonePlaces.wgsl` `stoneLand_`: told by how bare that snow is, to a hair) |
| **An icy moon's ground** | White from afar, dark gravel at one's feet | Bare rock was asked for by its height over a sea it has not (`made/globe.wgsl` `steepOver`): all of it was over that. Its ice pale and grey now, its world's dust on it in wide soft reaches, the same near as far |
| **Lakes** | One flat teal, thin walls | Deep and shallow under the ice, sliding as one walks; white discs of gas in stacks; thicker, brighter walls, wider frost; the sky's own colour mirrored that way |

**Where they may be** (the owner, 2026-12-25, as the improving went on): "ice towers etc should only be in icy biomes, places constantly iced, and not on frozen rivers etc (those towaers take time to exist and can only happen under certain conditions)". So: towers, blades, their blocks, cracks and cliffs only on ice that lasts from year to year, of a glacier, a sheet or an airless world's caps, thick enough to break; never on a river's, a lake's or the sea's, whatever the season; nor on a tongue that has run down into a green valley, whose own land has a warmest month over 4 °C (all of them under 2 °C). One rule, `rules/iceYears.wgsl`, asked by the four; a test holds it (`ice_stands_only_in_icy_land`). So the first cliffs shown, over a green valley, are gone: a tongue thins out there.

What a point tells of a crack or a cliff (how much lower its ice is cut) is kept in the bits its water has no use for on ice (`made/pieces.wgsl` `cutPacked_`); what a pixel met, in its water's word (`made/pass_pack.wgsl` `iceMet_`). No room more is taken on the card.

## How the frozen lakes are made (I8, begun 2026-12-25)

- **Its rule is one** (`iceNear`, `world/rules/fromHigh.wgsl`: summer, warmth now, depth, floes): the card draws by it, and what one stands on asks it too (`icedAt`, `world/rules/ground.wgsl`). One walked through a
  frozen lake onto its bed; its ice holds up one's feet and the jumper's legs now (`Under::bottom`, `Under::bed`), the sea's too, but not what is under it already. Open water still lets one through
  (the owner, 2026-12-23). The boots and the ear are told of standing water's ice by it as well (`Lay`), no more by a shorter rule of their own.
- **Seen into near**, by the program that sees into a glacier's clear ice: its tiles are those with a frozen lake in them too (`pass/sort.wgsl` `ICE`), no other land paying. The plates of the Texture Viewer's D
  (`ground/plates.wgsl`), over the lake's own bed as its water shows it.
- **Its snow**: some three tenths of a lake that thaws in summer, most of one that never does and of a river; from afar the same share and the same mean (`world/rules/lakeIce.wgsl`, read near, by
  the smallest lakes and from space), no line where near ends. Its sides are lit (`lakeLit_`). First thin straight drifts, one lozenge like another; the owner, 2026-12-25: "What are the white "trails"/"lines" and can you improve them?". So: fields of it some 30 m wide, ragged, thin at their edges, wide places swept clean between; threads the wind draws off on the lee of each (`lakeCovered_`), one shape near and far, its fields the planet's own. The sea's ice keeps its look.
- **Only on level ground**: a steep shore's side showed its water in teeth between two of the mesh's points (`groundByWater`).
- **Its cracks from far and from the air, and its smooth parts** (the owner, 2026-12-25, shown the lakes: "All are much much better now. Only issue I see is those cracks on frozen lakes: the parallax seems to work well
  but clearly fades when you look further, to only show nothing. The further texture should still show coherent cracks but without parallax to save perf, so cracks should show up from further away and when flying
  over too. Also, cracks shouldn't cover ALL lakes or ALL parts of a lake, some lakes can have some of be fully clean and smooth without cracks"; **in hand**). The same plates laid flat (`ground/lake_net.wgsl`
  `platesFlat_`), in every program of the land: each wall as wide as it stands in the ice seen that way, the frost along each seam, each as much of a pixel as it covers, then their mean. Its long cracks
  are some of those seams ("The cracks should ideally coincide with the parallax ones"): those between two plates of a wide net, 26 and 130 m, each small plate the one's or the other's; straighter from high up. How cracked it is: `lakeCracked_` (`world/rules/lakeIce.wgsl`, by the planet's own place), whole lakes smooth, whole lakes in plates,
  most some of each; a few long cracks run on alone into the smooth parts. What lies under the ice was smeared seen from right above (its slide divided by the slant, not times it): mended.
- **Its shine**: the sky by its slant, the star small and bright. No trees mirrored: the game mirrors nothing but the sky in its water.

## How the ice towers are made (I5, begun 2026-12-25)

- **Solid stones of a tenth family, ice** (`forms/src/rocks`), come three ways of their own: a **tower** (4 to 40 m high, some 10 the most often; two or three broad slabs side by side, seldom one alone, each in one mass or two set into one another, the highest broken off aslant, lower ones beside), a **blade** (1.6 to 18 m, two to four thin slabs side by side, all one way: the sun's work, where there is no air), a **block** (0.3 to 3.4 m, most small, few large). No crust's own, and never brought to other grounds: a world's other stones stay as they were.
- **Where** (`world/rules/iceStands.wgsl`): in crowds 30 to 60 m wide, where a glacier falls steeply (its big forms from 6 to 12°), at its snout, seldom on a sheet; on an airless world in wide fields. Their blocks among them and some 20 m round. One rule for the solid
  ones and for the smallest bits, which their ground is painted with (part 10's way: none on ice before).
- **Their look** (`draw/shaders/stones/ice.wgsl`): flat broken faces cut through it at two sizes, so that nothing repeats on 40 m of it; two pictures on the same stone, broken and eaten by frost; the years' beds straight through. Its light: the star's through it, blue the
  longer its way, only where the sun reaches; the sky's in its hollows. On an airless world greyer, darker at its foot.
- **What fell of it**: over a third of its ground's colour, the smaller the more, its ground's dust or snow on its flat tops, its foot raggedly in it: the owner's rule, above.
- **State**: built and looked at. World - Plant generator, asked on 2026-12-25 who makes the shapes, has not said: made here.

## How the ice cliffs and the open cracks are made (I6 and I7, begun 2026-12-25)

- **Both are the land's own heights**, no thing set on it: walked round, met and fallen into as any ground, drawn from as far as the mesh holds them.
- **A cliff** (`world/rules/glaciers.wgsl` `glacierEnds_`): a glacier thinned out to nothing at its snout; where its land is icy too (above, "Where they may be"), one in two now ends 13 to 48 m high, in blocks some 18 m wide, each its own height and standing out or back. Its lower blocks stand a step before
  the rest. Before it, some 7 m of snow (`APRON_`) with its broken blocks, the thicker and the larger the nearer to it (`iceStands.wgsl` `iceHeaps_`, `stonePlaces.wgsl` `FOOT_SHEDS_`), no towers.
- **A crack** (`world/rules/iceOpens.wgsl`): 5 to 11 m wide, 10 to 32 m deep, no deeper than three quarters of its ice, at most 125 m long, all those of 2 km nearly one way; straight runs of some 14 m with sudden kinks. Both its ends rise to the
  ground: one who fell in walks out by them. In sets where a glacier falls steeply, seldom on a sheet; where there is no air, a low ridge along each side. None within 120 m of the gate.
  A sheet's only where its land lies under some 19 to 29 degrees by its **whole** slope, its map's with its relief's (2026-12-31, ticket 278): by the relief's own alone they opened across faces of rock 50 degrees steep, with ice painted round each in toothed patches.
- **Their walls** (`ice.wgsl` `iceWall_`): broken in blocks some 5 by 8 m, each its own tone and slid a little; the years' snows one straight bed on another, the dust of a dry one a line 4 to 14 cm thick, broken here and there; blue where it broke lately, white where the sun has eaten it. On a
  glacier or in a crack alone; a wall never turns to rock for being steep (`iceLevel_`), and none of the season's snow lies on it (`iceWalled_`).
- **Told by the face that is drawn**, not by its points (`inputs.wgsl` `iceFaced_`): a wall is narrower than the mesh's cells, so its triangles hang down it from points that lie level, and the snow of those points hung down it in white teeth.
  Two mends by the points' own slope changed nothing. Any new shape as narrow (part 18's) has the same to meet.
- **Painted by its own face** (`ice.wgsl` `paintFacing_`): the near ground's paint is kept as seen from straight above, and hung down a wall in hairs; so are its textures laid. A high cliff makes its land's big forms steep
  too, so any glacier's face over some 50° is a wall, however steep its land. A wall that leans back a little (39° and more) is painted so too: white panels hung on its lower half.
- **Its border's raggedness ends two cells inside** (`iceEdge_`): 5 °C either way was enough to uncover its land's gravel all over a glacier, in patches from the air and in teeth down its cliffs. Its foot and its very end are
  rubble (`iceFoot_`), which thins out to nothing before a wall (`glacierTrough` `foot`).
- **Told as far past its lip as a triangle reaches** (`iceOpens.wgsl` `iceLip_`): nine of a point's steps, 11 m on the finest land. Its rules are given a step of **none** there
  (`nodes.rs` `spacing_of`), so that a mark in steps was no mark: white panels on every wall far from the equator, through three mends. A shape's reach goes by `max(px, spacing_ / FINEST_)`.
- **A crack near is asked for only where one is cut** (`pass_pack.wgsl` `iceMet_`): a wall's steep triangles with a crack within reach were drawn by the crack's rule, which gave them back the level snow round it: the last white panels,
  after three mends that missed. Found by painting each rule its own colour in an open copy. Now one corner at least must be cut (`cutUnder_`, its third number), or the drawn face itself lie level (`faceUp_`): by the points' own slope,
  thin blue slivers came along a crack's lips.
- **The blocks under a wall lie on the snow, not in it**: a kind's `buried` is how deep it is set, not how thick it is; 60 large ones were counted there and none seen, white on white and sunk. Now shallow, 0.6 to 0.86 as thick as long, two in three
  without the season's snow on them, and less of their ground's colour where that is snow; then ten metres of snow still looked bare: one of them every 5 m, 1 to 1.5 m wide,
  under a wall of 26 m, a cell of the ground (5.6 m) holding but one thing. So two in three are now heaps of five to seven blocks (`kinds.rs` `heaped`), up to 6.4 m wide and most over 3 m along all the foot, and between them the small cells' are 0.4 to 1.7 m
  (`pass_grown.wgsl` `size_`). A wall in a cell's own slope no longer empties it (`stonePlaces.wgsl` `holds`).
- **Timed, improved** (2026-12-25, RTX 4060 Ti, 1920 by 1080, the land's ms against the shared game's): a wall and its rubble 10.8 over 7.6 (89 frames a second), a cracked lake on foot 8.5 over 9.8 (113), from 60 m up 11.4 over 7.5 (86). At 2560 by 1440: 16.9 over 12.1, 14.3 over 16.8, 19.3 over 12.7; and a desert with no ice 8.1 over 7.5. **What it was**, each part taken out whole of the shaders (`desk --tries`): the lakes' code, carried by every program of the near land, cost the wall 1.4 ms with no lake in sight; fewer products, tiles seen into sooner flat: next to nothing. So a frozen lake has a kind of tile and a program of its own (`LAKE` in `draw/shaders/pass/sort.wgsl`, tile 12 in `programs.txt`, `ground/lake_deep.wgsl`), the others `no_lake.wgsl`, its mean alone; a volcano's kinds and the far land's keep its cracks laid flat (`ground/lake_flat.wgsl`). **The lake from the air, last** (2026-12-26, at 2560 by 1440: 18.6, then 16.3, 60 frames a second, a wall 14.8 and 64, a lake on foot 12.6 and 76; handed to the shared game that night): the bed under it was painted and covered (`hidden_` in `made/near_kept`: 1.3 ms); shore, sea ice and how frozen it is were asked where they can change nothing; its snow's light is told by its height's own slope (`lakeRise_`), not by a second set of forms. The four corners' numbers of the ground's noises are made with fewer products (`same`, `lookAt_`, `latticeD_`): a desert is quicker than it was without any ice. Asking the nearest cells first for the cracks: nothing, taken out again.
- **An open copy takes in a shader only as it changes under it**: it opens with those it was built with (`tools/seen.sh` with `LIVE=1`, outside the repository).
- **What a fresh reader found that no picture had shown** (2026-12-25), mended: a crack stopped dead at a sheer wall wherever fewer were allowed (its share was asked at the place, yes or no; it now grows shallower), and along the sides of
  its lattice's cells (it is now a disc stood on edge, within them); it could run lower than a lake or the sea beside it (`room`: no deeper than its ground stands over its water); on a world with no air it could open in bare rock (now where its
  caps are, `kit_.z`); towers could stand in one (`stonePlaces.wgsl`: none where its lip is told). One landed on a frozen lake waits till the season is known, or was put on its bed (`under.rs`).
- **What a second one found** (the same day, after the improving), mended: where two cracks meet, the shallow one's floor hung over the open deep one, and one seen near its end was drawn up to twenty times too deep (`iceWalls.wgsl` `riftMet_`); a glacier's ragged
  border, a crack's floor and a wall's blocks each changed at a distance (`pass_colour`, `near_kept`, `pass_pack`: now by the pixel, or the same both sides); an airless world's far mountains were still too rocky (`fromHigh.wgsl` `hiddenSteep`).
- **Left**: a bridge of snow over a crack (nothing in the land's heights can stand over a hole: a thing of its own, if the owner wants it).

**Not in it**: the sea's ice, melt pools (the weather's).

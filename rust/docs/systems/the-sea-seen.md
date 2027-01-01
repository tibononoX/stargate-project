# The sea as it is seen

## Job

What light the sea, a lake and a river send to the eye: the sky and the star off a surface of waves, the same at every height, from standing by it to orbit.
**Not its job**: where the water stands and how deep its colour is ([its plates and its sea](plates-and-sea.md), [water and rivers](water-and-rivers.md), [the land on the card](the-land-on-the-card.md)); how it breaks and runs on a shore ([the water simulated](the-water-simulated.md)); swimming, and its sounds under water (not made).

## Owns

- `world/rules/sea.wgsl`
- `world/rules/flow.wgsl`
- `world/rules/openSea.wgsl`
- `world/rules/mirrored.wgsl`
- `world/src/moment/waves.rs`, `world/src/moment/waves/lake.rs`
- `world/rules/seaWaves.wgsl`
- `draw/shaders/pass/sea_waves.wgsl`
- `draw/shaders/pass/sea_asked.wgsl`
- `desk/tests/waves.rs`
- `world/examples/sea_winds.rs`
- `world/rules/apart.wgsl`
- `draw/shaders/beds.wgsl`, `draw/shaders/pass/bed.wgsl`, `draw/shaders/pass/bed_corners.wgsl`
- `draw/shaders/topped.wgsl`, `draw/shaders/pass/water_corners.wgsl`
- `draw/shaders/pass/water.wgsl`, `draw/shaders/pass/water_laid.wgsl`
- `draw/src/waters.rs`

**Door**: `seaWaved` (the water's own colour, how much of it is open water, the way up there, the way looked, the star's, a pixel's width, a lake or the sea, the sky's light and the star's; out: what is seen), called by `litBy` for the sea and by the near land's shaders for lakes and rivers. `seaFirst` (a way, its place, a pixel's width, its surface's up, its map and its water there; out: what is told of it before its floor), then `openSea` (that, how high its floor stands, the same place; out: its colour, how much is open water), for a pixel with nothing but sea in it; `seaLies`, the same colour for the coasts of `groundAt`: one sea, not two. `waveMoved_` and `waveMovedOf_` (how far its waves move a point: all its pictures', or some), `seaKeeps_` and `seaBroken_` (how much of its long waves is there, how white it is by [the water simulated near one](the-water-simulated.md), which has the rest). Near the eye, `Scene::water_drawn` (the frame's list calls it) by `waters::near` (the land's pieces that may have water in reach) and `Tops`, held with the waves (`draw/src/waves.rs`).

Door sum: `8f409529`

## In and out

In: `Moment::waves` (what makes the waves, what reads them). `u_seaWaves` (`world/src/moment/under.rs`): for rivers, the eye's place in the square their ripples come round in (2,048 m) and the clock in their time (600 s), so that no wave is told a large number. Out: linear light, before the air and the eye's curve.

## How it is built

- Each wave is one thing at three sizes (after Bruneton, Neyret and Holzschuch, 2010, without their moved mesh): wider than a pixel it leans the surface; narrower, its slopes go into how rough the pixel is; from orbit all of them have. The light is the same at every height: only which half has it changes.
- **Real waves** ([rust-plan/28](../../../docs/rust-plan/28-water.md), WA1, 2026-12-30): four pictures of 256 by 256 waves, 1,400, 260, 47 and 8.6 m wide, each with its own lengths (700 to 43 m, to 7.8, to 1.4, to 0.13), made
  on the card each frame (`pass/sea_waves.wgsl`, held by `draw/src/waves.rs`, [a world on the card](a-world-on-the-card.md)): each wave begun by its strength and a chance of its own (`begun`, only when the wind has changed), turned by the clock as fast as its length runs under the world's pull (`rows`), summed
  (`columns`), its smaller copies made (`halved`). A point holds how the surface leans, that squared, its height; the spread of a picture's leanings is 1, and how much each has is told beside (`Told::sea`, `Told::lake`).
- **What raises them** (`moment/waves.rs`): the wind (the one wind over open sea, by the root of the air's weight), the room it has (the sea upwind, looked for on the map; a lake as wide as it is found round the eye, a place a beat), the
  pull: how long and how high the longest are (`Raised`, by the Shore Protection Manual's growth up to Pierson and Moskowitz's full sea). A lake has less of the wind the narrower it is (`sheltered`). A swell from the windiest belt
  comes in over seas some hundreds of km wide. All of it goes over from one place to the next in some 12 s.
- **A sea to look at**: `cargo run --profile live -p world --example sea_winds -- 4 3000 20` (threads, worlds) tells where worlds' open seas are most and least stirred, with their wind, its room, their waves and their swell.
- **Never seen to come round** (`wavesAt`, `seaWaves.wgsl`): each picture is laid by a net of triangles as wide as itself, every corner reading it from another place; between corners one gives way to the next over a wave or two.
- **The same for all**: the net lies on a chart of the sea's own, one of 27 by 27 a face of the planet, never the eye's, which is laid anew every 1,500 m (the waves of before jumped then). From one to the next it goes over in 6 s.
- **From a boot to orbit**: what a picture's smaller copy lost of the leaning goes into the roughness (`left`), wave by wave, as the pixel widens.
- **White on it** (WA2, 2026-12-30): a wave that folds past a mark breaks, folds along the wind alone counted (by the fourth power of its angle's cosine: a line along its crest; by all ways alike it was a round spot), and its white stays where it broke, a third of it left after 3.5 s (`columns`, `LINGERS`). The mark is set so that as much of the sea is white as its wind makes it (`whitened`,
  `Raised::breaks`; Monahan and O'Muircheartaigh 1980: none under 3.4 m/s, 0.5 % at 8, 4 % at 15), shared among the first three pictures by how long the waves are that break (some an eighth of the longest; at a quarter, rafts 20 m wide). Four pictures more hold it, with a soft field that tears it into patches
  as it goes (`laced`, made once; read once more five times as fine at one's feet), an eighth of it a thin film between them; old white is thin, the water seen through it. Narrower than a pixel it is its share by the wind (`wavesAt`), so that a sea seen from high up pales evenly. It is laid over what the water gives back, lit as snow is (`seaWaved`). A sea come upon has its last 9 s gone through first, a tenth of a second at a time (`BEFORE`).
- **The star's own light off it** goes out over the last of its set (`seaBack_`), as its disc does: ended at the horizon to the hair, its road over the sea was cut straight across from orbit (ticket 228).
- The wind over it is the one wind ([weather](weather-and-ground.md), `windOver`), by its world's belts and their season since 2026-12-26 (`seaWind_`; 4, 6 and 10 m/s by the Earth's before), a lake's by its width (0.45 of it on any, before). How far its slopes spread by it as Cox and Munk measured in 1954: 0.003 + 0.00512 a m/s.
- **The star's path** is told wave by wave to nine tenths near, to six from some 100 m up (`told`, `seaWaved`), the rest as roughness: told whole, dark lines like cracks ran over it.
- What is given back: the sky the surface leans to by a rough sea's own share (Fresnel's), the star's light spread over the slopes not told one by one.

- **A storm raises it** (WA6, 2026-12-31): what the weather's storms bring where the eye is (`AtEye::wind`) goes to `Waves::beat`, which adds it to the wind that always blows, way and all (`stormed`), and lets it have blown over 300 km at the
  most (`room_of`): 30 m/s raise some 8 m, not the 19 of a whole ocean's wind. The colour has it too (`Told::storm`, `seaWind_`), less from 100 km off, none past 300. White stops at 0.35 of the sea (`WHITEST`).
- **Its top moved, near the eye** (WA6, 2026-12-31). Seven squares of 96 by 96 edges round the eye, each edge twice the last's, 0.25 to 16 m (longer from 200 m up), on a net that stays as the eye goes (`draw/src/waters.rs`, `pass/water_corners.wgsl`).
  A ring's last points slide onto the next one's net, so no edge opens. Each is moved by the pictures' own heights (`waveMoved_`), waves of four edges and more alone, up and towards the crests, which are sharper than the troughs
  (`SEA_PINCHED_`; how high for how it leans: `Told::tall`). No wave stands higher than its water allows; none rises over an eye near it. The pixel reads its waves where the point lay before it was moved (`seaShift_`).
- **The water from above** (`beds.wgsl`, `pass/bed.wgsl`): the net knows nothing of the land, so the land's pieces in view are first drawn flat from above into a picture of 768 by 768 points of 2 m: how deep, how high its level top, how much is drawn apart, how cold.
- **Its own depth first** (`topped`), so that a crest hides what is behind it and each pixel is lit once; then in the frame's (`pass/water_laid.wgsl`), for what is laid over the view by how far it is (the clouds, the smoothing, the marks on the land).
- **A deep sea is as warm as its surface** (`sunkAt_`): the warmth a point keeps is brought to the sea's level from its floor, some 26 degC colder 4 km down, and all deep water was taken for water that may be ice, so left flat.
- **Seen through, near the eye** (WA3, 2026-12-30): to 160 m, 470 where waves stand (`Waves::reach`), the land under the sea and under lakes is drawn at its bed (`sunk_`, `apart.wgsl`), and its water's top by a pass of its own after all that stands in it (`pass/water.wgsl`). It reads a copy of the view as it was before it, follows the way in, bent by the top's lean (1.333), to what is drawn there (`bentTo_`), and takes each colour by how deep the bed lies right under the top, less what is painted already on what is seen. Between 160 and 240 m (470 and 700) less and less is
  drawn apart, the rest painted on the land by the same losses. Its edge is where the land's own told depth is nought. None where there may be ice, by a river, or with the eye under water.
- **The floor near the eye is the one drawn** (`floorHere_`): to 500 m from the eye, none of it past 1,500, how deep it lies is told by the land's points, not worked out again a pixel at a time, which was a metre or two otherwise. Not under some 150 to 240 m: a point tells no more than 256.
- **Wet ground** (`wetShine`; rust-plan/13, N6) is water too, thin on its grains: a share of the sky by its slant and the star spread as wide as it is rough (closer the wetter), laid over its colour, which is darker for being wet. It was given as more light on the ground's own colour, a paler patch rather than a gloss. **Under trees it gives back the trees** (`woodsMirrored_`, `world/rules/made/crowns.wgsl`; the owner, 2026-12-25: it "ignores completely the trees"; [the research](../../../docs/render-tricks/15-reflections.md)): as closed as the crowns are over it (`shutOver_`), their colour from beside in the light they have there, and of the sky what their gaps let through that way; in the open, the sky as before. The colour is that of the wood the eye is in, or was in last, by its season (`u_beside`, told by `moment::woods::Woods`), from one wood to the next in some seconds: near, the ground is read from its rings, which do not keep whose trees stand there. No trunk or gate in its place: that is the next step ([what waits](../../../docs/backlog/03-the-3d-game.md)).
- **What all that shines gives back** is one text (`mirrored.wgsl`; the owner, 2026-12-25: "stuff like jumper's windshield, water, ice etc", then "Yes, step one"): the sky that way, through the place's fog and dust (`skySeen_`), for the jumper's glass;
  half of it from all round, no lower than some 12 degrees up, for what is rough (`skyRough_`: wet ground, clear ice, metal, the jumper's paint). All water is as it was, the sea's own words for the sky (`seaWaved`), a film's light all round: the trees on its shores, looked for from
  each pixel, cost 2.2 ms before a river, a film's own sky drew a pale line along a wooded bank, and the water is to be made anew (the owner, 2026-12-25). [The jumper](the-jumper.md), [the gate](the-gate-drawn.md) and [its DHD](the-dhd-drawn.md)
  see round them the trees of the wood the eye is in, by how closed it is (`u_wooded`, told by `moment::woods::Woods`), none once over their tops (`overSeen_`). Colours in their right place, no shape of anything; a hill before the sky is not told either.
- **A river runs** (`flow.wgsl`; [rust-plan/24](../../../docs/rust-plan/24-rivers-and-lakes.md), RW4, 2026-12-26). A piece of land, as it is made, works out how fast its two rivers run at each of its
  mesh's points (`speedsPacked_`, by the map's squares) and which way (`runsPacked_`, by how far off the river the points beside are), sixteen bits a river, in a place its slopes left free (`runsAt_`,
  `made/inputs.wgsl`). `riversOver` mixes them to a pixel, slack by the banks, and `flow_` takes them on, m a second in the eye's level plane, in twenty bits: the last ones of the pixel's width and of
  its climate, for no room was left (`flowInto_`, `flowRead_`; both `made/pass_colour.wgsl` and `made/near_kept.wgsl` read them). The way is kept a point, not taken from how the distance changes in a cell:
  that turns at once from a cell to the next, and the ripples were cut along straight lines.
- **What rides on it** is carried for 2.5 s, faded out and begun again elsewhere, two of them half a turn apart (`carriedBy_`): its ripples (`flowWaves_`, by the sea's table of before, `SEA_TOLD_`, from 2.8 m down to a
  hand's width, crests across the stream the more the swifter it is), its lanes of rough and smooth water some 4 m wide, which lie still, and its white water (`flowSeen_`), which comes as it runs nearly as fast as its own
  waves could (`flowSwift_`): a hundredth of it at half that, a third as it breaks; down a rapid's face it is carried for 0.7 s alone, in long threads down the stream (`rushedBy_`). A lake and the sea have none of it, and one turns into the other over the last 0.15 m a second.
- **From under it** (the owner, 2026-12-23: "so that underwater land can be seen too"): once the eye is under the water's top where it is (`Under::wet`; `u_seaWaves`'s last number, how deep, m), the
  land is drawn by its bed, each point lowered by the depth it keeps of its water and its slopes the bed's own (`drowned`, `bedUnder` in the land's made shaders, laid there by `tools/today/lean.mjs`), with
  no water over it, and what is seen goes through the water last of all (`throughWater`, `pass/smooth.wgsl`): each colour lost by its way, red first, the light lost on its way down too, the
  water's own light added; its surface from below is the sky in a round window 41 degrees off the level and steeper, the water's own dark beside it. The star's glare is left out there.
- With the old look (`--old-look`) none of it: the glint as it was.

- **By itself where nothing else shows** (`openSea`, drawn by [the land's](land.md) tiles of open sea): its floor's relief, the dearest part, is worked out only where it shows or tells of its ice
  (`seaFirst`, 2026-12-24). Its long swells and its first hills are read, the rest of it known to lie within some tens of metres of them, more in mountains (`floorStands`); so is told, for less,
  whether it lies all over a kilometre down, where the water's own colour is all there is, and whether it is surely all ice, or none, some way off the ice's edges (`floesPast`). The hills of the floor
  move those edges, a kilometre down too: near them it is worked out as before. Before that day only warm deep water did without it, its floor taken to stray by up to 2 km.
- **A crater dug under the sea's level in high land** (`craterFloor_`, 2026-12-27, ticket 191): the map knows nothing of it and says land there, so its water was pale shallows in the tiles of open
  sea and brown land round them, in squares. Where the map's land is 40 to 80 m up and more, its floor is as deep as the water is there, in both. In lower land, which a coast may cross anywhere, only
  where the water is some metres deep while map and relief say land, and its points are nearer than 200 to 800 m to each other (as seen from some tens of kilometres up and lower).

## What is modular

A wind: `seaWind_`. How a wind raises waves: `Raised::by`, `sheltered`, the swell in `Waves::raised`. The pictures' widths and lengths: `WIDES`, `ENDS`, the same in `seaWaves.wgsl`. How long white stays: `LINGERS`; how much there is by the wind: `whitened`, and `seaWhite_` in `seaWaves.wgsl`, the same. A river's ripples: `SEA_TOLD_`. A river's white water: `flowSeen_`'s `edge` and `cover`, which go together.

## What must hold

- Warm water is open at one's feet, where the ground is read from its rings, as further off: `a_warm_river_is_no_ice_at_one_s_feet`.
- The eye's place and the clock come round where the waves do: `the_sea_s_waves_come_round_where_the_eye_does`.
- The table of a river's ripples is their rule's: `the_waves_told_are_those_of_their_rule`.
- The card's waves are the processor's, `the_card_s_waves_are_the_processor_s`; as high as their wind raises them, `a_sea_is_as_high_as_its_wind_raises_it`; its swell no higher than told, however short a strong pull makes it, `a_short_swell_is_no_higher_than_told`; where they stand for all, `a_crest_stands_where_it_does_for_all`; what a pixel cannot show is in its roughness, `what_a_pixel_cannot_show_goes_into_its_roughness`.
- As much of a sea is white as its wind makes it, from near and from high up: `a_sea_is_as_white_as_its_wind_makes_it`, `a_sea_whitens_with_its_wind`.
- From 40 m, 4 km and 20 km up the star's path lies on it and the sea beside is the sky's, never black: `the_open_sea_gives_back_its_star_and_its_sky`.
- A deep sea's floor is never taken from its points, which tell 256 m at the most: `a_deep_sea_s_floor_is_its_map_s`.
- Its floor lies within what is told of it first: `the_sea_s_floor_lies_within_what_is_told_of_it_first`.

No weave, no rings, no contour lines, nothing that comes round in its waves at any height, and frozen water left as ice: looked at, no test.

## Why so

A dead calm mirror with one hard spot stood under 20 km, black where no star was; from orbit the rough sea's glint. The two met at a switch.

## Cost

**With real waves, white and the water's own pass** (2026-12-30, 2560 by 1440, RTX 4060 Ti; ms: the waves made, the water's pass, the land's colour; frames a second): deep sea at 2 m 0.1, 0.1, 2.7 (134), a windy one from 20 m 0.1, 0.2, 6.2 (91), a lake's shore 0.1, 1.0, 2.3 (82), a jungle shore 0.1, 1.7, 10.4 (55), a shelf at 2 m 0.1, 1.7, 17.7 (42). The colour that morning, before them: 3.3 on the deep sea, 8 on the windy one, 20 on the shelf, 2.8 by the lake (others' work lies between the two). The pass is over its 0.8 ms where shallows fill the view. **With its top moved** (WA6, timed 2027-01-01, the same size and card; ms: the water from above, its own depth, its depth in the frame's; the water's pass; the land's colour; frames a second): a beach 0.18, 0.04, 0.07; 1.9; 8.8 (59), deep sea at 2 m 0.20, 0.05, 0.07; 2.0; 1.9 (102), a windy one from 20 m 0.20, 0.05, 0.09; 0.2; 6.2 (87), from 200 m 0.2; 7.3 (78), from the jumper's seat 0.1; 1.7 (102), a warm bank from 200 m 1.6; 21.8 (35). So some 0.3 ms for the moving itself; and a deep sea at one's feet is now drawn by the water's pass, which had been left flat by mistake: 2 ms there, 0.8 less of the land's colour. The arrival at a windy sea is not timed; its pictures hold some 9 MB for the bed from above and 4 bytes a pixel for the top's depth, by their formats. What follows is of before them. The land's colour, ms a frame, 2560 by 1440, RTX 4060 Ti, 2026-12-23: over open sea from 1 km up 5.7, where it was 24.4 before its own small program (its land and its planet were worked out under it at each pixel); most of what is left was its floor. Without the floor where it cannot show (2026-12-24, ms before and after, frames a second): standing by a cold sea 4.4 to 2.7 (151 to 205), over it from 1 km 5.2 to 3.0 (106 to 138), a warm sea from 200 m 6.0 to 2.8 (119 to 193), a frozen one from 300 m 6.1 to 3.3 (115 to 174), a planet of seas from 900 km 4.2 to 2.4 (125 to 161). By the edges of its ice, as at 62 N, nothing. On the land as its streams leave it, since the same day, as much: 103 to 134 over a cold sea, 141 to 183 over a warm one, 118 to 166 over a frozen one, 136 to 158 from 900 km. Standing at a river's bank 8.6, its waves some 1.3 of them (2.1 before their groups went without dividing whole numbers). The eye under water costs nothing over it (the bank 9.8 with it or without); from 3 m under the sea over its shelf 11.8, 68 frames a second.

## State

Works: the owner's "make sea look realistic too (not full water work ye)" (2026-12-21). Since 2026-12-30 its waves are a real sea's and break white (WA1, WA2). Near the eye its surface stands up as they do, crests before the horizon, and a storm raises and whitens it (WA6, 2026-12-31), flat past some 700 m and where it may freeze. From over it, near the eye, one sees into the sea and the lakes, bent and by true depth (WA3); a river is a sheet still. Where the bed drops at once, as at some shores just under the water's level, a faint line shows (rust-plan/28, WA7). From under it no wave is seen, the bed has no plants of its own, and steps sound as on dry ground.

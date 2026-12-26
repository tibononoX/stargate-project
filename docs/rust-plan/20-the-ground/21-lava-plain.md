# The ground, 21: the lava plain, live lava above all

Part of [the ground](../20-the-ground.md). Researched on 2026-12-26 by Doc - High Intensity for part 18's drawing 13, on the owner's word of the fourteen drawings: "13 lava plains needs more work, where's the lava?". The cold forms in short are in [part 20](20-the-other-shapes.md). Drawn again since, and agreed by the owner the same day (told by Game - Rust conversion); built after the savanna.

**How sure**: a letter in brackets is a source, at the end, with how much of it was read. **[c]** is common knowledge, not checked against a paper. **[p]** is my own judgement or my own sum. Nothing here was tried in the game.

## In short

1. **What glows is what was torn open this second.** A skin of lava is at 800 °C after one second, 550 °C after a minute, 300 °C after an hour [B]: orange in the sun for under a second, black even at night after a minute and a half. So live lava is never a glowing sheet. It is **bright lines and spots
   on black**, where the crust is being torn: a channel's two edges, a fall, a vent, a front's newest toes, the seams between a lake's plates, a skylight.
2. **A live flow is a river on a bank of its own making**, 5 to 30 m wide in a bank five to ten times as wide, fast and open at the vent, slower and more and more covered down its length. Its inside hardly cools (6 °C in 10 km in a large one [A]): what changes is its **cover**, from open melt to smooth grey
   plates to rough clinker.
3. **By day and by night it is two pictures.** In full sun only melt above some 1,050 °C shows, orange beside black; at dusk every crack does; at night the whole stream, its smoke and the cloud above are lit [p]. Draw it at both hours.

## What the game has already [read in `made/fire.wgsl` and `made/firePaint.wgsl` only]

- **Flows as tongues** round each volcano: each sways, widens down its length, has a frayed edge, a step of its own thickness and an age in years. A lake in a live crater; ash downwind; a field of hot springs with pools.
- **A live flow glows over its whole width, the same from vent to toe**: black plates of crust (cells of 1.7 m and of 9 m) with glowing cracks, open melt in round patches of 8 to 23 m; one mean orange from afar; the ground lit within 90 m of it.
- **Cold lava**: black to grey between 10 and 1,200 years; bare, then its first plants, by a time of 150 years where it is warm and wet, longer in the cold and the dry; bare for ever where nothing grows.
- **Its light on what is by it** (ticket 154, 2026-12-26, the plain version, to be redone with the rest): up to eight lamps on the molten ground round the eye, lighting trunks, plants, stones, whoever stands there and the ground (`desk/src/lava_light.rs`, [the light that falls](../../../rust/docs/systems/the-light-that-falls.md)); its colour is one orange for all heats.
- **Not there**: anything that moves; a channel with its banks, a front, a tube, a skylight; any change down a flow's length; smoke or steam of the flow itself; the forms of a cold field (a tongue is smooth but for half a metre of noise).

## 1. Live lava

### Its heat, by day and by night

The brightness is my sum from Planck's law, for a body that gives 95 % of a black one's light [p]. Beside it, black crust sends back some 4 % of the daylight (0.02 to 0.04 on glassy samples [N]): 1,300 cd/m² in full sun (100,000 lux), 130 under heavy cloud, 5 at sunset, 0.003 under a full moon [c][p].

| Heat | What is that hot | Its light, cd/m² | Linear red, green, blue | Seen |
|---|---|---|---|---|
| 1,150 to 1,170 °C | Lava as it erupts [A][E]; still 1,140 °C after 10 km in a tube [E] | 3,100 | 1, 0.13, 0 | In full sun: over twice the sunlit crust, under half of sunlit pale sand (8,000). Vivid orange |
| 1,020 to 1,055 °C | The open face of a stream, its inside at 1,161 °C [B] | 600 to 900 | 1, 0.10, 0 | In the sun, just: orange-red beside black |
| 700 to 900 °C | The cracks of a rough front; a channel's middle, 871 °C on average [B] | 1.4 to 85 | 1, 0.02 to 0.07, 0 | Its hot end under heavy cloud and in shade; its cool end from dusk on. Never in the sun |
| 800 °C | A skin one second old [B] | 13 | 1, 0.04, 0 | From sunset on |
| 600 °C | A skin half a minute old | 0.09 | 1, 0, 0 | At night, plainly, under a full moon too |
| 525 °C | A skin a minute and a half old; the least heat that glows [H] | 0.007 | dull red | In the darkest night only |
| 300 to 550 °C | A channel's crust, a lobe's skin (269 to 682 °C measured) [B] | none | black | Never; it still warms one's face |

- **The rule of a skin's age** [B, after Hon]: `°C = 800 - 140 × log10(seconds)`. Crust thickens as the root of its age: 2 to 5 cm before it holds [O], some 8 cm in an hour, 0.4 m in a day, 1 m in a week [c]; a lake 100 m deep had 14 m of crust after three years [L], which fits.
- **Yellow is the eye dazzled.** The observatory's rule (yellow 1,000 to 1,200 °C, orange 800 to 1,000, red 600 to 800 [G]) is how it looks at night and on film. In linear light molten basalt is never yellower than 1 : 0.13 : 0 [p]: let the exposure turn it yellow, not the paint.

### A channel: the river of lava

| | |
|---|---|
| Size | 5 to 25 m wide and 2 to 5 m deep in Kilauea's flows [C]; 31 m (5 to 57) by 5.5 m on Mauna Loa in 1984 [B]; 100 to 300 m wide, 9.5 m at its deepest, at Kilauea in 2018, the most there is [D] |
| Speed | 10 to 15 m/s within tens of metres of the vent, 1 to 3 m/s a kilometre on [C]; Mauna Loa: 15 m/s at the vent, 2 m/s at 10 km [A]. Its front: under 0.1 m/s [C]; in its first hours 0.02 to 0.3 m/s by how much comes out (25 to 300 m³/s) [C] |
| Banks | It **stands above the plain**: a ridge with the stream in a trough along its top. Rubble pushed aside by the front, then coat upon coat of thin smooth overflows [C]. A channel 5 to 10 m wide lay in banks 50 m wide [A]; banks 5 m high on Etna [B]. Steep inside, gentle outside [p] |
| Three reaches | **Stable** (two fifths of its length): one trough, open or plated. **Between** (two fifths): lower banks, a river of glowing clinker. **Spread** (one fifth, 1 to 2 km): no channel, the whole width creeps, to the front [B]. The same shares at 25 km and at 755 m [B] |
| Across it | Dead crust stuck to each bank; a **torn bright line** along each side; between them the stream, which moves as one raft, all at one speed [B]. The middle at 871 °C on average, the sides at 556 °C [B] |
| Its cover | By its speed: `covered = 0.9 × e^(-0.16 × m/s)` [B]: under a fifth at 10 m/s, two thirds at 2 m/s, over four fifths at 0.5 m/s. A calm small stream was 96 to 98 % covered in its first kilometre [B]. A skin forms in some 100 s where nothing stirs it [A] |
| Down its length | The melt cools 12 to 14 °C in 2 km in a small stream, 5 to 7 °C in 10 km in a large one [A]: **it does not dull**. The cover does: smooth grey plates; slabs broken and piled; then spiny clinker, from **the banks** inwards, 2 to 5 km down [A][C]; then clinker ground round |
| Parts and joins | Round a rise it parts and joins, leaving an island of old land. It bends; over a step it falls, the crust is drowned and it glows across its whole width [A]. Blocked by rafts of crust or balls of lava (to 3 m [L]) it spills, mostly within 1 km of the vent [A] |
| Its pulse | The level rises and falls, spilling a thin sheet over the banks each time [L]. In 2018 a surge came about once a day and was at its height 4 hours on [D] |

### The rest of a live field

- **A rough front** (aa): a wall of loose clinker 2 to 10 m high [c] that creeps. Blocks roll down its face and are overrun; in the gaps behind them the inside shows red, 700 to 900 °C [B]: at dusk and at night, hardly by day. It clinks and rumbles [c].
- **A smooth front** (pahoehoe): **toes** 0.2 m thick and up to a metre wide bud one from another, orange for a second, silver-grey within a minute; they join and swell into lobes a metre thick [J], then into a sheet of 1 to 5 m within days [C][O].
  A small breakout covers 1 to 5 m² a minute, a large one 40 [I]; a front gains 120 to 400 m a day, by fits [J].
- **Breakouts are all over the field**, in clusters that move from week to week, many well upslope of the front [I]: at a tube's bend, at a break in slope, at the foot of a swollen dome (dense, blue and glassy [C]).
- **A tube**: a stream on gentle ground roofs itself over; from vent to sea, 10 to 12 km, took 2 to 8 months [C]. A stream 1 to 2 m deep at 1 to 3 m/s in a tube 3 m wide and 5 m high, larger by the vent [C][P]; it loses under 1 °C a kilometre [C]. Its line shows above by fume, long low domes, spatter spires 0.15 to 12 m high and breakouts [C].
- **A skylight**: a hole of a few metres in a tube's roof [c], the hottest and steadiest light of the field, deep in black rock, a thread of blue-white fume over it. On slopes of a few degrees and more: on flat ground the tube stays full and has none [C].
- **A lake**: rare, eight that last on the Earth [L]. Kilauea's was 280 by 200 m, 20 to 60 m below its rim [F]. Large black plates parted by narrow glowing seams: lava wells up along one shore, the plates drift to the other at 0.1 to 0.2 m/s and sink there, splitting and joining as they go [F]. The seams are **straight pieces that
  zigzag**, as mud's cracks, never curls [c]. Spatter where plates sink, thrown tens of metres; the level rises as much as 20 m, then falls in a fit of spatter [F].
- **How much is alight** [p]: a channel 20 m by 10 km is 0.2 km² in a field of tens, under a hundredth; by day only its fast upper reach is an orange band. A field fed by tubes: 1.3 m³/s [I] laid 0.2 m thick is 6.5 m² of new skin a second, each alight a second by day and 90 at night: **6 m² by day, 600 m² at night**, on square
  kilometres. From the air by day it shows no red at all.
- **For how long**: a fountain's flow, hours to days; Mauna Loa's of 1984 ran 25 km in 5 days [B]; a fissure's river 2 to 8 months (Kilauea 2018, Holuhraun, Laki) [D][M]; a field fed by tubes, 20 years and more [C]; a lake, years to decades [F].
- **Smoke**: the flow itself hardly smokes (flows and tubes give 1 % of an eruption's sulphur gas [C]). The plume stands over the **vent** (white, 4.5 km high and 60 km long at Holuhraun; fountains 800 to 1,400 m at Laki [M], most tens to hundreds [c]). Smoke where it burns plants, along its edges only. **Steam** where rain falls on it,
  for months [c], and a white acid wall of it where it meets water [K]. **Heat haze** over all of it [c]. At night smoke, steam and cloud are lit orange from below, seen from tens of kilometres [c].

## 2. Cooling, then life

| When | What |
|---|---|
| Seconds to minutes | Orange, red, black, by the rule of part 1. Smooth lava's skin is glass: black with a sheen, silver in the sun, here and there golden or blue [Q][R]. Rough lava is dull from the start, black to red-brown [c] |
| Hours to years | Walked on within hours, with care (300 °C after one: shoes melt [U]). Cracks of a thick flow glow at night for days [c]; it steams in the rain for months; a lake 100 m deep was not solid for decades [L][c] |
| Years to decades | The glass flakes off and the sheen goes: dull black [Q] |
| Centuries to millennia | Black, grey, brown, tan, orange, red, as its iron rusts and clay forms [Q]; the darker of two flows is the younger [Q]. Fast where it is wet and warm; a desert's flow is still black after 5,200 years [T][c] |

- **Life, by climate**: warm and wet (Hawaii): a pale lichen plain to see in 4 years, ferns in the cracks, a wood in under 150 years; the dry side of the same flow nearly bare [S]. Cool, wet, by the sea (Surtsey): a flowering plant in 1.3 years, moss in 3, lichen in 6 [S]. Cold and wet (Hekla): moss and lichen on lava under 70 years, a thick
  moss mat from 170 to 700 years, flowering plants and birch past 600 [S]. Cold and dry (Idaho, 383 mm a year, 4 °C): 15 % covered after 2,000 to 15,000 years [T].
- **Where first**: cracks, pits and fallen tubes (shade, damp, dust gathers); smooth lava before rough [S]; a cinder cone's shaded side first [T]. So green lines and dots in black, not a green wash.
- **Against the game's rule** [p]: its 150 years, longer in the cold and the dry, gives some 8,000 years for Idaho: it fits. Its black to grey in 10 to 1,200 years fits the wet; let the dry stretch it as it stretches the plants.

## 3. The land it makes

| Form | Size | Plan and section |
|---|---|---|
| Swollen smooth sheet | 1 to 5 m thick [C][O], one swelled by 23 m [R]; hundreds of metres wide [C] | A flat-topped rise on slopes under 2° (part 20); its edge a bank of tilted slabs with deep clefts [R]. On it ropes, from centimetres to festoons of metres [R], and low billows |
| Domes (tumuli) | Under 10 m high, metres to tens of metres wide [C][R] | Split along the top by one cleft; lava squeezed out of it in places [R] |
| Ridges | Most under 100 m long, to 500 m; to 15 m high [V] | Cracked along their length; two cracks at the edges if broad [V] |
| Pits | Tens of metres across (part 20); as deep as the sheet rose, 23 m in one [R] | Where the sheet never rose, over a knoll: their floor is the old level, their walls the sheet's edge [R] |
| Rough tongue | Its edge a step of 2 to 10 m [c]; hundreds of metres to kilometres wide [c] | Lobed in plan; clinker of 0.1 to 1 m over a solid core; a drained trough 5 to 25 m wide and 2 to 5 m deep along it, between two banks [C] |
| Fallen tubes | To 15 m wide, 1 to 15 m under the ground [L]; one cave 65.5 km long with 101 ways in [V], one every 650 m [p] | A row of pits and trenches down the slope, a dark arch at each end |
| Vents | Spatter cones 3 to 5 m and walls of spatter along a crack; cinder cones 50 to 350 m high, 800 m wide [V]; shields over a tube 500 m wide and 20 m high [C] | In a line along the rift: one 85 km long [T] |
| Islands of old land | From metres; one of 22 km² [T] | Older, with soil and its trees, a step below the lava round it |
| On wet ground, at the sea | Cones without roots, in swarms [V][c]; a new shelf, black sand; under water pillows a metre across [V] | |

- **Shares** [p, no source found]: on flat ground some 70 % swollen smooth sheet, 20 % rough tongues, 8 % islands, 2 % vents; on a slope the rough takes most. Smooth where little comes out and the ground is nearly flat; rough above 5 to 10 m³/s or on a slope ([2.12](../../terrain/2.12-volcanoes.md)).
- **How it begins and ends**: it begins at a line of cones or a shield. It ends **at a step**, the last flow's lobed edge on the old land, never in a fade; tongues reach on down the valleys. Several ages lie side by side, each of its own grey and its own green: 60 flows of 2,000 to 15,000 years in one field of 1,600 km² [T].
- **What changes it**: the slope (smooth and swollen under 2°, channels and clinker above); how much comes out; its age (part 2); rain and warmth, which hide a flow under a wood in 150 years or leave it black for 5,000.

## 4. When and where a world has it

- **Cold**: where [2.12](../../terrain/2.12-volcanoes.md) has fields of small vents (1,000 to 10,000 km², a cone every 2 to 7 km [p]), shields' flanks, rifts, hot spots' chains, flood basalts (single flows 10 to 100 m thick, to 750 km long [V]).
- **Live** is rare, and brief beside the land it leaves: one field erupted in eight spells over 13,000 years [T]; a shield's flank renews 20 to 90 % a century [S]; eight lakes last on the Earth [L]. So [p]: live lava only on a volcano the game already holds as live, one vent alight at a time, as its youngest flow; the lava plain a gate
  stands on is cold, of mixed ages. A heat-pipe world is the exception: half its calderas alight (2.12).

## 5. How it is seen

| From | By day | By night |
|---|---|---|
| 300 km | A dark blot, its edge in fingers down the slope; the young flows darker stripes on the old; a white plume tens of km long | One orange point, the cloud over it lit [c] |
| 30 km | Tongues, each of its own grey; green islands; the plume. The live stream: at most a hair of orange by the vent | A line, bright at the vent and fading to its toe; sparks where the front breaks out |
| 3 km | The stream in its bank, parting round islands; lobed fronts; cones in a line; a tube's row of pits | A mottled band; skylights as steady points |
| 300 m | Plates and seams, the two torn lines, a fall; smooth against rough | Every seam |
| 30 m, on foot | Ropes, toes, clefts, clinker; the sheen; the air shaking | The glow on one's face; the cracks under one's feet |

- **Mean colour**: young smooth lava near black, 2 to 4 % [N]; rough lava black-brown and matt; old lava grey to brown; planted lava grey-green in lines. **What light tells**: smooth lava glints, whole flats flashing silver towards the sun; rough lava never does. A low sun picks out steps, domes and clefts.
- **Near as far**: the stream's mean light must be worked from the same shares as near (how much is open, by its speed, down its length), so that from afar it is bright by the vent and fades to its toe, in place of today's one orange [p].

## 6. What a player comes upon, and what kills

- **Landmarks** [p, from part 3's sizes]: a way into a tube every half kilometre along one; a split dome every few tens of metres on a swollen sheet; a cone every 2 to 7 km; an island of old woods; a drained trough with a frozen fall; moulds of trees the lava stood round [V]; ice that lasts 2,000 years in a tube, moss gardens at its
  mouth [T]; blue glassy lava at a dome's foot [C].
- **Heat** [p: my sum for someone standing, open melt at 1,100 °C and crust at 550 °C; 2 kW/m² is borne for long, 5 for a quarter of a minute [c]]: a stream 10 m wide and two thirds covered gives 20 kW/m² at 2 m from its bank, 3 at 10 m, 1 at 20 m.
  A river 100 m wide and mostly open: 11 at 10 m, 5 at 20 m, 1.6 at 50 m. A toe is reached to a metre or two, for seconds [U].
- **Thin roofs**: crust over a tube or a skylight's lip gives way; heat and fume from a hole warn of it [U]. **Blasts**: gas from buried plants gathers in holes tens of metres from the edge, as far as some 100 m along old tubes, and throws rocks a metre wide [K][U].
- **At the sea**: a new shelf 60 by 240 m slid away at once, another in 6 seconds; hot rocks thrown 90 m inland; acid steam that scalds [K][U]. **Gas**: stay upwind [U]. **Cold lava** cuts as glass does; most are hurt walking in or out [U].
- **Speed**: a front goes slower than a walk; the rare killers are a lake that empties (to 100 km/h) and a great flow's first day (3 to 4 m/s) [L][C].

## 7. Other worlds

| World | What changes |
|---|---|
| Lighter | Flows thicker and longer ([2.12](../../terrain/2.12-volcanoes.md): some 6 times on Mars), channels and tubes far wider: tubes may hold to 500 m on the Moon against 15 m here [W][L]. Imbrium's flows: to 1,200 km, their fronts 10 to 35 m [W] |
| No air (the Moon, Io) | No smoke, steam, haze or fire. The skin cools much as here (it cools by its own light [c]). Fountains throw far wider: no steep cones, low dark sheets [c] |
| No air: what stays | Lobed fronts, channels (one 1.5 km wide and 300 m deep), tubes and their pits (5 to 900 m; one 65 m wide and 36 m deep), domes [W]. Gone: all that water, ice and plants make. The rock darkens and reddens over ages [W] |
| Io | Lakes in calderas 41 km wide on average, one 202 km: its crust sinks as a wave moving 1 to 3 km a day, every 400 to 600 days [W]. Flow fields over 300 km. Lava to 1,330 °C, some six times as bright as basalt's [W][p]. Black fresh lava; red rings 1,000 km wide round the great plumes, gone in months to years; white frost [W] |
| Thick hot air | Few blasts, little ash (2.12); flat domes 15 km wide and more, under 1 km high [W] |
| Thin air, cold | More blasts and ash; sheets hundreds of km long; cones without roots where lava ran on wet or frozen ground [W] |
| Cold and wet | Lava on ice: steam, floods, pillows and glass rubble, table mountains [V]. A flow warm inside stays a bare black stripe in the snow for years [p] |
| Another star | Cold lava takes that star's light; its own glow does not change. Under a dim star it shows by day at a lower heat: with a tenth of the daylight, melt at 900 °C is as plain as melt at 1,050 °C here [p] |

## 8. How it is made, at one point alone [p throughout; never anyone's code]

- **A river needs no flow map.** A flow map (a painted direction for each texel, two copies of the pattern blended half a turn apart) pulses, stretches and resets, which showed worst on what glows [X]. A lava stream has one way to go and a known speed at each length: the time a parcel took from the vent, `age(along)`,
  is a sum done once (a closed form, if the speed falls evenly down the length). A pattern laid in `(age - now, across)` rides down for ever with no reset.
- **Lanes, not shear.** Slid evenly across, any pattern smears into streaks and curls: the marbling to avoid. As the real stream does, move the middle as one raft and each side as two or three narrow lanes, each at its own steady speed; the lines between lanes are the torn bright lines. They follow the banks: long, near straight.
- **Plates are cells with straight sides** (`platesAt`): a cell is crust or open by its own number against `covered`, a seam by its true distance to the cell's edge (today it is the difference of the two nearest middles, which makes seams of uneven width [X]).
  Cells keep their size in metres by taking the lattice from the local speed, as a pixel's width chooses one today; where one lattice hands over to the next the plates split and join, as real ones do.
- **Heat gives light by one table** (part 1's): open cell 1,050 °C, seam 800 to 1,000 °C, fall and vent 1,150 °C, crust none. Day and night then come out by the exposure alone.
- **The cover's kind by length**: smooth plates, then tilted slabs, then clinker from the banks inwards; the banks, the trough and the three reaches from `along` and `off`, which each tongue has already.
- **Toes**: cells along the edge, each on a turn of a minute or two (out, bright, silver, grey), only in clusters that drift. **A lake**: the same cells in a frame that slides one way. **A skylight**: one cell on a tube's line. **Afar**: the mean of the same shares.
- **Simulations** (particles with heat and thickness [X]) need the neighbours and the past: to compare with, not to use.
- **What looks fake**: a glowing sheet, as bright by day as by night; swirls of two noises slid over each other; the pulse of a flow map; crust that stays while the glow slides under it; lava level with the ground, thin and quick as water, with no bank and no step; yellow painted in; no light on the banks and the smoke; red in every
  crack of a cold flow; one look from vent to toe.

## 9. Drawing 13, what to change, most important first [p]

1. **Put the river in.** Along the rough tongue a trough some 15 m wide between two raised banks: open orange at its far end by a low spatter cone with a fountain and a white plume, plated nearer, clinker nearest, ending in a creeping front with red in its gaps.
2. **Two drawings**, as the frozen plains have summer and snow: under cloud by day, and at dusk. In full sun there is honestly little red to see.
3. **The rough tongue is too tall and too brown**: clinker of half a metre to 2 m, one lobed edge of 2 to 10 m, black-brown and matt. Now it reads as a mountain range.
4. **The grey flats need their own forms**: a few domes split along the top, a pit, a ridge, one row of fallen roof with a skylight alight; a silver sheen on the youngest sheet; fewer and straighter cracks.
5. **The green in the right places**: cracks and pits of the old flow only, and one island of old land with its trees a step below. **A cone or two** on the skyline, in a line.

## What this did not settle

The shares of the forms, the height of a rough flow's edge and of its banks, a skylight's size: common knowledge or my judgement.

**Two figures asked of the game's code, looked up the same day** (`firePaint.wgsl`, read by Doc - Research and plans; not looked at in the game):

- **The glow is in cd/m²** (it is divided by the 127,000 of a thing as bright as the sun's light, `SUN_CD`). Its hottest melt is given 16,000, some five times part 1's 3,100 for lava as it erupts; and from afar a whole live flow is given 3,000, as if it were open melt from bank to bank. With a third of it open the mean is some 1,000. Both are the paint's own choice until now: to be judged by eye beside part 1's figures.
- **The rock's colour is right**: 0.17 is a colour as on the screen, which `reflects` turns into 0.023 of the light sent back, within the 2 to 4 % of young lava.

## Sources

"Read" is through the page-reading tool, which gives its own account of a page; long pages in part. [A], [B], [C] I read myself as text, in the parts named. "Told" is as a search told it, not opened.

- [A] K. Cashman et al. (1999), Bulletin of Volcanology 61, 306, https://pages.uoregon.edu/cashman/pdfs/Cashmanetal1999.pdf (its summary, opening, the channel of May 1997 and its cooling).
- [B] A. Harris, S. Rowland (2001), "FLOWGO", Bulletin of Volcanology 63, 20, https://www.soest.hawaii.edu/GG/FACULTY/ROWLAND/pdfs/FLOWGO.pdf (its three flows, the crust's cover and heat, its discussion).
- [C] J. Kauahikaua et al. (2003), USGS Professional Paper 1676, 63, https://wpg.forestry.oregonstate.edu/sites/default/files/seminars/pp1676_Kauahikauaetal.pdf (channels, swelling, tubes, what forms over tubes).
- [D] Kilauea 2018: https://www.usgs.gov/volcanoes/kilauea/news/photo-and-video-chronology-kilauea-july-17-2018 and its neighbours (told); https://www.usgs.gov/publications/dynamics-and-evolution-kilauea-lower-east-rift-zone-2018-fissure-8-lava-flow-and (summary read).
- [E] https://www.usgs.gov/faqs/how-hot-a-hawaiian-volcano. [G] https://www.usgs.gov/news/volcano-watch-remotely-measuring-temperature-kilauea-lava (told). [H] https://en.wikipedia.org/wiki/Draper_point.
- [F] Kilauea's lake, https://www.usgs.gov/volcanoes/kilauea/science/chronology-kilaueas-summit-eruption-2008-2018, https://pubs.usgs.gov/publication/sir20185008 (told).
- [I] https://www.usgs.gov/publications/thermal-mapping-a-pahoehoe-lava-flow-kilauea-volcano; https://www.usgs.gov/publications/pahoehoe-flow-cooling-discharge-and-coverage-rates-thermal-image-chronometry (summaries read).
- [J] https://www.usgs.gov/observatories/hvo/news/volcano-watch-pahoehoe-lava-makes-fitful-advance-june-27th-lava-flow; https://pubs.usgs.gov/publication/70200852 (told).
- [K] https://www.usgs.gov/observatories/hvo/news/volcano-watch-molten-lava-plus-vegetation-can-create-hazardous-explosions; https://en.wikipedia.org/wiki/Laze_(geology); https://en.wikipedia.org/wiki/Lava_delta.
- [L] https://en.wikipedia.org/wiki/Lava, https://en.wikipedia.org/wiki/Lava_lake, https://en.wikipedia.org/wiki/Lava_channel, https://en.wikipedia.org/wiki/Lava_tube.
- [M] https://en.wikipedia.org/wiki/Laki; https://en.wikipedia.org/wiki/2014%E2%80%932015_eruption_of_B%C3%A1r%C3%B0arbunga. [N] https://ui.adsabs.harvard.edu/abs/2019AGUFMEP21E2204R (told).
- [O] K. Hon et al. (1994), https://www.usgs.gov/publications/emplacement-and-inflation-pahoehoe-sheet-flows-observations-and-measurements-active (told; the root law's figures from memory). [P] J. Kauahikaua et al. (1998), https://pubs.usgs.gov/publication/70020452 (told).
- [Q] https://www.usgs.gov/observatories/hvo/news/volcano-watch-sun-exposure-can-help-determine-age-lava-flows; https://www.usgs.gov/news/volcano-watch-lava-rocks-come-many-colors.
- [R] https://www.nps.gov/articles/000/inflation-structures-lava-rise-plateaus-inflation-pits.htm; https://www.nps.gov/articles/000/lava-flow-forms.htm; https://www.nps.gov/articles/000/lava-flow-surface-features.htm.
- [S] https://www.usgs.gov/news/volcano-watch-lava-flow-forest-primary-succession; https://en.wikipedia.org/wiki/Surtsey; Hawaii's lichen, https://www.nps.gov/parkhistory/online_books/science/5/chap2.htm, and Hekla, https://escholarship.org/uc/item/4zj4t818 (both told).
- [T] https://en.wikipedia.org/wiki/Craters_of_the_Moon_National_Monument_and_Preserve; https://en.wikipedia.org/wiki/Carrizozo_volcanic_field; https://en.wikipedia.org/wiki/El_Malpais_National_Monument.
- [U] https://www.usgs.gov/news/volcano-watch-hazards-lava-viewing; https://www.usgs.gov/news/volcano-watch-viewing-lava-safely-kilauea-advice-those-who-do-a-lot-it.
- [V] Wikipedia: Pressure_ridge_(lava), Hornito, Volcanic_cone, Rootless_cone, Kipuka, Lava_tree_mold, Kazumura_Cave, Pillow_lava, Tuya, Columbia_River_Basalt_Group (https://en.wikipedia.org/wiki/ and the name).
- [W] Wikipedia: Volcanism_on_Io, Loki_Patera, Rille, Lunar_lava_tube, Space_weathering, Volcanism_on_Venus, Volcanism_on_Mars; Imbrium's flows, https://ntrs.nasa.gov/citations/19740040061 (told; a later count finds its fronts under 10 m).
- [X] A. Vlachos, "Water Flow in Portal 2" (2010), https://advances.realtimerendering.com/s2010/index.html (its listing); https://catlikecoding.com/unity/tutorials/flow/texture-distortion/; https://iquilezles.org/articles/voronoilines/; https://80.lv/articles/making-lava-for-games/;
  D. Stora et al. (1999), "Animating Lava Flows", and a poster of 2024, https://diglib.eg.org/bitstream/handle/10.2312/sca20241172/sca20241172.pdf (both told).

# 15. Grass as tall as it grows, walked through

Part of [PLANT_MAKER_PLAN](../PLANT_MAKER_PLAN.md). Asked by the owner, 2026-12-22, after the sheet of sixteen kinds' cards: "This isn't nearly varied
enough, where's the tall grass? Long spikes like wheat on earth etc?", then "make grass as tall as it could get in real life, and depending on the
conditions of the planet" and "walk through that grass by pushing it away, like it does when walking on grass". It ends the thigh's cap (LOOK_RULES,
"What grows, in 3D"). Paths from `rust/`.

## How tall grass grows on the Earth (~)

| Grass | Leaves | In flower | Where |
|---|---|---|---|
| Grazed sward, alpine turf | 0.05 to 0.15 m | to 0.3 m | grazed, cold |
| Hay meadow (timothy, cocksfoot, fescues) | 0.25 to 0.5 m | 0.5 to 1.2 m | temperate, moist |
| Steppe bunches (feather grass) | 0.25 to 0.5 m | to 1 m, long awns | dry summers |
| Wild grain (wild wheat, barley, rye) | 0.3 to 0.7 m | 0.5 to 1.2 m, dense spikes, awns to 15 cm | dry summers, mild winters |
| Tallgrass prairie (big bluestem, switchgrass, Indian grass) | 0.6 to 1.2 m | 1 to 2.5 m | warm summers, 0.6 to 1 m of rain |
| Wet savanna (thatching grass, red oat grass) | 0.5 to 1.1 m | 1 to 2.5 m | hot, wet season |
| Sedges, rushes of wet ground | 0.35 to 0.9 m | to 1.5 m | wet |
| Giants (elephant grass, pampas, a warm marsh's reeds) | 1.2 to 2 m, arching | 3 to 4 m plumes | hot the year round, wet |

Bamboo and giant cane are woody: their own family (slice 3).

## Its heights

- **A kind's height** is drawn within its form's (`world/src/numbers/grass/forms.rs`, the table above for its leaves), then made more or less by its
  places' wetness (×0.7 to ×1.3) and by its gravity as g^(-1/3) (half the Earth's gravity, a quarter taller), never over **2 m of leaf**
  (`forms::grass::genes::TALLEST`: a blade drawn up to 1.35 times it, a seed stem 1.4 times that, its plumes some 4 m up, elephant grass's).
- **New forms**: a tallgrass prairie's (warm path, a meadow's where it rains over 0.6 m: fingers, plumes, open panicles), wild grain (cool path, a
  meadow's or a dry land's: most stems in flower, long dense spikes, long-awned, curing gold), giants (warm path, a year's mean over 20 °C and over
  1.2 m of rain, or a warm marsh: elephant grass's, pampas's tussocks, plumes and panicles over one's head).
- Bunches over 0.3 m still only where it rains over 0.6 m a year (part 02); so are giants in a marsh.

## Walked through

- **Where one walks**, and where one went these last seconds (`world::moment::trodden::Trail`): the feet's place now, then one kept every 0.3 m
  walked, sixteen in all, each forgotten after 8 s, the whole forgotten when one is put elsewhere (over 20 m in a beat) or stops walking (flying,
  seated, between two gates). The desk steps it each frame (`desk/src/flown.rs`) and tells the grass (`draw::grass::TRODDEN`, a block of its own,
  `draw/shaders/tufts.wgsl` `trodden`).
- **A blade** (`draw/shaders/grass/blade_corners.wgsl` `trodden_`) leans away from each place within reach of it: 0.3 m for short grass, to 0.55 m for
  grass over 1.2 m (one's body meets it higher, and wider), as much as the place is near and recent; short grass is trodden down (half its height,
  underfoot), tall grass parted round one, its blades bent aside. A place left behind lets it stand again: within some 5 s short grass, 1.5 s tall
  grass, which springs back.
- **Cost**: sixteen places read by a blade's corners only within 12 m of where one stands; none while nobody walks. Timed alone in the game's window
  (2560 x 1440, the eye 1.7 m over world 27's savanna at 10.487, 84.996 in its summer, the middle of three readings, against the commit before): the
  things' pass 4.12 ms (3.28 before: chest-high grass where it was 0.4 m, more of each blade on screen), the land's colour 3.20 (3.16), the card's
  whole frame 11.23 (10.44); 60 frames a second either way.

## The far cards as the near blades

The owner, 2026-12-22: "grass tips colored close to the camera but white afar, make sure impostors follows the grass type, colors, sizes etc
correctly". The cards' pictures held how far up its blade a texel was, and painted a head as straw made brighter by its form (cotton 1.75 times):
near, a head is its kind's heads' colour. Now a picture's second channel holds how much of a texel is heads (a head 0.9, its stalk up to 0.25 at its
top, as `blade_corners.wgsl` colours them), and the cards colour it so (`card_pixels.wgsl`); its brightness its blades', the thinner at the
picture's top. Far off, where the cards melt into the ground's colour, a kind's straw is its straw and its heads' colour by how many of its blades are
dead and how many seed stems (`grassFarStraw`, `seen_of`). Its form and sizes were already the near ones' (the pictures painted from its genes, its
seed stems 1.4 times its blades, the cards 1.35 times its height); a giant's own plumes are no longer swapped for the warm path's heads.

## Tested

`world/tests/grass.rs`: every kind within its ranges, none over 2 m of leaf (`every_kind_is_within_its_ranges_as_tall_as_real_grass`).
`forms/tests/grass.rs`: today's nine as genes, seen far off on a meadow's green with their straw and heads, within 0.04 of today's colour
(`today_s_nine_as_genes_are_seen_as_today`).
`world::moment::trodden`: a walker leaves a place each stride, standing leaves none more, put elsewhere or gone leaves none
(`a_walker_leaves_a_way_behind`).

## Not yet

Others walking (other players, the person when the eye is far from him): only one's own way. The jumper parked presses grass as before (`u_shipAt`),
not yet told in this game. The sound of grass brushed aside. What tall grass hides behind it is still drawn (culling, LOOK_RULES). The far cards do
not part: they begin at 32 m.

## Heads near the eye

2026-12-24, seen by the Rust game's session on world 27: a wood's grass "plain white … like paper strips", near and far. Four causes:

- **A head was one flat triangle**, half a metre long, of one colour. Now it is cut out of that triangle a pixel at a time, by its form
  (`rust/draw/shaders/grass/heads.wgsl` `headCut_`): an ear of overlapping scales, a plume of hairs ragged at its edge, a panicle of thin branches with
  their grains, a rush's cluster on its side. No corner more is drawn; what is cut away is dropped before it is lit. What is finer than two or three
  pixels goes into its mean, a slender shape, never dots, and that fills out to the outline of its pictures by the time they take over (far as near).
- **Four times too many near the feet**: the denser grass had its seed stems too, 146 plumes a square metre on that wood. The tufts that stand near the
  feet alone have none now (`tuft.wgsl`, 64 more in `t_lie.w`): as many heads there as at 20 m.
- **A silver head gave back 0.6 of the light**, near snow's. As shown it gives a third, as dry grass does, and is a little warmer (`dried`, `head_most`,
  `rust/world/src/numbers/grass/mod.rs`), near and far alike; a gold one is as it was. It is laid on **after** a world's kinds are chosen: they are picked
  the most unlike one another, their heads' colours too, and changed in the table (tried first) world 27 grew another grass, half as tall.
- **A plume was painted far off nearly a metre long**: half its stem. A third of it now, a quarter slimmer (`HEAD_FROM`, `forms/src/grass/stems.rs`).
- **Timed** (alone, by turns, each twice, that wood at 2560 x 1440): 134 frames a second before, 133 after; the grass and things 0.12 ms more.
- **For whoever goes on**: near, an ear covers about half of what its picture does where one takes over from the other (as the old triangle did); wider
  near, it was a club. A head near is a flat strip that keeps its turn: seen edge-on it is thin.

## Slimmer, straighter ears

2026-12-25, with the owner's OK. On world 27 the ears close by were broad red leaves lying every way on the grass. Three causes, three mends:

- **As wide as a finger**: an ear near is a third of its triangle wide now, not half (`heads.wgsl`), and fills out to its picture's width by the time that takes over.
- **Leaning as far as leaves do**: a stalk is stiff. Seed stems lean 0.6 of what a leaf does, near (`blade_corners.wgsl` `STEM_STIFF_`) and in the pictures seen far off
  (`forms/src/grass/stems.rs` `STEM_STIFF`) alike.
- **All of one colour**: each ear keeps some of its young colour or has gone to straw, as many of each.

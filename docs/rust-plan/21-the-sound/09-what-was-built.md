# 21, part 9: what was built and proposed

Part of [the sound, held against today's games](../21-the-sound.md). What each of [its steps](06-the-steps.md#the-steps) measured, does or proposes, a part each. **S1 and S2 are done;
S3's voices, S4's water, S6's night and S9's what hides, made first as propositions, are in the game since 2026-12-24** (the owner: "just improve the sounds and put them in"), not heard yet.

## What S1 measured

2026-12-23; the figures and how they were taken are in the game's own page, [the sound mixer](../../../rust/docs/systems/the-sound-mixer.md#cost). In short:

- **Cost, timed alone.** A point 0.1 to 0.4 % of a core, 0.2 as a rule; a wide sound 0.2 (leaves, wind, sea) to 1.3 (crickets, frogs, bees); the test's full
  scene 4.8 % through headphones, 3.4 on two speakers: under its aim of 5 %, with little to spare. **Proposed: the aim stays at 5 %, and the points at 24.**
  A step that wants more points takes them from the wide insects and frogs, each of which costs as much as five to eight points.
- **Loudness, over a made half hour of play.** Normal −31.5 LUFS, its highest peak −7.9 dBTP; Night −35.4 and −10.7; Cinema −25.3 and −3.7. The −23 the owner
  chose is 8.5 dB over Normal: turned up as it is, its peaks would pass the −1 dB agreed by 1.6 dB. So S11 needs its limiter, or a lower figure.
- **For the owner's ear in S11**: the same gate opens 12 dB softer on a windy plain than in a still wood, because the ear is used to the wind there.
- **Not measured**: how loud it is on real land with its covers and rivers (after S2: the same command), nor how loud players in fact set it.

## What S2 does

Built on 2026-12-23, held until the owner had heard it, and put in on 2026-12-24 (asked "Once you've listened, should the sound that follows the land go
into the game?": "Put it in"). That yes is for this step alone, not for what is proposed below. How it works is in the game's own page,
[what is heard](../../../rust/docs/systems/what-is-heard.md#how-it-is-built). In short:

- **The land is asked** at 113 places round the ear, by the rule it is drawn by: its cover, its water, its river and what that carries, what the boots meet.
  12 to 15 µs a frame while one walks (timed alone), a thousandth of a core; nothing while one stands still. Flown low at 250 m/s, 40 to 45 µs a frame, 0.7 ms the
  longest: a third of a hundredth of a core, over the 0.1 % guessed for this step, on the game's side and not the sound's thread.
- **Checked against the ground itself**: on a line of 400 m across the nearest river of ten worlds, the river told and the ground's own water agree at each
  place asked.
- **The cold is heard as it is seen** (found by the pictures of the open copy, world 77 in its winter): a river, a lake or a shore drawn as ice is silent, boots
  meet ice and snow where they are drawn, grass under snow does not rustle, and insects go by the warmth there now, not by the year's mean.
- **The 32 covers have their lines** of [part 4](04-the-covers.md), with today's voices only; what no voice of today's can do (a tundra's whining insects, a
  mangrove's shrimps) is left out, not replaced. A world has some three kinds of each voice and deals them to its covers.
- **Walked with no window** (`desk/examples/land_walk`: a real world, its nearest edge of two covers, then down to its nearest river, heard twice over the
  same steps, today's way and by the land), and in an open copy. On world 200, 2026-12-24, by the Audio Tuner over the world opened: on a savanna
  grasshoppers 69 dB and bees 66, cicadas 62 from the left, where the trees stand; 200 m on, among them, cicadas 73 all round, grasshoppers 56; the river 48 dB
  from there, 66 on its bank, each time from the side it is drawn.
- **For the owner's ear**: by a stream, or in a savanna's insects, one's own steps sound softer than today: the ear is used to what lasts there, as it was
  made to be, and today nothing lasted there. The insects are at the level they had, some 67 dB in a savanna's morning: loud.
- **How loud, on real land** (one to two minutes' walk on each of four worlds, Normal, no gate): −33 to −40 LUFS by the land, −28 to −42 by the biome
  (two of the four heard before the cold was told).
- **In the Audio Tuner** (2026-12-24, agreed with Tool - Ascended Editor): a cover picked is heard by its own line, by the same rule as the game's land; under
  "Heard as", the biome marked "as before" is today's way (by order, `sound "Woods" "as before"`).
- **The two ways are not equally loud there** (the 32 covers, dawn, noon, dusk and midnight, six worlds' voices, dB at the ear by the tuner's own figures;
  `ascended/examples/two_ways.rs` tells them all, or a cover named hour by hour): within 3 dB in 88 of the 128, and on the whole the same (0.9 dB softer).
  Where they part it is what lives there, not a volume changed: fewer insects or none by day (at noon woods −17, temperate rainforest −27, evergreen forest
  −11, marsh −12; at dawn green ribbon −10, and swamp forest −14 with its birds softer too); frogs come at midnight (bog +27), insects on old lava (+21),
  birds on bare rock at dawn (+10). **The louder of two sounds better to an ear, whichever it is**: the tuner brings them to one loudness only with its
  second phase.
- **Not done**: a tree, a perch, a reach of the brook as a thing of its own (S3, S4, S8); the boots' wet and frozen ground (S7; ice and snow are
  told, with today's steps on them).

## What S3 proposes

2026-12-23, as propositions beside the one hiss there was; **in the game since 2026-12-24**. Eleven voices, made by rule, no recording:

| What the wind blows through | The covers that have it | What tells it from today's hiss |
|---|---|---|
| Needles | taiga, temperate rainforest | A sigh whose pitch climbs with the wind |
| Broad leaves | woods, swamp forest, green ribbon, old lava | Thousands of small knocks, in bunches as branches tremble |
| Bare twigs | the same woods in winter | Low, hollow, few knocks |
| Hard leaves | jungle, evergreen forest, Mediterranean scrub, mangrove | Lower and slower clatter |
| Reeds | marsh | A dry rattle under a hiss |
| Stiff dry grass | steppe, savanna, tussock moor, salt marsh | High and fine |
| Soft grass | meadows, high ground, bog | A soft rustle, little pitch |
| Heather | heath and moor, tundra | Thin, high, a faint whistle in it |
| Blown sand | desert, sand sea, beach, cold desert | Nothing under some 5 m/s, then a fine hiss |
| Rock's edges | bare rock, lava plain, frost-broken stone, fresh lava | A narrow low whistle that wavers |
| A gully | badlands | A hollow moan |

- **To judge**: `sound/examples/wind_voices.rs` writes a file for each, today's for 14 s, then the proposed one for 14 s, on the same cover, in the same
  wind rising from a breeze to a strong one. Each is brought to the level of today's leaves, so that none wins by being louder; where today has nothing (sand,
  rock, a gully) the first half is the wind alone.
- **By itself a proposed voice is louder than today's under trees**: some 10 dB in woods, 6 in a marsh or a savanna (worked out from the code; Tool - Ascended
  Editor measured 10.3, 9.3 and 4.5). Today's hiss follows the wind at the ear, 0.8 m/s in a wood in the breeze; the voices the wind up at the crowns, which
  is what blows the leaves, 5.3. In those files both halves have the crowns' wind, so today's blows harder there than in the game. Which wind is right for the
  game is the owner's to hear: a voice's own level can be brought down.
- **Where the numbers are from**: the plants' from the web game's study of them (Fégeant 1999, Bolin 2009); sand, edges and gullies are reasoned, the least
  sure.
- **Found on the way: in a wood the wind is hardly heard at all today.** The leaves over one's head are worked out by the wind at one's ear, which the trunks
  shelter: 19 dB, where a meadow's grass has 36 in the same breeze. As proposed, what grows above one is blown by the wind up in the crowns, so a wood would
  be some 20 dB louder than today in a breeze. In the files both halves have that wind, so that the voice alone is judged; how loud is a question of its own.
- **Since, as it went into the game (2026-12-24)**: each of the four sides has its own voice, so that a wood walked into comes ahead, then at both sides, then
  behind, one voice becoming the next over 1.6 s; one wind for all of them, whose gusts go by from where it blows, up and down by a fifth of its speed; grass,
  reeds and sand from round one's feet, trees from over one. The wind is the crowns', so a wood is louder than it was: the ear gets used to it.
- **Not done**: trees near as points one can walk up to; the gusts one hears are not yet the ones one sees go over the grass.

## What S4 proposes

2026-12-24, **in the game since that day**, in place of one river and one surf. How it works is in the game's own page,
[sounds proposed](../../../rust/docs/systems/the-lands-voices.md). In short:

- **A brook is heard from its bank**: its nearest place, one up it and one down, slid along as one walks; followed so along a winding one, the ear is taken to
  within 0.3 m of its edge at the worst (a test, on a made land). It babbles in runs of bubbles, each ringing no longer than one of its size does; more water is
  lower and louder, a great river deep and wide hardly speaks.
- **A still shore laps by the wind** and by how far that blows over the water; nothing in a calm, nor at a marsh's pools. Today a lake breaks as a small sea.
- **The sea's wash by what its beach is of**: sand draws back softly, shingle rattles, rock is slammed and drips; each wave runs along the beach.
- **To judge**: `sound/examples/proposals` writes eight places, each heard twice, today's then the proposed, brought to one loudness.
- **How sure**: a bubble's pitch and how it dies are measured science (Minnaert; van den Doel 2005); how many, how grouped, how loud against the rush, and the
  whole of the shingle and the rocks, are reasoned from the web game's recipes, the least sure.
- **Not there**: rapids and falls, the land does not tell how steep a river runs; a rock in a brook as a thing of its own; ice that creaks (S10).

## How a proposition is written and heard

Settled between Game - Sound and Tool - Ascended Editor, 2026-12-24, as the owner asked for them to work together. **One holder** (`sound/src/own.rs`) and one
file, JSON, in `rust/ascended/sounds/<layer>/<letter>.json`: the wind's voices, water's, what hides, the night's, each voice by its numbers' names; one that
is not named stays as it is today ([a sound proposed](../../../rust/docs/recipes/a-sound-proposed.md)). The tuner's phase 2 is merged, and the sound's side
fitted to it on the branch of Game - Sound: **done, 2026-12-24**. **Next, Tool - Ascended Editor's**: the three families shown in the tuner, S2's covers in its
words. The listening page goes once the tuner has all of its families.

**Mended 2026-12-24**: the hiss over sand was cut and begun again every second or so (seen in an open copy's recording, world 77's gate): a slow voice held one level, then snapped to the next. Each now glides from one to the next.

## What S5 does

2026-12-24, by made ways only (the recordings still wait for the owner's yes). How: [the land's voices](../../../rust/docs/systems/the-lands-voices.md).

- **Each bird has its own songs**, its species' for good, sung a little otherwise each time; each world's and each cover's birds have others. Eight kinds: whistlers, trillers, warblers, sparrows' chirps, doves, crows, gulls' cries, shore birds' pipes.
- **To judge**: whether a wood at dawn sounds of birds or of a machine; whether one's song comes back too often; the crow, the least sure of them.

## What S6 proposes

2026-12-24, **by made ways only** (no recording: that list still waits for the owner's answer), **in the game since that day**, over the night's wide choruses. How it works: [sounds proposed](../../../rust/docs/systems/the-lands-voices.md).

- **Crickets, bush crickets and frogs near are heard one by one**, up to nine, each in its own place and staying there as one walks: by a pond,
  three crickets together 63 dB at the ear over the 56 left of their wide chorus, four frogs 71 over 54 (today the choruses alone: 74 and 68).
- **By the warmth**: a cricket's chirps, 47 a minute at 12 °C and 121 at 24; none under 5.
- **Frogs along the water's edge**, none on dry ground; two of one water answer each other. **They fall silent as one walks up**, and begin again some ten seconds
  after.
- **An owl** of two kinds and **a nightjar** in place of today's two notes and churr.
- **To judge**: seven places in `sound/examples/proposals`: a meadow warm, cool, and walked through; a pond; a jungle; an owl; a nightjar.
- **How sure**: how each is made follows how the animal makes it, by the web game's numbers; the levels (80 dB a metre off for an insect, 88 for a frog) are of the
  order published for loud kinds, not measured here.
- **What it costs**: 0.13 % of a core a cricket, 0.09 a frog, nine at the most, over the choruses, which go on. The full scene of the test is still 4.8 %, against
  the 5 the owner chose: little is left for more.
- **Not done**: owls and nightjars by recordings, which the list has; the day's cicadas and birds (S5, S8); not tried in a world yet.

## What S9 proposes

2026-12-24, **in the game since that day**; before, only the hills hid. How it works: [sounds proposed](../../../rust/docs/systems/the-lands-voices.md).

- **The woods between take a sound's highs**, by how many metres of them lie on its way: a bird 100 m off with 68 m of wood
  between is 3.4 dB softer and keeps its highs up to 2.9 kHz, where the air alone leaves it 5.
- **The gate, its DHD, the jumper and boulders** are plain shapes a sound bends round: over them, past both sides, through the gate's ring while nothing fills
  it. A brook straight behind an open gate loses 15 dB, and what is over 2 kHz; behind a gate at rest, nothing; walking past, a jumper takes 12 dB at the
  most, a boulder of 1.8 m 10. Small things hide only the highs.
- **To judge**: five places in `sound/examples/proposals`: a walk behind a gate open and at rest, behind a jumper, behind a boulder; a bird deep in a wood.
- **How sure**: the bending is measured science (Maekawa), used as three ways added up, which is an estimate; what a wood takes is a published figure for thick
  leaves (ISO 9613-2), made harder in the highs by reasoning.
- **Not done**: trees' trunks one by one (the wood stands for them); the fine land within 100 m, which the plan lets drop: the hills are still the map's coarse
  ones, lifted under the ear; the wide sounds (leaves, the sea) are not hidden; not tried in a world yet.

## What S7 does

2026-12-24, **in the game since that day, by made ways only** (no recording: that list waits for the owner's answer), not heard yet. How it works:
[the body heard](../../../rust/docs/systems/the-body-heard.md).

- **What was wrong**: a step was one burst of noise at the ear, each 0.75 m walked: five a second at a run, where legs make three, all as loud on every ground.
- **Now each foot is heard when and where it lands**, by the walker's own body, which told it all along to nobody: a walk's heel, then its ball, a run's one
  strike, the toes leaving, a foot turning, a skid, a jump, a landing with what one carries coming down after; cloth and gear; a leg through tall grass; one's
  breath, all but silent at rest, through the mouth after a sprint.
- **22 grounds in place of 12**: also moss, ash, a salt crust, wet leaves, wet sand, crystal, snow in a hard frost (it creaks) and in a thaw, laid stone (the
  gate's), the sea's bottom. At a water's edge the ground is wet; on a boulder it is rock. The recipes are the web game's, made live: no step is heard twice.
- **Levels**: moss 7 dB under packed soil, gravel 4 over; a run 7 dB over a walk. On gravel at a run, some 14 dB over a light wind.
- **In time with the feet** (the owner, that evening: "not synced with actual footsteps"): the old ones went by the distance walked; the new ones struck a walk's
  sole a third of a second late, half-way to the next step. Now it comes as the drawn toes land, and the sound is told in the same picture.
- **Not done**: a wet film on hard ground, which waits for the rain; real pieces in place of made ones, if the owner's ear asks for them.

## What S11 does

2026-12-24. Figures and how: [the sound mixer](../../../rust/docs/systems/the-sound-mixer.md#how-loud-the-game-is).

- **As loud as the owner chose**: half an hour of play at −24.3 LUFS in Normal (−23, give or take 2), where it was −34.5: some 10 dB louder, all of it.
- **Nothing over −1 dB**: a true limiter sees a blow 3 ms ahead and holds it, never cut flat.
- **The gate and its DHD are always minded**: a wind no longer takes 12 dB off a kawoosh or hides a key.
- **To judge**: whether it is too loud all at once (`USED` in `loudness.rs`, 1 for 1 dB), the kawoosh beside the rest (`HUGE`, `CEILING`), the jumper's cabin.
- **A fresh read of all that went in that day** found eleven faults, mended with it: steps on rock where there was none when seen from behind, no season told to the
  sound (winter woods rustled in full leaf), all that is made 8 % low on a device at 44.1 kHz, voices short by night water, a breath heard under the sea. **A second read, of the mix**, found nine more, mended too: the south given the north's season, a winter of 20 °C
  without a cricket, all that a sleeping device missed begun at once, a sharp blow over −1 dB, a kawoosh cutting two voices short, a steep slope still heard as rock.

## What S12 to S16 do

Made on 2026-12-24, straight into the game, by the owner's word that day ("just improve the sounds and put them in"). **None of it heard by the owner yet**; each is
measured from what comes out, and there to be made better as they hear it.

- **The gate and the DHD (S12).** Why they sounded closed: one channel of sound at one point, no lows and no highs in it, nothing given back by the air round it.
  Now each stands as wide as it is (the kawoosh over the ring's 6.7 m, a chevron over less, a key as wide as a hand), its two flanks unlike each other; the air close
  round it answers within some 60 ms, never as a late echo in the open; and what its recordings lack is made under them: a chevron's weight and ring, the kawoosh's
  blow and spray, the wormhole drawn back, the DHD's keys and dome. The open wormhole has water-like glints over its hum. How alike the two ears are (1: one
  place, shut in): a kawoosh at 6 m 0.23, at 20 m 0.55, at 150 m 0.96, one place again; a chevron at 8 m 0.52, a key 0.33.
- **The ride through the wormhole (S13).** The web's trip and the owner's own levels, all round one: the plunge, the tunnel's roar from four sides, a whoosh for each band of
  light that goes by, from ahead to behind, far voices, the stars closing in, the blow as all turns white. Made as it is heard, so that a longer loading
  stretches the roar and never the end; no two rides alike. How: [the ride heard](../../../rust/docs/systems/the-ride-heard.md).
- **The recordings (S15).** All 40 checked: 19 had been cut from the show too loud, the tops of their waves sliced flat, up to two thirds of the way across: harsh and shut
  in. Those tops are worked out again from the sound round them; what lies under hearing is taken out, silences before a sound (up to 0.37 s) dropped, ends that stopped short
  faded, hiss sunk, no seam in what goes round. Done as they are read, so the 2D game's files are as they were. What the mp3 threw away over 16 kHz does not come back.
  How: [the recordings](../../../rust/docs/systems/the-recordings.md).
- **The jumper (S16).** The web's hum and drive, never brought over before, made again from the notes measured in the show, a side to each ear: 0.30 alike hovering and
  0.5 flown hard, 1.0 before. Its power up and down, its pods, its ramp and its lamps are heard, from the cabin and from outside; its walls muffle it and the world outside,
  less with its ramp down; seen from behind, it is heard whole. How: [the jumper heard](../../../rust/docs/systems/the-jumper-heard.md).
- **A fault found on the way, there since the sound came into the program**: nothing heard once was ever let go. The clock it was told by was set back twice a second, so
  that after some twenty steps the birds had no voice left, and the land round the ear was asked too seldom. Mended: it has a clock of its own.
- **Next for each, by the owner's ear**: is the gate wide enough or too much so (`bloom` and the width of its rows in `table.rs`); the ride's levels (`DB` in `ride.rs`);
  the jumper's level aboard (the row `cabin`) and how muffled it is there (`WALLS` in `craft.rs`).

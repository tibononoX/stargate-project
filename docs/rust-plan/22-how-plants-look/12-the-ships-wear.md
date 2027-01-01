# The ships' wear: each bears the marks of where it stood

The owner, 2026-12-29: "Do you think you can apply the same kind of weather as you did on the gate (minus the creeping plants) to the jumper and the new tel'tak? the idea is to have them
look like they stayed in their environment for long, and to carry is per ship (they're now individual entities). So a sand gate biome would get sand worn ships, icy ones iced ships, jungle one
with moss marks etc. Each of the types would eventually clear over time (max 1h, depending on the effect (for ex ice should melt faster etc)). It would be independently tied to the ships so if
I cross the gate with a sand worn jumper to an ice planet, I end up having an ice jumper and sand worn one. Eventually I'd like these effect to slowly build up on the ships too, see it as
wear & tear, so ships carry marks of their time you know?"

The same day, having seen it: "Improve what you've done first, they don't looks as good as they could (for ex moss is too even spread, we shouldn't see patterns etc). And extend the maximum time to
12 hours (moss takes too little time to build up). Also, glass should have SOME of the effect, not strong enough to bother the player but visible enough to see what the ship has been through
(maybe on the rim and edges of the windshields, with some little marks in the middle, but not bothering or big enough to obstruct your view). And yes start on marks that never fully go."

## What a ship bears

The five things [the gate bears](10-the-gate-s-wear.md), by the same rules, so that a ship looks as the gate it stands by: a green film, moss, dust or sand, rime, snow.
No plant climbs it. Its lamps, its nozzles and its inside stay clean, the windshield's signs stay to be read; its glass takes a little, below.

- **A ship nobody has moved** has stood there for long: all its place lays is on it, from the first time it is seen.
- **One that comes to another place** keeps what it bears, which goes in its own time, while the new place lays its own over it. So the one flown from a sand sea stands sandy beside the ice
  world's own iced one, and is iced too a while later.
- **It is each ship's own**, by its ID, kept in the file of the ships from one run to the next. The time the game was shut counts, where it was left.

## How it is painted

`draw/shaders/wear.wgsl`, one paint for the ships and the gate since 2026-12-29 (the owner: "This needs to be the case for the gate and DHD too"); how a ship takes it, `ship_worn.wgsl`:

- **No patterns.** Seven sizes of one noise, 3 m to 3 mm, each pushed out of place by the slope of the one before, and rough here where it is smooth there: no size of blot comes back over the hull.
- **Things lie where they would**: moss in the seams and what is shut in, on ledges, low down and on one side, each ship its own side, in colonies with ragged edges, young and pale at their
  rim, thick and dark within, a stain round them and under them; much of the hull has none. Sand low down, in the seams, on what is flat, and in a few streaks under what holds it. Snow on what
  is flat, swept off some of it, a sprinkling past its edge. Rime thickest on the side the wind came from.

## On the glass

The owner, 2026-12-29: "The marks on the windshield should also be visible from inside the ship too". Looked at from the pilots' seats of both ships, in a jungle and on an ice sheet. The Model Viewer lays its plain backdrop over what is seen through the
glass, its marks too: from the seats they are judged in the game. The panes are thick since that day (3D design: "it shows the jumper's windshield lacks thickness"), seen
from the seats out to their own rim, so nothing is taken off for a frame any more.

`draw/shaders/ship_glass.wgsl`, both windshields, seen from outside and from the seats: a thin veil of dirt over all of the glass, thicker here than there, washed down in tracks by the rain, with specks;
more along the rim, in some stretches of it; moss in colonies along the rim. The veil never covers more than some 36 hundredths away from the rim. Snow heaps at the foot, frost grows in from the rim.

Put right 2027-01-01, seen on World 114 from space: colonies of moss, and the rim's dirt, came up to the middle and hid parts of a planet (the owner's words, above: "not bothering or big enough to obstruct your view"). Both are
now gone a forearm in from the rim (`AHEAD_`, half as far on the Tel'tak's small panes), at full wear too; over the middle are the faint veil, even, and the little marks: specks, flecks, scratches.

The owner, the same day, of the first one (a crust at the rim, hardly anything within): "the moss from the cockpit doesn't look right, too simple, and only on the rim very strongly / The whole windshield needs
some faint layer of dirt accumulation/moss etc, like the rest of the ship does, just make sure it doesn't fully obstruct the view (some little dirt is fine, like a real windshield would)"; and "Make it
reflect properly to light too, a scratch should be visible under specific light". So: dirt lights up before the sun, moss lets light through where it is thin; a scratch, on the glass or on the hull, sends
the sun to the eye only square to itself (`catches_`): in arcs round the sun when one looks towards it, next to nothing elsewhere.

And: "make sure the outside wear/dirt matches from inside too". Each mark was at the same place and covered as much from both sides, but sand by a low sun shone from the seat and moss was near black: from
within all of it now has nearly the light it has outside (`glassMarks_`).

And of the jumper's outline: "make sure it correctly follows the outlines of the windshields, on the jumper some parts are ignored". Its rim was a box with round corners, up to a hand off at the steps of its
foot and head; it is now the opening's own lines (`jumperIn_`), each corner of the glass within 12 mm of them by the test (`forms/tests/glass.rs`).

### Its scratches, made anew (2026-12-30)

The owner, with a picture from the jumper's seat before the sun in space: "Those scratches needs much improvements, look for free resources online as reference". They were short dashes, one in the middle
of each cell of a grid, most with a twin beside it.

Looked at (nothing taken from them, none kept: they are stock pictures): worn plane windows and car windscreens against the sun, by "scratched airplane window sun" and "windshield wiper scratches" in a
picture search; the best, a Cessna 182's window (dreamstime 148139880). What they have in common: hundreds of hairlines, long, a little bent, every way across each other; of each only the stretch square to
the light shines, a web round the sun, thick close to it; broken, pressed harder here than there; whole patches rubbed, others nearly clean; pits between; against a bright sky the deep ones are thin dark lines.

`draw/shaders/ship_scratches.wgsl`: a pixel works out which way a scratch must run to shine there, and looks for the lines of that way alone, of 13 ways of hairlines and 11 of longer ones; so there are
thousands for the price of four. Three ways of deep ones, few, are looked for everywhere. The glass they are laid on is pulled about by a noise, so that they bend together. Tried first on paper, with no
game: the first were too neat, as stars' trails, and too many pits looked like stars.

### Kept out of their rooms (2026-12-30)

The owner, with a picture of the jumper's dashboard, moss in its slots: "the new weathering layers can bleed INSIDE the model sometimes". The wear goes by a surface's material, and what is dark and sunk
in the jumper's rooms (the dashboard's slots, the bulkhead's grooves, the hollows of the aft bays) was of the hull's seams' (`mat::GAP`); so was the dark sheet behind the rear, whose foot is seen from the cabin over the shut ramp's hinge. Both are now of one of their own, `mat::SLOT`, as dark as the grooves, which mirrors no sky: a surface seen from its back mirrored all of it, a pale line across the cabin's floor.
What bears the weather is told once, `mat::WEATHERED`, and a test holds both ships' rooms to none of it, at every level of detail (`forms/tests/worn.rs`).

### Kept out of what is folded away (2026-12-30)

The owner, with a picture of the jumper from behind, its pods out and green: "The jumper seems to have gotten weathering in its pods arms and inside of the pods, which shouldn't be the case as they're
closed when landed / Normal wear can come there (the one that accumulated like the windshield's scratches), but not the environmental ones, unless they're built up in flight with the pods open".

What is folded away is of the hull's own materials, so it bore all the hull does. It is told apart now (`mat::IN_POD`, `mat::IN_BAY`: the same materials, so many on): the pods' arms, engines and bars, their panels'
inner sides and edges, their bays; the weapon bays, their racks and drones. The panels' outer sides are the hull's.

- **The pods have marks of their own** (`Bears::podded`), laid at the hull's pace but only while they are out, where the hull too is laid on: low over the ground, or stood on it with the pods left out. Shut in again they keep them,
  and lose them in time, with no rain nor wind to hasten that; ice melts. A ship seen for the first time has clean ones.
- **The weapon bays never bear any**: they are open for seconds.
- **The marks for good** (faded, rubbed, stained, scratched) are on all of it, as on the hull.

### Its hull's own wear, made anew (2026-12-30)

The owner: "did the hull visual wear got an update like the windshield did? The windshield looks very good now", then "Yes, redo the hull's scratches, edges and stains on both ships". They were short straight dashes, soft
patches along the edges, one wide run of brown.

Looked at (nothing taken from them, none kept: stock pictures): "scratched chipped military green painted metal" and "C-130 fuselage worn paint" in a picture search. What they have in common: paint is broken off sharply, in lobes along
an edge with loose chips beside them, most tiny, a few wide, thickest on what goes first through the air; fine scuffs lie in patches, most one way, pale and low in contrast, a few cuts to the metal among them;
stains run straight down in many thin runs, of all lengths. Tried first on paper, with no game: small chips with pale rims were pebbles, bent scratches were hairs, runs pushed about by a noise were marbled.

`draw/shaders/ship_aged.wgsl`, both ships and the pods too: scuffs in three sets along the way it flies, cuts in three more, and every way those that would shine there (the glass's own lines, `strand_`); `bareIn_`, how far a
place is inside bare metal, from which its sharp rim, its pale lip and its thin shade; stains in runs down to a centimetre wide. Each is left out from where it is finer than a pixel, so the hull from afar costs less than it did.

### Seen close (2026-12-30)

The owner, with a picture of the windshield's film and moss a metre from the eye: "if you can improve the weathering/dirt/moss etc resolution when up close it'd be great, lacks a bit of details/depth". It was
noise alone, its finest blots some six pixels wide there. What there is to be seen from close by (`closeUp_`, `draw/shaders/wear.wgsl`), on the ships, the gate and its DHD alike: round things side by side, lumps 11 mm
wide with others 3 mm wide on them, each with a slope of its own that takes the light, a little darker between them (black there, a hull was a field of pebbles), what is low seen past what is high as one goes by. Moss is cushions of shoots, its edge breaking up into single
ones; dust lumps of grains; snow and rime crystals. Gone by itself from farther than it can be told (5 mm a pixel). On the glass a finer grain too, and flecks of dirt by themselves.

### Beside the suns' glares

World - Suns gives each kind of star its own halo out in space, held by what covers the glass (`draw/shaders/clearing.wgsl`, reading how much the glass's paint covers). So the scratches light no glow of their own round the
sun: their lines alone.

## How fast, in real time

From none to all, and from all to none where nothing hastens it: the constants of `world/src/moment/ship_worn.rs`, to be changed there. Twelve hours at the most (the owner, 2026-12-29; one hour at first).

| | Laid in | Gone in | Sooner |
|---|---|---|---|
| Snow | 45 min | 4 h | over 0 °C it melts: some 8 minutes at 20 °C; blown off as it flies |
| Rime | 1 h | 3 h | the same: 6 minutes at 20 °C |
| Dust, sand | 3 h, ten times as fast in a dust storm | 6 h | rain washes it off, twelve times as fast; the wind of its flight, up to seven; a minute in water |
| A green film | 6 h | 9 h | |
| Moss | 12 h | 12 h | |

## What was seen

- In the game: deserts 18 and 24, the jungle 3000, snow on 3015, 153 and 3374. A jumper of world 24 put beside world 3374's own (its line in `ships.txt`), sandy as it came, half under snow and
  rime after three minutes, none of its sand left after an hour (`worn 3`, `worn 60`). The test flies one through the gate: `desk/tests/by_the_gate/ships.rs`.
- The Tel'tak shows less sand than the jumper: its slopes are steep and it mirrors the sky.
- **What it costs**, alone, 2560 x 1440, the ships from close by, with their marks and without, twice: the Tel'tak 0.3 to 0.45 ms a frame, the jumper 0.2 and less.
  The uneven paint against the first (SW1b, that day, twice, worlds 3000 and 3374, both ships from close by and the gate from 5 m): 0.1 to 0.3 ms more in the jungle, none on the ice, where the gate is
  0.2 ms quicker; what others had merged meanwhile is in it.
  The glass made anew, from the jumper's seat (twice, alone, both worlds, 2560 x 1440): what is drawn through and over the picture 0.93 ms in place of 0.72, some 0.2 ms more; the whole frame the same, 100 to
  106 frames a second. From outside, both ships and the gate close by: none on the ice, 0 to 0.5 ms more in the jungle, uneven from one run to the other.
- **What all of it costs** (SW8, 2027-01-01; alone, 2560 x 1440, noon, no weather, every mark at its most: `worn 240`), the picture's own milliseconds with it less those without (`passes`, `worn off`),
  each twice, the two within 0.1 ms of each other. Each thing fills the view, the dearest there is; from farther it is less, by how much of the view it takes:

  | From | World 3000, moss: before, now | World 24, sand: before, now | The whole picture on 3000 now, with and without |
  |---|---|---|---|
  | The gate, 6 m | 0.7, 0.7 | 0.8, 0.7 | 13.8, 13.1 |
  | Its DHD, 1.6 m | 1.3, 0.9 | 1.2, 0.8 | 13.3, 12.4 |
  | The jumper's side, 3 m | 3.3, 2.9 | 3.1, 2.7 | 12.8, 9.9 |
  | The Tel'tak's, 5 m | 4.7, 2.9 | 4.6, 2.9 | 11.7, 8.8 |
  | The jumper's seat, through its glass | 1.9, 1.2 | 1.7, 1.1 | 12.5, 11.3 |

  What made it cheaper: the noise it all lies by, in its sizes under 10 cm, is read from a block where it was worked out once (`soft.wgsl`, `forms::soft`: 96 numbers a side, 4 MB on the card), in
  place of some hundred and fifty sums a pixel each; what shows nothing at a pixel (stains, runs, grains from close by) is not worked out there. The widest sizes are still worked out: the block comes
  back every sixteen cells, and the moss stays where it was. Found by taking each part out in turn (`--tries`), not by reading: the noise was half of a hull's, its scratches a fifth, its chips and its
  clumps next to nothing. What is left of a hull's: its widest noises, then its scratches (each of eight sets looks for its line at every pixel). Reading the next two sizes from the block too would save 0.1
  to 0.3 ms more, and move the moss.
- Not seen: marks washed off by rain or in water, blown off in flight, a dust storm (their rules are tested: `ship_worn.rs`); the browser's version.

## The marks for good (SW2)

The owner, 2026-12-29: "Eventually I'd like these effect to slowly build up on the ships too, see it as wear & tear, so ships carry marks of their time you know?", then "yes start on marks that never fully go".
Four, each 0 to 1, each slower the more there is (`world/src/moment/ship_aged.rs`); two thirds of what is left comes in:

| | How it looks | What makes it |
|---|---|---|
| Faded | paler and greyer where the day falls on it | 80 hours of flight, or 60 days standing |
| Rubbed | bare metal along stretches of its plates' edges, chips by them | 40 hours of flight, 10 with sand on it, 4 in a dust storm; 30 days standing in sand |
| Stained | brown in the seams, down from them, at its foot | 30 days green, 10 days of hard rain |
| Scratched | thin straight scratches low down and on its nose; hairlines and pits on its glass | what it strikes at over 3 m/s, a third of what is left at the most each time |

Each ship begins with a few of its own. No scorch from heat: a jumper does not glow (the owner's word, `sim/src/felt.rs`). In the Model Viewer: "Its age".

## The steps

| Step | What | Done when | How it stands |
|---|---|---|---|
| SW1 | The marks on both ships, by their place; each ship its own, kept; laid and gone in time; a pick in the Model Viewer, an order for a driven copy (`worn 20`: twenty minutes on) | looked at in sand, ice, a wood and a jungle; one flown from sand to ice seen beside that world's own; timed | Done 2026-12-29 |
| SW1b | A better look with no patterns, up to 12 hours, a little on the glass (the owner, 2026-12-29) | both ships looked at in the Model Viewer by each kind of place, and from the seats | Done and timed 2026-12-29 |
| SW2 | Marks that never quite go: paint faded and rubbed, scratches, by the hours it was flown and the places it stood in | looked at new, worn and very worn; kept from one run to the next; timed | Done and timed 2026-12-29, the glass made anew with it |
| SW3 | The windshields' scratches made anew, after photographs (the owner, 2026-12-30) | looked at from both ships' seats before the sun, by day and in space; timed | Done 2026-12-30, timed 2027-01-01 ("What all of it costs") |
| SW4 | None of it in the ships' rooms (the owner, 2026-12-30) | a test on both ships; looked at from their seats and their aft rooms | Done 2026-12-30 |
| SW5 | More to see from close by: tufts, grains, flecks (the owner, 2026-12-30) | looked at from the seat and from a metre or two, ships, gate, DHD; timed | Done 2026-12-30, timed 2027-01-01 |
| SW6 | None of it on the pods, their arms and their bays but what they caught while out; none in the weapon bays (the owner, 2026-12-30) | a test of what is told apart; looked at with the pods out, clean under a mossy hull; that they catch it while out is held by a test (`pods_bear_only_what_they_caught_while_out`), not seen in the game | Done 2026-12-30, timed 2027-01-01 with the rest |
| SW7 | The hull's scratches, edges and stains made anew, after photographs (the owner, 2026-12-30) | both ships looked at close up and whole in the Ascended Editor's Model Viewer; timed | Done 2026-12-30, timed 2027-01-01 |
| SW8 | What it all costs, SW3 to SW7, the gate's and the DHD's wear with it: timed as "What it costs" says | each one's milliseconds told, on world 24, with the wear and without; what is dear made cheaper | Done 2027-01-01 ("What all of it costs"): a third less on the Tel'tak, the glass and the DHD, a tenth on the jumper, the same look |
